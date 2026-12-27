# Security — foundation

Date: 2026-12-27. Spec: [[SP-001-foundation-walking-skeleton-and-local-pipeline]]. The code of the cycle is audited in `cycles/01/security.md`; findings are numbered once across both reports (F1–F3 here, C1–C4 there).

## Scope

Foundation: pipeline and scripts (`scripts/`), `.gitignore`, `.gitleaks.toml`, `backend/deny.toml`, dependency lists and lock files, the single environment `local`, secrets handling, and personal bank data in the repository. Code was uncommitted, on top of `75c19c5`.

## Audit engine

`security-review` was invoked. It works from the git diff, and its diff was empty because all the new code is untracked, so **it produced no findings and proves nothing here**. Its method and false-positive rules were applied by hand to the files, with the role's checklist, plus tests on the running executable.

## Scans

| Scan | Command | Result |
|---|---|---|
| secrets, as configured | `sh scripts/secret-scan` | exit 0. It reads the git index and the history only: `backend/`, `web/`, `scripts/` and `contracts/` were **not** covered (F1) |
| secrets, everything that would be committed | `gitleaks detect --no-git --redact --config .gitleaks.toml --source <copy of tracked + untracked, not ignored files>` | 257 files, no leaks; no `.csv`, `.xls` or `.xlsx` among them |
| dependencies | `sh scripts/dependency-audit` | exit 0. RustSec database `3efcfee5` of 2026-12-27, fetched in this run. Advisories, licences and sources ok; npm (high and above): no known vulnerabilities. One warning: `chrono` 0.4.46 unmaintained (RUSTSEC-2026-0543) |

### Personal bank data

Searched by script for content of the 5 real files (232 distinct descriptions, 53 digit runs of 6 or more digits, 676 amounts) in the working folder (without `node_modules`, `target`) and in every blob and commit of the history. Counts only:

| What | Hits |
|---|---|
| Account numbers, references, any long digit run | 0 |
| A description together with its own amount on one line | 0 |
| Descriptions | up to 3 per file, in planning records only. All consist only of generic banking words; none has a number or a name |
| Amounts | up to 5 per file, all round (`.00`), in invented examples |
| Common personal names (own word list) that occur in transfers and entered the records after the real files arrived | 0 |
| Names of the uploaded files | 0 |

**No personal bank data found.** The words of `LICENSE` that also occur in the files were there before them, in the copyright notice.

## Findings

| # | Severity | Location | Weakness | How it can be exploited | Expected fix | Destination |
|---|---|---|---|---|---|---|
| F1 | medium | `scripts/secret-scan:15-17`, `scripts/pipeline` (runs on a commit), `.develop/team/scripts/guard-commit.sh`, `.develop/config.yml:88` | The only check for personal bank data runs too late or on the wrong files. In `verify` it reads the index, so new untracked code is not looked at and the cycle still says "passed" (this cycle). In the pipeline it runs after the commit. The commit guard looks for keys and tokens, not bank data. The repository has a GitHub remote which is **public** and pushes are authorized, while `config.yml` and ADR 0009 still assume no remote. | A real export is copied into the folder to try the import, `git add -A`, commit, push. The scan refuses it afterwards, when it is already public and in the history. | Run `scripts/secret-scan` on the staged files as a condition of every commit and before every push; make the scan fail, or include them, when there are untracked files that are not ignored. Correct the "no remote" statements. | infra; architect (ADR 0009) |
| F2 | low | `.gitleaks.toml`, `scripts/secret-scan:24-37` | The scan does not see the real format. Exports are UTF-16 without a byte-order mark; gitleaks finds nothing in such text. Tested with invented values: IBAN, card and account number in UTF-8 give 3 findings, the same text in UTF-16 gives 0. The file is refused only by its extension. | An export saved as `.txt` or without extension passes the scan. | Refuse tracked files with UTF-16 content (many NUL bytes), or convert before scanning; test with an invented UTF-16 file. | infra |
| F3 | low | `.gitignore` | `*.csv`, `*.xls`, `*.xlsx` and `.env` are not ignored (checked with `git check-ignore`). | First step of the F1 scenario: `git add -A` takes the file. | Ignore them, with exceptions for the two fixture folders. | infra |

Checked and in order: no secret in code, scripts or configuration; no secret needed at build time; one crates source, explicit licence list, install scripts of npm packages off; frozen lock files in the pipeline; every direct dependency is on the approved list; the pipeline stops only its own instance, writes its files under `umask 077` and does not print the token; `utoipa` is absent from the executable.

### Design findings that SP-001 had to close

Design 1 (token), 3 (closed set of log codes, panic hook), 6 (dependency gate) and 9 (exact `Host`, `Origin`, headers): implemented; the first, third and fourth exercised in the running product, but see C1 for a way around the token. Design 5: temporary test folder and harness guard read in the code. Design 7: partly, see F1–F3. The rest belongs to later specs.

## Not verified

- `scripts/pipeline` from start to end: it needs a commit and the `foundation` approval. Read, not run.
- macOS and Windows, including file permissions there.
- Moderate and low npm advisories: the approved command reports from high up.
- The personal-data search compares text; a paraphrased or partly altered real row would not be found.

## Skipped or deviated

- `security-review` gave no usable input (empty diff).

## Only the user can do

- Confirm that the GitHub repository is meant to be public; if not, make it private (Settings → General → Danger Zone → Change visibility).

## Verdict

3 findings: 0 critical, 0 high, 1 medium, 2 low. Nothing reaches `security.block_on: high`; all are carried as open items. F1 should be closed before the first commit of code.

VERDICT: APPROVED
