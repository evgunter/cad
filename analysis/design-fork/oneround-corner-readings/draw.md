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
