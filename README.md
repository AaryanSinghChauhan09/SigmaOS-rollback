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

## See Also

Related SigmaOS **Package Management** repositories:

- [SigmaOS-pkg-core](../SigmaOS-pkg-core/README.md) — SigmaOS core package manager
- [SigmaOS-build-system](../SigmaOS-build-system/README.md) — SigmaOS package build system
- [SigmaOS-ports](../SigmaOS-ports/README.md) — SigmaOS ports tree
- [SigmaOS-dkms](../SigmaOS-dkms/README.md) — SigmaOS dynamic kernel module support
- [SigmaOS-update-system](../SigmaOS-update-system/README.md) — SigmaOS rolling-release update manager
- [SigmaOS-recovery-system](../SigmaOS-recovery-system/README.md) — SigmaOS snapshot & recovery utility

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
