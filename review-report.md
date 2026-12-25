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
