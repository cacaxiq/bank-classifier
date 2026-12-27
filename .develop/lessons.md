# Lessons

What the team learned in this project, so the same finding is not paid for twice. Read by the architect, the devs and the reviewer before each story. Keep it short: a lesson that is no longer true is removed.

| # | Lesson (the rule to follow) | Why (what happened) | Source |
|---|---|---|---|
| 1 | A check that passes must be shown to fail first | The secret scan passed without seeing any new code, because it read only the index. It now covers untracked files and has its own tests | cycle 01, review; closed by T-039 |
| 2 | Run new tests with the project's own `verify.test` command before handing over | A test that limited a process's file size passed with `cargo test` and failed under coverage, because the limit also hit the coverage tool | cycle 05 |
