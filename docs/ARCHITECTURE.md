# Architecture / Architektur

## Wave 01
Loopback HTTP health service, bounded request parser; no database or PHP service bundled yet.

Lokaler HTTP-Health-Dienst mit begrenztem Parser; noch kein integrierter Datenbank- oder PHP-Dienst.

## Wave 02+
HTTP routing/static content, PHP-OM FastCGI-style adapter, SQLite and SQL service adapters, process supervisor, dashboard, certificate handling and installers.

## Platform strategy / Plattformstrategie
- Windows, Linux, macOS: Rust core and native adapters; builds not verified.
- Android: NDK/JNI and platform UI; planned.
- iOS: static core and Swift/Objective-C adapter; planned.
- Web: WASM-compatible pure core where applicable; filesystem, networking and native host operations require separate adapters.

## Integration
The four repositories remain independent. The JSON manifest records the proposed v0 contract, not implemented IPC. Versioned message schemas, limits, authentication and compatibility tests must precede cross-process integration. No default host execution. No external API costs or privileged installers.

## Acceptance gates
1. Compile and execute tests on Linux, Windows and macOS.
2. Add integration fixtures and negative tests.
3. Implement native platform adapters, measure feature parity.
4. Verify package signing and rollback before release.
