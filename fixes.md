# PR 11130: the confirming read, and what to do

`report-2.md` beside this file is the report, in full: APPROVE-WITH-FIXES, no
MAJOR. One pass, and then the PR merges on hosted CI. Usage may run out, so
push after each item, and build nothing beside these.

| Finding | Decision |
|---|---|
| MINOR 1: the stated lineage says "removed" of an operand edge that the union joined into another, so a carried record is found again and cites this operation, by the order of the operands | **Fix at the cause.** A result edge states every operand edge that it holds, and not one. Row: the reader's scene, both orders, all three citations `Carried`. Look at the other readers of `Own::edges` for the same reading |
| MINOR 2: a touch that is on record is also said `unread` | **Find the cause first.** If the finding and the record name one meeting, only one is said, at the place that says them, with the reader's scene as a row. If the cause is in main's census and not here, a P2 row, and say so. In either case `records_what_the_runs_do` excuses a missing touch only by an unread finding about the same two solids |
| MINOR 3: no row holds `SolidFrom::undecided` | **Fix**: the turned prism on a box's walls, both ops. A solid whose box is apart from the face's is ruled out and is not in `undecided` |
| NOTE 4: "carved once" is true of a cut's target only | The body says so |
| Style: "the ledger reads the same facts" | With MINOR 1 mended, a drawn row that holds the lineage to the ledger, if it is cheap. Else the sentence says that nothing holds the two together |
| Style: five dated `bounds:` comments | One, or none |
| The rest of Style, NOTE 6 | Not now. No row either |

The branch: `bypiece/boolean-per-solid-2`, where I have merged main (`slit.rs`:
BORDERS' `(contacts, points)` and `Partings` beside our `kept`). Take my head,
and do not merge main again unless I ask. Run clippy, the gates and the suites
that the change reaches, not the wide sets: hosted CI runs those.
