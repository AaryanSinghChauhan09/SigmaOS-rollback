# SigmaOS-rollback — Status, Connections & AI Agent Development Rules

> **Last Inspected:** 2026-12-08 | **Component ID:** `sigmaos-rollback` | **License:** `GPL-3.0-or-later`

## 1. Current Working Status

- **Description:** System rollback: BTRFS snapshot management, pre-update snapshots, restore on failure
- **Working State:** **Implemented & Tested**
- **Component Metadata:** Name `SigmaOS-rollback` · Version `0.1.0` · Kind `meta_concept` · Category `Documentation`
- **Declared Maturity:** `Implemented` | **Active Registry (`COMPONENTS-ACTIVE.toml`):** No
- **Test Evidence:** Compiles and passes AAA unit tests
- **Next Milestone:** Hardware and runtime integration
- **Primary Language & Build:** `Rust` (`Cargo.toml`)
- **Codebase Footprint:** 4 source file(s), 627 non-empty LOC, 1 dedicated test file(s), Unit/Inline Tests: Yes
- **Rust Safety Guard:** Yes (`#![forbid(unsafe_code)]` present)
- **Cargo Crates:** `thiserror`
- **CI Workflows:** `ci.yml`, `component-ci.yml`
- **Git State:** Branch `main` · Remote `https://github.com/AaryanSinghChauhan09/SigmaOS-rollback.git` · Last Commit: `e80df2c (2026-12-07) ci: add least-privilege permissions (contents: read)` · Dirty Paths: 2

## 2. Connection Status (SigmaOS Fleet Interconnectivity)

- **Provides:** sigmaos-rollback
- **Consolidation / Suite Status:** Standalone (not part of a consolidated suite in `CONSOLIDATION.toml`)
- **Fleet Control Plane (`SigmaOS`):** `tools-sigmaos.sh` Present · `AGENTS.md` Present · `COMPONENTS.toml` Registered
- **GitHub Wiki Staging (`wiki/`):** Present (WARNING: contains unreplaced `$comp` placeholder)
- **Reverse Dependents (0):** None
- **Declared Dependencies (0, 0 unresolved):**
- None declared (`depends_on = []`).

## 3. AI Agent Rules for Future Development

### 3.1 Core SigmaOS Engineering Rules (Mandatory)

- **No Demo & No Stub:** Every scaffold or placeholder must be upgraded to real, tested, production-ready code. Never leave `todo!()`, `unimplemented!()`, or dummy outputs.
- **SigmaOS Identity Only:** Shipped code, comments, UI strings, and docs must carry SigmaOS identity only — never reference upstream/external project names in shipped code or UI.
- **Verification Gate:** Before marking any change done:
  - Enforce `#![forbid(unsafe_code)]` in crate root (`src/lib.rs` / `src/main.rs`).
  - Run `cargo fmt --all -- --check`, `cargo clippy --all-targets --all-features -- -D warnings`, `cargo build`, and `cargo test`.
- **Testing Standard (AAA + FIRST):** Write Fast, Isolated, Repeatable, Self-Validating, Timely tests using Arrange-Act-Assert, including deterministic failure-path tests.
- **Security & Git Hygiene:** Single `main` branch (feature branches only for tested work, merged after tests pass). Never commit secrets/keys/tokens; use env vars or SigmaOS secret manager. Maintain `GPL-3.0-or-later` licensing and SOLID/DRY/KISS/YAGNI principles.
- **Registry Sync:** Keep `COMPONENT.toml` truthful and run `make verify` in `SigmaOS` when changing `[contract]` `provides` or `depends_on`.

### 3.2 Domain-Specific Rules (Storage, Filesystems, Backup & Snapshots)

Architectural and reliability patterns inspired by mature open-source components in this domain:

- **Comparable Open-Source Inspirations:** btrfs-progs & OpenZFS (CoW snapshots, scrub & checksums); restic & BorgBackup (content-defined chunking & deduplication); cryptsetup / LUKS2 (Argon2id key derivation & dm-crypt).

- Never mutate live data in place without write-ahead/CoW staging and `fsync` durability barriers.
- Verify data integrity using cryptographic hashes (BLAKE3/SHA-256) on read-back and restore paths.
- Use memory-safe zeroizing buffers for encryption keys and passphrases; never log key material.
- Include corruption-injection and truncated-write recovery tests in the test suite.

## 4. Future Development Plan (Open-Source Inspired Roadmap)

### 4.1 Immediate Actions (Stabilize & Verify)

- [ ] Replace `$comp` template placeholders in `wiki/` and sync to the SigmaOS GitHub Wiki.
- [ ] Deliver declared next milestone: Hardware and runtime integration.

### 4.2 Architecture & Feature Roadmap (Storage, Filesystems, Backup & Snapshots)

1. Add CoW snapshot/restore workflows with content-defined chunking and end-to-end integrity scrubbing (btrfs/restic pattern).
2. Integrate Argon2id key derivation and zeroized key-handling for encrypted storage/backup paths.
3. Add automated corruption-injection and truncated-write recovery benchmarks in CI.

### 4.3 Debian-Track Readiness (Debian/Mint-style stability)

Rollback is the recovery path when a Debian-track `apt` upgrade regresses:

1. **Signed publish** — `.deb` packages built by `scripts/build-deb.sh` must be ingested into the `trixie-sigmaos` reprepro suite via `SigmaOS-pkgs-deb/scripts/publish-deb.sh`, signed with a maintainer-held GPG signing key (`SIGMAOS_DEB_SIGN_KEY` from CI secrets, never committed).
2. **Repo hosting** — the suite served over HTTPS and referenced via `SIGMAOS_DEB_REPO_URL` when building the Debian live image.
3. **Installed-system verification** — `apt install sigmaos-rollback` on a clean trixie system; `piuparts` install/upgrade and `autopkgtest` smoke green in CI.
4. **Parity upkeep** — verify rollback restores a working system after a failed `apt` upgrade in CI; bump `COMPONENT.toml` `next_milestone` when a gate flips.

### 4.4 Maintenance & R&D (Debian-like stability)

- Track `timeshift`/`apt` rollback patterns upstream and backport safe restore semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every rollback subcommand vs. Debian/btrfs reference behavior, with exit-code fidelity notes.
- Regression watch: run rollback tests on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: atomic pre/post-update snapshot hooks tied to `apt` transactions (Debian `apt` hooks pattern).

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `Implemented`
- **Next milestone:** Hardware and runtime integration
- **Test evidence:** Compiles and passes AAA unit tests
- Declared next milestone: Hardware and runtime integration
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->
