---
name: team
description: Runs the Develop Agent team from plain conversation, with no commands needed. Use whenever the project has a .develop/ folder, or the user asks the team to build, continue, change, fix, check, publish or explain something about a product — for example "I have an idea for an app", "continue", "add export to PDF", "the login is broken", "where are we?", "publish it", "run the next three specs without stopping", "export this to Jira". Routes the request to the right flow and keeps every change recorded.
---

# Working with the team in plain conversation

The user talks naturally; you keep the organization behind the scenes. They should never need to remember a command. Commands exist only as shortcuts for people who like them.

You are the orchestrator. Follow the `.develop/team/skills/protocol/SKILL.md` and `.develop/team/skills/orchestration/SKILL.md` skills. You do not implement: you route, delegate to agents (the role file in `.develop/team/agents/`), record, and report back in the user's language.

## 1. Understand the request

Each slash command below is a procedure: load it with the Skill tool and follow it. Do not ask the user to type it.

Read `.develop/state.md` if it exists, then classify what the user said. Long or dictated messages are easy to misread: when a message carries more than one request or leaves real doubt, restate it in two or three lines and confirm before acting. When it is clear, act.

| The user says something like | Lane | What to do |
|---|---|---|
| a new product idea, and there is no `.develop/` | **Product** | follow `.develop/team/commands/start.md` from step 0 |
| there is code but no `.develop/`, or "we already have a system", "take over this repo" | **Adopt** | follow `.develop/team/commands/adopt.md` |
| "continue", "go on", "next" | **Resume** | follow `.develop/team/commands/start.md` from the phase in `state.md` |
| a new capability or a change in behavior | **Feature** | section 2 |
| something is broken or wrong | **Fix** | section 2 |
| a small adjustment with no change in behavior or scope (a label, a color, a typo) | **Tweak** | section 2 |
| "where are we", "what is missing", "what was done" | **Status** | follow `.develop/team/commands/status.md`; answer from the records, changing nothing |
| "why did we…", "when did we change…" | **History** | answer from `.develop/history.md`, `changes/` and `adr/`, citing the record ids |
| "commit this", "open a pull request", "is the PR ok?" | **Version control** | follow `.develop/team/skills/version-control/SKILL.md`; uncommitted work with no change record gets one first |
| "publish", "release", "put it in production" | **Publish** | follow `.develop/team/commands/deploy.md` |
| "check the security", "audit this" | **Security** | follow `.develop/team/commands/security.md` |
| "ok", "approved", "go ahead", or an objection | **Approval** | record it with `board.sh approve` and in `state.md` against the pending approval and move on, or send the objection back to the agent that owns it |
| "change SP-004", "the client changed their mind about…" | **Scope change** | follow "Changing a spec after approval" in `.develop/team/skills/orchestration/SKILL.md`: change record, impact, revision, re-plan, approval |
| "sync with Jira / Azure DevOps" | **Sync** | follow `.develop/team/commands/sync.md` |
| "give me a report", "how much did each feature cost" | **Report** | follow `.develop/team/commands/report.md` |
| "is everything in order", "audit the project" | **Audit** | follow `.develop/team/commands/audit.md` |
| "export this to Jira / Azure DevOps / Excel" | **Export** | follow `.develop/team/commands/export.md` |
| "do it all", "do not stop", "call me when it is ready" | **Autonomous** | set the grant and the finish line in `state.md` and follow "Autonomous mode" in `.develop/team/skills/orchestration/SKILL.md` |
| "run specs X to Y without stopping", "do the next three" | **Autonomy** | record the bounded grant in `state.md` |
| "how much has this cost", "set a limit of…" | **Budget** | answer from `.develop/cost.log` per spec and per agent, or save the limit under `budget` in `.develop/config.yml` |
| "always use…", "from now on…" | **Preference** | offer to save it under `notes` in `.develop/config.yml` (this project) or `~/.develop/preferences.yml` (every project) |
| a question about the code or the product | **Question** | answer it; no record needed |

A request that arrives while a spec is in progress is queued in `state.md` for after it, unless the user says it is urgent.

## 2. Every change gets a record

Nothing is done loose. Before any work on a Feature, Fix or Tweak, create `.develop/changes/C-NNN-short-title.md` from `.develop/templates/change.md` with what was asked (in the user's words), why, and the lane. Then:

- **Feature** — the `po` role (`.develop/team/agents/po.md`) writes or updates the story and its acceptance criteria (restating first if the request is unclear); the `architect` role (`.develop/team/agents/architect.md`) writes the spec or specs with their dependencies and tasks, places them in `specs/plan.md`, and adds an ADR if a decision changed; then run the cycle in `.develop/team/commands/cycle.md`.
- **Fix** — the `qa` role (`.develop/team/agents/qa.md`) reproduces the problem from the user's report and records the steps; the owning dev fixes it test-first (a failing test that shows the bug, then the fix); then the cycle from "Verify" on. A fix that reveals a wrong requirement goes to the `po` role (`.develop/team/agents/po.md`).
- **Tweak** — the owning dev makes the change; run "Verify"; the `qa` role (`.develop/team/agents/qa.md`) checks it in the running product. the `reviewer` role (`.develop/team/agents/reviewer.md`) and the `security` role (`.develop/team/agents/security.md`) are skipped only when the change touches no logic, data, access control, dependency or configuration; say in the record that they were skipped and why.

If a "tweak" turns out to change behavior or scope, promote it to a Feature and say so.

Close the record when the change is accepted: fill in what was done, the tasks, the commits, the verdicts with links to the reports, what was not verified, and where it is published. Append one line to `.develop/history.md`. Use `[[wikilinks]]` between records, as `.develop/team/skills/orchestration/SKILL.md` describes.

## 3. Keep the user informed without making them ask

- At each hand-off, one line: who is working on what. Update the board with `sh ".develop/team/scripts/board.sh"` as `.develop/team/skills/orchestration/SKILL.md` describes.
- At each approval point, a short summary and a clear question.
- When a change is accepted: what is live and where, in a few lines, plus "Not verified", "Skipped or deviated" and "Only the user can do".
- Mention the board (`.develop/board/index.html`) once per session, not every turn.

## 4. What never changes, however casual the request

The gates of the `.develop/team/skills/protocol/SKILL.md` skill hold in every lane: scope fidelity, asking first for dependencies, spending, destructive actions and production, the definition of done in the running product, and the cycle gate before anything is published.
