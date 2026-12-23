# SigmaOS-rollback Component Wiki

System rollback: BTRFS snapshot management, pre-update snapshots, restore on failure

## Component contract

- **Provides:** `sigmaos-rollback`
- **Maturity:** Implemented
- **Language:** rust

## Engineering principles

SigmaOS components follow fleet-wide rules: single responsibility,
fail-fast errors, secure defaults, SOLID/GRASP, DRY/KISS/YAGNI,
AAA + FIRST testing, SigmaOS identity only, GPL-3.0-or-later, and
`#![forbid(unsafe_code)]` outside kernel/driver modules.

## Development & verification

- Run the build/test/lint gates documented in `AGENTS.md` and `README.md`
  before committing (e.g. `cargo build`, `cargo test`,
  `cargo clippy -- -D warnings`, `cargo fmt --check` for Rust crates).
- Agents must read `.agents/skills/sigmaos-rollback-maintenance/SKILL.md` before changing code, tests, manifests, or docs.

## Debian-Track Readiness (Debian/Mint-style stability)

Rollback is the recovery path when a Debian-track `apt` upgrade regresses:

- [ ] Signed `.deb` publish into `trixie-sigmaos` via `SigmaOS-pkgs-deb/scripts/publish-deb.sh` (maintainer GPG key `SIGMAOS_DEB_SIGN_KEY` from CI secrets).
- [ ] Repo served over HTTPS at `SIGMAOS_DEB_REPO_URL`; referenced when building the Debian live image.
- [ ] Installed-system verification on clean trixie: `apt install sigmaos-rollback`; `piuparts` install/upgrade and `autopkgtest` smoke green in CI.
- [ ] Verify rollback restores a working system after a failed `apt` upgrade in CI.

## Maintenance & R&D (Debian-like stability)

- Track `timeshift`/`apt` rollback patterns upstream and backport safe restore semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every rollback subcommand vs. Debian/btrfs reference behavior, with exit-code fidelity notes.
- Regression watch: run rollback tests on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: atomic pre/post-update snapshot hooks tied to `apt` transactions.

## See Also

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation status is established from the component repository's source, CI, and release evidence.*
