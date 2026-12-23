# SigmaOS-absvolume Component Wiki

Audio volume manager with channels, levels, and mixer control

## Component contract

- **Provides:** `audio-volume`, `mixer-control`, `channel-management`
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
- Agents must read `.agents/skills/sigmaos-absvolume-maintenance/SKILL.md` before changing code, tests, manifests, or docs.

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

- [Home](Home.md)
- [SigmaOS connector](https://github.com/AaryanSinghChauhan09/SigmaOS) — fleet registry and hub

---

*This page summarizes registry metadata; implementation status is established from the component repository's source, CI, and release evidence.*
