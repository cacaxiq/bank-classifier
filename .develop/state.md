# State

- **Current phase:** implementation
- **Cycle:** 9
- **Spec:** SP-020, SP-008 and SP-014, in the same cycle. Cycle 10 is the last: SP-009 and SP-005. SP-017: first green run on Windows and both Macs, version 2026-12-27-120b005 (run 52125056224), given to the owner on 2026-12-27; the owner ran it on their own computer without problems the same day (TC-12). "Finished" is defined in `specs/plan.md`
- **Foundation closed:** yes
- **Updated at:** 2026-12-26

## Standing permissions and autonomy
- Commit and push to `main` of cacaxiq/bank-classifier: granted by the user on 2026-12-26.
- Autonomy grant (2026-12-27, widened by the owner): run to the finished product without interaction. The product is ready when a person can open the site, load a CSV, classify the transactions and see the reports. Open choices are decided by the team with the recommended option and listed for the owner. Stop only for what only a person can resolve. A spec that reaches `max_qa_cycles` is parked while independent specs go on.

## Decided for you
| What | Why | Alternative |
|---|---|---|
| `time` instead of `chrono` for dates (Rust, MIT/Apache) | `chrono` is marked unmaintained by RustSec | keep `chrono` with a warning |
| `@types/react`, `@types/react-dom` (MIT, development only) | type checking of the approved React | hand-written types |
| Automatic pairing of the card bill with the account stays out of the first version | both sides go to "internal transfer", so no total is wrong | build the pairing |
| Visual direction "Azulejo": modern Portuguese tile, cobalt and ochre | calm, its own character, easy to read | "Talão" (paper bank slip) or "Painel noturno" (dark dashboard); changing it means redoing the tokens and base components |
| A newer data file is refused by an older program, untouched | opening it could damage the data | open it anyway |
| Account names are cleaned of invisible characters without a message | nobody typed them on purpose | refuse with a message |
| When the program stops, the whole page says so and that it can be closed | the address changes at each start, so the page cannot recover | a message beside the step |
| Protect against a card export with reversed signs and the same file imported twice before anything else | neither can be undone yet, and the owner is about to load real statements | only tell the owner to be careful |
| Safe import is part of SP-004: rows already imported are skipped by count, and a file that is mostly money in must be confirmed | it prevents both mistakes instead of undoing them | bring "delete an import" forward |
| A file without a header row is refused with an explanation (SP-005) | its first row was being lost | name the columns by position |
| The big figure is called "Receitas menos despesas", not "Saldo" | it would be taken for the bank balance | keep "Saldo" |
| Correcting a category and teaching a rule comes as early as possible | half of the owner's real movements arrive uncategorized | keep the original order |
| New order: 006 with 015, 007, 011 (card), 008, 009, 010, 012, 013, 014, 005 (Excel and other formats last) | the owner's bank exports CSV and the owner has a card | Excel right after the list |
| Amounts of a billion or more are refused as unreadable | two crafted files could stop the totals from opening | keep 12 digits |
| Both ways to undo come next: manage rules (SP-010) and delete an import (SP-016, new) | the owner is about to load real files for good | the card first |
| A movement sent back to "Por categorizar" can be taken by later rules | that is what a person expects | keep it as set by hand |
| A proposed rule text is narrower, at the cost of a few more corrections (11 and 48 instead of 10 and 44) | a rule that catches too much spoils the totals | the wider text |
| The product is prepared for Windows and Mac before knowing which one the owner has | the owner cannot run it today | wait for the answer |
| Closing the program is closing its window; the browser opens by itself | nothing to learn | an installer with an icon and a stop button |
| "Next page" goes to the first movement not yet seen | nothing is skipped and nothing repeated | always go back to the first page |
| At most 12 screenshots and 2 MB of evidence per cycle | cycle 06 alone added 9 MB to the repository | keep all |
| Reports come before managing categories, grouping and other banks | it is what the owner asked for first, and nothing in them needs the others | the original order |
| Charts are plain drawings beside their table, without a library | they stay readable without colour and add no dependency | a chart library |
| A card with no movement for 90 days counts as no longer used, and stops being asked for | nothing to declare | a box "this card is closed" |
| Excel and other banks are built on invented files, and no bank is promised by name | there is no real file of another bank | wait for one |
| Joining two categories keeps the rules of both | the next statement would come uncategorized | delete them, as first written |
| An account imported on the same day as the others is not told as missing, up to 35 days without movements | a false warning costs the trust in all of them | mark it always |
| No catch-all rule for transfers | it would be the oldest rule and block every transfer rule the person creates | categorize 66% of the account instead of 49%, with that cost |

## Queued requests

## Open items
- User decision on requirement point 1: the older rule wins over a new one. PO to update S-003; architect to update SP-006. Points 2-6 still with the PO.
- Suggestions 1-8 in pitch.md are not in scope; none accepted yet.
<!-- open findings, blockers, decisions waiting for the human -->

## Next step
