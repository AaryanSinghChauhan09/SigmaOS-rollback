# SigmaOS-rollback

SigmaOS System rollback: BTRFS snapshot management, pre-update snapshots, restore on failure.

## Build & Test

```sh
cargo build
cargo test
```
## Documentation

Wiki documentation is available in the SigmaOS Wiki Staging repository:

- [SigmaOS Wiki Staging](https://github.com/AaryanSinghChauhan09/sigmaos-wiki-staging#SigmaOS-rollback) - Full Wiki documentation for all SigmaOS components

## Debian-Track Readiness (Debian/Mint-style stability)

Rollback is the recovery path when a Debian-track `apt` upgrade regresses:

- [ ] Signed `.deb` publish into `trixie-sigmaos` via `SigmaOS-pkgs-deb/scripts/publish-deb.sh`
      (maintainer GPG key `SIGMAOS_DEB_SIGN_KEY` from CI secrets).
- [ ] Installed-system verification on clean trixie: `apt install sigmaos-rollback`;
      `piuparts` + `autopkgtest` smoke green in CI.
- [ ] Verify rollback restores a working system after a failed `apt` upgrade in CI.

## What's next

- Declared next milestone: Hardware and runtime integration
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

Related SigmaOS **Package Management** repositories:

- [SigmaOS-pkg-core](https://github.com/AaryanSinghChauhan09/SigmaOS-pkg-core) — SigmaOS core package manager
- [SigmaOS-build-system](https://github.com/AaryanSinghChauhan09/SigmaOS-build-system) — SigmaOS package build system
- [SigmaOS-ports](https://github.com/AaryanSinghChauhan09/SigmaOS-ports) — SigmaOS ports tree
- [SigmaOS-dkms](https://github.com/AaryanSinghChauhan09/SigmaOS-dkms) — SigmaOS dynamic kernel module support
- [SigmaOS-update-system](https://github.com/AaryanSinghChauhan09/SigmaOS-update-system) — SigmaOS rolling-release update manager
- [SigmaOS-recovery-system](https://github.com/AaryanSinghChauhan09/SigmaOS-recovery-system) — SigmaOS snapshot & recovery utility

## Scope & Sibling Components

This crate is the **rollback policy/orchestration layer**: it decides when
snapshots are taken (pre-update hooks), tracks update transactions, and
drives restore-on-failure.

Related but distinct components:

- **SigmaOS-snapshot** — snapshot *metadata registry* (record model, not the
  copy engine).
- **SigmaOS-timeshift** — the snapshot *engine* that performs the actual
  file-level/Btrfs copies this crate orchestrates.
- The ISO's `sigmaos-snapshot rollback` (bash, `usr/local/bin/`) performs the
  in-place Btrfs restore; this crate is the Rust-native orchestration core.
