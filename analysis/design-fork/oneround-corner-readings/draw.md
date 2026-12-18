# Draw: oneround-corner-readings

- Date: 2026-12-18 (bytes drawn at 17:34Z, before dispatch).
- Protocol: `e4f7f90fbdb` (`docs/DESIGN-FORK-PROTOCOL.md`).
- Bytes (`/dev/urandom`, in order): 167, 130.
- First byte 167 is not below 86: two designers.
- Second byte 130 is even: **Opus is A; Fable is B.**
- Program: ONEROUND; the row `work/oneround/the-touch-reach-and-cover-read-a-corners-two-readings-within-few-ulps.md` (P1, M, design), filed by PR 9030 (`oneround/chart-turns`). It also covers the chart-corner question that lane raised (what a chart corner's reach reads: the joint's hull or the meet).
- Models as dispatched: A = `claude-opus-5-5`, B = `claude-fable-5-2`, each its own cloud session (`create_session`), with the statement in `problem.md` and identical prompts but for the letter.
- Dispatched 17:36Z: A = `session_01EdpJs5w4C2j7NAxmur1cBs` (claude-opus-5-5), B = `session_01EdpJs6Rn6MJbPdAKg44Y2L` (claude-fable-5-2), both at main `71ff35a37cf`.
- Round 1, A delivered (message queued 18:44:47Z) (`round-1/A.md`, verbatim). Two rules: R1, a whole turn is a deck step (`(k, x)`), never an enclosed sum; R2, a coordinate a held line fixes is read from that line (the meet at a corner), reversing PR 8821's hull there. Corrects the brief: two of four class-1 bodies already hold with slacks exact; the bar's and class 2's reds are turn-moved values; class 2's window is `full_turn` at both ends; the cone wedge holds. Residual on the notched donut: one meridian stored as two lines three ulps apart. B pending.
- Round 1, B delivered (message queued 19:13:16Z) (`round-1/B.md`, verbatim).

## First reports (recorded before any reconciliation)

| | answer | one line of argument | confidence | rejected the framing | proposed changing ratified text |
|---|---|---|---|---|---|
| A | R1: a whole turn is a deck step `(k, x)`, never an enclosed sum; the window is a half-open turn with no guard below 0. R2: a coordinate a held line fixes is read from that line; a corner's joint is the meet, and the images' values are hulled only on a free axis. | Each slack stands between two computations of one number; delete the second computation. Measured: the bar's and class 2's reds are turn-moved values; R2 removes the notched donut's reach decisions, leaving one residual (one meridian stored as two lines three ulps apart). | likely (R1, R2); sure that the reds are turn-moved | y (two of four class-1 bodies already hold; the bar is not a corner; class 2's window is `full_turn`) | y (R2 reverses the lift row's "one enclosure of that point and of both images' values", PR 7991/8821) |
| B | One rule for C1 and C2: an enclosure meets a cell's side three ways (before, past, holds), and "holds" is equality at the side; no slack, and no enclosure flattened to an outward `f64` bound. Span ends, extents and copies are enclosures; the window starts at 0, its end stays `turn_from`'s. | Every slack stands where an enclosure was flattened before meeting the side. A prototype with every slack deleted embeds all eight bodies at `f64`, keeps `sweep`'s fast set at 2,952/2,952, and embeds two valid bodies main refuses at `Interval`. | likely (the rule); sure that C1 and C2 are one question | y (two readings of one vertex is not the root; the window's overhang is not what refuses class 2) | n (one sentence added to "Float rounding"; agent-written module doc rewritten) |

Agree: partly. Both find two class-1 bodies already holding on main, both delete every slack in the brief, and both name `full_turn`'s guard below 0. Split on the corner (A: the meet, reversing the ratified joint enclosure; B: keep the enclosure, read three ways) and on turns (A: an exact turn count; B: enclosed turns read three ways).

## Round 2

- Dispatched 19:16Z by message to both designers: each reads its own brief on `oneround/briefs` @ `185bac8bf5a` (`briefs/corner-r2-to-A.md`, `briefs/corner-r2-to-B.md`). Each brief holds the same round-2 questions but for the letter, followed by the other designer's first report, whole.
- Round 2, A delivered (message queued 19:16:27Z) (`round-2/A.md`, verbatim). **A moves to B on both points**: R1 and R2 are withdrawn, and so is the reversal of PR 7991/8821's text. A adds three refinements to B's rule: (1) two types, an enclosure of one value and a hull of many, with equality read only on the first; (2) the width of a joint's enclosure documented as the joint concession, not as a rounding (up to `2.5e-14` at the vase's rim, and `4ε` over the chart's speed near a pole); (3) the extent's ends carried as enclosures, with B's prototype stand-in not to land. A also proposes adding to B's "Float rounding" sentence: "the enclosure's width is what it holds: a rounding, or at a joint the joint concession's bound". To file: one meridian stored as two values (P3, citing PR 7991's run rule). B pending.
- Round 2, B delivered (message queued 19:20:48Z) (`round-2/B.md`, verbatim). B keeps its rule and takes A's turn count as the representation: a moved value is a count plus the stored value, and the sum is formed at one door, only for a comparison across counts, which reads three ways. B holds the joint's enclosure over the meet. Measured again: the notched half donut passes `f64` and its `Interval` pin reads `Embedded`, and the three-way and slack readings differ 155 times in the first 300 logged. Not built by either designer: the turn count.
- **After round 2.** At a corner the two agree: the joint's enclosure, read three ways, with the meet withdrawn and no change to ratified text. Both agree on two types. On whole turns they crossed: A now takes the enclosed sum, and B the turn count. Both moved, so rule 5 runs a third round.

## Round 3

- Dispatched 19:21Z by message: each reads its own brief on `oneround/briefs` @ `b84c5419c3e` (`briefs/corner-r3-to-{A,B}.md`). Each brief has four questions, the same but for the letter: whole turns on the final state; A's added words on a joint enclosure's width; whether "one value per line at rest" gets a row; and the one "Float rounding" sentence. Each is followed by the other designer's round-2 report, whole.
