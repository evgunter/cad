# PR 9957: the review adjudicated (orchestrator, UNBLINDED)

- Report: `reports/review.md`, on `c7e0391442d`, received 2026-12-23 08:03Z. Verdict APPROVE-WITH-FIXES: MAJOR 0, MINOR 3, NOTE 3.
- Served version `claude-fable-5-2` (`get_session` `last_served_model`). Dispatched 07:08Z, reported 08:03Z (55 min). Output 63,365; cache read 13,462,387; $8.19. Rows: `scalar/review-foot-scale` @ `23b072b78`.

| finding | severity | ruling |
|---|---|---|
| 1: the net's scale charges a light, far control point that the rounding does not scale with, and turns steep feet shallow (reach 1.3e-15 m to 8.9e-8 m, from 1000 m out) | MINOR, DEMONSTRATED | TAKEN, by code and not by text: the held number is the cover's scale, as before the PR, read once per curve. No answer can then move |
| 2: "read once per curve" is pinned by nothing | MINOR, DEMONSTRATED | TAKEN: with the cover held, the counting row reds when the hold goes |
| 3: the bounding row is green under four wrong scales | MINOR, DEMONSTRATED | TAKEN: the row becomes equality with the cover's scale |
| 4: `steep`'s lever does not cover `C'`'s rounding | NOTE, DEMONSTRATED | TAKEN as a filed row; older than the PR |
| 5: a conic's or a line's scale is covered per `far` call | NOTE, BY-INSPECTION | TAKEN: once per `with_reads`, lazily |
| 6: `lever_length` reads a cover, this PR a net | NOTE, BY-INSPECTION | settled by the ruling on 1: both read the cover |
| style Q1: a second spelling of a box's largest coordinate | read | TAKEN: one home in `geom` |
| style Q5 on `steep` and `Reads::far` | read | settled by 1; the docs are checked against the new code |
| style Q5 on `restrictions.rs` | read | left to whichever of this PR and 9880 lands second |
| style Q2, Q7 (unsure) | read | follow from the hold's new content |
| style Q6: the comparison has no guard | read | settled by 1: the number is the same one |

Argued down: none. No MAJOR, so no re-review; the orchestrator reads the fix pass.
