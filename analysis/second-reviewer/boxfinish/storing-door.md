# Second reviewer: the draw for the storing-door unit (no PR number yet)

- unit: boxfinish, `the-storing-door-admits-at-a-dual-on-the-value-channel`, branch `boxfinish/storing-door` (stacked on PR 8523; its PR opens when the map lands, and this file is renamed to it then)
- protocol: `f8f4ecb1245` (`git log -1 --format=%h origin/main -- docs/SECOND-REVIEWER-PROTOCOL.md`)
- letter M, tier DUAL (sequential), on the unit's row since its filing (2026-12-06), before this draw
- drawn 2026-12-12T21:46Z, one `/dev/urandom` byte: **193** → arm **FF**
- first review: Fable 5.2 (claude-fable-5-2). The second review, run only if the first raises a MAJOR, after the fix pass: a fresh Fable 5.2 agent (claude-fable-5-2).
- implementer: Opus 5.5 (session `session_013QoYWYF4itD5V5RAHTgRvh`), no draw; served model and figures to be read from `get_session`
- frozen head for the first review: `4d3bc80bc3b` (its base, the map: `1bf887b6e06528ba27093ff90ef1972fdde1760e`)

## Unusual, for the row

- A six-day account outage (2026-12-06 to 2026-12-12) fell inside the implementation phase.
- The unit is reviewed while its base (PR 8523) is itself under review; the base's fix pass may move under it.

## Dispatch

- First review: `session_013QoYWYYcQEeaWwA1qFXz3N`, dispatched 2026-12-12 21:46Z, configured `claude-fable-5-2`, brief `probe/briefs/review-storing-door.md` @ `5457328cb2e` on `boxfinish/briefs`. Served model to be read from `get_session` when it reports.

## The first review's report

- Reported 2026-12-12 23:53Z (dispatch 21:46Z to report: 127 min), with a one-fact addendum at 23:54Z (the map commit's stale demo lock files; not the unit's diff). `get_session` at 23:58Z: configured `claude-fable-5-2`, last served `claude-fable-5-2`; cost_usd 12.32, output 90,950, cache read 23,946,498, cache write 243,060, input 194.
- Verdict APPROVE-WITH-FIXES. **No MAJOR**, 5 MINOR (four DEMONSTRATED, one BY-INSPECTION), 4 NOTE. Rubric: idiom 4, tests 3, docs 3. Executed (three ci sets at three ε, eleven and nine env-switched mutants, a differential row, doctests, clippy in the outside roots; rows pushed on `boxfinish/review-storing-door` at `b78e57779f`).
- **Sequential rule: the first review raised no MAJOR, so it is the unit's only review; the drawn second reviewer (arm FF) does not run.**
- The orchestrator's adjudication (UNBLINDED): every MINOR and NOTE TAKEN. MINOR 1 (the derive lets a proposal and its proof types cross scalars by any sealed lift, from any crate: an f64 proposal mapped to `Interval` is stored with a reach no `Interval` search stated) is ruled as a type: none of the five proof-bearing types implements `MapScalar`; the door's one crossing is a private dual-to-base value view. NOTE 6 (the admit reads only the span's carrier) is ruled: hand the admit the carrier; `Span::mapped` and the speed bounds' map go. ONE fix message to the implementer at 23:59Z.
- Not interrupted; nothing was sent to the reviewer between dispatch and report.
- Fix pass: the ONE fix message went 2026-12-12 23:59Z; report in and delta read sent 2026-12-13 01:13Z, head `8555768843`. Delta verdict from the first reviewer 01:36Z: APPROVE, 0 MAJOR; executed (`store_rows` 20/20, `door_reach_rows` 8/8, a tangent-sign mutant red in ten rows, editor-core's dual files 301/301, the `curve_face` doctests). Two remains, neither blocking: a clause added to `crates/geom-core/README.md` DL5.2 (a ratified page), and the record row's absolute tangent tolerance.
- `get_session` on the reviewer at 01:38Z: last served `claude-fable-5-2`; session total cost_usd 18.30, output 99,557, cache read 29,088,155, cache write 530,823, input 225 (the delta read is this less the first-review reading above).
- The lane merged PR 8523's head `e8b43955a5b` at 01:32Z (`f7a2011c8b`): the merge commit's tree equals `git merge-tree 8555768843 e8b43955a5b` (`46b32cbda5e`), so nothing of the unit's was re-written and no second delta read is owed.
- The reviewer's session at its release (archived 2026-12-13 01:48Z): total cost_usd 18.56, output 99,703, cache read 30,159,371, cache write 533,004, input 770; last served `claude-fable-5-2`.
