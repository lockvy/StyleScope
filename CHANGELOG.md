## 0.1.0-alpha.1

First public preview of StyleScope. Includes the Rust analysis library, native CLI, browser dashboard, parallel project reports, comparisons, budgets and reproducible CSS Stats benchmarks.

The JSON schema and scoring weights may change. This release measures authored CSS. It includes a PostCSS adapter. Native custom-property substitution and Wayback retrieval are not included. Browser URL imports require CORS and static HTTPS stylesheets. See the parity tracker in docs/parity.md.

Preview binaries are provided for Windows x86-64 and Linux x86-64 (musl). macOS targets passed cross-checks but are awaiting native verification.

Download the archive matching your platform. Extract it with tar, then run the included stylescope executable with --help. SHA256SUMS covers the compressed archives. Binaries are unsigned.
