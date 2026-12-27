# Verify — cycle 02

Run by the orchestrator on the working tree. UI tests ran in Chromium only: Firefox and WebKit are not installed here.

| Step | Exit code | Seconds | Summary |
|---|---|---|---|
| build | 0 | 3 |  |
| lint | 0 | 2 |  |
| typecheck | 0 | 4 |  |
| secret_scan | 0 | 22 | secret-scan-test: 179 passed, 0 failed; secret-scan: passed |
| dependency_audit | 0 | 2 |  ├ Advisory: https://rustsec.org/advisories/RUSTSEC-2026-0543; advisories ok, licenses ok, sources ok; dependency-audit: passed |
| test_rust | 0 | 11 | 117 Rust tests passed; test categorization::starting_data::tests::a_file_in_another_format_is; test platform::settings::tests::errors_map_to_log_causes ... ok; test platform |
| test_web | 0 | 28 |  Test Files 10 passed (10);  Tests 234 passed (234);  ✓ 4 [chromium] › e2e/first-account.spec.ts:62:1 › the first acc;  ✓ 9 [chromium] › e2e |

VERDICT: PASSED
