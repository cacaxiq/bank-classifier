---
description: Runs the security audit on the design, the foundation, the current cycle or the pending release
argument-hint: [design | foundation | cycle | release]
---

Requested scope: $ARGUMENTS

Follow the `.develop/team/skills/protocol/SKILL.md` and `.develop/team/skills/orchestration/SKILL.md` skills. With no argument, use `cycle` when a cycle is open and `release` otherwise.

Delegate the audit of that scope to the the `security` role (`.develop/team/agents/security.md`) agent. It uses the skill set under `security.skill` in the user configuration (`security-review` by default) and its own checklist.

When it returns, update `state.md` and present the verdict, the findings by severity with their destinations, and what was not verified. Do not route fixes; `.develop/team/commands/cycle.md` does that.
