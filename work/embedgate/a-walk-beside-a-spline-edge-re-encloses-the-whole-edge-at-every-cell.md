---
id: a-walk-beside-a-spline-edge-re-encloses-the-whole-edge-at-every-cell
kind: issue
title: Beside a spline edge every cell encloses the whole edge again, so one body costs the gate minutes to hours, and six slow sweep tests that pass on main do not finish
status: open
opened: 2026-12-23
priority: P1
cost: M
refs: [the-at-rest-gate-certifies-embedding, a-cells-presentation-is-read-again-for-every-pair-it-joins, a-face-bounded-by-one-closed-spline-edge-has-no-spanned-run, a-pair-whose-extent-no-rate-can-lever-past-the-threshold-is-halved-to-the-depth-floor, no-run-gates-a-cells-certificate-and-tier-3-keeps-none-for-the-question, the-walk-drops-no-cell-of-a-cylinder-or-cone-face-a-spline-edge-bounds, two-curved-faces-stuck-together-at-a-junction-of-their-section-are-refused-at-the-root-with-no-lens]
---


## Finding

Six slow `sweep` tests pass on main and had not finished on the gate
when their shards were cut (the landing census, gate `9053a00a6d`,
default ε). Two separate things are wrong, and both have to be fixed
for these tests to pass:

- **Each cell costs too much.** This is one cause, and it is local.
- **The bodies then refuse.** Five of the six tests were seen to
  refuse, for reasons that differ by body. Some are already read on
  main.

It is not many finishes: each test finishes a few bodies of 2 to 6
faces (12 for some rods), and one face pair takes nearly all of a slow
body's time.

## How it was measured

2026-12-23, gate `9053a00a6d` and main `fe3d7c7853`, default ε, CI's
test build settings, one 4-core box with one to six processes at a
time, one run each. A time is good to perhaps 1.5×, except where two
are called an A/B: those ran side by side. Split counts and verdicts do
not depend on the load. The instrument is
on this branch (`crates/topo/src/walk_trace.rs`): `RW_TRACE=<file>`
writes each ask's face pairs, and the prototypes below are off unless
their variable is set. None of it is for merging.

## Cause 1: each cell re-encloses the whole edge

A certificate beside a spline edge costs 0.1 to 0.17 s, and 52 to 79%
of samples are in one place, `geom_core`'s `span_restrict`, which
restricts a spline's control net to a window. In a run of 10 million
restrictions, over 99% were exact repeats. Three readers repeat
them, and what each repeats does not depend on the cell:

- `injective::runs` encloses all 64 pieces (`PIECES`) of the edge's
  chart image for every presentation;
- `injective::wall_told` encloses the same 64 pieces and their rates,
  for every wall beside a cell (90% of the time on the "wider than the
  wall" test's bodies);
- `containment::arc_distance_floor` builds the arc's cover for every
  point it is asked about.

A walk that certifies has the same profile. The turned-chart union on
main, `Embedded` after 325 splits, spends 73% there and 85 s in all.

**Main has all three readers too**, so any body with a spline edge pays
this at any ask of the question.

## Cause 2: what the bodies answer

| body | gate | main, same body and budgets |
|---|---|---|
| turned chart, A ∪ B (5 faces) | `Uncertified(Departure)` at the depth floor, 978 splits in the pair | **`Embedded`**, 325 splits |
| tube through a ball, A ∪ B (5 faces) | the same, 518 splits | **`Embedded`**, 260 splits |
| turned chart, A ∖ B | not traced | **`Embedded`**, 398 splits |
| ball on the cone, ∪ (5 faces) | refuses `Departure` at the edge (traced unlevered) | **`Embedded`**, 1,097 splits |
| wider than the wall, A ∪ B | `Uncertified(Departure)`, stuck together with no lens | the same refusal |
| ringed wall, A ∪ B (6 faces) | the same, at a vertex | the same refusal |
| rods: torus × plane (6 or 12 faces) | `Departure` at an edge: the torus face is mostly `Local` | the first three asked refuse too |
| turned chart, ∩ (2 faces) | **`Budget(Pairs)`**, 65,533 splits, no cell on the edge certified | no verdict when stopped, about 1,000 s into the test |
| ball on the cone, ∩ (2 faces) | no verdict; with fixes 1 to 3 below, `Budget(WitnessCells)` | no verdict when stopped, about 1,000 s into the test |

What each lacks, and the row that names it:

- **The first four: a closed spline section read at its own join.** On
  the turned chart both faces are presented by the shared curve and no
  separator signs them (893 of 978 splits), closing on one point of the
  edge. Main reads them. PR 9679 (`embed/section-edge-graph-at-join`)
  is on main, not on the gate, and closed this shape for a sphere and a
  torus, so it is the likely source. Not bisected.
- **Two-face bodies: the lever.** Each face is bounded by the one
  closed shared edge, so tier 3 keeps a run of about 1e-16 and no rate
  can pass (`no-separator-extent-under-1e-12` in the log). Known:
  `a-face-bounded-by-one-closed-spline-edge-has-no-spanned-run` and
  `a-pair-whose-extent-no-rate-can-lever-past-the-threshold-is-halved-to-the-depth-floor`,
  which name the tube and ringed tests. They wait on
  `no-run-gates-a-cells-certificate-and-tier-3-keeps-none-for-the-question`
  (PR 8537, an open draft).
- **Wider and ringed unions:**
  `two-curved-faces-stuck-together-at-a-junction-of-their-section-are-refused-at-the-root-with-no-lens`
  (on main).
- **The cone's ∩ also lacks a point door.** `ruled_face_region` reads
  no spline edge on a cone, so no point is ever placed on the cone's
  face, not even its centre, and the search for a point of it clear of
  the ball can only fail. Known:
  `the-walk-drops-no-cell-of-a-cylinder-or-cone-face-a-spline-edge-bounds`.
- **Rods:** no row found that names it. The torus face is unpresented
  (`present_chart_in`, `Local`) beside its spline edge. Not traced
  further.

## The cone test never reached its walk

Its time is in `part_distance::a_point_clear_of`, before the walk. The
search reads one point-to-face distance per station, on the face or
not, and each may take 4,096 cuts (`RUN_CUTS`), for up to 4,096
stations (`WITNESS_CELLS`). Here no station is ever placed on the face,
and stations close to the shared edge spend all their cuts. The two
limits multiply, so the ask is bounded only in theory.

## Asks that run on

`a-refusing-ask-runs-on-to-its-whole-budget-looking-for-a-verified-crossing`
is closed, and holds: a walk ends at its first refusal. Two kinds of
wasted work remain before that point:

- **Known at the root.** On the two-face bodies the 1e-16 lever is a
  fact of the faces, so the whole walk is spent on a pair no cell of
  which can pass: 65,533 splits, 617 s even with the prototypes.
- **Known part way.** On the five-face bodies, a narrow chain runs from
  about level 24 to the floor: 65% of the pair's cell pairs on the
  turned chart, 61% on the tube.
- **A held refusal.** When an ask before the walk refuses, the refusal
  is held and the pair is still walked for a crossing. The cone's ∩ had
  its refusal 2.4 s into the search with the prototype on, and its walk
  then ran past 200 s with no verdict.

## Fixes, cheapest first

1. **Hold what does not depend on the cell. LOCAL.** The edge's chart
   pieces and their rates, once per chart image; the arc's cover, once
   per arc and span (`Curve3::pieces_over` with `Pieced::nearest_from`
   is the door for the cover). Switches `RW_ROWS` and `RW_COVER`.

   | first body, gate | none | held | compared |
   |---|---|---|---|
   | turned chart | 179 s | 16.6 s | A/B |
   | rods, first four | 81 s | 30 s | A/B |
   | wider than the wall | 64 s | 3.8 s | separate runs |
   | tube | 293 s | 27 s | separate runs |

   Every body compared gave the same verdict on the same faces. The
   turned chart also took the same 1,209 certificates. It touches
   `ChartCurve`, `runs` and `wall_told` in `injective.rs`, and
   `arc_distance_floor` in `containment.rs`: none is changed on
   `pinned-two-face-pair`, `carry-one-source`, `pyramid-1e-12` or
   `line-and-arc`. It helps main as well.
2. **Read no distance at a station that is not on the face. LOCAL.**
   Such a station can be no witness. `RW_STATION`: the cone's search
   ends in 2.4 s where it had not ended in 1,300 s. One thing to weigh:
   an off-face station read in the band can tighten a cell's bound
   today, so a face wholly in the band might then refuse at the
   search's budget and not as in the band.
3. **No run gates a cell (PR 8537): already ruled, not a new fork.**
   `RW_NOLEVER` reads every rate at one metre. That is unsound and only
   prices the walk: the two-face body ends in 11 s where it took 617 s,
   and then refuses at the section's join, as the five-face bodies do.
   With 1, 2 and 3 on, the whole cone test runs in 150 s, still red.
4. **Bring the gate the section-join reading main has (PR 9679).** The
   first four bodies of the table need it. How it reaches the gate is
   the orchestrator's.
5. **A spline edge in a cone face's region. LOCAL**, a wider roster:
   the EMBEDWALK row above. The cone's ∩ refuses without it.
6. **Refuse at the root where the lever can pass no rate, or stop at a
   held refusal. DESIGN FORK, not recommended now.** Both change what a
   refusal promises: the first may cut off an arm that does not read the
   lever, the second gives up the crossing that outranks a refusal. Fix 3
   removes the case that costs most.

No per-body limit is proposed, and none is missing here: the limits
that exist do stop these walks. One pair reaches 65,536 only because
each certificate is slow and none can pass.

## What the six would then cost

Fix 1 alone leaves all six red, and the tests with a two-face result
still at tens of minutes: 617 s for each such body. Only with 3 and 4 as
well does the turned-chart test come near main's time. That is an
estimate from the bodies above (six asks of about 11 to 19 s beside the
test's own Booleans), not a run. The wider, ringed and rods tests stay
red until their own readings land.

## The six tests on main, body by body

Main `fe3d7c7853`, `clearance::embedded` at the gate's budgets, default
ε, `f64`, each edge's readings held (2026-12-23). "Unlevered" reads every
rate at one metre, which is unsound and stands in for PR 8537; it also
had the cone face's region read a spline edge. Splits in brackets.

| test | main reads it now | needs PR 8537 | refuses, another reading |
|---|---|---|---|
| turned chart | `A ∪ B`, `B ∪ A` (325), `A ∖ B` (398) | `A ∩ B`, `B ∩ A` (239), `B ∖ A` (257) | none |
| tube through a ball | `A ∪ B`, `B ∪ A` (260) | `A ∩ B`, `B ∩ A` (330), `A ∖ B`'s two solids (156), `B ∖ A` (329) | none |
| ball on the cone | ∪, both orders (1,097 for the one asked) | ∩ (763), also the cone's region; cone ∖ ball (364); ball ∖ cone (169) | none |
| wider than the wall | none | `A ∩ B`, `B ∩ A` (455), `B ∖ A` (3,143) | `A ∪ B`, `B ∪ A`, `A ∖ B`: stuck together, no lens |
| ringed wall | none | `A ∩ B`, `B ∩ A`, one solid of `B ∖ A` (241 to 511) | `A ∪ B`, `B ∪ A`, `A ∖ B`: stuck together, no lens; the other solid of `B ∖ A` refuses `Departure` at its root, not traced |
| rods | not surveyed | not surveyed | the first three solids: the torus face unpresented |

The cone's second ∪, and whether its differences need the cone's region
as well as the lever, were not asked apart. Owners of the third column:
`two-curved-faces-stuck-together-at-a-junction-of-their-section-are-refused-at-the-root-with-no-lens`
(EMBED) and `a-torus-face-cut-by-a-planes-spline-section-is-presented-in-no-deep-cell`
(EMBEDCHART, filed with the PR that holds the readings).

So turned chart, tube and cone wait on PR 8537, and the cone on its region
too. Wider and ringed wait on the no-lens reading as well.

## Not measured

- How the ringed test's two-face walks end: 22,377 cell pairs, no verdict.
- The tube's ∩ and `A ∖ B` on main: the latter gave no verdict in 400 s.
- Any body at 1e-6 or 1e-12, or at `Interval`, on main or the gate.
- Whether PR 9679 alone is what closes the first four bodies.
