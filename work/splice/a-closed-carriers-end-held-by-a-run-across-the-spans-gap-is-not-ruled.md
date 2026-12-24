---
id: a-closed-carriers-end-held-by-a-run-across-the-spans-gap-is-not-ruled
kind: issue
title: on a closed carrier an end decided on is held by a meeting whose run to it crosses the span's gap, which the end rule does not rule, and the answer turns on which copy names the root
status: open
opened: 2026-12-23
priority: P2
cost: M
design: true
refs: [an-end-on-a-torus-past-a-shallow-crossing-reads-no-meeting-where-the-run-certificate-runs-out]
---


Filed by SPLICE's gap-end lane, 2026-12-23, from the second review of PR 9793 (`splice/gap-end-escalates`).

## The finding

`curve_face::cross`'s end pass (`owed_ends`) holds an end decided on by a meeting whose root is joined to both ends, which by C5's end rule is neither end's. It reads each run from the meeting's copy nearest the end, so on a closed carrier the run to an end may cross the span's gap, past the seam. The end rule (`curve_pair/span.rs`, "The root's run") rules two cases: a root inside the span joined to both ends is neither's, and a root in a closed span's gap joined to both is each end's meeting. A root joined to one end through the gap and to the other inside the span is in neither case.

The witness: ε 1e-9, a unit circle tilted 1e-5 over `z = 0` (height `1e-5·sin θ`), span `(0, 2π − 2e-5)`. The stop stands 0.2ε off, joined across the gap to the root at the start. The answer is `[End(Start), Inside(π)]`, no meeting at the stop: the start's meeting holds the stop by its run back across the seam. With that hold removed, or with the run read from the meeting's own copy, the stop refuses on `curve_face_end_owed`.

The answer turns on which copy names the root: started 30ε of chord inside the root, the span answers `Joined{Start}` alone; 3ε past it, it refuses; 30ε past it, `Joined{Start}` and `Joined{Stop}`.

The hold keeps three crescent-tip rows building (`sweep`'s `a_closed_conic_in_the_partners_face`), which refused on an earlier head of that PR where the run was read the long way round. `cross::owed_ends_rows::a_closed_carriers_end_is_held_across_the_gap_until_ruled` pins the present choice, and `conic_oracle::settled_outside` reads joins the same way, citing this row.

## What would close it

A ruling on what an end decided on is owed where the only meeting joined to it reaches it across a closed span's gap: held by it (today's choice), owed its own meeting (refuse where none stands there), or that meeting is the end's (one meeting at each end, as for a root in the gap). Whichever, the answer should not turn on which copy names the root. Then `owed_ends`, the oracle and the pinned row follow it.
