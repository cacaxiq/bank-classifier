# Lessons

What the team learned in this project, so the same finding is not paid for twice. Read by the architect, the devs and the reviewer before each story. Keep it short: a lesson that is no longer true is removed.

| # | Lesson (the rule to follow) | Why (what happened) | Source |
|---|---|---|---|
| 1 | A check that passes must be shown to fail first | The secret scan passed without seeing any new code, because it read only the index. It now covers untracked files and has its own tests | cycle 01, review; closed by T-039 |
| 2 | Run new tests with the project's own `verify.test` command before handing over | A test that limited a process's file size passed with `cargo test` and failed under coverage, because the limit also hit the coverage tool | cycle 05 |
| 3 | Try a recovery the way the message tells the person to do it, with what a crash leaves behind | The refusal asked to put a backup file in place, and an old journal then changed it: the test used a backup of another store, so it passed | cycle 09 |
| 4 | A test that fails now and then is a question about the product first | Three such tests hid real faults: a focus lost while typing, a false "stopped answering", a second click on another button | cycles 07 to 09 |
