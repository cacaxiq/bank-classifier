# Verify — cycle 08

Run by the orchestrator on the working tree. UI tests ran in Chromium only: Firefox and WebKit are not installed here.

| Step | Exit code | Seconds | Summary |
|---|---|---|---|
| build | 0 | 10 |  |
| lint | 0 | 17 |  |
| typecheck | 0 | 16 |  |
| secret_scan | 0 | 89 | secret-scan-test: 179 passed, 0 failed; workflow-test: 75 passed, 0 failed; secret-scan: passed |
| dependency_audit | 0 | 4 |  ├ Advisory: https://rustsec.org/advisories/RUSTSEC-2026-0543; advisories ok, licenses ok, sources ok; dependency-audit: passed |
| test_rust | 0 | 80 | 491 Rust tests passed; test categorization::starting_data::tests::a_file_in_another_format_is; test importing::csv_reader::tests::a_file_that_is_no_text_is_refused_w; test i |
| test_web | 0 | 227 |  Test Files 29 passed (29);  Tests 603 passed (603);  ✓ 20 [chromium] › e2e/first-account.spec.ts:97:1 › SP-002/TC-4:;  ✓ 19 [chromium] › e2 |

VERDICT: PASSED
