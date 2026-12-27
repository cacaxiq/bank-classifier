# Verify — cycle 05

Run by the orchestrator on the working tree. UI tests ran in Chromium only: Firefox and WebKit are not installed here.

| Step | Exit code | Seconds | Summary |
|---|---|---|---|
| build | 0 | 6 |  |
| lint | 0 | 5 |  |
| typecheck | 0 | 7 |  |
| secret_scan | 0 | 55 | secret-scan-test: 179 passed, 0 failed; secret-scan: passed |
| dependency_audit | 0 | 2 |  ├ Advisory: https://rustsec.org/advisories/RUSTSEC-2026-0543; advisories ok, licenses ok, sources ok; dependency-audit: passed |
| test_rust | 0 | 30 | 300 Rust tests passed; test importing::csv_reader::tests::a_file_that_is_no_text_is_refused_w; test categorization::starting_data::tests::a_file_in_another_format_is; test i |
| test_web | 0 | 158 |  Test Files 14 passed (14);  Tests 337 passed (337);  ✓ 3 [chromium] › e2e/first-account.spec.ts:54:1 › the first acc;  ✓ 4 [chromium] › e2e |

VERDICT: PASSED
