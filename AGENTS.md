<!-- develop-agent:start -->
## Develop Agent team

This project is run by a team of roles that takes a request to a published change and records every step in `.develop/`. This block is only an index: open a file when you need it.

**Every session:** read `.develop/state.md` if it exists, then follow `.develop/team/skills/team/SKILL.md`. It routes whatever the user says, in plain language, to the right procedure.

**Always:**

- No feature, fix or tweak without a change record in `.develop/changes/`.
- Minimal means the simplest way to deliver the full agreed scope, never less scope.
- Ask first: new dependencies, spending, destructive actions, production.
- Before each commit run `printf 'git commit' | sh .develop/team/scripts/guard-commit.sh` and stop if it fails.
- Before a conversation is compacted or ended, update `.develop/state.md`.

**Roles** are in `.develop/team/agents/`; read the skills each one lists under `skills:`. With subagents, start one per role. Without them, take one role at a time; review, security and QA start from the files and the running product, never from your memory of writing the code. `model_tier` maps to a real model under `models.tiers` in `.develop/config.yml`.
<!-- develop-agent:end -->
