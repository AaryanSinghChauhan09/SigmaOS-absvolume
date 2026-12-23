# SigmaOS-absvolume

Audio volume manager with channels, levels, and mixer control

## Overview

`SigmaOS-absvolume` — Audio volume manager with channels, levels, and mixer control. It follows the fleet-wide
engineering principles: single responsibility, fail-fast errors, secure
defaults, AAA-tested code, and SigmaOS identity only.

## Component Contract

See `COMPONENT.toml` for the machine-readable contract (`provides`,
`depends_on`, maturity). See `AGENTS.md` for agent/contributor rules.

## Debian-Track Readiness (Debian/Mint-style stability)

`sigmaos-absvolume` provides audio volume management used by Debian-track desktop/audio flows:

- [ ] Signed `.deb` publish into `trixie-sigmaos` via `SigmaOS-pkgs-deb/scripts/publish-deb.sh` (maintainer GPG key `SIGMAOS_DEB_SIGN_KEY` from CI secrets).
- [ ] Repo served over HTTPS at `SIGMAOS_DEB_REPO_URL`; referenced when building the Debian live image.
- [ ] Installed-system verification on clean trixie: `apt install sigmaos-absvolume`; `piuparts` install/upgrade and `autopkgtest` smoke green in CI.
- [ ] absvolume interoperates with Debian `alsa-utils`/PulseAudio/PipeWire volume stack on trixie.

## Maintenance & R&D (Debian-like stability)

- Track Debian `alsa-utils`/PulseAudio/PipeWire stable releases and backport safe volume-management semantics compatible with SigmaOS identity.
- Maintain a compatibility matrix: every absvolume command vs. Debian audio reference behavior, with exit-code fidelity notes.
- Regression watch: run absvolume tests on every Debian point release in CI; record results in `wiki/Regression-matrix.md`.
- Research: reproducible volume-state output for deterministic desktop/audio fixtures.

## See Also

- [SigmaOS](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet connector and registry
