---
description: Runs one cycle for a spec — implement, verify, review, security, QA, publish
argument-hint: [spec, e.g. SP-004]
---

Requested scope: $ARGUMENTS

Follow the `.develop/team/skills/protocol/SKILL.md` and `.develop/team/skills/orchestration/SKILL.md` skills. Requires `.develop/architecture.md`, specs in `.develop/specs/` and a closed foundation (see `state.md`); if one is missing, say which command to run first (`.develop/team/commands/architecture.md` or `.develop/team/commands/start.md`) and stop.

You orchestrate and do not implement. Update the board at every hand-off with `sh ".develop/team/scripts/board.sh"`. After every delegation record the agent's token usage with `board.sh cost` and obey the budget. Every cycle belongs to a change record in `changes/`; open one if the work has none. Run **one** cycle, exactly as steps 1 to 9 of "Cycles" in `.develop/team/commands/start.md`:

1. **Scope** — what was requested. With no argument: the open findings of the last cycle, if any; otherwise the next spec in plan order whose dependencies are all accepted. Create `.develop/cycles/NN/` with the next number.
2. **Plan** — present it and wait, unless the mode is autonomous or an autonomy grant in `state.md` covers the spec.
3. **Implement** — delegate each task or finding to the agent that owns it.
4. **Verify** — run the `verify` commands and write `verify.md`.
5. **Review** — the `reviewer` role (`.develop/team/agents/reviewer.md`).
6. **Security** — the `security` role (`.develop/team/agents/security.md`), cycle scope.
7. **QA** — the `qa` role (`.develop/team/agents/qa.md`), in the running product.
8. **Gate** — `sh ".develop/team/scripts/check-cycle.sh" NN`.
9. **Publish and close** — on a passing gate: commit, push and, when configured, open the pull request (`.develop/team/skills/version-control/SKILL.md`); once merged, have the `deploy` role (`.develop/team/agents/deploy.md`) confirm the publication and the `qa` role (`.develop/team/agents/qa.md`) smoke-test it, then close the change record, append to `history.md` and update `state.md`. On a failing gate: list the findings with their destinations and say that `.develop/team/commands/cycle.md` opens the next cycle with them. If the spec reached `cycle.max_qa_cycles`, say so and ask for a decision.

End with the "Not verified", "Skipped or deviated" and "Only the user can do" lists.
