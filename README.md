# OmegaMPP — Local Web Stack

![Status](https://img.shields.io/badge/status-experimental-orange) ![Rust](https://img.shields.io/badge/Rust-core-orange)

Loopback HTTP health service, bounded request parser; no database or PHP service bundled yet.

**DE:** Lokaler HTTP-Health-Dienst mit begrenztem Parser; noch kein integrierter Datenbank- oder PHP-Dienst.

## Quick start / Schnellstart

```sh
cargo test
cargo run
```

Run locally and open http://127.0.0.1:8080/health. Ctrl+C stops the process.

[Architecture & roadmap](docs/ARCHITECTURE.md) · [Verification](docs/VERIFICATION.md) · [Contract](contracts/omega-foundation.v0.json)

## Federation

- [Orion-Electron-Alternative](https://github.com/Pierreg99/Orion-Electron-Alternative)
- [OmegaMPP](https://github.com/Pierreg99/OmegaMPP)
- [PHP-OM](https://github.com/Pierreg99/PHP-OM)
- [Runtimes-OM](https://github.com/Pierreg99/Runtimes-OM)

No production readiness, full compatibility or native builds claimed.
