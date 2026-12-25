# Review of PR 10976, FULL (correctness and style)

Read at `493b7fff2`, and the live head `84056a79` by its diff: one kernel line
(`verify_distinct` refuses on `Unread`) and tests. The builds below are of
`493b7fff2`. The PR's gate has not run on either commit.

**APPROVE-WITH-FIXES.** No wrong body in 4,892 results. The fixes are MINOR 1 (file
or mend a gap that nothing records), 2 (close or state a premise that no longer
holds) and the PR body's text (4).

## What the oracle is

`crates/sweep/examples/review_10976.rs` and `review_10976_b.rs`. It shares
nothing with the shear twin: a body is a predicate (a prism over arcs,
half-spaces); the shared volume is an integral of exact slice areas; membership
is the winding number of the result's mesh about random points; areas hold
|d(A u B)| + |d(A n B)| = |dA| + |dB|. The twin is asked only whether *it*
builds where the leaned body refuses. Replay: `POSE=<id> TWIN=1 review_10976
<mode> 1 60`.

The oracle had four faults of its own, each found by random points siding with
the kernel, and mended before the counts below: hole loops not turned, a panel
closed on five zero samples, a side through a profile vertex, a ray through one.
It stays undefined for a tool face that lies on a flat side of the profile;
three such poses are left out, each read by hand, the kernel right.

| | poses | results held | random points |
|---|---|---|---|
| lean 5 to 80 degrees, 1e-9 | 412 | 1,355 | 2.6 M |
| lean 80 to 87.2 degrees (to 20 : 1), 1e-9 | 218 | 705 | 1.0 M |
| lean 5 to 80, 1e-6 | 74 | 244 | 0.5 M |
| lean 5 to 80, 1.37e-12 | 139 | 421 | 0.8 M |
| upright, touching, 1e-6 and 1e-9 | 125 | 334 | 0.7 M |
| tools with round or leaned walls (all three eps), and chains of up to four Booleans | 867 | 1,497 | 2.4 M |
| `Interval`, 1e-9 and 1e-6, against the closed form | 93 | 336 | |

Tools of 14 kinds: boxes at any attitude, small ones on the wall, an edge on a
ruling, a face touching (exact, inside eps, 30 eps, 0.05 off, from outside and in),
a face through a ruling or a seam, a face or an edge through a vertex, a corner on
the wall, a tetrahedron, flush with a cap, in a hole, along the lean, a half-space.
Eleven profiles, bores and drawn-in arcs among them.

## MAJOR

None. No wrong body, side or "clear" was found.

## MINOR

**1. A profile whose two arcs are of two circles and meet at a corner refuses
most unions and cuts, where the round twin builds, and nothing says so.**
sure. `EdgeInFace { gap: CarrierUnread }`, from `slit::conic_or_line_on`
(`crates/topo/src/boolean/slit.rs`, the last arm), reached by `slit::holding`:
the cap's arc of one wall ends on the other wall, both its faces go into that
wall's material, and a conic against an elliptic cylinder has no pose.
With a leaned lens (`(0.8, 0) (-0.8, 0)`, bulges 0.4 and 0.6) 54 of 179 results
refuse so, with a lune 35 of 206, the twin building each; at every eps. With the PR's
own 22 tools at its own lean, 4 of 176: "the lens, flush with a cap, the union", "...
along the wall, through its seams, the union", and tool less post round either.
`review_a_leaned_lens_combines_as_its_twin`, added to the lane's file, is red on them.
The refusal is typed. But the title and the row's *Closed* say that a body of
plane faces combines with a leaned body, "What still refuses" does not list it,
the arm table calls the conic's `CarrierUnread` settled, and no row in `work/`
holds it. Either read the conic on the wall's shrunk image (an "off" decided
there is one on the wall), or file the row and say it in the PR.

**2. `foot`'s distance on an elliptic wall is no distance past the reach, and
the one walk that takes it for a floor is `carrier_touch::Walk`.** sure of the
arithmetic, and that no pose I ran reaches it.
`elliptic_wall::nearest` answers at `f64` the distance to whichever wall point
four moves end at. Inside, past the sharpest radius, that overstates by up to
the ratio of the axes (20 : 1 at (0.27, 0): 19.73 for 1.00), and outside, far
off, by any amount (16 % of points within five long axes, at 20 : 1).
`Walk::walk` settles a piece as clear where `|dist| - l` is past the band, "since
the distance is 1-Lipschitz" (`carrier_touch.rs`, module docs and
`piece_range`). `off_face` over a window that runs through the wall would answer
"off the face" of a line that crosses it twice.
`crates/sweep/examples/review_10976_foot.rs` shows it with the walk's own
arithmetic: at 5.76 : 1 and at 20 : 1 a piece that crosses the wall twice reads
CLEAR.
Every window that reaches it today is a graze's or an axis-parallel line's, a few
K eps from the wall, so nothing wrong comes out: of about 7,500 calls of `foot`
in the campaign that overstated, none was from there. They came from `departure`,
`end_reading` and `walk_pieces`, which take the sign, or "off", from it, and
both hold. The PR body says that "`distance` stays `None`, since its readers go
past the reach"; so do `foot`'s. `elliptic_distance_floor` is at hand for the
lower end.

**3. "To rounding for a point within the wall's reach" (`nearest`'s docs) holds
to about 0.8 of the reach.** sure. Worst error over the reach by depth, at
20 : 1: 2e-10 at 0.8, 1e-5 at 0.9, 5e-3 at 0.95, more than the reach itself at
0.98. `face_outward_normal_at_foot` admits a point down to the reach less the
band. The row stops at half the reach, so it holds the sentence nowhere near
its end.

**4. Two of the three arms said to have no row are not what the PR says.**
- `sectors::departure_code`'s normal: "reached where an edge leaves its vertex
  tangent to the wall, and that pose refuses earlier". It is reached at every
  pierce vertex on the wall (`vtxfac::read_vertex_on_face`), about 3,400 times
  in 45 s of ordinary poses. sure. And a fault
  there shows: with the normal turned round, 190 of 211 bodies become refusals and
  `a_leaned_post_...`, `a_leaned_obround_...`, `a_post_leaned_far_...`,
  `a_block_beside_...` and `a_posts_meets_...` go red. Only `None` in its place is
  quiet, since the first-order reading then answers. So the arm is held, and the
  body should say so.
- `reduce::curved_face_arm`'s `line_touch_inside`: the argument (a convex
  residual) is right. No pose reached it in my runs either.
- `join::one_site_segments`: right as said. A closed edge of the post pierces
  a face of the tool, and those are planes.

**5. The lever at a pierce is held by no Boolean row on its unsafe side.** sure.
`bend_radius_about` ten thousand times too long leaves all 19 rows green; the
fault that the PR names is a lever too *short*. Its unit row holds the bound,
and my own port agrees with it (3,000 sections to 40 : 1, none under). In 624
  results of the probe the long lever let 14 refusals through, and each body was
  right, so this is a missing row and no wrong answer.

## NOTE

- **Slender walls at general attitudes refuse where the round twin builds**,
  outside the filed rows and at 1e-9, where the PR's table has none: 12 of
  218 poses at 80 to 87 degrees, some named as the kernel's fault. Replay
  (`slender`): 101000016 `ClassificationInvariant` "a pierce's runs read as
  crossing chords", 101000041 `UnpairedLooseEnds`, 102000041
  `SectionLoopMixed`, 101000001 `PierceCurvature`. The table is true of its own
  22 tools.
- `tangent_locus` answering `Unread`: five callers. `tangent_pair_at_rest`
  `NotCertifiable`; `tangent_lump` `CurvedBooleanUnsupported`; the germ in
  `insert.rs` `ClassificationInvariant`, which would blame the kernel, and is not
  reached; `step-import`'s `tangent` refuses, naming it; `verify_distinct` took it
  for "not glued" at `493b7fff2` and refuses at the live head. Right now.
- `tangent_relative_side`: a run whose sagitta shows at one end was
  `ClassificationInvariant` (aborts a ladder) and is `TangencyUnsupported` (a
  limit, which a ladder keeps and may answer past). The arm fired in none of 125
  touching poses of round bodies, and with the old answer switched back in all 19
  rows are green. No round body is lost or changed.
- The ring lane: every zero on the image says nothing, or is read along the axis,
  which the map does not scale. At `493b7fff2` the image at the longer semi-axis
  turns no Boolean row red; the live head's `oval_wall_rows` holds that mutant.
- `plane_misses` refuses a leaned wall `Unsupported` before any crossing of a
  draft's trace is read. Typed, and right.
- Quiet sites that the PR's list leaves out, each right:
  `sectors::same_construction` (`false`: asks for two pairs verified one carrier,
  and an elliptic face has none), `mod.rs`'s `tangency_certifies_side` (`false`: a
  tangency along a line does not ask it), `reduce::one_approach_a_meeting`
  (`false` for a conic: every stretch then has to be off the face).
- Eight results in 3,059, upright ones among them, had a random point or a few
  between the mesh and the wall, 3 to 15 chords off, on slivers. The volume was
  right in each, and `point_in_solid` right or undecided. `mesh`'s, and not this
  PR's. unsure.

## Faults, on the lane's 19 rows

| fault | rows red |
|---|---|
| `carrier_pair::verdict` blind to the pair | `a_tool_with_an_edge_on_the_wall_...` |
| `slit::bend_across` turned round | `a_block_beside_...`, `a_block_that_touches_an_oval_wall_...` |
| `FaceSector::chord`'s point on the wrong side | the same two |
| the roster opened to every kind | `a_bored_slab_...` |
| `nearest`'s distance with its sign turned | 16 of 19 |
| the ring image at the longer semi-axis | none (the live head has a row) |
| `bend_radius_about` 10,000 times over | none |
| `face_outward_normal_at_foot` with no reach read | none (its unit row holds it) |
| `departure_code`'s normal turned round | five of the five run |
| `departure_code` answering `None` | none: the first-order reading answers |
| `one_site_segments`, `line_touch_inside` closed | none |
| `tangent_relative_side` as it was | none |

## Style

Q1, Q2, Q3, Q4, Q5, Q6 and Q8 were exercised over the diff; Q7 lightly.

- **Matters most. Q4: `carrier_touch`'s module docs** still say "the distance is
  1-Lipschitz" and that a carrier with "no closed-form distance and foot"
  localizes nothing. An elliptic cylinder has neither, and is localized. See
  MINOR 2. sure.
- **`boolean_arm_exists(kind, other)` is a question about a pair whose answer
  depends on the order**: (EllipticCylinder, Cylinder) is no, (Cylinder,
  EllipticCylinder) is yes. `glue::ruled` has to ask it both ways, and its own
  docs spend three lines on it. The next caller that asks once gets a yes for a
  pair with no arm. sure.
- **"Asked of a kind the ladder lacks" is now spelled three ways**:
  `verdict::plane_and_elliptic`, `mod.rs`'s `read_elsewhere`, and the inventory's
  own omission. Each is right; the next kind will need all three. likely.
- Q4: `mod.rs`'s comment on the one-sided cover lists the witness lane's kinds as
  "plane x cylinder along a ruling and parallel cylinders". Plane x elliptic is
  one now. sure.
- `link.rs` says that the arc "turns less than a radian" and `link/README.md`
  "half a radian at most". With the speed growing by an eighth it is 9/16. sure.
- `FaceSector::chord` has `match face.surface { EllipticCylinder .. }` three times
  for one difference (its normal, its radius, its far point). likely.
- Q6: the battery of 616 that the PR's first table counts is not committed, so
  the table is a measurement that nothing takes again. The body says so. likely.
- The new row `a_post_leaned_far_...` asks only `is_err()` of the pose left out,
  so any refusal passes, a kernel-fault one too. sure.

## Not run

The existing suites, the demos, Python, the viewer, `Dual` and `Sym`; the live
head's own new rows; the whole base for round bodies (the lane's bit-for-bit
claim is taken on its word, but for the one shared arm above).

## To run it

`cargo build --release -p sweep --example review_10976 --example review_10976_b
--example review_10976_foot`. `review-faults.patch` holds the faults, each behind
`RF=<name>` (`verdict`, `ringlong`, `bendsign`, `chordback`, `roster`, `lever`,
`footsign`, `noreach`, `siteseg`, `depcode`, `depflip`, `touchin`, `oldtangent`),
and `AUDIT=1` prints every distance of `foot` that overstates, with its caller.

## Addendum: the live head's body, `84056a79`

Read after the verdict, which stands.

- **MINOR 6. "No body of ours can hold an edge between a round and an elliptic
  wall" is false**, in the PR body and in the docs of
  `a_box_across_a_leaned_post_and_the_round_base_under_it_holds_its_volumes`
  (`crates/step-import/tests/an_elliptic_wall_is_read_where_a_round_one_is.rs`).
  sure. The tree builds one: `an_oval_builds_where_its_two_radii_take_two_forms`
  (`crates/sweep/tests/a_leaning_arcs_wall_across_the_choice_of_form.rs`), four
  tangent arcs of radii 2 and 0.5 at a lean of about half of eps, whose walls are
  round and elliptic by turns. So no test takes such a body through a Boolean.
  `crates/sweep/examples/review_10976_mixed.rs` does, 7 boxes in 4 operations at
  three eps: what builds (a level slab, a half, over a joint, through a joint,
  flush with a cap) holds the addition laws, and the rest refuses typed
  (`Escalated`, `InteriorLoopGuard`). No wrong body. With the lean at a tenth of
  eps, all walls round, all 7 build. That check has no closed form and no
  membership, so it is weaker than the campaign's.
- **MINOR 1 is worse near upright**: a lens of radii 0.05 and 1 leaned by 2 eps,
  one wall round and one elliptic, refuses all 7 boxes, and at 0.2 eps, both round,
  builds all 7.
- The callers of `Unread`: the lane's table is right, line by line.
- The ring lane's image: its section agrees with my own reading, `SameCircle` and
  `LeadPoint` included, which hand on to a reading that has to decide.
- `plane_misses`: right as said.
- `a_box_across_a_leaned_post_and_the_round_base...` puts round and elliptic walls
  in one body apart from each other, which is what it can show. Read, not run.

# Delta review, `84056a79b..8c2cbf04b`

**APPROVE.** No MAJOR and no MINOR. No wrong body, side, or "clear" was found, and
the review's items 1 to 8 are answered.

**A correction of mine.** The first report said of `foot`'s readers that take the
sign that "both hold". It was wrong: my port tested the sign inside the wall
alone, and far outside a slender one it could be the wrong one. The lane found it.

## 1. `Nearest { least, most, foot, normal }`

`crates/geom-brep/examples/review_10976_delta.rs foot`, against the nearest point
as the root of its own equation, itself held to a sampling of 100,000 points.
1.5 M points: aspects 1.01 to 100, either axis the longer, semi-axes 1e-6 to 1e5,
frames turned and moved; within half the reach, on the wall, at the evolute, near
and on the axis, on the long axis, outside to 1,000 long axes. **None** on the wrong
side, none with `least` over the distance or `most` under it, none with `most` under
|q - foot|, and within half the reach the lengths and the normal exact to rounding.

Readers, one by one: `end_reading`, `ends_then`, `off`, `between`, `departure` take
`least`, for a side or for "off". `walk_pieces` takes `least` for off and `most`,
through `piece_range(..).1`, for on. `Walk` takes `|least| - l` for clear. The balls
(`off_face`, `run_clear_of_boundary`) and `piece_curl` take `most`.
`face_outward_normal_at_foot` refuses past `found_within`. Right, each.

`end_at` reads "on" where `least` is in the zero band, which is a floor taken for the
distance. It is sound: past the depth found the floor was never inside eps, on walls
down to a radius of 10 eps at the sharp end (2 M points, sampled outside the wall alone).

NOTE: on the axis exactly, `foot` and `normal` are poison at `f64` (`least` and
`most` are right). Its docs say so.

## 2. `rides`, and 3. the miss

`... conic`: 11,800 conics at the three eps: the wall's own sections moved, swollen
and tilted by 0 to 1,000 eps, circles and ellipses at a clearance of 0.2 eps to
1,000 eps, coaxial, across, in planes along the axis; whole turns and arcs down to a
thousandth. No false "on", "off" or `Apart`. The nearest that is read apart stands
1.003 K eps off, so the floor is in metres and is tight. Of those past 1.5 K eps
none is refused. `... interval`: 700 circles, each a box of centres up to a
centimetre wide, 14 members sampled of each: 572 apart, right of every member.

NOTE: about a quarter of the conics that do lie within eps of the wall refuse with a
`KernelLimit` of the within-band reader, and become `CarrierUnread`. Typed.

Booleans (`review_10976_b round`): discs beside, on their side and inside, holed
plates round and beside, round bases under, on top and through, about discs, lenses,
obrounds and rings leaned 5 to 85 degrees, the rim's clearance from 0.6 through
30, 3 and 0.3 eps and 0 to 0.1 across.

| eps | poses | results held, all right |
|---|---|---|
| 1e-9 | 501 | 370 |
| 1e-6 | 532 | 359 |
| 1.37e-12 | 505 | 381 |
| 1e-9, and at `Interval` beside it | 152 | 114, and 88 boxed, each holding the `f64` volume |

Membership, the addition laws, and an empty meet held to 20,000 random points.

**The gate hides the lane.** It refuses three results in four; of rims 5 cm clear
and more, 532 results build and 900 refuse (the filed P1 row, which says so). So I
opened it (`RF=gate`): 365 poses, the rims that touch and cross among them, went on
to the lane and the guard. Still no wrong body. `CurvedPierceUnsupported`,
`FallbackExtentUnsupported` and the guard refuse. The lane does not lean on the gate.

## 4. The first campaign again, with the two lengths in place

At 1e-9: slender, two seeds, 116 poses, 408 results; the lens 100 poses, 379; the
lune 80 poses, 302. All right. Refused where the round twin builds: the lens none (54
of 179 before), slender one pose (101000001, filed), the lune two, both a touch.

## 5. Faults (`review-faults-delta.patch`)

| fault | red |
|---|---|
| the floor `G` itself, not in metres (`gfloor`) | two rows of `conic_elliptic_rows`; no Boolean row |
| a piece clear by its middle alone (`midclear`) | three of three there; no Boolean row, but refusals as the kernel's fault in the probe |
| `rides` never on (`ridesoff`) | `a_conic_on_the_wall_lies_on_it` |
| "on" answered as off in `slit` (`rideoff`) | no Boolean row, and no result of 416 moved to a wrong one |
| the side along the found normal (`oldside`) | `a_turned_block_...`, `past_the_reach_...`, `a_piece_across_...` |
| the greater length for the lesser (`leastmost`) | `past_the_reach_...`, `a_piece_across_...`; no Boolean row |
| the roster opened (`gate`) | `a_bored_slab_...` |

NOTE: with the gate opened, `leastmost` turns 12 results into `UnpairedLooseEnds`.
So the pass over a wide window past the reach, latent before, is live behind the
gate. When the gate's P1 row is done, that arm wants a Boolean row.

## 6. The union that the rest gate refuses

`POSE=2000042 review_10976 slender 2 60`. With `wall_comes_back` answering
`ComesBack::No` (`RF=backgate`) and nothing else changed, the union comes out: its
volume right to 5e-14, the area law kept, every random point right, and every other
finding of the gate absent. The body is right, and it is that one reading alone.

## Style

- `held`, in the twins' file, now lets `BoundaryCrossesItselfUndecided` by for every
  row, where only a corner of two walls needs it. The rows that have no such corner
  hold less than they did. likely.
- `found_within`'s docs give numbers (1e-10 at 0.8, a hundredth at 0.95) that no row
  takes again. They agree with mine. unsure that it matters.
- `boolean_arm_exists` and `wants_an_arm`: the order trap is gone. sure.

## Not run

The existing suites, `topo`'s unit rows (`rideoff` is `a_line_and_a_conic_...`'s to
hold), demos, Python, the viewer, `Dual` and `Sym`, the base. The PR's gate has not
run on this head: it is a draft.

---

# Second delta review, `8c2cbf04b..4287c8db0`: the at-rest gate's gap proof

**Verdict: REQUEST-CHANGES.** One MAJOR: a silent wrong body.

## Findings

**MAJOR 1. Two walls that plainly cross are read "apart", and all four Booleans answer
wrong.** `crates/topo/src/census/elliptic_gap.rs`, `Wall::section` and `in_slabs`' `reach`.
Where the partner's axis lies in the slabs' planes, `along = m·axis` is 0 on paper and
about 1e-17 after a rigid motion. `is_finite_length` lets it by, the section is about 1e16
long, and `Rim::support` subtracts numbers of that size: its rounding is of order 1, where
an upper bound is wanted. `reach` takes the lesser of it and the cover's sound support, so
`misses` finds a gap. An exact 0 gives an infinity and falls back to the cover, so a pose on
the world's axes is safe.

- Solids (`review_10976_b hunt 31 60`, `32 60`): a level rod let 0.005 to 0.08 into a leaned
  post where the wall's normal is at 45 or 22.5 degrees to the section's axes, turned at
  random: 292 of about 10,400 let in. No edge meets the other body, so nothing later
  refuses: the meet is empty, the union's volume is the plain sum, the mesh's winding number
  is 2 where the two overlap.
- The proof alone (`BODY=half`, `BODY=whole`): 391 of 17,513 pairs parted.
- Contacts at 0 or 90 degrees: none in about 64,000 solid poses, for `misses` samples the
  middles of its pieces. One thin wheel passed the gate, and the edge reader refused it.
- Row, red here: `review_a_rod_let_into_a_leaned_post_is_never_clear` in
  `a_round_wall_clear_of_a_leaned_one_combines.rs`; a touch alone is let in at 12 turns of 60.
- A fix tried (`RF=fix`): no section where its centre or a half is longer than 100 times the
  cover's farthest point from the slabs' origin. The row passes, none of 4,784 plainly crossing
  pairs is parted, the lane's four fuzz rows pass, and clear poses build as often as before.

**MINOR 2. The fuzz cannot meet MAJOR 1.** `elliptic_gap_fuzz.rs`, `Face`: every rim is level
on the world's z, every lean is under 60 degrees, no pose is turned, and both faces propose
the same line, so the second pass of `in_slabs` never reads anything new. sure.

**MINOR 3. The stated debt is wrong in one of its three.** `leastmost` and `gfloor` change
nothing behind the gate (110 poses of `round`, 350 of `turned`, the same tallies). `midclear`
now does: an obround of half-length 1.5 and end radius 0.5 leaned by (-2.498723618257258,
2.086874206735246, 1.6195980981713953) with a disc about (-0.9903753600546263,
0.8271378149959698) of radius 0.2226970593179508, from 0.3320457477264984 to
0.9518177719524047 up: all four build, and with the fault all four refuse with
`ClassificationInvariant`. That row can be written now. sure.

**NOTE 4.** `Wall::section` is a second spelling of the section that
`geom_brep::elliptic_wall::plane_elliptic_section` holds, without the decision that the
other makes first: whether the plane runs along the wall. That is MAJOR 1's gap (Q1). sure.

**NOTE 5.** If the ball's arm in `sphere_extent_scan` is let by without its question
(`scanyes`), no row goes red, for the gate refuses first. The question does work: with the
gate open too, 105 poses give 37 wrong bodies. sure.

**NOTE 6.** Where the two faces' rims are parallel, `apart_from_a_wall` cuts the same slabs
twice, so a pair not cleared costs double. `far` is read again in every slab and does not
depend on it. likely.

## 1. The proof, derived before theirs was read

Outside: one direction in which the region starts past the wall's reach parts two convex
hulls. Inside: over a wedge from n0 to n1 the region's support is at most the same
combination of its two end supports, and the wall's at least that of any one of its own
points; so one wall point that beats the region at both ends holds the wedge. This needs the
wedges to close the turn and the same point at both ends. Slabs: a point of both faces is in
one slab, and a ruling's stretch in a slab runs between the two sections. Theirs is this
proof, and it is right over the reals. What it lacks is a bound on the rounding of a section.

`review_10976_gap` places two faces (whole or part turns, leans from 0 to within 0.001 of
flat, near-round to 20 to 1, sizes 1e-6 to 1e6) so that they share a point, within 15 eps,
at rims, seams and slab ends. With the fix: 8,405 pairs at `f64` and 631 at `Interval`, one
parted. Part-turn walls alone, an obround's end among them: 10,110 pairs, none. The one is of
size 1e6. There, 26,490 pairs more: 32 parted; the twelve of them that I looked at (and by
the counts the rest) are leaned to within 0.1 radians of flat, most to 0.002, so their frame
stands 5e8 to 4e9 off, and `f64` places the shared point no nearer than about 1e-7, past the
pads. I take that for my probe's limit and not the proof's: with leans under 1 radian, 7,762
of these pairs, none.

## 2. Booleans against the exact oracle

| head | poses | results held | wrong |
|---|---|---|---|
| as it is: ball, cone, ring, rods, half of them turned | 2,928 | 1,489 | 0 |
| as it is: `hunt` | about 10,400 | 292 let in | all of them |
| with the fix: `round` at 1e-9, 1e-6, 1.37e-12 | 939 | 1,596 | 0 |
| with the fix: `round`, `Interval` beside it | 77 | 118, and 120 boxed | 0 |
| with the fix: `turned` at 1e-9, 1e-6 | 1,358 | 804 | 0 |

Of the results with a rim 5 cm clear or more, 784 of 920 build: 85 %, where the lane says 86.

## 3. The other kinds

The cone and the torus go through the same proof at the gate and again in `walk_pairs`. With
the gate open, 301 cone poses and 417 ring poses give no wrong body: later readers refuse.

## 4. Faults (`review-faults-gap.patch`)

| fault | the lane's unit rows | its Boolean rows |
|---|---|---|
| the first, or the last, quarter unread (`qturn`, `qlast`) | red | green |
| pads left out (`nopads`) | `a_touch_is_left_...` | green |
| a piece by its middle, or by one end (`midonly`, `oneover`) | red | green |
| the wall's reach as its shorter semi-axis (`minreach`) | red | green |
| the run cut 2 % short, one section for two, half the slabs unread, the deepest slab let by (`shortrun`, `oneend`, `dropslab`, `deepok`) | red | green |
| no proof at all (`noproof`) | not run | all three red |
| the ball's arm always refusing (`scanno`) | not run | the ball's row |
| the ball's arm always passing (`scanyes`) | not run | green (NOTE 5) |

## 5. Cost, at opt-level 1

Cleared 0.1 ms, not cleared 8 ms at `f64`; 0.5 ms and 110 ms at `Interval`. The ratio is
the lane's. I did not take its dev numbers or the plates of 36 bores again.

## 6. Main's own proof on two round walls

`faces_parted` on an upright post and a rod that touches it or is let into it, across, along
or aslant, turned by random motions: 309,900 poses at 1e-9 and 1.37e-12, none parted. The
divisions there: `nearest_offset` and `segment_nearest` clamp theirs to the segment, and
`face_nearest`'s far pierce point only says that the least is on the boundary, which holds.

## Style

Exercised: Q1 (NOTE 4; the loop over pieces of the turn is written out twice, in `holds` and
`misses`, likely; the two pads are also spelt in `depth_gap::gap`, likely), Q2, Q3 (MINOR 2),
Q4 (nothing). `reach` names a method, a closure in `in_slabs` and one in
`apart_from_a_wall`, three different things. unsure.

## Not run

The existing suites, `topo`'s own test binary (its four fuzz rows ran in a copy, through a
door that the patch adds), the lane's faults of the slabs, inside or outside alone and of the
turn's cap at 64, `Dual` and `Sym`, `08d4dfeb3` (tracker text only).

---

# Third delta review, `4287c8db0..e88035f08`: the mend and the leaned slot

**Verdict: APPROVE.** MAJOR 1 is closed. No wrong body and no wrong "apart" was found.

## Findings

**MINOR 1. No row pins the factor of the section's decision.** `elliptic_gap.rs`,
`Wall::section`: with `2.0` as `2e9` (`RF=factorbig`) every row of `elliptic_gap_fuzz` and
of `a_round_wall_clear_of_a_leaned_one_combines` stays green at eps 1e-9, and
`a_level_rod_...` does at 1.37e-12 too. The fault is a real one there: `RF=factorbig LAY=8
SCALE=1 MILD=1 CAD_TOLERANCE_EPS=1.37e-12 review_10976_gap 542 9999999` parts 4 of 4,233
pairs that share a point, all with the partner's axis 1e-10 to 1e-6 off the slabs' planes.
The rows have the axis in the planes to a rounding, or far off them. Owed: a rod tilted by
1e-10 to 1e-6, run at the tight eps. sure.

**NOTE 2.** A pair not cleared costs 4 to 14 ms at `f64` by the family, and part turns 163 ms
at `Interval`, at opt-level 1 (8 and 110 before): each chord bound reads the support nine
times. sure.

## The five questions

1. **The decision** is a margin in metres: two lengths, each times a cosine or a sine, held
   against the band, which scales with eps. It keeps `|m.axis|` over about the radius over
   twice the run, so a long thin wall still multiplies: 1e5 for 1 km by 1 cm. That does no
   harm, by form: what is multiplied runs along the wall's own axis, two neighbouring slabs
   read the very same section where they meet, and the outer ends are pushed out by the pads,
   multiplied by the same factor. Run, all inside the 1 km box, 69,755 pairs that share a
   point, none parted: sizes 1e-6 to 100, axes 1e-12 to 0.1 off the planes, partners up to
   30,000 radii long, partners placed just past the decision, eps 1e-9 and 1.37e-12.
2. **The chord.** Derived again: past the plane, `x.n <= h(n + km) - k.at` for every `k >= 0`;
   the bound at the two ends of a wedge covers the wedge, since each is no less than the cut
   region's true support. Any unit `m` square to the axis is sound, for `at` is read off the
   whole face's cover along that same `m`; so a chord between two near ends costs only
   tightness. 11,636 of the pairs above are part turns on both sides, contacts at the arcs'
   ends among them, and 246 more at `Interval`: none parted.
3. **The slot.** The proof is of the two faces alone and leans on no other face: a partner's
   point short of the plane is at least both pads from the arc. The flat sides are pairs of
   their own at the gate, and planes have an arm. Booleans on obrounds, half discs, a turn of
   330 degrees and two arcs that share both vertices, as posts and as slots, contacts at and
   near the seams: 555 poses at three eps, 373 results, all right.
4. **`oblique_section`**: the other caller hands it the same frame, semi-axes, normal, foot
   and gap, and it spells the same products in the same order. By reading, its answers keep
   every bit. Not run against the old code.
5. **Faults** (`review-faults-gap2.patch`): below.

| fault | fuzz rows | Boolean rows |
|---|---|---|
| the decision left out (`decideoff`) | `a_level_rod_...` | the two rod rows |
| the decision's sign turned (`decidesign`) | four | four |
| factor a hundredth (`factorsmall`) | two | two |
| factor 1e4 or 1e9 times (`factor1e4`, `factorbig`) | **none** | none (`factor1e4` not run) |
| the chord held at the face (`nochordpad`) | `a_partner_at_an_arcs_end_...` | none |
| the chord's other side (`chordside`) | two | not run |
| the partner read whole (`pastwhole`) | `a_part_of_a_turn_...` | `a_pin_slides_...` |
| the wall's arc read whole (`arcwhole`) | `a_part_of_a_turn_...` | none |
| the second line never cut (`oneline`) | three | not run |
| the ten of the last pass | each red | `qturn` none, the rest not run |
| `midclear` | not run | two |
| `leastmost`, and `scanyes` | not run | none, as the debt says; the scan's own row is `topo`'s |

## The probes asked for first

`hunt`: 7,216 turned poses at two eps. Four posts are let in, each at all 40 motions, and every
result is right; the one that I measured misses by 13 mm. `mainround`: 61,100, none parted.
`BODY=half`: 4,966 pairs, 52 parted, none of which plainly crosses. `turned`: 538 poses, 278
results; `round` with `Interval` beside it: 60 poses, 101 results and 100 boxed. All right.

## Style

Exercised: Q1 (the section and the turn's loop have one home now), Q2, Q3 (MINOR 1), Q4
(nothing stale found). The docs of `holds` and `misses` break mid-line where words were put
in. The factor stands as a bare `2.0` whose meaning, four of the face, is in the prose alone.
unsure that either matters.

## Not run

`topo`'s own test binary, so the new row of `sphere_extent_scan` (its fuzz rows ran in a copy
through the patch's door), the existing suites, a dev build, `Dual`, `Sym`.
