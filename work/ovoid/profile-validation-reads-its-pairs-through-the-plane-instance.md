---
id: profile-validation-reads-its-pairs-through-the-plane-instance
kind: unit
title: profile validation's pair pass reads the plane instance, and seg's pair reader is deleted
status: open
opened: 2026-11-22
priority: P0
cost: H
refs: [the-plane-reader-refuses-corners-and-pairs-that-seg-answers]
---


PLANAR's sixth unit; runs beside unit 7 once the differential agrees.

## The ruled text

C5 (`crates/geom-brep/README.md`): the co-surface arm's readers include
*"profile validation's pair pass"*; in a sketch plane two segments meet
by the plane instance. `docs/DESIGN.md` Layering, the `profile` row:
validation *"reads how two of its segments meet ... through
`geom-brep`'s curve-pair reading"*. PR 7290: `seg`'s pair reader is
deleted only after the differential agrees. Not part of it: the joint
pass (`seg::joint_tangency`, `junction_turn`, `coincident` and the
turn at an authored vertex) and the fillet constructions.

## Measured before any switch

At 166c74468de, lines and circular arcs alone. Each `Profile::validate` of a run was put
to both readers, pair by pair, and where they differ the two were judged from their
stored numbers at 40 digits, by neither reader. A loop's verdict counts
`judge_opposite`, which stands beside either.

| validations of | both alike | `seg` refuses, the reader answers | the reader refuses, `seg` answers |
|---|---|---|---|
| `profile`'s suite | 25,182 | 249 | 15 |
| `sweep`'s suite | 8,418 | 25 | 0 |
| the demo tour, whole | 11,740 | 0 | 0 |

- **Of the 249**, 176 have nothing within ε but the corner: the reader is right. 51 cross
  at 1 to 10 ε from the corner, nearly all of them drawn arcs of a megametre and more. 8
  run together without crossing. 14 cross further off: nine of the same large arcs at
  some 15 ε, and five readings of corners whose legs run together past the crossing.
- **`judge_opposite` is then needed by one loop** of the 1,822 that it refuses.
- **The 15 are the switch's cost, and six kinds**:
  - a rounded rectangle known to ± 0.01, at `Sym<Interval>`: its smooth joint was
    undecided (`PairGap`). **This one is a document's own shape**, and it is read now
    ("Over a box");
  - a lens of two arcs of gap 10.2 to 1000 ε, over `Interval`;
  - a shallow crossing beside a boxed corner
    ([`a-boxed-corners-own-root-could-be-excused-by-the-depth-of-its-lobe`](a-boxed-corners-own-root-could-be-excused-by-the-depth-of-its-lobe.md));
  - at `f64`, an arc of nearly a full turn whose neighbour crosses it 150 ε from their
    corner, inside the 288 ε that they run together: `Crossing`, where it is the corner's;
  - two drawn continuations off an arc, one a crossing of that kind and one with no
    crossing at all, read as `Crossing`;
  - two drawn lenses whose crossing is some 8 and 10 ε off its corner, left without a kind, and a
    loop of 1e8 m sides, which is refused later either way.

**The suites with the reader in place**: 34 of `profile`'s 1,065 are red, and 2 of
`sweep`'s 3,159 (of its integration tests). `sweep`'s two pin that `seg` refuses a lens
of kilometres that is sound. Of `profile`'s most name a gate of `seg`'s, or which pair of
a loop is refused first; the rows of the six kinds above are the rest.

## The slivers

80,000 drawn corners, half the reach fuzz's `joint` and half legs near tangent, `f64`
at 1e-9. The reader excuses 7,728 that `seg` refuses, and refuses 3,811 that `seg`
excuses. Judged: 900 and 100 of them.

| of the 7,728 | share |
|---|---|
| nothing within ε past 10 ε from the corner, no crossing: `seg`'s refusal is of the carriers | 66% |
| the legs run together, mostly for more than 1e4 ε, and part without crossing | 23% |
| the same, and they cross in that run | 10% |
| a crossing past the run | none |

**The first two are the rule as it stands.** DESIGN `[topology.census]` and
`crates/profile/README.md` ("not how long two neighbours run together past their joint")
do not measure how far a corner's legs run together. The third passes too where the crossing is the
neighbourhood's, which is what C5's stretch says; `seg` calls most of them a tangency.

Of the 3,811, 92% have legs that run together for more than 1e4 ε. 19% also cross in it.

**What a lobe at a corner still gets, once `seg`'s pairs move over**
(`a-corners-own-crossing-is-refused-by-the-plane-reader`): the reader excuses a crossing
at a corner where the two part by up to `ε/√2` before it.

- A lobe between `ε/√2` and ε is refused, as a crossing or a tangency.
- Most cusps on nearly concentric circles are then `MeetingUndecided`, and some validate,
  so `a_cusp_on_near_concentric_carriers_refuses_its_crossing` changes for those. Bodies
  built from such loops, to 0.95 ε deep and 0.33 rad along, were right or refused typed.
- `seg` refuses a lobe of any depth past 10 ε from its corner, so until then a circle's arc
  is refused where an ellipse's validates.

## What it costs a sketch

One `Profile::validate`, ms, optimised with debug assertions on, the best of several. The
outline is every other side an arc; the plate is a square with round holes of two arcs.
*Spared* passes over a pair whose two regions stand apart by more than the escalation
(`crates/profile/src/meeting.rs`, `Regions`), which the pairs of an ellipse arc do
today. `seg` and *spared* are of one run, and the reader's column of an earlier one.

| | `seg` | the reader | spared |
|---|---|---|---|
| outline of 4, `f64` / `Interval` / `Sym<Interval>` | 0.01 / 0.05 / 1.5 | 0.05 / 0.42 / 4.2 | 0.04 / 0.25 / 3.6 |
| of 40 | 0.41 / 1.3 / 22 | 6.5 / 69 / 900 | 0.45 / 1.9 / 31 |
| of 400 | 37 / 102 / 2,180 | 640 / 6,720 / out of memory | 7.1 / 68 / 1,980 |
| plate of 4 | 0.005 / 0.013 / 0.09 | 0.03 / 0.10 / 0.74 | 0.02 / 0.09 / 0.71 |
| of 40 | 0.43 / 0.96 / 11 | 9.7 / 163 / 2,380 | 0.22 / 1.4 / 20 |
| of 400 | 39 / 71 / 1,050 | not finished | 6.2 / 30 / 770 |

- **It costs up to eight times `seg` on a sketch of 4 segments, and less than `seg` on one
  of 400.** The two halves of a hole are in it, so they need no reading of their own.
- **Not spared it cannot ship**: 400 segments at `Sym<Interval>` took the machine's 16 GB.
- Loops lifted with box coordinates are refused before any pair is read, so no sketch over
  a box is in the table.

## Over a box

**As it stood, the switch would have refused every one of these over a box**: the reader
took an arc's ends from the numbers, and over a box those say as much as the box is wide.
It is now told what the segment's own checks showed (`seg::Landed`), and a line's two
roots at a smooth joint are one place.

Outlines of four to six segments, 60 of each, half of them turned, the place and both sizes
known to the box, each pair read by both at 1e-9. How many have every pair clear
(`an_outline_that_seg_clears_over_a_box_is_cleared` in `crates/profile/src/boxed_joint_fuzz.rs`
makes the table again at `CAD_FUZZ_EFFORT=6`):

| | ± 0.001: `seg` | the reader | ± 0.01: `seg` | the reader | ± 0.1: `seg` | the reader |
|---|---|---|---|---|---|---|
| rectangle | 60 | 60 | 60 | 60 | 60 | 60 |
| L | 60 | 60 | 60 | 60 | 59 | 58 |
| slot | 60 | 60 | 60 | 60 | 59 | 60 |
| chord and half circle (D) | 34 | 60 | 33 | 60 | 0 | 37 |
| plate with a round bump | 30 | 60 | 30 | 60 | 0 | 37 |
| oval of four smooth arcs | 0 | 60 | 0 | 60 | 0 | 3 |

**A turned outline of lines is cleared where `seg` clears it, and where `seg` does not.** The
reader took two parallel sides' distance as the length of a turned vector, each coordinate of
which holds the place and both sizes, so an L turned and known to ± 0.1 was lost, 94 of 2,821.
It asks two lines first now which side of each the other's ends are on, as `seg` does
(`pose.rs`, `parted_by_sides`). Of 1,000 each, turned any way:

| | `seg` clears | the reader, before | now |
|---|---|---|---|
| L, 1 to 2 m by 0.25 to 0.8 m, ± 0.1 | 932 | 24 of them lost | 1,000 |
| L, 0.2 to 0.4 m by 0.05 to 0.16 m, ± 0.024 | 862 | not read | 998 |
| rectangle of the same | 1,000 | not read | 1,000 |

**It is most of what lines cost, too.** Every pair of a star of lines, each segment lowered
once, µs, the least of 20 (of 3 for sixty), optimised with debug assertions. *Before* asks the
carriers of every pair. Sizes over a box: each coordinate by itself, to ± 1e-3.

| | `seg` | the reader, before | now | now, times `seg` |
|---|---|---|---|---|
| nine lines, `f64` | 11 | 214 | 43 | 4 |
| `Interval` | 35 | 770 | 130 | 4 |
| `Sym<Interval>` at a point | 140 | 3,900 | 760 | 5 |
| over a box | 140 | 21,800 | 810 | 6 |
| sixty lines, `f64` | 510 | 10,200 | 2,000 | 4 |
| `Interval` | 1,700 | 38,200 | 5,800 | 3 |
| `Sym<Interval>` at a point | 8,300 | 232,000 | 28,800 | 3 |
| over a box | 8,000 to 11,000 | 925,000 | 52,000 | 5 |

PR 11943 made the carriers' reading of two lines some quarter dearer. Why was not found, and
pairs of lines do not go that way now but where they meet or are left open by their sides.

*Not yet*: no row here draws a lens of two arcs over a box, or two segments that cross away
from their corner. A review drew 5,000 pairs of circles and lines that share no end or both, and
cleared some 2,000 with no crossing.

**`seg`'s own kinds have the gap of the sharp corner, and a wider one.** Corners drawn off
the axes, sizes of 0.4 m and more known to ± 1e-3 to ± 0.1. How many each clears:

| | drawn | `seg` | the reader |
|---|---|---|---|
| two circles, under 0.5 rad between them | 12 | 0 | 0 |
| two circles, at any angle | 17 | 0 | 14 |
| a circle and a line, under 0.5 rad | 48 | 0 | 0 |
| a circle and a line, at any angle | 35 | 0 | 24 |

Of all the corners drawn, `seg` clears one that the reader does not: an arc of radius 1.8e-7 m beside a line,
known to 3 ε. It needs nothing.

## `editor-core` with the reader in place

The `ci` set (3,906 tests) at 1e-9, 17,551 validations, each put to both readers with a
pair far apart passed over. **No profile that `seg` accepts is refused.** 60 differ, and
both refuse those, under another name.

11 tests are red, and all pin a number or a name that moves rightly:

- **Fewer decisions on the record**: `Regions::ask` keeps nothing of a pair found clear, so
  a rectangle's six pairs go from each of two validations, 79 to 67. Seven in
  `kstats_bracket_rows` and `asm2a_instantiate`, and the golden keys of `m10_6_ci_rows_interval`.
- **More decisions in the drive's count**, which holds what a pair's reading tried too:
  517 to 602 in `the_drive_report_reads_word_for_word`, and 625 to 709 numeric in
  `m10_8_the_shipped_set_is_inert_on_straight_geometry`.
- **Another name for a refusal**: `a_wide_interval_binding_aborts_typed_rather_than_certifying`
  names `Gate::CarrierLineCircle`, and gets `MeetingUndecided` on `EdgePairPose::Swing`.

Four more were red, and were a defect: over a box a pair was found clear with readings
left open on the record, which a drive splits on. `profile::meeting::read` drops them now,
for a clear pair alone.

What a validation costs, median and worst, ms: `f64` 0.007 / 0.1 to 0.029 / 0.3,
`Interval` 0.016 / 0.2 to 0.096 / 1.5, `Sym<Interval>` 0.10 / 0.8 to 0.98 / 12.7
([its row](the-plane-instance-costs-a-profile-many-times-what-seg-does.md)).

## What changes (named in the tree, 2026-11-22)

- `crates/profile/src/validate.rs` `judge_pair` reads each pair through
  the instance (the sketch-plane constructor, the lowering unit 5
  wrote) and decides only from the answer: a meeting at the shared end
  of both adjacent spans is excused where all it took in is crossings that close a lobe within the zero
  (`profile::meeting::read`), so neither a touch beside the joint nor a folded leg
  passes. What such a meeting still leaves unsaid is
  `a-meeting-does-not-say-how-far-its-stretch-runs`; a shared run is
  `NonSimple { Overlap }`; a point meeting is `NonSimple { Crossing |
  Touch }` or `TangentialContact` by the meeting's kind; a refusal is
  the escalation at `SegmentPair`.
- `contact_at_shared_vertex` and its `ContactAtSharedVertex` gate go if
  nothing else reads them.
- Deleted from `crates/profile/src/seg.rs`: `pair_contacts`, `joint`,
  `gaps_apart`, `touches_only_near_the_shared_end`, `collinear_overlap`,
  `line_line`, `line_arc`, `arc_clear_of_carrier`,
  `segment_clear_of_circle`, `end_clear_of_circle`, `arc_clear_of_circle`,
  `arc_arc`, `carrier_pair`, `candidates`, `end_in_stretch`,
  `carrier_side`, `end_touches`, `touches`, `touches_from`, `CKind`,
  `Contact`, `PairOutcome`, `pair_contact_tests`, and the trim readers
  `line_span` and `arc_span` if `ray_crossings` (unit 7) no longer needs
  them; `seg_reach_fuzz.rs` reads the instance. The differential retires
  with them; its corpus rows stay as rows on the instance.
- `crates/profile/src/gate.rs`: the gates only those functions read go
  (`ChordSide`, `LineSpan`, `ArcSpan`, `CarrierLineCircle`,
  `CarrierCirclesChord`, `CircleEndClear`, `CircleExtremePastArc`,
  `CircleFootPastSegment`, `CircleSide`, `CollinearOverlap`,
  `ContactAtSharedVertex`, `SegmentGap`, as the lane's grep finds them);
  a gate the joint pass also reads (the `CarrierCircles*` rows through
  `joint_tangency`) stays.

## Done when

- The eight cusps of `a_cusp_on_near_concentric_carriers_refuses_its_crossing`
  (`crates/profile/tests/rejections.rs`) still refuse. The pair pass alone
  refuses them: the joint pass and the opposite-side pass accept all eight.
- `profile`'s suite, `sweep`'s and `editor-core`'s profile corpora are
  green; every moved golden or pin (`m4_pr6_eps_diff`, the `m10_*`
  interval pins, `revalue_corpus`, `sym11_exact_channel_rows`,
  `sym_9_retry_interval`, `m10_bulge_renders.txt`) is re-baselined with
  the reason in the PR.
- The five span-clear witnesses of
  `validate-reads-in-band-carriers-before-spans-in-line-line-arc-arc`
  (claimed, `parent:` this unit) validate.
- No function in `profile` decides how two segments meet (grep for the
  deleted names, and for `Circles` reads outside the joint pass and the
  fillet constructions).
- `crates/profile/README.md` and the `seg` module doc describe the pass
  as it is (the ruled text is already in C5 and the Layering row).
- The documents under "Three documents that wait on it" in
  `an-adjacent-pairs-shared-vertex-is-recomputed-as-a-root` certify at ± 1e-3 m.
- The rounded rectangles and slots typed to 0.01 mm pass the pair pass at ε = 1e-9,
  by a bulge, by three points and by the tangent arc ("Half of the rounded shapes" in
  `an-adjacent-pairs-shared-vertex-is-recomputed-as-a-root`: main refuses 25% to 86%
  of each).

## Pairs that would stop validating

**Few of the loops that a person draws, and not none.** Closed loops of three and four lines
and arcs, 2,000,000 drawn at each ε, `f64`, seed 7, every pair of the loops that validate
today read by the reader too. Pairs that it does not clear:

| | 1e-6 | 1e-9 | 1.37e-12 | which is right |
|---|---|---|---|---|
| loops that validate, and their pairs | 547k, 2.19M | 618k, 2.47M | 676k, 2.69M | |
| a crossing in the corner's stretch, the corner off its arc | 360 | 2,451 | 3,251 | `seg`; and the reader's caller, since PR 11832 takes that for the corner's own |
| a sliver whose number is in the band | 32 | 25 | 24 | the reader |
| two that share nothing, in the band | 2 | 1 | 2 | the reader |
| a sliver whose number is 10 to 20 ε | 33 | 39 | 36 | `seg` |
| a corner's crossing whose lobe is `ε/√2` to ε | 8 | 2 | 1 | `seg` |
| an arc of 80 to 1,000 km, which `f64` does not hold to ε | 0 | 1 | 177 | neither can be judged |

"Right" is by the number that DESIGN's `[topology.census]` gives: of two that share a
vertex, their largest distance over the shorter; of two that share none, their least.

- **The slivers past the band** are two lines up to 1,135 ε long at a small angle, or two
  long arcs folded at one vertex, whose far ends the third segment joins. The far end of
  the one is in the band of the other. All but one are loops of three.
- **The lobes** wait on
  [`a-corners-own-crossing-is-refused-by-the-plane-reader`](a-corners-own-crossing-is-refused-by-the-plane-reader.md).
- None of the slivers is wider than 20 ε, so they do not hold the switch up. Its PR says
  that they stop validating.

A pair within a part in a thousand of the band's edge, and a fold along one tangent whose
legs lean apart by less than they bend, were drawn as lone corners and in no loop here.
Over a box, a shallow corner whose own root is not decided near it
([`the-plane-reader-refuses-corners-and-pairs-that-seg-answers`](the-plane-reader-refuses-corners-and-pairs-that-seg-answers.md)
has the counts, and
[`a-boxed-corners-own-root-could-be-excused-by-the-depth-of-its-lobe`](a-boxed-corners-own-root-could-be-excused-by-the-depth-of-its-lobe.md)
the way to win those back).

## First check, and what to do if it fails

**How a reader's refusal becomes a profile refusal.** Every profile
escalation is minted from a `Gate` (`crate::gate`, D4 ¶1 (ii): *"one
[`Gate`] per `k_stats` name this crate decides under"*), and
`ProfileError` and `StructureRefusalKind` carry `gate: Gate`. The
instance refuses with `MeetFault` and its own `k_stats` names
(`curve_pair_pose_extreme` and the rest). Whether the profile refusal
carries a gate per reader row, one gate for "the pair's meeting" with
the reader's diagnostic as its source, or no gate, is not settled by the
ruling; it is a question in the cut's PR. Stop until it is answered.
Also check `pncad-py`'s bindings for the gate names (LIB's): a removed
variant is a Python-visible change, announced on LIB's log first.

## Leaves for later

- The ray walk: `both-planar-ray-walks-share-one-driver-beside-the-reader`.
- The ovoid's ellipse-arc segment (PROFILE's `an-ovoid-cannot-be-authored`,
  part 1) lands after this unit: its pair rows (line × ellipse,
  circle × ellipse, ellipse × ellipse) are then the instance's arms, and
  the lowering's exhaustive match takes its one new arm.
- The pair pass's pruning (PROFILE's log, 2026-11-20: 60 teeth of 8
  pieces is about 115,000 pairs per evaluation and tier) is PROFILE's row
  to file; this unit's PR says what the instance costs on it.

## Rows

Closes `validate-reads-in-band-carriers-before-spans-in-line-line-arc-arc`
(claimed). With unit 3 closes
`check-9-arm-5-is-a-second-copy-of-seg-planar-edge-pair-intersector`.
Closes PROFILE's `an-adjacent-pairs-shared-vertex-is-recomputed-as-a-root`
(the instance divides a held meeting's root out of its equation, C5)
and the curved half of `a-widened-shared-vertex-escalates-the-pair-pass`;
both were live on PR 7264. The first is merged into
`an-adjacent-pairs-shared-vertex-is-recomputed-as-a-root`, so the lane closes it there. Changes
PROFILE's `circle-pair-home-is-planar-by-name-and-hands-out-an-undecided-half-chord`
(seg's five-way classifier goes; arc_fillet's stays) and
`computed-points-read-uncharged-where-err-means-no-contact`.

## Territory

`crates/profile/*`: PROFILE. `crates/editor-core/tests/*` and
`crates/sweep/tests/*` goldens: announce on PROFILE's log. `pncad-py`:
LIB.

## Review

**Dual**, difficulty **H**: the sketch door's acceptance moves for every
profile, the refusal vocabulary changes, and the re-baselines must be
judged.

- 2026-12-23 — Banded P0: lily wall 4 (`the-lily-bud-is-an-ovoid-and-wall-4-is-deleted`) went P0 on request in chat and waits on this, and a blocker takes the band of what waits on it.
- 2026-12-24 — Moved to OVOID from PLANAR, id kept (Ev, in chat). "This program" and "PLANAR's unit" above still name the seven-unit build in `work/cpair/plan.md`. C5's quoted sentences were re-worded since: read `crates/geom-brep/README.md`, "Two curves".

Moving lines and circles onto the reader would accept slivers that `seg` refuses: 2,200
of 22,287 drawn joints whose legs stay within ε for a while and part without crossing
([`a-meeting-does-not-say-how-far-its-stretch-runs`](a-meeting-does-not-say-how-far-its-stretch-runs.md)).
