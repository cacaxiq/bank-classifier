# State

- **Current phase:** implementation
- **Cycle:** 2
- **Spec:** SP-002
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
| No catch-all rule for transfers | it would be the oldest rule and block every transfer rule the person creates | categorize 66% of the account instead of 49%, with that cost |

## Queued requests

## Open items
- User decision on requirement point 1: the older rule wins over a new one. PO to update S-003; architect to update SP-006. Points 2-6 still with the PO.
- Suggestions 1-8 in pitch.md are not in scope; none accepted yet.
<!-- open findings, blockers, decisions waiting for the human -->

## Next step
