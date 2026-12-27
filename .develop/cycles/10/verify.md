# Verify — cycle 10

Run by the orchestrator on the working tree. UI tests ran in Chromium only: Firefox and WebKit are not installed here.

| Step | Exit code | Seconds | Summary |
|---|---|---|---|
| build | 0 | 15 |  |
| lint | 0 | 22 | criteria-check: 86 of 86 criteria have a test that names them; 20 of 2 |
| typecheck | 0 | 22 |  |
| secret_scan | 0 | 200 | secret-scan-test: 179 passed, 0 failed; workflow-test: 87 passed, 0 failed; secret-scan: passed |
| dependency_audit | 0 | 3 |  ├ Advisory: https://rustsec.org/advisories/RUSTSEC-2026-0543; advisories ok, licenses ok, sources ok; dependency-audit: passed |
| test_rust | 0 | 298 | 718 Rust tests passed; test categorization::starting_data::tests::a_file_in_another_format_is; test importing::csv_reader::tests::a_file_that_is_no_text_is_refused_w; test i |
| test_web | 0 | 436 |  Test Files 35 passed (35);  Tests 731 passed 1 expected fail (732);  ✓ 49 [chromium] › e2e/first-account.spec.ts:55:1 › the first ac;  ✓ 50 [ |

VERDICT: PASSED
