# Unit brief: a kept crossing is placed along a leg with its reach

**Branch.** Work on `scalar/a-kept-crossing-is-placed-with-its-reach`.
- Branch from `origin/scalar/a-legs-section-side-reads-every-candidate`, which is PR 9176 (open, stacked on PR 9147). Fetch first.
- Name the sha you branch from in the PR body.
- Open the PR against 9176's branch. It retargets to `main` once 9176 lands.
- Bring 9176's branch in by merging whenever it moves. Its lane will merge 9147's next head into it.

**Row.** `work/scalar/a-kept-crossings-place-along-a-leg-is-read-at-the-candidate-alone.md`, filed on 9176's branch.
- This unit carries it. The orchestrator makes it a unit at state-sync, so leave its header alone.
- Do add a dated section to it that corrects its measurement paragraph (premise 1, below).

**What this is.** Three designers weighed this as a design fork. They agree on everything below except one narrow point, which is still being weighed (*Still open*, below). Nothing they agree on moves ratified text:
- it applies DL5.2's allowance route (`crates/geom-core/README.md`: a reader "carries the check's bound as an allowance");
- it follows the fault classes `RayFault`'s doc already states (`topo/src/ray_walk.rs`), and DESIGN `[failure.taxonomy]` row 1.

Below is the agreed final state. Measure each premise against the tree before building on it. If one is false, STOP on that point and report it.

## The premises, as the designers corrected them

1. **The measured case is not a wrong answer.** On the row's fixture (`far_spline`, parameter near 10⁹):
   - the bracket's other scalar stands about 240 zero bands off the ruling's plane, so the storing door's check (`admit_stored` → `decide_admit`, its `on_residual`) refuses it;
   - the model's root is about 10⁻⁹ m from the candidate, so "short of the end" is the model's answer;
   - the row's sentence "two candidates the door could store" is false there. Correct it.
2. **The live exposure is a long enclosure, today latent.**
   - A shallow `f64` bracket is about `2Kε ÷ sine` long, nearly all along the leg (2·10⁻⁵ m at a sine of 10⁻³). An `Interval` bracket is a few ulps.
   - 9176's section side (`Place::decide_each`) refuses all of these as a stretch, so none reaches the leg today.
   - Once the section side reads with the reach, they do reach it. The candidate alone can then put a crossing on the wrong side of a corner.
   - So the section side and the leg land together, in this unit.
3. **The defect is a type.** `CoMeeting` carries a searched meeting as its candidate's point alone, so every reader after `OnSurface::meet` reads the candidate by construction:
   - `landings`;
   - `offer`;
   - `Leg::place` (start);
   - `Leg::short_of_end`;
   - `off_leg`, for an unsided meeting and for the in-band window's middle;
   - `Crossings::push` and `closest`.
4. **The leg's start is no safer than its end.** The boundary pre-pass bounds the query's distance across the edge, and a shallow reach along the leg is about that distance over the sine.

## The final state

1. **`CoMeeting` holds the point and its reach as one value**, with no accessor that gives the point alone.
   - The reach is an upper bound, in metres, on the edge's length over the door's proved bracket: `Proposal::along`'s arc.
   - It is zero for a closed-form root and for an edge's own end.
   - `geom-brep` states it. `topo` asks every question about the leg.
2. **The section side reads with the reach.** `meet` decides each section margin (a distance, a dot product or a height) with the reach as DL5.2's allowance, not at each scalar.
   - `decide_each` stays only where a reading is not a distance (`joined_on_face` walks a run at each scalar).
   - Say in the PR which readers moved and which stayed.
3. **A place along a leg is an interval**: the candidate's place plus or minus the reach's image on the course.
   - Along a ruling, the image is the reach itself.
   - Round a circle it is bounded by about `R ÷ (R − r)` times the reach, and the reading refuses past that.
   - A whole-turn circle's interval that wraps the start does not decide the start.
4. **Every question reads both bounds, signed, through one door.** The questions are:
   - the start;
   - a closed corner;
   - an open apex;
   - `off_leg`;
   - `landings`' in-band window, with the window's own arc as its reach.

   Add a signed sibling of `geom_core::solved::decide_reaching`:
   - decide `d − a` and `d + a`;
   - if they agree, that is the answer;
   - if both read `Zero`, that is today's zero: a graze at a closed end, off the leg at an open one;
   - any other pair is the straddle. That covers `Zero` against a sign and opposite signs, through `k_stats::straddle`, whose cases already list both.

   Check first whether such a door exists (`cover.rs`'s `allowance.metres()` was named).
5. **Order.**
   - `offer` pushes spans (`Crossings::push_span`).
   - `closest` certifies the closest crossing on spans, with both reaches as the allowance, as `first_count_as` already reads for the solid's ray.
   - A tie grazes, and a straddle is in band.
   - `Crossings`' doc changes with it.
6. **A straddle is `RayFault::InBand`, steep or shallow, `f64` or `Interval`.** The path is set aside with its margin kept, and the walk reads its next path. The one exception still being weighed is in *Still open*.
   - The designers checked three things against the tree:
     - a looser band moves any straddle, so none is a limit "no tolerance moves" (`Evidence`, `RayFault::Blocked`'s "met on definite decisions alone");
     - `k_stats::straddle` logs the escalation before the walk files any fault, so the subdivision driver acts the same under either class;
     - a straddle's ending is `Shows::Unresolved` and offers no tolerance.
7. **`CrossingUnread` keeps only genuine limits**: the composite's own `Unsettled::Reach`, where its walk could bound no reach.
   - Narrow its doc and its `validate`, census and refusal-text rows.
   - If no producer remains, delete it and `SplineCrossingUnread`. Report which.
8. **The closest hit's face side needs no reach.** Its sign is the residual's slope sign across the leg's plane, which the door proves one-signed over the bracket.
   - Say so in one line at the read.
   - Guard the case where the leg's plane is tangent to the surface (a torus crest parallel), where the walk grazes a tangential crossing.
9. **The leg's end is read once.** On the leg-across-edge arm it is read twice today: `meet`'s `Span` end rule, then `short_of_end` in `offer` (solved roots). Leave only the path's reading.

## Still open (build so that either answer is one site)

The designers are still weighing two related questions:
- The class of a steep `f64` straddle whose reach is only the edge's own float step, on an edge whose parameter steps coarser than the band (the `far_spline` case). The options are in band, or `Blocked` as the nearest spelling of the ladder's `Unsettled`, with a kind on the reach derived from `Closing`.
- Whether the door should state a tighter reach, `min(bracket, zero ÷ sine)`, which would remove that case.

Until you hear otherwise, build every straddle in band and add no kind to the reach. Make these one site each:
- every straddle leaves through one function, which files the fault;
- the reach is computed in one place (where `CoMeeting` is built from the door's `Proposal`).

The answer should then change one site, not the readers. If building shows that the class cannot be one site, say so early.

## Rows and measures

- **The worked example.** A spline edge crosses a ruling's plane at a sine of 10⁻³ at `f64`:
  - corner 5 µm past the candidate: in band (bounds −15 µm and +25 µm);
  - corner 50 µm on: decided short.
- **One bound at `Zero` against a sign:** a straddle, in band.
- **Both bounds at `Zero`:** a graze at a closed end, off the leg at an open one.
- **The start, straddled.**
- **A circle leg.**
- **Two crossings whose spans overlap**, and two that clear.
- **The coarse fixture** (`far_spline`): now in band where it answered "short". Say so.
- **An `Interval` crossing is read on a path again.**
  - Close or narrow `an-interval-crossings-bracket-is-a-stretch-at-every-reader-of-every-candidate` (P2) by what it still covers.
  - Read `a-long-shallow-bracket-inside-the-span-is-refused-by-its-reach` (P2) against this unit and say what it leaves.
- **9176's rows that change class.** Restate each with its mutant (M7, M8):
  - "two halves": blocked → in band;
  - "the axis beside one half": graze → in band, unless both bounds read `Zero`;
  - the shallow "stretch": decided where clear, else in band.
- **A mutant per reader** that reads the candidate alone again must turn a named row red. The readers are: start, end, `off_leg`, window, order, section side.
- **What the user sees** when no path settles on a straddle: the refusal text as the tree produces it (`Escalated` → `close_to_boundary`). Pin it.
- `Along::metres` needs `Bounds`, which the region's `T` lacks. `joined_on_face` takes `ScalarLanes + Bounds`. Watch the `no-extra-real-bounds` gate.
- Run the fast sets of `geom-core`, `geom-brep`, `topo`, `sweep` and `editor-core`, and the slow sets of every file you touch, at ε 1e-9. Also run the 1e-6 and 1e-12 rows of the files you touch.

## File, do not fix

- **A straddle's refusal text.**
  - Any `f64` straddle ends "subdivide the parameter box", whether or not a box exists. `Escalated`'s summary says "undecided at this ε".
  - `PointInSolidError::Escalated` names the face, not the edge.
  - File one row on the program that owns `Indeterminate::reading` / `sized_recourse`.
- **The second spelling at an edge's own span ends.** `Along::decide_every`'s `Neither` becomes `PlaceWhy::Reach`, then `Unsettled::Reach`, then `Blocked(CrossingUnread)`, where `decide_reaching` makes the same event a straddle escalation. Add it as evidence on `the-crossing-reach-left-second-homes` (or on the P2 above, if that is where it belongs).
- **`Place::point()` and `Place::value()`**, public and bare, are the candidate-alone doors. Add them as evidence on the same row.
- **`Proposal`'s doc** allows a candidate at a bracket's end, while `spline_crossings` charges half the bracket about it. The code is sound (`cross.rs` takes the advance's middle). Fix the doc where you stand, or file it.

## Coupled lanes running now

- PR 9147 (the composite; the brackets this unit reads), PR 9176 (your base), PR 9200 (the door; `solved.rs`), PR 9203 (the feet).
- PR 9181 (`[ev]`, F1) is open. Its Q3 only shortens a shallow reach and does not change this design.
- Say in the PR body where your change meets each.

Review tier, logged at dispatch: DUAL (letter H). It reworks the region walk's certified reading across two crates, and the fault classes it files are hard to change later.
