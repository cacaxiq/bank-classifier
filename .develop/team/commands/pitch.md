---
description: PO only — turns an idea into a pitch, a PRD and a backlog
argument-hint: <product idea>
---

Idea: $ARGUMENTS

Follow the `.develop/team/skills/protocol/SKILL.md` and `.develop/team/skills/orchestration/SKILL.md` skills. If `.develop/` does not exist, create it and copy the templates from `.develop/team/templates/` to `.develop/templates/`, creating `config.yml` and `state.md` from them.

Delegate the idea to the the `po` role (`.develop/team/agents/po.md`) agent: first the understanding round (show the restated idea and ask its open questions), then the pitch and requirements round with the answers. If `pitch.md`, `prd.md` or `backlog.md` already exist, ask `po` to revise them in light of the request, without starting from scratch.

When it returns, update `state.md` and present: pitch summary, MVP scope, prioritized stories and open questions. Do not move on to architecture.
