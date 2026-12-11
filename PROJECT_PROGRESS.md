# Software Supply Chain Security Lab — Project Progress

Repository: `blankwall/fuzzy-doodle` (Public)

## Phase Status

| Phase | Title | Status |
|---|---|---|
| Phase 1 | Basic build pipeline | In progress (Milestone 1.1 complete; 1.2 in progress; 1.3 pending) |
| Phase 2 | GitHub Actions supply chain security | Not started |
| Phase 3 | Dependency security and malicious packages | Not started |
| Phase 4 | Artifact integrity and cryptographic provenance | Not started |
| Phase 5 | SLSA and hardened build systems | Not started |
| Phase 6 | Artifact consumption and enforcement | Not started |
| Phase 7 | Supply chain detection and incident response | Not started |

## Implemented Controls

- **Milestone 1.1 (Rust target app — complete):**
  - `Cargo.toml` + committed `Cargo.lock` (binary crate, 50 resolved external crates).
  - Streaming SHA-256 manifest CLI (`fuzzy-doodle manifest <path>`) delegating cleanly to `hash_reader`.
  - Unit + integration tests and strict `cargo clippy --locked --all-targets -- -D warnings` passing.
- **Milestone 1.2 (Baseline CI & Release workflows — in progress):**
  - `.github/workflows/ci.yml` created with deny-all top-level `permissions: {}`, job-scoped `contents: read`, pinned Rust `1.93.1`, `--locked` enforcement, and 5-day artifact retention.

## Outstanding Work (Phase 1)

- Run `cargo fmt` locally before first push.
- Author `.github/workflows/release.yml` (split `build` and `release` jobs, artifact transfer, least-privilege token scoping).
- Push to GitHub and verify live Actions runs.
- Milestone 1.3: Inert vulnerable workflow audit in `labs/phase1-workflow-audit/` + Phase 1 interview checkpoint.

## Core Interview Mental Models

1. **Pre-runtime execution:** Dependencies run untrusted code before production (Rust `build.rs`/proc-macros, Python `sdist`/`.pth`, npm `postinstall`).
2. **Lockfiles = consistency, not safety:** Prevent silent drift & post-lock tampering, not initially-malicious versions; require `--locked` in CI.
3. **Never co-locate untrusted execution with high-privilege credentials:** Split build from sign/release across separate job VMs with minimal per-job permissions.
4. **Signatures prove origin, not cleanliness:** Compromising build inputs before signing yields a valid signature on malware.
5. **Workflows share blast radius until explicitly isolated:** Weak PR/issue workflows can subvert downstream release pipelines via repo writes, secrets, or caches.

## Key Concepts Covered

- **Build-time arbitrary code execution in Rust:** Enabling `derive` features on `clap` and `serde` pulls in 2 proc-macro crates (`clap_derive`, `serde_derive`) and 10 `build.rs` crates (`cpufeatures`, `getrandom`, `libc`, `proc-macro2`, `quote`, `rustix`, `serde`, `serde_core`, `serde_json`, `zmij`) across 50 external crates. Both proc-macros (loaded as native shared libraries into `rustc`) and `build.rs` (compiled & run as native binaries) execute unsandboxed during `cargo build`, `cargo check`, and IDE indexing (`rust-analyzer`).
- **Limits of `Cargo.lock`:** Lockfile SHA-256 checksums only guarantee post-resolution integrity against silent mutation/MITM; they do not prevent initially-malicious packages, compromised maintainer updates, or lockfile drift unless `--locked` is enforced.
- **Public repo threat model:** Public visibility exposes live `.github/workflows/` to unauthenticated internet actors and automated vulnerability scanners, changes how GitHub Artifact Attestations interact with Sigstore (Public Good Rekor instance vs. private instance), and makes strict separation between PR workflows and release workflows non-trivial.

## Misconceptions & Course Corrections

1. **"Public repo visibility is irrelevant because PRs only trigger a test pipeline while release is protected":**
   - *Correction:* On a public repo, any misconfigured PR/issue/comment workflow (e.g., `pull_request_target`, `workflow_run`, expression injection, cache poisoning) can be exploited by unauthenticated internet actors to escalate into `contents: write`, secrets theft, or release compromise. Moreover, release workflows are not inherently protected—protection requires explicit branch/tag rulesets, deployment environments, and minimal token scoping across *all* workflows in the repo. Deliberately vulnerable lab workflows must never be placed in `.github/workflows/` on a public repo.
2. **Focusing only on runtime code surface / crate count for `clap`/`serde` derive:**
   - *Correction:* The critical supply-chain risk is **compile-time unsandboxed execution** (proc-macros + `build.rs`) inside the CI build trust boundary, which can exfiltrate build-job tokens (including OIDC tokens if `id-token: write` is co-located) or trojanize the binary prior to signing.

## Interview Questions & Weak Spots to Revisit

- *(Populated at each phase checkpoint)*
