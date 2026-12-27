---
description: Publishes to an environment, or closes the delivery foundation if it is not set up yet
argument-hint: [environment, e.g. production]
---

Requested environment: $ARGUMENTS

Follow the `.develop/team/skills/protocol/SKILL.md` and `.develop/team/skills/orchestration/SKILL.md` skills. With no argument, use the first environment under `deploy.environments` in `.develop/config.yml`.

1. If the foundation is not closed (`state.md`), run step 4 "Foundation" of `.develop/team/commands/start.md` and stop there.
2. If the environment does not exist in `config.yml` or has no `how`, ask the user how it is published. Do not invent a procedure and do not choose a provider.
3. Run `sh ".develop/team/scripts/check-cycle.sh"` for the latest cycle. If it fails, show what is missing and stop, unless the user explicitly asks to publish anyway.
4. For production, delegate the **release** audit to the `security` role (`.develop/team/agents/security.md`) first.
5. Delegate the publication to the `deploy` role (`.develop/team/agents/deploy.md`). When it asks for confirmation, pass the question on to the user with environment, version and how it will be published, and wait. Production always requires confirmation. For production, then tag the released commit (`.develop/team/skills/version-control/SKILL.md`).
6. Delegate a smoke test of the environment to the `qa` role (`.develop/team/agents/qa.md`).
7. Update `state.md` and present the real outcome: published and verified, published without verification, or rolled back — and why.
