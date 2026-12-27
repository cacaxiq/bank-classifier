# Verify — cycle 03

Run by the orchestrator on the working tree. UI tests ran in Chromium only: Firefox and WebKit are not installed here.

| Step | Exit code | Seconds | Summary |
|---|---|---|---|
| build | 0 | 7 |  |
| lint | 0 | 5 |  |
| typecheck | 0 | 8 |  |
| secret_scan | 0 | 36 | secret-scan-test: 179 passed, 0 failed; secret-scan: passed |
| dependency_audit | 0 | 3 |  ├ Advisory: https://rustsec.org/advisories/RUSTSEC-2026-0543; advisories ok, licenses ok, sources ok; dependency-audit: passed |
| test_rust | 0 | 19 | 188 Rust tests passed; test categorization::starting_data::tests::a_file_in_another_format_is; test importing::csv_reader::tests::a_file_that_is_no_text_is_refused_w; test i |
| test_web | 0 | 65 |  Test Files 11 passed (11);  Tests 276 passed (276);  ✓ 4 [chromium] › e2e/first-account.spec.ts:52:1 › the first acc;  ✓ 7 [chromium] › e2e |

VERDICT: PASSED
