# Deploy — cycle 09

Third attempt. The first stopped at the evidence ledger (two reports of cycle 07 had grown after their seal), the second at one unit test that ran out of time on a busy machine; both causes were corrected. The pipeline wrote this file under cycle 10, which was already open; it was moved here.

Written by `scripts/pipeline`.

- **Environment:** local, http://127.0.0.1:60008
- **Version:** 3cab093b2fcff9c10e449bb1ada08851ac75499cbd4eb203a2c97664846ff3e4
- **Finished:** 2026-12-27T17:45:43Z, after 1276 s
- **Browser engines run:** chromium only; the others were NOT verified
- **Result:** running at http://127.0.0.1:60008

| Step | Exit code | Seconds |
|---|---|---|
| check out | 0 | 0 |
| install | 0 | 3 |
| verify: build | 0 | 114 |
| verify: lint | 0 | 74 |
| verify: typecheck | 0 | 27 |
| verify: test | 0 | 756 |
| verify: secret_scan | 0 | 286 |
| verify: dependency_audit | 0 | 4 |
| evidence ledger | 0 | 3 |
| audit | 0 | 7 |
| stop previous instance | 0 | 1 |
| no other instance | 0 | 0 |
| install executable | 0 | 0 |
| start | 0 | 1 |
| smoke check | 0 | 0 |

VERDICT: PUBLISHED
