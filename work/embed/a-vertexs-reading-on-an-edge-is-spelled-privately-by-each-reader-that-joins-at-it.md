---
id: a-vertexs-reading-on-an-edge-is-spelled-privately-by-each-reader-that-joins-at-it
kind: issue
title: Where topology says two stored values are one point, each reader that joins there spells the by-key reading for itself: at least seven sites in injective.rs
status: parked
opened: 2026-11-22
priority: P3
cost: M
blocked_on: [9588]
---


Filed by the EMBED orchestrator, 2026-11-22. Owed since the third
by-key ruling (log, 2026-11-21) and given its list by PR 7322's review.

## What

Four times in one week the certificate was found comparing two stored
evaluations of what topology says is one point, and each time the
comparison decided rounding:

- a pole's or apex's collapsed side against the edge that ends there
  (`embed/pole`, PR 7115: `ends_on_collapse`, key AND the band's
  incidence `parallel_at`);
- two collinear edges of a chart line at their shared vertex
  (`embed/collinear-cover`, PR 7322: `joints`, key alone), and one step
  earlier, which rows are one line at all (that PR's review, MAJOR-1:
  two joined rows holding `v = 0.0` and `v = 4.0e-16` read as two
  lines);
- a run's switch from a curve to the next edge against a partner's
  side that ends at the same vertex (`embed/tangent-corner`, PR 7320);
- whether a zero side lies on its edges, decided by a rounded bound
  against 1 (`embed/strip`, PR 7334: `hi <= 1.0`).

The ruling each time: identity is read by key, never by a numeric
compare or a slack. Each lane wrote its own reading. PR 7322's reviewer
counted the private spellings of "vertex v's reading on edge e" in
`crates/topo/src/injective.rs` on its head: `line_ends` (1666),
`corners` (1829), `present_line_corner` (about 4268,
`if e.ends[0] == c.vertex { i0 } else { i1 }`), `through_of` (about
3123), `continues`, and, on their branches, `embed/pole`'s
`ends_on_collapse` and `embed/tangent-corner`'s run end.

## What is not known

Whether one form fits them. The reviewer: "pole needs a band check,
this needs none"; `corners` is a third kind. So this row is first a
reading of the seven once they are on main together: what each asks
(which end of which edge is this vertex; what the row holds there; what
is conceded), and which are one question.

## Beside it, the cause

`boundary_of` lifts each row's end as its own `pcurve.eval(t)`, a point
at f64, so one vertex has as many readings as rows that end at it
(`the-lift-reads-a-rows-ends-as-points-at-f64-so-a-joints-two-rows-read-a-rounding-apart`,
P3, filed by PR 7322; its review notes a row's held value `iso.at` is
the same per-row reading). A lift that gave a vertex one reading on a
face's chart would remove the question at its source; the by-key
readers are what the certificate does meanwhile. Which of the two this
row ends in is its design question.

## When

After PRs 7115, 7322, 7320 and 7334 have landed, so the readings exist
side by side.

## What a by-key reading concedes (PR 7322's reviewer, 2026-11-22)

A by-key join compares nothing, and it still rests on a tolerance: the
range it bridges is whatever lies between a vertex's two stored
readings. On a body at rest that is bounded by two certified checks of
tier 3 (each row's `pcurve_envelope` within ε of its carrier; each
carrier end pinned within ε of its vertex), so the two chart ends of a
joint are within 4ε of each other in space (`pcurves/decision.rs`,
1335-1345, as an inference; no one check decides that distance). In
the chart the bridged range is about 2πε over the lever: near a pole or
apex it can be a large azimuth and still a few ε of boundary.

So each by-key reading is sound to ε in metres, the class of the
module's other concessions, and is one: a face that truly came through
a gap that narrow would go unread by that reader (the distance side of
the question reads pieces of the boundary that close to a vertex). The
orchestrator's three rulings said "identity by key, never a compare or
a slack" and did not say this. What follows:

- each reader lists what it bridges, bounded by which checks, in the
  module docs' list of what the certificate concedes (asked of PR 7322
  in its fix pass; owed by the others);
- each reader says which gate has run before it (the bound is a fact of
  a body at rest);
- the unified form, when it is written, carries that bound in one
  place.

Whether this class wants Ev's word, as the sliver did, is part of this
row's design question: it declares a boundary continuous at a vertex
topology says it is continuous at, where the sliver declared a face
absent from a cell it was in.

## The eighth spelling (`embed/tangent-corner`, PR 7320, 2026-11-23)

Beside the run's own end (the seventh, `RunEnd`, read from the
corner's vertex key), PR 7320 has a second reader: **a partner's zero
side cut at the run's vertex**, `Along::stops` recorded in
`present_chart` and read by `Along::ending`.

- **What it asks.** Does this side's one edge end at the vertex the
  graph leaves its own edge at? By key: a line of the other axis
  whose own edge ends at that vertex clips the rectangle (`corners`).
- **What it bridges.** The strip between the edge's stored end and
  the other line's outer bound: two rows' readings of one vertex's
  coordinate, times the chart's speed along the side. `Along::ending`
  compares no length; a keyed side is cut however far past the vertex
  it reaches (`a_keyed_side_is_cut_at_the_vertex_however_far_past_it_reaches`,
  to `0.1`).
- **Which gate has run before it.** `sides_are_the_faces` (every
  side its edges' own run on to the other line's far bound, every
  corner convex): a stop is recorded only on a rectangle that passed
  it, and on no whole patch
  (`a_chart_side_stops_at_the_corners_it_makes_and_at_no_other_end`).
  The bound is that test's and the body's, not the reader's.

## The design (two designers, 2026-12-01)

**The unit is a joint, not a vertex.** A joint is the place in a loop
where one edge's chart image ends and the next begins. A vertex has no
one chart point on a face (two on a seam, a whole latitude at a pole,
one per pass where a loop passes it twice); a joint has one. The lift
(`topo::pcurves::Lift`) already holds each joint and its chart point
(`docs/DESIGN.md` `[one-way.places]`, "A loop's position in its face's
chart"). The certificate's door, `boundary_of` in `clearance.rs`, does
not read it: it evaluates each image at its two parameter ends, keeps
both values on the row and discards the loop's order. Every by-key
reader in `injective.rs` repairs that.

**The seven sites are three questions**, none about a vertex:
which end of which edge is here (incidence, about 35 key comparisons
with per-site guards for closed edges, lenses and twice-passed
vertices); what chart value is there (`line_ends`, `joints`, `run_on`,
`present_line_corner`, `straight`, `on_vertex`, `ends_on_collapse`,
`forward`); and which images are one line (`present_chart`'s merge,
`vacuous`), which `Lift::runs` already answers and the certificate
never calls.

**The final state.**
- The door reads each joint once, as one enclosure of the joint's
  point and of both images' own values there, at every joint. At a
  corner whose rows lie exactly on their lines that enclosure is the
  meet; where a row misses the meet by a rounding it holds the miss.
  The volume certificate's `props::quad_lane::joint_defect` already
  reads a joint as those three values and charges the stretch between
  them; this is the same rule in a certificate that works in
  enclosures.
- A run of images on one line, through joints off the singular set and
  running one way, is one side; its line is one enclosure of its
  members' stated lines. Run membership is the lift's structure, never
  a comparison of held values.
- Incidence is by joint: "which end of this use is here" compares
  joints, not vertex keys. Whether the lifted boundary is an ordered
  chain or uses naming their two joints with the lift's runs beside
  them is the implementer's shape.
- The lift keeps its ratified reading (`joint_point` stays a point for
  the readers at `f64`) and gains one accessor that returns a joint
  whole: its point, both images' values there, and its kind (a row
  meeting a column; a cut; an image that is no line; a joint on the
  singular set, decided once as the vertex's incidence).
- What goes from `injective.rs`: `joints` and its bridged range,
  `line_ends`, `run_on`'s run to the other line (if the probe below
  bears it out), the merge's "common value or joined by key", and the
  two checks that decide a joint again in the chart, `on_vertex` and
  the row-end test in `ends_on_collapse`. C4
  (`crates/geom-brep/README.md`: "the joint's 3-D coincidence is not
  decided again in the chart") is the ground for the last two; they are
  the one place the unit removes a refusal the code makes today, and
  its PR says so.

**Read, not built.** Neither designer built or ran anything. Before
the unit is briefed: print the mirrored three-arc disc's three stored
carriers (if they are one circle as values and the rows still hold
different `v`, the derivation is at fault and the run rule is
re-opened); check that the placed clip line and the corner's enclosure
agree after a whole-turn wrap, which is what lets `run_on` go; and
diff the 13 cylinder and torus census rows and the tour walk with the
door built this way. Outside the lift and so needing their own
one-reading-per-joint: a pose of a sphere (its images are computed,
its joints' integers not stored) and plane faces (`present_plane`
projects each carrier's own end; the strip's `hi <= 1.0` is there).

**Ground.** The unit touches `crates/topo/src/pcurves/lift.rs`
(CHARTTAIL's), `boundary_of` (EMBEDWALK's) and `injective.rs` (EMBED's
and four sibling tracks'), and every corner reading, so it is a
dual-review unit dispatched after the units now in flight on
`injective.rs` have landed. It closes EMBEDCHART's row
`the-lift-reads-a-rows-ends-as-points-at-f64-so-a-joints-two-rows-read-a-rounding-apart`
with this one.

**Ev's answer (PR 7991, 2026-12-02):** the reading is adopted ("this is
a good idea"), and so is the removal of the two checks ("this sounds
like an improvement"). The sentence that states it lives in
`crates/topo/README.md`, under "A loop's position in its face's chart";
`docs/DESIGN.md`'s row is left as it was, since that row is not the
place for that much detail. The row is a unit to cut, with the three
probes above first.

## 2026-12-05: the door reads a use's ends as the joint's one enclosure (EMBEDSMOOTH, `embedsmooth/lift-corners`)

`boundary_of` now takes each use's two chart ends (`Use::image`) from
the loop's lift, as the reading above states it: at each joint, one
enclosure of the joint's point (`Lift::joint_point`, the meet where a
row meets a column) and of the two images' own values there
(`Lift::joint_reading`). The use that leaves the joint and the use
that arrives at it hold that same enclosure, so no reader of
`Use::image` sees two readings of one joint. It closed
`work/embedsmooth/a-trimmed-spline-walls-seam-side-misses-its-edge-by-the-rim-rows-rounding-at-their-corner.md`,
where the seam's end missed the rim row's held value by 2.5e-14.
The rest of the unit is not done here: runs read as one side, the
by-key readers (`joints`, `line_ends`, `run_on`'s run, the merge) and
the two checks the design removes are all still in place, and the
three probes are not run.

## The ninth spelling (`embedchart/curve-ulp-past-v`, PR 8348, 2026-12-05)

A second writer of `Along::stops`, which the same `Along::ending` reads:
**a curve read alone through a corner, stopped at the corner's
vertex** (`Graph::ends_at`, recorded in `graph_read`'s
`GraphRun::Alone` arm, carried to `Along::stops` by `present_curved`).

- **What it asks.** Is the column end on the vertex's side exactly the
  vertex's own chart reading (`a1 == vc.hi()`, or `a0 == vc.lo()`, the
  side chosen by `rising == (th.end == End::Finish)`)? Here `vc` is
  `chart.on(column, at(t_V))` on the copy nearest the cell.
- **What it bridges.** The curve's parameters past `t_V` that
  `narrowed` brackets in the columns: points of the curve continued,
  within the vertex's chart reading (2–4 ulps on the tie bar).
- **Which gate has run before it.** None beyond the equality: the
  bound is the reading's width, enforced where the stop is recorded.
  A cell reaching past the reading records none
  (`a_curve_read_alone_through_a_corner_ends_at_the_vertex_by_key_within_its_reading`).

## The tenth spelling (`embedcorner/two-shared-arcs`, PR 8195, 2026-12-04)

`one_way` (`injective.rs`) asks which way a use runs at a vertex,
`plus == (End::of(rim, v) == End::Finish)` for the edge arriving and
`== End::Start` for the edge leaving. It decides whether a face's loop
runs on from one shared arc into the other at their common end. It is
the same question the `traversed` binding in `present_curves_corner` spells, and
`left_is_above` reads the use's `plus` for the face's side. Nothing is
bridged: both read keys and flags, no length. Not unified here.

## 2026-12-06: two more private spellings, from `embedchart/corner-extreme-stop` (PR 8377)

The corner-extreme stop reads the plane chart `(P − origin)·ref` by
hand twice more in `crates/topo/src/injective.rs`: `plane_reading` (an
edge's cover range along a column's reference, less the frame
origin's) and `corner_extreme`'s plane arm (the other edge's carrier
ends, and the vertex's own reading `vc` it is compared with, which
`graph_read` takes from the curve's chart curve). Not consolidated
there; listed here so a single door for the plane chart reading takes
them too.

## 2026-12-06: The lift's half is built and waits here

Branch `embed/joint-lift` @ `42a1aecdf4` (PR 8362, reviewed twice) holds
the lift's half of this row, which no reader but this one reads, so it
lands with this row's unit; what of it a reader on main needed landed
from `embed/harmonic-corner` (the unit row
`the-lift-states-one-held-line-breaks-its-runs-and-gives-a-joint-whole`).
It holds: `Lift::joints` → `LiftJoints`, each joint a
`JointWhole { point, arriving, entering, kind }` decided once, its
`topo::pcurves::JointKind` (`InRun`, `Corner`, `Reverses`, `Singular`,
`Unheld`, `Unjoined`) with its incidence on the chart's singular set at
the caller's band, on the chart the lift was lifted on (`Lift.surface`);
`Lift::runs(&LiftJoints)`, which goes on only across `InRun`;
`props::quad_lane`'s `trim_rectangle` grouping its rows itself; and its
rows (`pcurves::joint_kind_rows`, `sweep`
`the_lift_reads_one_held_line`). Two pieces of "The final state" above
are not built there, since no reader in that unit read them: the
joint's one enclosure of its point and both values, and a run's line as
one enclosure of its members' stated lines.

Owed before it lands:

- `Lift::joints` reads its surface by `.expect()`
  (`clippy::expect_used`, red on hosted run 47666530504), reachable
  through `Lift::read` of an `Empty`-boundary loop on a chart still
  pending.
- Two mutants survive its rows: `joints` reading the face's stored
  chart in place of the lift's own, and the structural shortcut
  widened.
- `runs`' check that the joints are the lift's own passes another
  loop's joints of equal length.
- Two point conventions: `JointWhole::point` beside `Lift::joint_point`,
  and `joints_on`'s `Corner` arm asks `corner` again, with a fallback
  that cannot be reached.
- `topo::pcurves::JointKind` beside `profile::JointKind`: one name, two
  meanings.
- `Lift::joint_reading` (PR 8821, `embedsmooth/lift-corners`), which
  `clearance::image_ends` hulls for the certificate's door, beside
  `JointWhole`: retire it onto `Lift::joints`. The two differ, so the
  move is a decision, not a rename:
  - `JointWhole::point` is the meet only at `JointKind::Corner`, and the
    entering value elsewhere, a `Singular` or `Unheld` joint included;
    `joint_reading`'s point is `joint_point` / `exit_point`, the meet
    wherever a row meets a column;
  - `JointWhole::arriving` is `None` at `JointKind::Unjoined`, where
    `joint_reading` puts the row's own value;
  - `JointWhole` is the joint into a row, so an open run's last exit has
    none, where `joint_reading(i, true)` reads the row's own value.
- The surface is cloned on every call.
- Its mutant a1 is wider than its name.
- `runs` and `trim_rectangle` disagree on a side that doubles back.

A problem this row's reader meets, found by tracing where the
quadrature lane's band comes from: a reader that decides a joint's
incidence at its own band can disagree with the mint's decision of the
same joint, since a body stores no band (there is no `Body::band`;
`Lift::read` takes none). Each door that mints a joint element decides
it (`singular_turn`, `singular_at`) at its own `Band::linear(tol)` when
the body is built; `Lift::joints` decides it again at the band its
caller hands it (in `props`, `Band::linear` of the `tol` passed to
`topo::mass_properties`). The two bands differ:

1. when a document is measured at its own tol, not the one the body was
   built at;
2. when a body built at one ε is read at another;
3. when the body is imported or at rest, so the band it was minted at
   is not known to the reader.

So "the same band by construction" is not available; the certificate's
reader states which decision it reads.

## Opened (2026-12-24)

PRs 8537 and 8634, which this row waited on for `injective.rs`, land. The
three probes of "Read, not built" come first, then the unit's cut.

## 2026-12-24: the three probes run on main, and the cut (`embed/joint-probes`)

Main is `bece6ee156`. The probe code is on `embed/joint-probes` and is not
for merging: switches read from `JP` (`injective::jp`), an event log
(`JP_LOG`), and the question asked of every finished `f64` body
(`JP_GATE`). "The door" below is all of the design's certificate half at
once: joints from the loop's own order (`Boundary::walk`), a run's line
the hull of its members' at `boundary_of`, no bridged range, no `run_on`
to another line, and neither of the two checks. Everything is at the
default ε and opt level 1.

**No body is known, on main, that is refused or read slowly because two
readings of one joint differ.** The door changes no verdict on any body
asked:

| Asked | Bodies | Verdicts moved | Cell splits, main then door |
|---|---|---|---|
| the tour walk | 84 (80 hold on both) | 0 | the same, line for line |
| every `f64` finish in the census rows' `sweep` files | 2275 (all embedded) | 0 | 880,073 then 880,185 |
| the injectivity suite, both scalars | 176 tests | 0 | not compared |

- The census files are `blend_value_decided_rows`, `blend_bore_two_rims`,
  `closed_chain_junctions` and its two review files,
  `rim_of_structural_review_probes` and `germ_plane_torus_chord`: all of
  each, since the 13 rows are not listed by name anywhere. Not run:
  `step-import`'s `tier_gate`, the one of the 13 outside `sweep`.
- In the suite two tests are red with every switch off, and with the door
  alike: `a_node_of_one_shared_arc_is_parted_by_its_pencil` and
  `a_narrow_sector_of_a_thin_rod_holds_cheaply_as_built_and_holds_turned`.
  Not traced, and not run on a tree without the probe code.
  `a_cone_cut_a_millionth_past_a_graze_…` had not finished on either side.
- The door first refused one valid body, a cone wedge (below). That was
  the switch taking too much, and the suite's figure is with it narrowed
  for that test alone.
- What the wall time shows is noise: runs shared the machine.

**The one candidate is not a case.** EMBEDSMOOTH's P1 row
`a-spline-walls-side-an-ulp-past-its-seams-end-is-read-under-no-graph`
says that a cut loft is refused because a side runs an ulp past its
seam's end. It is refused, on main and with the door, in the same cells.
But the same loft cut at half its height is refused too, where the
vertex reads exactly `[0.5, 0.5]` and nothing is an ulp off. What
answers no is `Along::under_graph`: forced to yes, all three poses are
embedded (a trace, and not a sound reading). The side is
`present_line_corner`'s, which writes `on_edges: false` as a constant,
and which presents the cell's whole span along the seam, past the
seam's end. Computing `on_edges` there from the joint's enclosure does
not clear it (1,862 splits become 1,514, still refused). So the fix is
in how far that side is presented, and not in this row.

### Probe 1: the mirrored three-arc disc

Unchanged since December. The torus band's foot parallel is one run of
three rows holding `v = 0.0`, `4.0145664570445617e-16` and `0.0`. It is
the one body seen whose lines are joined by key while their values are
apart (the merge, by 4.01e-16). It holds on main and with the door.
**So the by-key join is needed until the door gives a run one line**, and
is then not.

### Probe 2: the placed line against the joint after a whole-turn wrap

544 row and column joint ends, both scalars. The turn counts always
agree. The hull of the line's value and of the row's own end holds the
placed line at all but 16; those miss by an ulp of `τ`, as in December
(`x + τk` rounds outward where `x` is not 0).

**`run_on` is two things, and one of them stays:**
- the run to another line decided a side only in the two-arc lune's
  hollow, on spheres, and those tests hold without it. A pose of a
  sphere still reads its ends off the map
  (`a-poses-uses-read-their-ends-off-the-map-not-the-joints-enclosure`),
  which is likely why; not traced;
- **the run to a collapsed side is load-bearing.** Without it
  `a_cone_wedge_past_a_half_turn_is_embedded_at_its_apex` refuses a
  valid wedge at a hundred times its size, `f64`, across `2v1`. The
  design does not mention this run. It stays.

### Probe 3: switch by switch

On 562 bodies of the bore and rim files, dropping the bridged range, the
run-on, `on_vertex` or the row-end test of `ends_on_collapse` moves no
verdict and no count. Reading runs by the walk moves no verdict, and the
counts of 26 bodies by a few splits. Neither check answered no anywhere
in the runs above; `on_vertex`'s widest gap was 4.8e-10 m.

### What is still true of the design

- **Built since:** the joint as one enclosure (`clearance::image_ends`,
  PR 8821). No reader of `Use::image` on a stored chart sees two values
  that are apart: the widest gap between a joint's two ends was 0 (they
  differ only as copies moved by a turn).
- **Not built:** runs, a run's one line, incidence by joint, the two
  checks' removal.
- **Changed:** `reaching_ranges` (PR 9577) is a new reader by key.
  ONEROUND's PR 9588, approved, deletes it and adds `line_cores`, which
  counts no end's enclosure as covered and **needs the joint's range** to
  cover a joint inside a run. So "`joints` and its bridged range" go only
  in part: the key test goes, the range stays as the joint's enclosure.

### The sites, on `embed/contact-depth` @ `07e2b8f295`

E: which end of which edge is here. V: what chart value is there. L:
which images are one line. None of the row's ten is gone.

| `injective.rs` | Line | Asks | Concedes |
|---|---|---|---|
| `line_ends` | 8327 | E, V | nothing |
| `joints` | 8367 | E, L | the range between two readings, 4ε |
| `corners`, `run_on` | 8680, 8705 | E, V | the end to the line's far bound, 4ε |
| `ends_on_collapse` | 8782 | E, V | the strip to the singular point, the band |
| the merge in `present_chart_in` | 9068 | L | the hull of the held values |
| `vacuous` | 8251 | L | as `joints` and `run_on` |
| `Along::ending`, its stops | 4913, 9238 | E | the edge's end to the line |
| `through_of`, `continues` | 13184, 16622 | E | nothing |
| `one_way` | 16692 | E | nothing |
| `straight` | 16750 | E, V | nothing |
| `present_line_corner` | 17592 | E, V | nothing |
| `on_vertex`, six callers | 15314 | V | the band |
| `stops_at_vertex`, `stops_by` | 21487, 21551 | E, V | the vertex's reading, some ulps |
| `corner_extreme`, `plane_reading` | 21584, 21677 | E, V | as above |
| **New:** `reaching_ranges`' stop | 8474 | E, V | the end to the line, 4ε |
| **New to the list:** `chart_corners`, `rect_corners` | 5930, 10600 | E, V | the touch |
| `convex` | 10542 | E | nothing |
| `closed_line_at`, `leaves_rim` | 10158, 10217 | E, V | nothing |
| `far_read`, `far_end_of` | 12799, 12850 | E | nothing |
| `present_plane_corner`, `present_cut_corner` | 17907, 18984 | E, V | nothing |
| `LensVertex::tied`, `lens_leaves` | 19936, 20023 | E, V | `on_vertex`'s band |
| `graph_run` | 27798 | E | nothing |

`Boundary::visits` (1281) already asks incidence of the loop's order. By
a text search there are 49 direct key comparisons and 29 calls of
`End::of`, where the design counted about 35.

| `clearance.rs` | Line | Asks | Concedes |
|---|---|---|---|
| `image_ends` | 7334 | V | nothing: it is the door |
| `iso_bounded_domain` | 6898 | V | the joint, 4ε |
| `hulls_of` | 7593 | V | its own meet, the ends' overlap: a second reading of a corner |
| `chart_use` | 7368 | V | nothing; a pose's map ends, not the joint's enclosure |
| `iso_of` | 7871 | L | nothing; one row's line, not its run's |

### The cut

**P3** (EMBED orchestrator, 2026-12-24): the design was P1 as a promise
of the page that the code does not keep, and its effect is measured above
and is none. It removes spellings and moves no verdict. PR 8634 is in. It
starts after PR 9588 lands, which rewrites these lines.
Line counts are code and docs on `embed/contact-depth`, estimated.

1. **The run-on to another line goes** (half a day). `run_on` keeps its
   collapsed-side run; `vacuous` drops its partners. Takes nothing from
   `embed/joint-lift`. About 40 lines. The lune's rows are its test.
2. **A run is the lift's** (a day). `Lift::runs` breaks where the way
   along the line reverses; `boundary_of` gives each use its run and the
   run's one line; `vacuous`, the merge and the cover read the run. Takes
   from `embed/joint-lift` the run break, `HeldRun`'s doc and the rows of
   `joint_kind_rows`; leaves `LiftJoints`, `JointWhole`, the band and the
   clone, which `joint_reading` and Ev's answer on PR 8697 overtook. In
   the probe the reversal alone was enough at a pole. Goes: `joints`' key
   test, `run_through`, `same_side`, the merge's common value, about 100
   lines. Cell counts move by a few splits. Two lines at one value and in
   no one run would become two: none was met. Spline charts keep their
   gate (`Lines::joined`), whose fixture R3 still needs it.
3. **The two checks go** (half a day), on C4's ground. `on_vertex` with
   its six callers and `ends_on_collapse`'s end test, about 100 lines.
   The one unit that can turn a refusal into a proof, so it is reviewed
   for that. First settle
   `a-convex-corner-of-two-curves-is-held-by-one-arms-end-alone`, which
   leans on `on_vertex` for its bound.
4. **Incidence by joint: not cut.** 78 sites, no body, and no reader seen
   to be wrong. A reader that meets a vertex its loop passes twice takes
   `Boundary::visits`, as one does today.
