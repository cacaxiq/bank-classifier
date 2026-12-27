# Verify — cycle 09

Run by the orchestrator on the working tree. UI tests ran in Chromium only: Firefox and WebKit are not installed here.

| Step | Exit code | Seconds | Summary |
|---|---|---|---|
| build | 0 | 12 |  |
| lint | 0 | 31 |  |
| typecheck | 0 | 25 |  |
| secret_scan | 0 | 121 | secret-scan-test: 179 passed, 0 failed; workflow-test: 77 passed, 0 failed; secret-scan: passed |
| dependency_audit | 0 | 2 |  ├ Advisory: https://rustsec.org/advisories/RUSTSEC-2026-0543; advisories ok, licenses ok, sources ok; dependency-audit: passed |
| test_rust | 0 | 132 | 559 Rust tests passed; test categorization::starting_data::tests::a_file_in_another_format_is; test importing::csv_reader::tests::a_file_that_is_no_text_is_refused_w; test i |
| test_web | 0 | 288 |  Test Files 31 passed (31);  Tests 659 passed (659);  ✓ 27 [chromium] › e2e/first-account.spec.ts:55:1 › the first ac;  ✓ 28 [chromium] › e2 |

VERDICT: PASSED
