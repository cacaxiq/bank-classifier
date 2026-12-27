# Verify — cycle 01

Run by the orchestrator on the working tree. UI tests ran in Chromium only: Firefox and WebKit are not installed here.

| Step | Exit code | Seconds | Summary |
|---|---|---|---|
| build | 0 | 2 |  |
| lint | 0 | 2 |  |
| typecheck | 0 | 4 |  |
| secret_scan | 0 | 4 | 1:19AM INF no leaks found; 1:19AM INF no leaks found; secret-scan: passed |
| dependency_audit | 0 | 2 |  ├ Advisory: https://rustsec.org/advisories/RUSTSEC-2026-0543; advisories ok, licenses ok, sources ok; dependency-audit: passed |
| test_rust | 0 | 5 | 49 Rust tests passed; test platform::settings::tests::errors_map_to_log_causes ... ok; test platform::settings::tests::everything_that_is_not_a_loopback_lite; test sp001_pr |
| test_web | 0 | 5 |  Test Files 5 passed (5);  Tests 20 passed (20);  ✓ 5 [chromium] › e2e/start.spec.ts:70:1 › SP-001/TC-4: the API ;  7 passed (2.4s) |

VERDICT: PASSED
