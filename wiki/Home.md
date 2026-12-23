# SigmaOS-rollback

System rollback: BTRFS snapshot management, pre-update snapshots, restore on failure

## Overview

`SigmaOS-rollback` — System rollback: BTRFS snapshot management, pre-update snapshots, restore on failure. It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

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

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
