# M20 probe switches (`boxfinish/probe-switch-off`)

- `BOXFINISH_M20=<file>`: the door sink (`k_stats::m20`): DOOR, TIE0, CALLS, NODES, ZERO, PARTED, FINAL, MEMBER, DEEP lines, and the leaf notes.
- `BOXFINISH_M20_CALLS=1`: one CALL line per F23 / F31 door call, K lines (`Period::near`'s copy, `side_at_infinity`'s ending, the walk's verdict).
- `BOXFINISH_M20_FORWARD=1`: plain forwarding (the door's escalations to its caller's frame).
- `BOXFINISH_M20_NOTE=1`: the note, read by `classify_replay` on a record that parts with no turned decision.
- `BOXFINISH_M20_DEEP=1`: a door's undecided outcome makes its node undecided.
- `BOXFINISH_M20_EXEMPT=F31,F41`: rows the three switches above leave alone.
- `BOXFINISH_SPLIT=1`: the wall-roots split's per-predicate decision timers (`m16::split`).
- With `BOXFINISH_TRACE=1` and `BOXFINISH_M19_MEMBERS=1` as M19; the reading ON is `BOXFINISH_M16=/dev/null BOXFINISH_M16_STEPS_MAX=7 BOXFINISH_M16_ON=7`.
Tabulators: `m20.py <run>` (rows, holders, zero width), `m20cmp.py <today> <switch>`, `m20path.py <call-log run> CERTIFIED|PARTED`, `m21.py <off> <on>`.
