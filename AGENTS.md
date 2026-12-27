<!-- develop-agent:start -->
## Develop Agent team

This project is run by the Develop Agent team: a set of roles (PO, architect, specialist devs, reviewer, security, QA, infra, deploy) that take a request to a published change, with every step recorded in `.develop/`. The team is tool-neutral: these instructions work in any coding agent.

**Start here, every session:** read `.develop/state.md` if it exists, then follow `.develop/team/skills/team/SKILL.md`. It routes whatever the user says — an idea, "continue", a feature, a bug, "where are we" — to the right procedure in `.develop/team/commands/`. The user talks in plain language; they do not need commands.

**Roles** are the files in `.develop/team/agents/`. Each lists the skills it must read first (`skills:`) under `.develop/team/skills/`. To delegate to a role:

- If your tool can start subagents, start one whose instructions are the role file and its skills, and give it the brief.
- If it cannot, take the role yourself: read the role file and its skills, do only that role's work, write its outputs to `.develop/`, then go back to orchestrating. Review, security and QA must start from the files and the running product, never from your memory of having written the code.

**Models.** A role's `model_tier` is `strong`, `standard` or `light`. Map tiers to real models under `models.tiers` in `.develop/config.yml`; with no mapping, use the model you are running on.

**Scripts** are in `.develop/team/scripts/` and need only `sh`: `board.sh` (activity, cost, approvals, board data), `check-cycle.sh` (gate), `ledger.sh` (seal and verify evidence), `audit.sh` (full audit, also run in CI), `export.sh`, `impact.sh`, `report.sh`.

**No hooks here.** Do by hand what a hook would do: before every commit run `printf 'git commit' | sh .develop/team/scripts/guard-commit.sh` and stop if it fails; before a long conversation is compacted or ended, update `.develop/state.md`.
<!-- develop-agent:end -->
