# OmegaMPP — Local Web Stack

![Status](https://img.shields.io/badge/status-experimental-orange) ![Rust](https://img.shields.io/badge/Rust-core-orange)

Loopback HTTP health service, bounded request parser; no database or PHP service bundled yet.

**DE:** Lokaler HTTP-Health-Dienst mit begrenztem Parser; noch kein integrierter Datenbank- oder PHP-Dienst.

## OMEGA delivery cockpit / Entwicklungszentrale

[![PROGRESS — Fortschritt / Evidence](assets/cockpit/progress.svg)](docs/PROGRESS.md) [![ROADMAP — 50 Phasen / Phases](assets/cockpit/roadmap.svg)](docs/ROADMAP-50.md) [![PLAN — Etappen / Delivery](assets/cockpit/plan.svg)](docs/DELIVERY-PLAN.md)

[![HANDOFF — Entwicklung / Resume](assets/cockpit/handoff.svg)](docs/COCKPIT-HANDOFF.md) [![HANDOVER — Betrieb / Runbook](assets/cockpit/handover.svg)](docs/COCKPIT-HANDOVER.md) [![ARCHITECTURE — System / Architektur](assets/cockpit/architecture.svg)](docs/ARCHITECTURE.md)

[PROGRESS](docs/PROGRESS.md) · [ROADMAP](docs/ROADMAP-50.md) · [PLAN](docs/DELIVERY-PLAN.md) · [HANDOFF](docs/COCKPIT-HANDOFF.md) · [HANDOVER](docs/COCKPIT-HANDOVER.md) · [ARCHITECTURE](docs/ARCHITECTURE.md)

**Evidence snapshot / Nachweisstand — 2026-12-16:** [Wave 04 CI](https://github.com/Pierreg99/MPP-OM/actions/runs/49796261341) reports 3/3 desktop jobs passed at `299562e`; [federation](https://github.com/Pierreg99/Runtimes-OM/actions/runs/49796422180) reports 12/12 authenticated HELLO pairs on Linux. Experimental; no production release. [Progress and scope](docs/PROGRESS.md) · [Review draft #4](https://github.com/Pierreg99/MPP-OM/pull/4).


## Quick start / Schnellstart

```sh
cargo test
cargo run
```

Run locally and open http://127.0.0.1:8080/health. Ctrl+C stops the process.

[Architecture & roadmap](docs/ARCHITECTURE.md) · [Verification](docs/VERIFICATION.md) · [Contract](contracts/omega-foundation.v0.json)

## Federation

- [Orion-Electron-Alternative](https://github.com/Pierreg99/Orion-Electron-Alternative)
- [OmegaMPP](https://github.com/Pierreg99/MPP-OM)
- [PHP-OM](https://github.com/Pierreg99/PHP-OM)
- [Runtimes-OM](https://github.com/Pierreg99/Runtimes-OM)

No production readiness, full compatibility or native builds claimed.
