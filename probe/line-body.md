A funnel of one wall thickness, a tapered tube put together from its halves, and a plate that a V-ring has cut a disc free of, all build now. Each has a seam that runs parallel to a generator of the other solid's cone, and the kernel had no answer for where such a line meets the cone.

Closes `a-line-parallel-to-a-cone-generator-has-no-root-lane` (P0), `a-body-whose-two-solids-touch-along-a-circle-refuses-its-next-cut-unread` (P1), `a-cone-seam-parallel-to-the-partners-generator-pierces-unsettled` (P2, SECTCONE) and `the-line-cone-lead-rung-is-levered-by-the-segments-length` (P3, GERM).

## What a user saw

Two cones of one slope about one axis are ordinary: the two sides of a wall that flares, or of a symmetric V. Each of these refused `CurvedPierceUnsupported`, or `SolidsOverlap` around it:
- a frustum less a coaxial one of the same slope;
- the two halves of a tapered tube, united, level cut included;
- any second cut near a disc that a symmetric V-ring has cut out of a plate;
- two cones of one aperture side by side, and a waisted body against its copy.

With one of the slopes a little different, all of them built.

**The second row's cause was filed wrong.** It said that a seam ending on the circle where the two solids touch could not be read. With a V that leans, the same circle and the same seam end built already. The parallel line was the whole of it, so nothing changes in `solid_pairs.rs`.

## The rule

The cone's quadric form along the line is `A s² + 2B s + C`. Parallel to a generator, `A` is zero, and the reader asked for the sign of `A` first.

It now asks two questions before that one (`geom-brep`, `curve_face/line_quadric.rs`, `pose.rs`):

1. **Does the run stand clear of the cone?** (`cone_stand_off`, `EdgeFacePose::Clearance`, asked where a wall's clearance is.) A line beside a generator stands off by one distance all along.
2. **Does it meet the cone only by crossing it?** (`EdgeFacePose::ConeAcross`.) It does where it goes one way across (`one_way`): the slope `A s + B` keeps its sign over the run, by more than it changes there. Then the run has one root at most, and it is read as `−C/(B ± √(B² − AC))`, with `B`'s sign, which divides by no `A`.

Where neither is shown, the reader goes on as before. A line that lies on the cone reads so, as before.

- **Both margins are taken on the factor that the residual stands in**, which is greatest at an end of the run, and not on the distance from the apex. A tapered tube's apex can be hundreds of metres off.
- **Neither margin adds or takes off a rounding.** The factor is a conditioning term: what turns the form's size into a distance.
- **Which nappe the root is on** is asked of the point by whoever reads the root, as it was. A run that reaches the apex is read before either question.
- **A root's slack** is read past its distance outside the run, and never below nothing. Before, a box that carries a root across the run's end was undecided where each of its members was held.
- **An edge and a ray** both read it.

**One question leaves one answer on the record, whichever reading finds it** (`past_a_bound`, the body that a wall's clearance already had). Two roots, or a miss, are `ConeAcross` too, and a run whose roots are all past it is clear. So a box that no test shows and its members that a test does show leave one record. Where the reading behind a test is left open, the test is left open ahead of it, so that a split can show it.

**The edge along a ruling** (a prism's corner edge lying on a frustum) was thought to be a second case. What refused there was the prism's opposite corner edge, which is parallel to the ruling and crosses the cone. The prism builds in every op but the frustum less it, which refuses the ring as a cylinder's does.

## Main against this PR

Main is 19e6194f885, `f64`.

| Drawn | Main | This PR |
|---|---|---|
| 600,000 segments against a cone, three ε | | 4,386 newly answered, none lost, no bit of a root moved |
| 60,000 points against 12 cones and frusta | | every answer the same |
| 180 tapered tubes, cut and united, three ε | 80 right | 179 right |
| 5,116 turns of the plate with rings and grooves (the review of PR 11920) | 1,517 refuse `SolidsOverlap` | none refuses so. 1,385 build with the right number of solids, 121 and 11 stop at other refusals |

- **The one tube left** refuses as on main, `NotFinished` at the least ε.
- **The turns' solids were counted from the drawings.** The review's count reads one level of the plate, and calls 86 of the new bodies wrong by a solid, turns of 16 drawings. All 16 were counted again in space, which settles eight. In the other eight each piece was looked at: four are a corner of the drawing one cell wide, and four are a sliver that is there near the plate's top alone. The kernel is right in all.
- **The 121 that escalate** (`GermOrderRead::Order`) are a plate met with a ringed one, in that order. Main does the same where the V leans. Filed, P1. The cure of germs that oppose each other (`boxfinish/probe-og` at 57a2ec3b2f9) does not reach it.

**Two solids beside the circle** where they would touch, the disc `d` past it:

| `d` | One slope | Two slopes |
|---|---|---|
| 0 | touching | touching |
| ±0.5 ε, -0.9 ε | `FallbackExtentUnsupported` (filed, P3) | touching. Main refused short of the circle |
| ±3 ε, ±30 ε | escalates | escalates |
| 300 ε, 3000 ε | overlapping | overlapping |

**What it costs**, one line against one cone (kernel at opt 0, the machine shared, two runs of each):

| | Main | This PR |
|---|---|---|
| crosses twice | 0.42 to 0.52 µs | 0.98 to 1.02 |
| an edge that crosses once | 0.42 to 0.48 | 0.74 to 0.80 |
| misses | 0.26 to 0.32 | 0.26 to 0.30 |
| parallel | 3.2 to 3.3 | 0.76 to 0.80 |

A line that crosses pays for the clearance it is asked first and for the one record, half a microsecond.

## Over a box

- **Whole records.** Runs across and beside drawn cones, cut where one of the two tests turns, with boxes of ±1e-3 and ±1e-6 laid over the turn: every box that answers leaves its members' record. Read on 18,104 such boxes that answered with each test leaving a record of its own, 15,929 parted from a member. None does, and none has stopped answering.
- **Thirty documents certify whole where main cannot build them at their own values**: a union, and the cuts either way, of two facing cones of one slope, whose walls cross, and of two coaxial frusta of one slope, with a cap's height moving by ±1e-2, ±1e-4 and ±1e-6, or with one of the solids moving by ±1e-6; and a tapered tube on another with its sleeve moving. The first is a row.
- **None that certified on main is lost**: 102 drives of a block out through a frustum's caps, buried in it, beside it and through its wall, and 99 of two bodies about one axis.
- **A union with a block through a cone's wall** certifies nothing, here or on main: its flat faces cut hyperbolas, which the Boolean does not write.
- *Not yet*: where the cones themselves move by ±1e-4 or more, or a slope moves, the two cones' own pair reader does not decide whether they are of one aperture, and refuses (`a-funnel-of-a-boxed-slope-refuses-at-the-interior-loop-guard`, P2). The prism with its frustum refuses over a box, on whether its edge lies on the wall.

## Rows

In `geom-brep` (`curve_face/cone_one_way_rows.rs`):
- `the_one_root_of_a_drawn_run_is_where_the_exact_form_changes_sign`: cones from a needle to nearly flat, a millimetre to a thousand kilometres, either nappe, leads from zero past the band either way. The cone's form is evaluated in exact arithmetic: it changes sign within the root's slack, its slope keeps its sign, and a miss has one sign all along. 600,000 draws hold.
- `a_box_about_a_parallel_line_reads_as_its_members`
- `a_box_over_a_turn_leaves_its_members_record`, `a_lead_in_the_band_is_left_open_behind_the_test_a_split_shows`, `a_box_with_a_miss_in_it_reads_its_crossings_root`
- `a_line_parallel_to_a_generator_crosses_the_double_cone_once`, `a_run_past_a_lines_nearest_misses_the_cone`, `a_short_edge_near_a_generators_direction_has_its_root`, `a_ruling_beside_a_needles_wall_does_not_meet_it`
- `a_slope_of_rounding_is_not_read_to_go_one_way`: lines along a generator stated from afar, where the slope is all rounding.

In `editor-core`: `two_facing_cones_certify_over_a_caps_height_interval`, driven over ±0.01.

In `sweep` (`a_line_parallel_to_a_cones_generator_crosses_it_once.rs`): the ringed plate with and without a hole and its four next cuts, the funnel, the tube at six tilts, the funnel over a box.

**Rows that pinned a refusal and now hold the body**: the waisted body against its copy, the prism along a ruling, two facing cones. Two countersinks side by side go on to refuse at their hyperbola, which has its own row.

**Eleven changes, each tried alone, turn a row red**: the root off the far arm; divided by `A`; read with no floor on the discriminant; the one-way margin read at one end; the stand-off without its dip about the vertex; either margin on the apex's distance; the slack's reading not held at nothing; each root's slack its own verdict; two roots their own verdict; the open test behind the rungs; no clearance ahead.
**One does not**: the one-way margin without what the slope changes by. It only sends a run whose other root is near its end to the rungs, which read both.

## Checked

- **Fast sets** of `geom-brep`, `topo`, `sweep`, `editor-core`, `step-import`, `step-export`, `verbs` and `mesh` at the default ε: 20,680 of 20,680 (run 52222937097, at 1d8de453a3d, all the kernel code with main in it).
- **Clippy** on `geom-brep`, `topo` and `sweep`, every target, at 1d8de453a3d, and on `editor-core`'s tests: no warning. **All 87 gates** at c81205b7078, and the formatting and the doc gate at the head.
- **At ε 1e-6, 1e-9 and 1.37e-12**: the line and cone rows of `geom-brep`, and in `sweep` this PR's rows with the copies, the cone poses and the ray probes. Green, but for main's ball below and an ignored probe that is red until its defect is cured.
- **Not yet read**: the slow rows whose names have to do with cones, hosted (run 52222939399), and `editor-core`'s new row as a test. Its document was driven alone at the same box, and certifies whole.
- The plate's turns, and the draws in "Two solids beside the circle", ran at 29523b8ff41, before the rule for the record. The segments, the points and the tubes ran again after it, with no answer lost.

## Filed

- `a-block-met-with-one-that-a-ring-parted-refuses-in-one-order` (P1)
- `a-funnel-of-a-boxed-slope-refuses-at-the-interior-loop-guard` (P2)
- `a-prism-edge-a-hundred-tolerances-off-a-cones-ruling-refuses-join-desync` (P2): these poses refused at the parallel line before
- `two-coaxial-cones-of-one-slope-half-a-tolerance-apart-refuse-the-extent-scan` (P3)
- `a-generator-stated-far-off-panics-in-the-line-cone-rungs` (P3): 28 of two million generators stated 1 to 1,000 km from their run, at the least ε, panic. Main has it too. The session box is 1 km each way, and 12 million walls drawn inside it, their apexes wherever the taper puts them, never do.

**Red on main, and not from this change**: `curved_copy_against_itself::a_copy_moved_within_or_past_the_band_builds_right_or_refuses` (slow set), a ball against its copy, at 19e6194f885 alone. Another lane has it.

The price of a cut by a row of touching boxes, owed since PR 11914, is on its row.

_Generated by [Claude Code](https://claude.ai/code)_
