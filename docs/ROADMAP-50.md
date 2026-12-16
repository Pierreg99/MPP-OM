# 50 prioritized phases / 50 priorisierte Phasen

Status V = verified for the stated bounded scope; P = partial; A = authored, not tested; C = CI configured, not verified; O = open. No phase accepted without evidence. Sequence is dependency-first; only one bounded wave at a time.

| ID | Deliverable | Status | Acceptance evidence |
|---|---|---|---|
| MP-01 | Core baseline | V | Runnable core baseline demonstration and relevant positive/negative tests at pinned commit |
| MP-02 | Frame codec | V | Runnable frame codec demonstration and relevant positive/negative tests at pinned commit |
| MP-03 | HTTP header validation | V | Runnable http header validation demonstration and relevant positive/negative tests at pinned commit |
| MP-04 | Desktop CI | V | Successful Linux/Windows/macOS jobs at same commit |
| MP-05 | Protocol interoperability | V | Runnable protocol interoperability demonstration and relevant positive/negative tests at pinned commit |
| MP-06 | HTTP routing | O | Runnable http routing demonstration and relevant positive/negative tests at pinned commit |
| MP-07 | Static file confinement | O | Runnable static file confinement demonstration and relevant positive/negative tests at pinned commit |
| MP-08 | MIME mapping | O | Runnable mime mapping demonstration and relevant positive/negative tests at pinned commit |
| MP-09 | Request body limits | O | Runnable request body limits demonstration and relevant positive/negative tests at pinned commit |
| MP-10 | HTTP timeouts | O | Runnable http timeouts demonstration and relevant positive/negative tests at pinned commit |
| MP-11 | Connection admission | O | Runnable connection admission demonstration and relevant positive/negative tests at pinned commit |
| MP-12 | Graceful shutdown | O | Runnable graceful shutdown demonstration and relevant positive/negative tests at pinned commit |
| MP-13 | Service supervisor | V | Runnable service supervisor demonstration and relevant positive/negative tests at pinned commit |
| MP-14 | Service configuration | O | Runnable service configuration demonstration and relevant positive/negative tests at pinned commit |
| MP-15 | Health registry | O | Runnable health registry demonstration and relevant positive/negative tests at pinned commit |
| MP-16 | Structured logs | O | Runnable structured logs demonstration and relevant positive/negative tests at pinned commit |
| MP-17 | PHP-OM adapter | O | Runnable php-om adapter demonstration and relevant positive/negative tests at pinned commit |
| MP-18 | PHP request isolation | O | Runnable php request isolation demonstration and relevant positive/negative tests at pinned commit |
| MP-19 | Database interface | O | Runnable database interface demonstration and relevant positive/negative tests at pinned commit |
| MP-20 | SQLite integration | O | Runnable sqlite integration demonstration and relevant positive/negative tests at pinned commit |
| MP-21 | SQL transaction tests | O | Runnable sql transaction tests demonstration and relevant positive/negative tests at pinned commit |
| MP-22 | SQL server protocol research | O | Runnable sql server protocol research demonstration and relevant positive/negative tests at pinned commit |
| MP-23 | SQL server prototype | O | Runnable sql server prototype demonstration and relevant positive/negative tests at pinned commit |
| MP-24 | SQL authentication | O | Runnable sql authentication demonstration and relevant positive/negative tests at pinned commit |
| MP-25 | TLS adapter | O | Runnable tls adapter demonstration and relevant positive/negative tests at pinned commit |
| MP-26 | Certificate storage | O | Runnable certificate storage demonstration and relevant positive/negative tests at pinned commit |
| MP-27 | Virtual hosts | O | Runnable virtual hosts demonstration and relevant positive/negative tests at pinned commit |
| MP-28 | Local DNS policy | O | Runnable local dns policy demonstration and relevant positive/negative tests at pinned commit |
| MP-29 | Reverse proxy | O | Runnable reverse proxy demonstration and relevant positive/negative tests at pinned commit |
| MP-30 | Backup manifest | O | Runnable backup manifest demonstration and relevant positive/negative tests at pinned commit |
| MP-31 | Restore verification | O | Runnable restore verification demonstration and relevant positive/negative tests at pinned commit |
| MP-32 | Dashboard shell | O | Runnable dashboard shell demonstration and relevant positive/negative tests at pinned commit |
| MP-33 | Service controls | O | Runnable service controls demonstration and relevant positive/negative tests at pinned commit |
| MP-34 | Log viewer | O | Runnable log viewer demonstration and relevant positive/negative tests at pinned commit |
| MP-35 | Database studio | O | Runnable database studio demonstration and relevant positive/negative tests at pinned commit |
| MP-36 | Project wizard | O | Runnable project wizard demonstration and relevant positive/negative tests at pinned commit |
| MP-37 | CLI | O | Runnable cli demonstration and relevant positive/negative tests at pinned commit |
| MP-38 | SDK | O | Runnable sdk demonstration and relevant positive/negative tests at pinned commit |
| MP-39 | Plugin policy | O | Runnable plugin policy demonstration and relevant positive/negative tests at pinned commit |
| MP-40 | Container image | O | Runnable container image demonstration and relevant positive/negative tests at pinned commit |
| MP-41 | Windows service | O | Runnable windows service demonstration and relevant positive/negative tests at pinned commit |
| MP-42 | Linux service | O | Runnable linux service demonstration and relevant positive/negative tests at pinned commit |
| MP-43 | macOS launch agent | O | Runnable macos launch agent demonstration and relevant positive/negative tests at pinned commit |
| MP-44 | Windows installer | O | Runnable windows installer demonstration and relevant positive/negative tests at pinned commit |
| MP-45 | Linux packages | O | Runnable linux packages demonstration and relevant positive/negative tests at pinned commit |
| MP-46 | macOS package | O | Runnable macos package demonstration and relevant positive/negative tests at pinned commit |
| MP-47 | Android local server | O | Runnable android local server demonstration and relevant positive/negative tests at pinned commit |
| MP-48 | iOS constrained mode | O | Runnable ios constrained mode demonstration and relevant positive/negative tests at pinned commit |
| MP-49 | WASM demo | O | Runnable wasm demo demonstration and relevant positive/negative tests at pinned commit |
| MP-50 | Release acceptance | O | Runnable release acceptance demonstration and relevant positive/negative tests at pinned commit |

Wave 03 evidence: run 49785047824, 12 Linux Rust tests; 3/3 desktop ABI jobs; 12/12 directed HELLO pairs in Runtime run 49785184817. V for core baseline, frame, desktop CI and HELLO interoperability only; full production/security/native coverage not implied. Wave 04 new SDK pending. Project-specific V limited to window validation/lifecycle or direct-child supervisor/header validation.
