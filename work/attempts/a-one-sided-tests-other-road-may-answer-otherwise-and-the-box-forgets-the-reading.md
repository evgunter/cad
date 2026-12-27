---
id: a-one-sided-tests-other-road-may-answer-otherwise-and-the-box-forgets-the-reading
kind: issue
title: A one-sided test's other road may answer otherwise than the test, and the box forgets the reading between them
status: dispatched
opened: 2026-12-25
priority: P1
cost: M
---


## The finding

`k_stats::one_sided` (`crates/geom-core/src/k_stats.rs:3799`) reads a test
and records nothing: shown, the caller prunes or answers; not shown, it goes
a longer road, whose reading must hold "whichever way the test would have
gone". That is a duty on the caller, which the door cannot check.

`solid_contain::curved_edges::passes` (`:389`) does not meet it. It asks
whether a ray's point is clear of an edge's carrier. Shown, the answer is
Clear; not shown, the point is carried to the ray's closest approach, which
may answer Met. Both hold of the ray, and they are two answers. Over a box
whose reading lies across the band's outer edge, some members are clear at
the point and the others go on, and nothing on the record says so.

Shown by the review of PR 11018 (`attempts/review-curved-edge-sign`): a line
edge 5 ε from the ray, points 2 to 14 ε along it. The box and its middle read
Met; the members from 9.2 ε on read Clear. On main the carrier's own
escalation still refuses such a leaf at whole rays, and PR 11018 takes it off
the record. No body is shown to come out wrong.

## What is owed

- A table of every caller of `one_sided` and `prove_one_sided`: can the
  longer road answer otherwise than the test, or refuse where it answers?
- For each that can: boxes whose ends sit where the test turns, against their
  members, a member that refuses counted.
- A door that makes the caller say which of the two it is, if that is small.

**On main too, at one ray against one edge** (2026-12-25, main at 3ce352c898):
an edge met within ε, whose box and middle leave the same verdicts, holds
members that read Clear and leave none. The line x = 1 along y, the ray square
to it and 0.7 ε off, its point 9 ± 1.3 ε along: at 10.3 ε the member is
clear. No solid's side is shown to differ, and whole rays of that kind are
being drawn.

`passes` itself is mended in PR 11018, on the door that this row asks for.

Done when each caller is shown sound, or keeps a reading that straddles.

## The audit (2026-12-25, main at `cb0be2e609`)

**What makes a longer road unsafe.** A box shows what every member shows, so
wherever the box shows the test the two agree. Where the test straddles, some
members take the short way and the box takes the long one, and the box forgets
that. That is safe unless

- **(a) the shown test has an answer of its own**, which the long road may
  contradict; or
- **(b) the shown test makes the search stop without an answer**, where the
  long road goes on and finds one. Then a member refuses inside a box that
  answers.

A test that prunes a part which the long road would find empty too is neither.

| Site | Shown | The other road | |
|---|---|---|---|
| `topo` `curved_edges.rs:389` `passes` | the edge is clear | the ray's closest approach: may be met | **(a)**, PR 11018's |
| `geom-brep` `curve_pair/pose.rs` `is_whole` at `Beside::Ends`, through `first_road` | the two segments are one curve | a crossing, or no pose: `shared` is `None` | **(a), drawn** |
| `geom` `on_carrier.rs:1777` `walk_kept`, a piece's reach | the walk stops, near | the piece is halved, and may clear | **(b), drawn** |
| `geom-brep` `curve_pair/plane.rs` `span`, `EndOff`, through `first_road` | the reading is refused | the span stands | **(b)**, by reading; its doc says that the box's width is in every later reading |
| `on_carrier.rs:1768` `walk_kept`, a piece clear | the piece is dropped | its halves cover it | sound; a stop rests on it |
| `on_carrier.rs:1750` the walk's speed | the walk runs | refused, and it rests | sound |
| `on_carrier.rs:1455` `one_way` | a restarted foot answers | the kept piece refuses | sound: the box refuses more |
| `curve_pair/span.rs:1231` `Near` | inside | the distance is decided, and a straddle escalates; or the walk, whose bound cannot clear a point shown near | sound, but for what it takes from `walk_kept` |
| `curve_face.rs:562` window gaps | the window is past | an undecided gap goes on the record | sound |
| `curve_face/pose.rs:661` the ball cull | apart | the arm's rungs; put back on the record unless a point meets (`Cull::settle`) | sound, and the pattern to copy |
| `curve_face/end_root.rs:472, 492, 506` | a window is proved, its far end clear | a nearer window, proved as well; a refusal rests on what was wanting | sound: each window is a proof, and `whole` is decided |
| `curve_face/line_patch.rs:382, 383, 701, 738, 879, 939` | a region is clear, one-to-one, or narrow enough | it is cut; a refusal rests on it | sound for the regions; one stop by (b) is not shown away: a crossing in a region that overlaps an earlier claim is refused where the overlap is not shown empty. Of 16,652 members of 4,163 boxes that answer, none was refused and none reached that overlap (`a_boxs_crossings_are_every_members`) |
| `curve_face/spline_face.rs:620, 703, 890, 1118` | a box is clear, or an end's | it is proved, cut, or refused with what it lacked | sound |
| `edge_wedge.rs:1243` | which of two refusals is said | the other | sound: refused either way |
| `half_angle.rs:1256` | a refused piece keeps a side | none is stated | sound; what was wanting is held |
| `spline_implicit/faces/patch.rs:124` | a side bounds the face | declined, and it rests | no box: it runs at `f64` alone |
| `topo` `ray_walk.rs:499` | two crossings in order | summed | sound where crossings alternate, as a closed boundary's do; a ray set aside rests on the orders |
| `solid_contain.rs:3376, 3386` | past an end, off the far bound | marked, and both rest | sound |
| `spline_region.rs:452` | a cell is past the ball | placed, quartered, or refused, and it rests | sound |
| `k_stats::proved` in `kind.rs:174` | the two run alike | `Root::Unread`, a typed refusal | sound; it leaves no cue to split |
| `k_stats::proved` in `curve_pair/walk.rs:268` | a tighter bound on the bend | the other bound | sound: both bound it |
| `k_stats::proved` in `ssi/pair.rs:765` | a narrow cell holds the row | a narrower one, or a refusal | no box: it runs at `f64` alone |

At PR 10525's head `294579bf0e`, by reading: `edge_gap.rs:227` (behind the
start), `ray_walk.rs:554` and `:576` and `solid_contain.rs:2982` are sound by
the same arguments. A place not shown past the cluster is read, which can only
set the ray aside. That reading is not among what the ray then rests on.

`region.rs`'s `decided_clear`, with `Places::passes` and `one_side_along`, drops
an undecided reading in the same way, and reads as sound: past an edge not
shown clear its crossing is read, and past a path not shown to pass a placed
point another path is, and each states the same side. A face that no path
answers refuses without them, so with no cue to split.

**`first_road`** (`curve_pair/pose.rs`) is a one-sided door of its own: it keeps
a yes, and drops an undecided reading whole. Of its other callers `held_off`,
`spans_apart`, `past`, `one_stretch`, `an_end_answers`, `way_out` and
`one_curve` prune or prove, and read as sound. **Not settled by reading**:
`in_zero`, `found_run` and `owed`'s `across`, where a yes offers no second root
and a no offers one, which has to come to the meeting already found.

### Drawn, `Interval` against `f64`, ε 1e-9 (branch `attempts/one-sided-audit-draws`, `02c77efe98`)

| Site | Boxes that answer | A member answers otherwise | A member refuses | Of those, matching their middle's record |
|---|---|---|---|---|
| `is_whole`, 12,000 pairs at `meet` | 2,169 | 168 | 0 | **33** |
| `walk_kept`, 20,000 points at `clear_of` | 4,926 | 0 | 460 | **98** |

- **`is_whole`**: two segments end to end, leaning by about ε. The box and its
  middle say `shared: None`, a member `Some(Same)`; the meeting at the end is
  the same. `curve_face.rs:765` hands it on as `WithEdge::one_curve`, which
  `topo/src/boolean/overlap.rs:816, 824, 841` reads. **Followed: no body was found to differ**, and `first_road` has its own
  row, `a-second-one-sided-door-in-the-pair-poses-drops-the-reading-that-tells-one-line-from-two`.
- **`walk_kept`**: the point is 10 to 11 ε off, and is clear. No answer is wrong:
  the member that refuses has the weaker reading, and could halve as the box does.
  PR 10499's review rows draw this walk too, and pass over it: their spans do
  not move, so no piece's reach straddles ε. Its `line_patch` row does not count
  a member that refuses.

## The door, built (PR 11234)

`OneSided` is asked by one of two methods (`crates/geom-core/src/k_stats.rs`):
`prunes(by)`, where the longer road finds the same and a straddle leaves
nothing, and `answers(by)`, where the shown test is an answer or a stop of its
own and a reading that some member of the box could show goes on the record.
`answers_among` is the same for a search that asks it at every piece.

**The question a pruning site answers** is whether a *member* may take the other
road and end otherwise or refuse. The table above argued at several sites that
the box's own answer is right, which is another question, and the review found
two of its lines wrong for it:

- **`end_root`'s windows.** A box not shown the whole run halves, and answers of
  what is left over a member that is shown the run, and refuses on what is left
  past it. The windows' tests are left open where that rest is not decided.
- **`walk_kept`'s reach**, where a margin's input was itself chosen by a
  reading. A box whose span ends about a knot read the fast span's speed, and
  its members short of the knot the slow one's. The speed over a run now holds
  what every member reads (`geom::SpeedsBySpan::over`). `offset_derive`'s
  `nearer` ran the walk aside and dropped what it left.

No proof is given at three sites, which rest on draws: `line_patch`'s cuts,
`edge_gap::start`'s near end, and an edge not shown inside its end
(`solid_contain::Waiting`).

## Left

- `curved_edges::passes`: its closed-form arm asks `answers`. Its walk's arm drops
  what the walk leaves, and PR 11018 replaces both.
- `is_whole` in the line-line arm, which PR 10980 mends, with `beside`.
- `first_road` and its other ten callers, `EndOff` among them: the next PR, and
  `a-second-one-sided-door-in-the-pair-poses-drops-the-reading-that-tells-one-line-from-two`.
- `a-parted-reading-inside-a-ladders-rung-is-drawn-by-no-row`.
