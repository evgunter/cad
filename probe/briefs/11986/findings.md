# PR 11986: what becomes of each finding

Reviewed at 2798550e8d1 (one FULL review). The report is below, whole. The fix pass is on `boxfinish/an-arc-middles-first`, with main 08cc072b764 in.

| Finding | Decision |
|---|---|
| M1, a segment of two planes asked at 63 hundredths in place of its middle | **Fix.** Three questions in turn, in the join and in the fate cut alike: the middles of the chords, as main asks them; where every one of those is decided `OnDivision`, the middles of the arcs; where every one of those is too, the points at 63 hundredths of all. A point that is open stops the walk. The reviewer's two poses are rows, and the whole `touch` table runs on the cure against main: nothing that main builds is lost. |
| m1, the fate cut's move has no row | **Fix**: a unit row that goes red where the points past the middle are asked beside the middles, in their place, or not at all. No document reaches it, and the body says so. It stays all the same, since one question is to have one list of points. The body's sentence about the two-arc plug is corrected. |
| m2, arcs that touch at the chosen share refuse, by order | **Fix by the same cure.** What stays is a side touched at 37, 50 and 63 hundredths: a pinned row, and a sentence in the body. |
| n1, two defect refusals come later | **Body**, in place of "unchanged". |
| n2, no box wider than 1e-10 | **Body**, as what was not tested. |
| n3, the union at `Interval` refuses on main too | **Row**: the document goes onto SELFTOUCH's open row of that refusal. |
| Style Q1, one question asked three ways | **Fix**: `InsideAsked`, one list of which points and in which order. This is the finding that M1 came from. |
| Style Q3, the interval row asserts that a body comes out | **Fix**: its volume. |
| Style Q4, names that say "middle" | **Fix.** |
| Style Q5, the constant's doc | **Fix.** |
| Style, length of the 21.9 s row | **Fix**: two of its five plugs are out. |
| Style Q2, `ring_side` takes the first point that decides | **Not here**: main's stated premise (`Answering::Any`), unchanged by this PR. |
| Style Q7, `StillToJoin` by index | **Not taken**: a list would hold clones per join, as the bodies are borrowed while one changes. |

The delta goes to the same reviewer, on M1, m1, Q1 and what main's merge changed in `carried_arc`.

---

# Review of PR 11986 at 2798550e8d1

**Verdict: APPROVE-WITH-FIXES.** There is one MAJOR: a right answer of main's is lost. I expect a small fix. I found no wrong body, and no disagreement between a box and its members that this PR causes.

## MAJOR

**M1. A segment of two planes is asked at 63 hundredths *instead of* at its middle, so a plug that main unites now refuses.** DEMONSTRATED, sure.
- **Where:** `boolean/join.rs` `point_to_come` (its last arm, `inside_chord`), read by `rehome_rings`. `ring_edge_points` asks the middle and the new point. `point_to_come` gives only the new point.
- **Pose:** a straight-sided plug of 3 or 4 sides, z in [1, 2], its corners inside the sides of a frame's hole. An arc of the hole bends in to touch each plug side at 37% of it, or at both 37% and 63%. The plug is flush with a plate's top, z in [0.5, 2].
- **Main** (merge base 68e3d227de6) builds lump ∪ plate (96.0000) and plate ∩ lump, in the join's own order and in six others.
- **The head** refuses `RingHomingAmbiguous` in the join's own order and builds in the others. So the answer also depends on the list's order now.
- **Extent:** 40 operations lost in `touch.rs` (20 poses, two operations each), all with straight sides and all in the join's own order. The touch may be off by 0, ±0.3 or ±0.9 tolerances. At ±3 the lump itself does not build, and at ±30 nothing is lost.
  - With the plug standing out of the plate, one more is lost (`n3b0f2d0z1`, plate ∩ lump).
  - With the lump standing on the plate, main's `RingMeetsOuter` becomes `RingHomingAmbiguous`.
- **How rare:** every side still to be joined has to touch at that one share. I know of no drawn part that does. I call it MAJOR by the brief's rule ("a right answer of main's lost"), not because users will meet it.
- **Repro:** `rv-11986-target/{main,head}/debug/touch 6 n4b0f0d0z0`, or `n4b0f2d0z0`.
- **The same swap** was made in the fate cut (`Run::owed`, `mid_point` to `inside_span`). There it is BY-INSPECTION, likely: I have no pose that reaches it.

## MINOR

**m1. The fate cut's move off the middle has no row, and I found no pose that needs it.** DEMONSTRATED, sure.
- Putting the middle back in `Run::owed` leaves green all seven rows of `a_ring_joined_along_its_face…` and 63 unit rows (`wall_ring_rows`, `ring_on_the_run`, `owed_rows`, `boolean::fate::`).
- It also changes none of about 5,460 operations of my hunt, nor the round and arc plugs of two and four sides that I tried.
- The body says that the two-arc round plug "needs all of these". In the poses I ran it needs the ring's own edges off the middle, and not this.

**m2. Curved segments that touch at the chosen share still refuse, also by order.** DEMONSTRATED, sure.
- With arc sides that touch at 37%, or at 37% and 63%, `RingHomingAmbiguous` comes in the join's own order, and some other orders build.
- Main refuses these too, so nothing is lost. The title and "What it is now" read as if arcs are settled. No row under `work/` names this case. The same cure as M1 would cover it, except where a side touches at 37%, 50% and 63%; that refuses in every order.

## NOTE

- **n1. `carried_arc` was not cut out "unchanged".** BY-INSPECTION, sure. Two defect refusals come later now: "surface is not described" and "a line of a chart is on no screw's wall". They used to precede the line-end and `CarriedForward` decisions. Both are kernel defects, and no answer moves.
- **n2. The widest box I could certify is ±1e-10.** DEMONSTRATED, sure. At ±1e-8 and ±1e-6 a bulged plug does not extrude (`DescriptionUncertified`). At ±1e-6 and wider, a round plug that slides in a slot makes a lump that refuses (`FaceThroughEdgeWedgeUndecided`), before any plate. So claim 5 cannot be tested at real widths by this route, and the interval row's enclosure has no width.
- **n3. Off target, and the same on main.** At `Interval`, that round plug standing out of the plate refuses `CarryRefused … Unread` in the union, where `f64` builds. I saw no row for it, from a search by the refusal's name only.

## The claims

1. **One point speaks for all: stands.** By reading the argument, and no counterexample in the hunts below. I did not build two sections that meet off a node, or that change sides at a higher order.
2. **A segment along an edge is the whole edge: stands by reading** (`GermLocus::Edge`, `ends_facing`). Plates that cut across plugs were in the hunt.
3. **The arc read early is the arc joined: stands.** The unit row goes red for the chord's point and for the other arc. I did not pose loops cut four times.
4. **Asking early costs nothing: stands, by reading.** A refusal of the seat, feet or forward reading is one that the segment's own join meets too, and every segment has to join. The departure is read at one site early and perhaps at the other later. I found no pose where the two differ.
5. **The record: equal in every pose without a touch off the corners.** Verdict for verdict, at `Interval` and at `Sym<Interval>` ±1e-10, against four or five members. The poses were plugs of arcs flush with the plate, in the list's order, reversed and one random, and the round plug in the slot, flush and standing out (intersection).
   - Poses with an extra touch part at `CarrierTouchRead`, which is not a ring's side. I did not run main on those.
6. **Off the middle: fails, as M1.** No ring went to a wrong piece.
7. **Users' solids: nothing lost and no wrong volume, outside M1.** Table below.
8. **Nothing else moved: stands,** but for n1.
9. **The rows can fail: yes,** but for m1.

| family (head against the merge base) | operations compared | lost | wrong volume |
|---|---|---|---|
| upright plugs in round, square, D, keyway, polygon and slot holes, 1,200 seeds, 5 orders | about 12,700 | 0 | 0 |
| the same lumps tilted, 500 seeds | 3,306 | 0 | 0 |
| conical and drafted (the base's run was cut short) | about 2,600 | 0 | 0 |
| spherical and toroidal, flush | 1,278 | 0 | 0 |
| cones whose sides touch at the corners, flush and standing out | about 1,700 | 0 | 0 (one seed flagged, equal on both; a fault of my oracle) |
| leaned (elliptic), on the head merged with main | about 5,700 | not compared | 0, and no order differs |

- On the upright family 68 of main's `RingHomingAmbiguous` build, and 47 reach another refusal: 31 `RingMeetsOuter`, 12 `EdgeInFace`, 4 `CarryRefused`.
- **What these runs reached.** I counted calls of the new door. Edges, and sections of plane with round cylinder and with elliptic cylinder, were reached. **Sections on a cone, a sphere or a torus never were.** The tilted family never asked it at all. For those the table shows only that nothing else moved.
- **Lofted sides:** a loft plug does not unite with its frame, so there was nothing to test.

**Mutants on this head** (sweep rows, and the unit rows where named):

| mutant | red |
|---|---|
| no point on any arc | 3 sweep rows |
| none on a carried section | the round plug's row |
| none on an edge | 6 rows |
| the chord's point everywhere, or on edges | the plug of arcs |
| the chord's point, or the opposite arc, on carried sections | only the unit row |
| the middle for every new point | the round plug's row and the unit row |
| a ring's edges by middles alone, in both places or only in the fate cut | the round plug's row |
| 30 hundredths in place of 63 | only the unit row, by its constant |
| the fate cut's chord by its middle | **none** (m1) |

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7. Q6 and Q8 only in passing. The first two below matter most.

- **Q1, the same points asked three ways** (`chord_join.rs` `inside_span`, `inside_chord`, `ring_edge_points` beside `ring_middles`; `join.rs` `point_to_come`; `fate.rs` `Run::owed`). One question, "which points of a curve say its side", gets "middle, then 63" for a ring's edges and "63 alone" for segments and for the fate cut. M1 is what that drift costs. `inside_chord` is a third spelling of `inside_span` for a line. Sure.
- **Q4, names left behind** (`loop_side.rs`, `side_of_what_is_to_come`: the parameter `middles`, the comment "what no middle placed"; `chord_join.rs`, `a_polygon_with_every_site_on_the_run_goes_by_the_middles_of_its_segments` and its doc; the header of the sweep test file, "by the middles of its own edges"). They are points off the middle now. Probably more of a class: search "middle" near ring homing. Sure.
- **Q4, who relied on `middle: None` for an arc.** Only the row that is gone and the old doc. Nothing else found. Likely.
- **Q3, the interval row** asserts that a body comes out, with no volume and no record, though its doc says "read over a box as at a point". It has one plug and two orders. It goes red only for a lost point, which two other rows catch. Sure.
- **Q7, `StillToJoin`** is a slice of halves and a closure by index that have to agree by position, and it takes the body again as an argument. `bool_connect` builds it twice around borrows. A list of segments, each with its halves and what `point_to_come` needs, would hold that by type. It works. Unsure.
- **Q2, the argument in `rehome_rings`' doc** is a long proof in the doc of a function whose code does not check it. Agreement is read among segments (`Parted`). In `ring_side` the first point that decides wins, so a middle and a 63 on two sides would pass in silence. Likely.
- **Q5, `INSIDE_A_SEGMENT`'s doc** gives symmetry as the reason to leave the middle. It does not say that the chosen share can be a touch too, where `OFF_THE_MIDDLE`'s own reader tries several shares. Likely.
- **Length of the rows.** In the 21.9 s row the first three plugs are in no mutant's way that I can name. Its last two hold the chord's point, and the other rows hold the rest. Keeping one of the three would likely miss nothing. I did not run it cut down. Unsure.

## What I ran and what I read

- **Ran:** the hunts, touches and records above, in a crate outside the workspace (opt level 1, debug assertions on); the seven sweep rows through that crate; 72 of `topo`'s unit rows by name, green on the head; the mutants. All at the default ε.
- **Only read:** claims 2, 4 and 8, the cone gap's row, the tracker rows, and the body's `arcplug` figures, which I did not repeat.
- **Not done:** 1e-6 and 1.37e-12; clippy and the gates; a main with elliptic walls to compare the leaned family with; gear-like plugs as a family of their own; boxes over which a touch parts and closes; a second operation on every result (I made one on the upright unions and intersections, and on the other families' intersections).
- **Commit:** the lab and the mutants' patch are `971e31f39d5` in `/home/user/rv-11986`, not pushed (`probe/rv-11986-lab/`; `src/bin/touch.rs` has M1). My other worktrees are `/home/user/rv-11986-{main,merged,mut}`. The targets are under `/home/user/rv-11986-target`. All of these can be deleted.
