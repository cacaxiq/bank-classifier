---
id: C-007
type: feature
title: Correct a category and teach a rule
status: accepted
requested: 2026-12-27
closed: 2026-12-27
spec: SP-006
story: S-003
cycles: [05]
commits: [73cd8cf]
branch:                  # empty when committed straight to the base branch
pull_request:            # its address, once open
published: local @ 73cd8cf
---

# C-007 Correct a category and teach a rule

## Request
Part of the approved plan, brought forward by the team: half of the owner's real movements arrive uncategorized, and the owner asked for rules that learn.

## Why
<!-- the problem or the goal behind it -->

## Scope
<!-- what is included; what was explicitly left out -->

## What was done
A person corrects the category of a movement in its row, sees which other movements a rule would change, and creates it. The oldest rule wins, and nothing set by hand is overwritten. On the owner's four real exports, 11 corrections leave 25% uncategorized and 48 leave 10%.

## Trace
- Spec: [[SP-006-correct-a-category-and-teach-a-rule]]
- Tasks: T-018, T-019, T-052, T-053, T-054
- Reports: cycles/05/verify.md, review.md, security.md, qa.md, deploy.md

## Verification
| Check | Result |
|---|---|
| verify | passed: 300 Rust and 337 web unit tests, 44 end-to-end in Chromium, 179 scan tests |
| review | approved |
| security | approved |
| QA in the running product | approved |
| published and smoke-tested | yes, local |

## Not verified

Firefox and WebKit, macOS and Windows, a real phone, a screen reader.

## Skipped or deviated

## Only the user can do
