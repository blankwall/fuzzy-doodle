use clap::{Parser, Subcommand};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{self, BufReader, Read};
use std::path::{Path, PathBuf};

#[derive(Parser, Debug)]
#[command(name = "fuzzy-doodle", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Compute size and SHA-256 manifest for a file
    Manifest {
        /// Path to the target file
        path: PathBuf,
    },
}

#[derive(Serialize)]
struct ManifestOutput {
    file: String,
    size_bytes: u64,
    sha256: String,
}

fn compute_manifest(path: &Path) -> io::Result<ManifestOutput> {
    let file = File::open(path)?;
    // 64 KiB buffer for efficient streaming I/O
    let reader = BufReader::with_capacity(64 * 1024, file);
    let (size_bytes, sha256) = hash_reader(reader)?;

    Ok(ManifestOutput {
        file: path.to_string_lossy().into_owned(),
        size_bytes,
        sha256, // hex::encode outputs lowercase by default
    })
}

/// Core streaming hashing logic decoupled from filesystem I/O
fn hash_reader<R: Read>(mut reader: R) -> io::Result<(u64, String)> {
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];
    let mut size_bytes: u64 = 0;

    loop {
        let bytes_read = reader.read(&mut buffer)?;
        if bytes_read == 0 {
            break;
        }
        hasher.update(&buffer[..bytes_read]);
        size_bytes += bytes_read as u64;
    }

    Ok((size_bytes, hex::encode(hasher.finalize())))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Manifest { path } => {
            let manifest = compute_manifest(&path)?;
            let json = serde_json::to_string(&manifest)?;
            println!("{}", json);
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Cursor, Write};
    use tempfile::NamedTempFile;

    #[test]
    fn test_sha256_known_vectors() {
        // NIST standard vector: empty input ""
        let (size_empty, hash_empty) = hash_reader(Cursor::new(b"")).unwrap();
        assert_eq!(size_empty, 0);
        assert_eq!(
            hash_empty,
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );

        // NIST standard vector: "abc"
        let (size_abc, hash_abc) = hash_reader(Cursor::new(b"abc")).unwrap();
        assert_eq!(size_abc, 3);
        assert_eq!(
            hash_abc,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn test_streaming_across_multiple_chunks() {
        // 200 KiB payload (> 3x the 64 KiB buffer size)
        let payload = vec![b'A'; 200 * 1024];
        let (size, hash) = hash_reader(Cursor::new(&payload)).unwrap();

        let expected_hash = hex::encode(Sha256::digest(&payload));
        assert_eq!(size, 200 * 1024);
        assert_eq!(hash, expected_hash);
    }

    #[test]
    fn test_deterministic_json_output() {
        let mut temp_file = NamedTempFile::new().unwrap();
        temp_file.write_all(b"hello world").unwrap();
        temp_file.flush().unwrap();

        let path = temp_file.path();
        let manifest_1 = compute_manifest(path).unwrap();
        let manifest_2 = compute_manifest(path).unwrap();

        let json_1 = serde_json::to_string(&manifest_1).unwrap();
        let json_2 = serde_json::to_string(&manifest_2).unwrap();

        // Identical runs produce byte-for-byte identical JSON
        assert_eq!(json_1, json_2);

        // Verify exact key ordering and expected values
        let expected = format!(
            r#"{{"file":"{}","size_bytes":11,"sha256":"b94d27b9934d3e08a52e52d7da7dabfac484efe37a5380ee9088f7ace2efcde9"}}"#,
            path.to_string_lossy().escape_default()
        );
        assert_eq!(json_1, expected);
    }
}
