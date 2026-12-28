---
id: an-end-on-a-torus-past-a-shallow-crossing-reads-no-meeting-where-the-run-certificate-runs-out
kind: issue
title: an arc whose end stands on a torus past a shallow crossing reads no meeting where the run certificate runs out of its budget
status: closed
opened: 2026-12-17
priority: P0
cost: M
refs: [9508]
closed: 2026-12-23
branch: splice/gap-end-escalates
---


Filed by SPLICE lane I, 2026-12-17. It comes from the 864-arc battery of `a-conic-arc-starting-on-a-torus-beside-a-crossing-reads-no-meeting`; the battery is `analysis/oneround/conic-distance-walk/cdw_edge_pos.rs` on `oneround/conic-distance-walk-wip-alt-probe`. It is the same C5 violation as that row, which PR 9508 closed on the rest.

## The finding

C5's end rule (`crates/geom-brep/src/curve_pair/span.rs`, "The end rule", `Span::place_root`) is read by `curve_face::cross::place_past` for a located root. That is a crossing the walk located and whose place its slack meter refused, over a window wholly past a span end.

The reading certifies a run with `carrier_distance::run_within`. Where the run is long beside the torus's reach, `run_within` runs out of `RUN_BUDGET` (64 pieces) and answers `false`. The root and both ends of its slack then read `Past`, and the arc answers **0 meetings** at an end that stands on the surface. C5 owes that end a meeting, or a refusal.

The instances:

- **The battery** (PR 9508's head): 13 of its 98 rows. All are ε 1e-12, the crossing 1e-5 m (1e7 ε) before the start, on R 100 / r 0.01 and R 300 / r 299.99. By `f64` sampling (2000 points) the run stays within ε of the torus. On these two tori the reach is about 0.01 m, so the curl term is about 100 m⁻¹. Holding `curl·ℓ²/2` under 1e-12 then needs pieces about 1.4e-7 m long, around 140 pieces of bisection over a 1e-5 m run.
- **PR 9508's second reviewer (R2)**: the PR's own `near_villarceau` fixture in `curve_face::slack_end_rows`, at ε 1e-9: R 100 / r 0.01, the radius off by −1e-7. Arcs starting 3e-4, 1e-3 and 1e-2 m past either crossing stand 3e-13 to 1e-11 m off the surface. `run_on` fails on RUN_BUDGET and the answer is 0 meetings. So at ε 1e-9 the threshold is about 3e-4 m; this is not an ε 1e-12 effect alone.
- **PR 9508's first reviewer (R1)**: 28 more at ε 1e-12, on the R 100 / r 0.01 and R 400 / r 0.5 Villarceau circles, the start 1e-4 m past the crossing.
- **R2, in the delta review**: a fat torus too. On R 1 / r 0.25 at ε 1e-9 (the same `near_villarceau` fixture), the arc meets at its start up to about 4e-4 m past the crossing and gives 0 meetings from about 1.2e-3 m past. The threshold is set by the run's length against the budget and the curl. A thin torus brings it in closer, but it is there on every torus.

## The fail-loud gap

`run_within` answers two values. `true` is a certificate. `false` means either "a point of the run is decided off the surface" or "the run was not certified within the budget", and its own doc says so. The end rule reads `false` as "not joined", so a run it could not certify reads as a root past the span: a quiet "no meeting" where the reader could not decide. That two-valued answer is where this row's answers stop failing loud.

## What would close it

- **(a) A larger budget, or a tighter piece bound**, that certifies these runs. It is to be done with its cost measured: every end reading pays for the budget on runs that are not on the surface. On the battery, `RUN_BUDGET = 1024` (an experiment, not landed) answers 12 of the 13 with the start's meeting, and 1 of the 17 gap-band rows too. A larger budget moves the threshold; it does not remove it.
- **(b) A three-valued run reading (on / off / not certified)** that refuses typed where the run is not certified. This is the C5 fix, the fail-loud reading. It also moves the 17 gap-band rows the parent row left open: arcs whose start lies in the band's gap, where whether "a stretch holding no meeting escalates" applies is unsettled. That makes (b) a possible design question. It is not decided here; if it is chosen, it goes to Ev as an `[ev]` fork first.

Tier: dual (letter M). Logic across every curve × face door, and a refusal class Ev ruled on; the second reviewer runs only if the first raises a MAJOR (SECOND-REVIEWER-PROTOCOL).

## Where it stands (PR 9591)

**The P0 half is closed by PR 9591** (`oneround/conic-distance-walk`), on the ConicTorus and ConicQuadric doors, by (b). There `run_within` reads three ways: on, off, or not certified (`carrier_distance::RunReading`). `cross::place_by_runs` places a root twice, a run not certified read once as not joined and once as joined. Where the two places differ, the door refuses typed.

On the 864-arc battery, the 13 rows that answered 0 meetings at a start on the surface now refuse, and no row answers 0 meetings there. `curve_face::slack_end_rows::a_root_beside_the_start_meets_there_or_refuses` holds R2's `near_villarceau` arcs, 1e-4 to 1e-2 m past the crossing, to a meeting or a refusal, judged by the exact oracle's distance.

**The gap-band half is still open.** A run whose end the band reads in its gap is still read off, as the two-valued reading read it (the comment at that arm of `carrier_distance::run_within_reading` names this issue). So the 17 gap-band rows keep main's answer. Whether such an end is owed a meeting, a refusal or neither is the open question in "What would close it" (b).

## Evidence from the near-tangent-line lane (2026-12-23): a line's crossing that hugs a wall to both ends

`carrier_distance` now reads a line's run on a plane, a cylinder or a sphere in closed form, so a long run beside a wall is certified where the walk ran out of its budget. A crossing just inside one end, on a span that stays within ε of the wall to its other end, is then joined to both ends. C5's end rule gives it to neither, and `Span::place_root` places it by its chord to the near end:

- **Past the escalation: `Inside`.** A line 11 ε inside a unit wall at a slope of 1e-4 to its axis, the span from just before the crossing to 0.9 ε off the wall.
- **In the band's gap: a refusal**, on `curve_pair_span_end_side`. The same wall, a line 1 mm inside it at a slope of 0.2, the span from 3 ε before the crossing to 0.9 ε off.

Both are pinned by `curve_face::line_run_rows::a_crossing_that_hugs_the_wall_to_both_ends_is_placed_by_its_chord`. Before, the near end took the meeting in such spans, because the long run was not certified. Of 15,897 spans ending at a crossing (the review's draw, ε 1e-9), 46 move from the end's meeting to `Inside` and 8 to a refusal. PR 9793 reads an end held by a meeting joined to both ends as held, and does not say what a chord in the gap is owed where both runs are on.

## Closed (2026-12-23): the gap half by PR 9793

PR 9793 (`splice/gap-end-escalates`) builds C5's ratified sentence (PR 9733). A run with a point in the band's gap, an end included, reads `RunReading::Uncertified`, and `Off` is a point decided off. Every run reader is three-valued through `Span::place_root`, which reads an uncertified run both ways and escalates where the root's place turns on it. `cross` then reads each span end that no window holds once, on every door with a distance: held by a meeting, ringed by one, for an end decided on held by a meeting whose root is joined to both ends (C5's end rule: neither end's), or refused on the end's own reading (in the gap) or on `CrossRead::EndOwed` (decided on, no meeting). The 17 gap-band rows refuse typed, and the 140 arcs of `end_gap_edge_rows` keep their meeting.

Measured at the code of the PR's final head (main `c060071bba` merged, the battery counts line for line as with `75be5251f1f`; the register is `analysis/splice/gap-end-batteries/`): the end battery and the 864-arc battery (183,024 arcs, 21 rows lying on the surface set aside) answer 151,751 right, refuse 29,587 and leave 6 wrong, all PR 9591's review's poses outside the 1 km session box and wrong on main alike; main, read at `3c1e9da0c27`, left 6,310 wrong by the gap-end rule. The whole unit refuses 7,729 of main's answers there (7,219 by the three-valued run reading, 510 by the end pass). The first review's probe (974,274 arcs; lines and circles against a plane, a sphere, a cylinder and a ring torus at ε 1e-12, 1e-9, 1e-6) leaves 0 ends in the gap unheld and 0 ends on the surface unheld; the second review's uncovered-end probe (81,912 arcs) leaves 0 refusals with a gap end no window covers and no meeting holds or rings (5,706 where a window anywhere on the span stopped the end pass).

The end's recourse words were the crossing lever's until `an-end-refused-in-the-bands-gap-reads-the-crossing-lever-not-the-ends` (closed, PR 10851). Whether a short span within the band from end to end is a meeting at all is `a-short-span-within-the-band-from-end-to-end-is-answered-as-a-meeting-not-as-lying-on-the-surface` (P2, design), and what a closed carrier's end joined across the span's gap is owed is `a-closed-carriers-end-held-by-a-run-across-the-spans-gap-is-not-ruled` (P2, design).

## Read again at main (2026-12-24)

SPLICE's torus-P0 unit read the row's instances at main `0e1abbc94e` (PR 9793 merged as `c63afe6467`), with `analysis/splice/gap-end-batteries/` (the reader `zz_gapend`, the judge `zz_gapjudge`), in a local debug build. No `curve_face`, `curve_pair` or `carrier_distance` file changed on main between the PR's measured head and this one. The row stays closed.

- **The 864-arc battery** (the 13 and the 17 gap-band rows among its arcs): 648 starts on the surface meet there, 128 refuse, the 48 starts in the band's gap all refuse, and 40 starts decided off answer with no start meeting. The judge finds 0 wrong.
- **R1's poses** (ε 1e-12, the near-Villarceau circles on R 100 / r 0.01 and R 400 / r 0.5, the radius off by ±1e-7 to ±1e-5; 144 arcs starting 1e-4, 3e-4 and 1e-3 m either side of each crossing, added locally to the reader's rows and not committed): the 28 starts on the surface 1e-4 m from the crossing refuse, as do all 68 on the surface. Of the 48 starts in the gap, 42 refuse; the other 6 stand at the band's edge (distance Kε within 1e-6 of it), answer with no meeting there, and are set aside by the judge's 1e-3 edge margin, as in the PR's register. The judge finds 0 wrong.
- **R2's `near_villarceau` arcs, the fat torus included**: `curve_face::slack_end_rows::a_root_beside_an_end_meets_there_or_refuses` passes at main with its pinned counts (39 met and 59 refused at each end), and `an_arc_ending_in_the_bands_gap_refuses_there` passes.
- **The near-tangent-line lane's cases** (`curve_face::line_run_rows::a_crossing_that_hugs_the_wall_to_both_ends_is_placed_by_its_chord`, passing at main): the span past the escalation answers an `Inside` meeting, which holds both ends (they are decided on, the root joined to both); the span whose chord puts the root in the gap refuses typed. Neither is silent. Whether a span within the band from end to end is owed a meeting, a refusal or a reading as lying on the surface is `a-short-span-within-the-band-from-end-to-end-is-answered-as-a-meeting-not-as-lying-on-the-surface` (P2, design), which now names these two spans too.
