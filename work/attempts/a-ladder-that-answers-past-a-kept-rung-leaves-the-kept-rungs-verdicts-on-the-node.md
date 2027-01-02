---
id: a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node
kind: issue
title: A ladder that answers past a kept rung, and a run held by hand and spliced superseded, leave the kept readings' verdicts on the node's record
status: dispatched
opened: 2026-12-05
priority: P1
cost: H
branch: attempts/ladder-sites
---



Found by the reader door's unit
(`an-undecided-unlogged-check-sets-a-ray-aside-and-leaves-nothing-on-the-leafs-log`,
2026-12-05), from its census of catches of an undecided outcome
(`scripts/gates/reader-door-catches.sh`). The ladders are held by
`any-climb-pins`; each held run (`detached`, `map_detached`) carries its
`#[expect(clippy::disallowed_methods, reason = …)]` at its site, naming
this row where it is one of the sites below.

## What happens

`geom_core::ladder` is the repo's standing reader that tries readings
in turn, and it records its route by design (`ladder.rs` module docs,
`Held`): every rung's run is held in a `detached` frame until the
outcome is known, then

- a rung that passes ahead of every kept rung is spliced at once, whole;
- under `Answering::Any`, and on every answer of `climb_agreeing` and
  `climb_differing`, a kept rung's run is spliced SUPERSEDED: its
  verdicts, marks and samples reach the node, its escalation does not;
- the answering rung's run is spliced whole.

So a leaf whose first rung is undecided over its box, and whose second
answers, holds the first rung's verdicts up to the undecided reading and
then the second's, where its witness (whose first rung answered) holds
the first rung's alone. ERROR-DESIGN E6 (Ev, PR 7700) says an attempt,
abandoned or answering, leaves no step and no escalation on the node,
and the reader records its answer once: every such ladder is a reader
of E6's kind outside the door (`geom_core::k_stats::read_in_turn`).

A run held by hand (`k_stats::detached`, its recording spliced whole,
superseded, or dropped by its caller) is the same discipline spelled at
the site: superseded, it keeps the verdicts and drops the escalation;
dropped, it leaves nothing at all (the unlogged door's shape).

## How many (at the reader door's merge base)

- Ladders answering past a kept rung (`Answering::Any`,
  `climb_agreeing`, `climb_differing`): 56 sites after the merge with
  main of 2026-12-12 (55 at the merge base), geom-brep 5, profile 1,
  topo 50. Four of them (`ray_walk::walk`, `solid_contain`'s two)
  are the point-in-solid rays, registered beside
  `the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door`.
- Runs held by hand (`detached`, `map_detached` outside the funnel's
  and the ladder's homes): 57 sites after the merge with main of
  2026-12-12 (54 at the merge base), editor-core 5, geom 1, geom-brep
  29, geom-core 1, mesh 2, topo 19. Seven of them (`curve_pair::span`'s,
  the foot's gap; `splitting::containment`'s, `point_in_loop`'s arm)
  are registered beside that row. Which of the rest splice whole (no
  catch: a parallel walk spliced in order) and which supersede or drop
  is not read here, site by site.

## Measured partings

- M19/M20 (the tilted cut): the side reader's, which was a
  `climb(Answering::Any, …)`; through the door since the reader door's
  unit.
- M20-pruning: `bool_point_in_solid_edge` against
  `bool_point_in_solid_advance` is the point-in-solid rays'
  (`ray_walk::walk`, a ladder); `point_in_loop_side` against
  `point_in_loop_arm` is `splitting::containment`'s held runs;
  `plane_eq_parallel` is the pair walk's pruning, no ladder.
- Any other ladder's parting: not measured.

## What a unit owes

Each site through the door, or argued at the site why the kept rung's
verdicts cannot differ between a box and its witness. The census's
register lowers as each goes. (BOXFINISH reader-door lane)

- 2026-12-20 — moved from BOXFINISH to ATTEMPTS by the track split (BOXFINISH log, 2026-12-20).
- 2026-12-23 — `ray_walk::walk` left the list (PR 9850): its rays are attempts of the reader door. The boundary pre-passes ahead of them (`ray_walk::on_boundary`, `region`'s `on_boundary`, `solid_contain::point_in_faces`) are still ladders here. (BOXFINISH solid-rays lane)
- 2026-12-23 — **a parting measured, outside `topo`** (PR 9850's review, `review/solid-rays-1` at `447288c86d`, `editor-core` `review_profile_rays_probe`): `profile::validate::point_in_loop` tries its 16 rays in turn and leaves a set-aside ray's steps on the node. A plate with a triangular hole whose corner slides ±1e-4 certifies in 1 leaf where the plate's corner stands 0.1 clear of the first ray's line, and in 4 leaves with 4 refused where it stands 3e-5 from it. (BOXFINISH solid-rays lane)

## Findings from the point-on-span reader's move (BOXFINISH, 2026-12-23)

- **`splice_superseded` keeping nothing does not cure this.** The door
  sees the run that lost. The parting comes from the other lane, where
  the same reading decided and was spliced whole. Measured on
  `kitchen_sink`'s variable 163: with every superseded verdict dropped,
  the two records still part, by the ten decided gaps `f64` keeps.
- **At some sites a superseded run's verdict is the answer's only
  trace**, so keeping nothing there would let a box answer differently
  from its witness and still certify. Every caller of
  `splice_superseded` in the crates' `src` was read (2026-12-23, none of
  these reproduced):
  - whichever way it answers: `topo`
    `boolean/reduce.rs`'s read at the corners, `contact_verify`'s
    `contact_tangent_second_order_at`; `geom-brep` `locus`'s section
    reading, `certify`'s `named_by_parallelism`. Each says so at
    its site (`cover::holds_points` and `reach`'s `REACH_FOLD_BINDS` were
    listed here and are not such: each picks between bounds that are sound
    either way, what is decided at the one taken is on the record, and an
    open point stands. Neither leaves a verdict since PR 11871);
  - on one arm: the Zero arm of `boolean/join.rs`'s nearest-sign check
    (which says so); `cover`'s `constraint` and `sphere_window` where
    they answer `None`; `boolean/point_touch.rs` where nothing touches;
    `boolean/mod.rs` where a table is not built;
    `curve_face::carrier_distance`'s run that is not on;
    `curve_pair::span`'s `clear_by` where it does not clear;
    `geom::one_foot`'s held end that is not one, and its farthest foot;
    `period`'s `not_over` and `containment`'s arc turn, decided at the
    sup.

  They need an answer recorded under a name of their own before that
  door can change.
- **What that search could not match**: a run whose record is dropped
  whole (`detached` with its recording let go, `trial`, `unlogged`),
  which leaves its answer no trace at all; a caller that hands the
  record on for another function to splice (`curve_pair.rs`'s
  `PlaceRead`, `contact_verify`'s `sag_logs`, both read by following
  them); and the ladders' kept rungs, spliced inside `ladder` for the 56
  sites counted above.
- **The ladders' fix is `ladder`'s `Held`**, which holds every rung's
  run, the answering one's included. It could drop them all and record
  the ladder's answer once, given a question's name and an answer that
  states its verdicts (`k_stats::Answer`, which
  `k_stats::read_in_turn_with` records). The held runs move site by
  site.
- Moved: `curve_pair::span`'s `read` and `place`, `Foot::on_carrier`,
  and `containment`'s `hit`. Left in that module: `place_root` and
  `clear_by`, and `curve_pair.rs`'s `PlaceRead`.

- 2026-12-24 — **Dispatched (ATTEMPTS), letter H, dual**: one change in
  `ladder`'s `Held` reaches 58 sites, and dropping a verdict that is an
  answer's only trace is a wrong certificate. In two parts, each its own
  PR: first every ladder and held run sorted by what its record is for,
  with `ladder`'s own door; then the sites, moved in groups.
- 2026-12-24 — **Part 1 (PR 10501): the door, and every site sorted.** The
  sorted table is in that PR's body. What it corrects here:
  - **The counts.** 77 ladders, not 58: the search above misses `Any`
    reached through `read_identity` (11) and `argmin_decided` (8). 81 runs
    held by hand, 20 of them the answer's only trace on some arm, 16 a
    route that another logged reading answers.
  - **The fix is not `ladder`'s `Held`.** At about a dozen of the 58 the
    answer is written beside the climb, where `Held` never sees it
    (`pole_side`'s circulations, `bounds_overlap`'s ties, `pairs_parity`'s
    count, `sides_turn`, `cycles_wrap`, `probe_vertices`, `link::place`,
    `proper_crossings`, `arc_arc`, `carried_alike`, `unheld_walk`,
    `insides_at`). The other eighteen of the thirty return the climb's own
    answer, which is more than a yes or a no. Either way the question is
    larger than the climb, so the door is `k_stats::asked` around it, with
    `ladder::climb_any` and `climb_every` over it for a yes or a no.
  - **Six of the twenty-five yes-or-no ladders hand back which item
    answered**: `blocked`, `held_cut`, `wedges_overlap` (both),
    `gaps_apart`, `walls_cross`, `face_crossings`. `climb_any` gives them
    the yes alone. Each uses the item to name a refusal, traced for
    `face_crossings`, whose production reader takes the window's `why`
    into one; the others are by their docs and are traced as they move.
  - Moved: `profile`'s `point_in_loop` (the plate above certifies in 1
    leaf at both distances), `rays_within`, `any_corner_meets`,
    `pole_side`, `partner_side`, `settle_in_face`.
  - **Part 2 is done when** no `Answering::Any` climb compiles outside a
    question (a token that only the door hands out; else `any-climb-pins`
    holds it), and each moved site has a box-against-members row as
    `topo`'s `ladder_question_rows` and `piece_held_rows` have.
  - What a question's record owes, from the review of PR 10501: a refusal
    with no escalation is recorded (`DoorRead::Unanswered`), every answer
    states names whose signs turn (`test_support::first_parting`), and
    every name has words where `topo::decision_words` can say them.
- 2026-12-24 — **a parting measured in `topo`, where neither build used what
  they part on**: `stands::ladder`, the witnesses of a shell's side (PR 10137's
  lane, traced on one draw of a build of its `c911669b1b`). A `subtract` asks for
  it in `join::resolve_roles_geometric`, through `shell_witness::complex_side`.

  | | the witness on the boundary | then |
  |---|---|---|
  | the nominal | the first face that holds it reads it on an edge: `Witness::On`, `Rung::Passes` | the next witness |
  | the box | undecided at that edge, and again from the face across it: `Rung::InBand` | the same next witness |

  Both take the side from one later witness. The nominal's `On` is a definite
  answer that the ladder passes over, since it asks for a side. So the question
  is which witness it rests on, and the records part on one that neither
  build rested on, with nothing open: the leaf is refused and never split. 18
  of 400 random pairs of blocks parted with nothing open there. In the eight
  looked at, the first difference is
  `LoopRead::PolygonBoundary` Zero at `f64` against
  `SolidPointRead::OnPlane` over the box, and ten more on another family have
  `LoopRead::PolygonSegment` in its place. That build read an edge wider than
  main does. PR 10137 as it landed reads it narrower, and none of the 400 parts
  so. PR 10267 cures the same shape at another reader. (BOXFINISH)
- 2026-12-24 — **Part 2, its first group** (`attempts/ladder-sites`): fifteen
  sites. `rim_exists`, `meets_axis`, `sides_turn`, `group_nappe`,
  `ringed_by`, `off_face`, `ball_clear_at`, `crescent`, `sector_overlap`
  (over `bounds_overlap`, whose tied pairs no two verdicts can state),
  `loop_circle`, `certify_plane`, `rim_pinned`, `point_in_solid_faces`, and
  the boundary pre-passes `ray_walk::any_segment` and
  `Region::on_boundary`. Each has a row that draws boxes and reads every
  member (`geom_core::test_support::members`), and each row is red where the
  door leaves its route on the record **and where a fault is planted at the
  site itself** (a reading in band dropped and read as one that decided),
  which is what every later group's row owes too. For the rest:
  - **An agreement is no theorem over a box.** `group_nappe` answered past a
    face it had not decided, since the faces of a chart agree. A member may
    read that face across the apex and refuse, so a leaf certified past
    it (460 of 1,994 boxes that answered). PR 10913 cured it by itself:
    every face decides, or none answers. The other readers of `climb_agreeing` had the
    same hole, and the ladder now closes it for them all
    (`attempts/agreeing-door`): over a box it answers past a kept rung only
    where every reading that rung left is a terminal sliver, so that each
    member leaves it undecided too. Before, a box passed over a rung that some
    member decides against the rest: 53 of 4,446 boxes of two rims, 15 of 188
    of a ring's corners, 37 of 184 of a cycle in a cylinder's face
    (`one_region`), 1,107 of 4,419 of a complex's witnesses. The record does
    not catch it: all of the ring's and the cycle's wrong boxes, and 93 of the
    witnesses', leave the verdicts of their middle member. **The at-rest gate
    certified falsely by it**:
    `validate_geometric` answered Ok over a box where a cavity crosses its
    block's wall at a member that it refuses. No document drive was seen to
    reach it. A caller states
    no reason, since the reasons did not hold: a ring that crosses its loop is
    check 9's to refuse, which has no contact arm off a plane or on a spline's
    edge. `climb_differing` keeps no rung past an agreement. A rung kept on no
    margin leaves the ladder open over a box, and is answered past at a
    point.
  - **An open ladder leaves nothing final** (the review of PR 11053): the
    driver refuses a leaf outright at a terminal sliver and at a parting, so
    the kept readings are left as ones a split may decide, and a rung open on
    no margin is named as an unread candidate of the search `agreeing_rungs`.
  - **No row of their own**, so main's rule put back turns nothing red there:
    `climb_agreeing`'s callers in `boolean/join.rs`, `boolean/sectors.rs`,
    `chord_join.rs`, `link/second_order.rs` and, new on main,
    `boolean/reduce.rs` (`off_the_rim`).
  - **Two readings the ladder never sees**: `one_region::door_side` maps
    `RegionRayExhausted` to a pass, and check 10 goes on past
    `EveryInside::Unread` with no trace (a documented residue).
  - A box beside a spline top's trim stays open at every width
    (`a-spline-carriers-walk-ends-on-a-reading-of-a-cell-it-quartered`).
  - **A row has to pose the kept rung.** Five of them were green under a
    broken door until their poses held a reading in band ahead of one that
    answers, so run each new row against such a door.
  - **A row asks its site alone.** Read through a larger question, a fault
    at the site was hidden by what the larger one read after it (a ray, a
    region's interior), so `before_rays` is a function of its own and the
    wall's row calls `Region::on_boundary`.
  - `point_in_solid_faces`' pre-pass (`before_rays`) records the side alone,
    over every face or those near the point (PR 10657's query). What building
    a face decided is on no record: which faces are built is the route, and a
    closure decided over a box is decided so at every member. What building
    one left undecided goes on the record of each reading of it
    (`k_stats::undecided_in`), since a query keeps the geometry past the ray
    that built it.
  - `census.rs`'s ladders can move now that PR 10267 has landed.
- 2026-12-25 — **Part 2, its second group** (`attempts/ladder-sites-2`):
  the Boolean's small ones, five sites. `blocked`, `pieces_hold`,
  `read_loop_tube`'s crossing, `one_run`'s ends (`ends_apart`) and
  `face_crossings`' windows (`first_held`). Each row is red under a reading
  in band dropped at its site.
  - `held_cut`, `unheld_walk` and `some_piece_wholly` keep their climbs, each
    read only inside one of these questions.
  - *Not yet*: `pieced_arc`'s `contact`. A region's `on_boundary` covers one of
    its readers, and `containment`'s `LoopEdge::contact` reads it outside any
    question, from `CarrierLoop::place_off` and from `carrier_walk`'s
    `Boundary::Verdict`. It can only part a record.
  - `junction_end_boundary_clear` keeps no rung, as its marker proves, so
    there is nothing for a question to drop.
  - The two that hand back which item answered were traced: `choose_starts`
    takes `blocked`'s owner into its refusal alone, and `reduce` takes the
    window's `why` into one. Each asks for the item beside the answer.
  - `blocked` over a box answers yes past a run that a member refuses, by either
    of two faults. No choice of starts rests on a yes, so no Boolean certifies
    by it
    (`a-boxs-blocked-run-is-answered-past-where-a-member-refuses-two-pieces-on-one-segment`,
    P3).
  - `face_crossings` asks only where there is a window, so that its record
    states whether there was one, which its reader goes on from.
- 2026-12-25 — **Part 2, its third group, `census.rs`** (`attempts/ladder-sites-3`):
  `line_holds_another_edge`, `wedges_overlap`, `shared_edge_run`,
  `planar_interiors_meet`, `meeting_witness` (two names, one for each caller),
  `arc_interiors_meet`, `face_interiors_meet` and `probe_vertices`. Each has a
  box row that is red under an undecided reading dropped at its site.
  - `arc_interiors_meet`'s cuts are read ahead of its pieces and are inside its
    question. A yes answers past an unread cut, and a no does not.
  - `face_interiors_meet` is one question of two attempts, the search for a
    place and then the pieces. No answer moved, and 38 of 8,831 boxes that
    answered beside an open search are closed by it. The two never disagreed at a
    point, in the readings where both say something. On a plane, near
    tangencies, lenses and shared corners, 3,736 where both find a meeting and
    2,088 where neither does; on one cylinder 840 and 508, on one sphere 398 and
    142 (`a_place_found_is_never_a_meeting_the_pieces_deny`,
    `curved_attempt_rows`).
  - A piece's own undecided rung matters at a point: dropped, the pieces deny a
    place found. No drawn box shows it.
  - A corner with no point, and a kernel's fault that the search for a place
    meets, end their question at once.
  - `probe_vertices` passes a vertex on another finding's word. Where that left
    no escalation the record did not say so, and it is named as unread now.
  - A body's curves certify only over a box narrower than about a tenth of the
    band's zero either way, so those rows draw their places about the band's
    edges (`turning`): with the harness's own widths few bodies build, and with
    its own places no reading turns.
- 2026-12-26 — **Part 2, the third group's second PR** (`attempts/ladder-sites-4`):
  the three readers whose answer is a side.
  - `insides_at` asks whether the witness lies on any other shell, and where it
    lies on none, one question for each shell: a solid may have more shells than
    one answer can state.
  - `shell_side`, and `side_of_a_loop_the_division_does_not_cross` for its two
    readers (`ring_side`, `rehome`), answer the side. Each rests on a premise
    of its caller's, that the plane or the cut does not cross the thing asked
    about, and each row's poses keep it. A vertex that no verdict was cached for
    is asserted against in `shell_side`.
  - `rehome` can be posed over a box: its reading of a vertex is a function of
    its own (`ring_vertex_rung`), asked of a face and points about its edge.
- 2026-12-26 — **Part 2, the fourth group, outside `topo`** (`attempts/ladder-answers-1`):
  `chart_singularity`'s `Sides::holds` and `sphere_region_material_sign`, a
  question each.
  - `Sides::holds` kept a loop's walk that it could not read, for the next point
    of the same face, so what it left undecided was on the first point's reading
    alone. It is walked again now (`an_undecided_walk_is_on_each_points_question`).
    That is a guard and repairs nothing: only `locate` asks two points of one
    `Sides`, for the STEP import, at `f64`.
  - A spindle sheet off its apexes reaches `Sides::holds` in a drive: a barrel on a
    shaft whose foot stands in a block
    (`a_barrel_on_a_shaft_certifies_over_its_height_in_a_block_interval`).
  - `profile`'s two (`arc_arc`'s ends, `touches_past_corners`) need nothing:
    their one reader is `judge_pair`'s question (`Gate::SegmentsMeet`).
  - `edge_wedge`'s `carry` owes nothing now: `covers` logs one verdict for a
    span once it is carried (ledger row F95).
- 2026-12-24 — **another parting with nothing open, in `geom-brep`**:
  `curve_pair::pose`'s `beside` asks `EdgePairPose::Overlap` in a held attempt,
  and where that is undecided it answers "neither beside nor end to end" and the
  record is spliced superseded, so the reading leaves no trace. A flush union
  over a corner's slide read Zero there at the nominal and nothing over the box
  (`a-flush-unions-record-parts-where-an-edges-end-moves-along-its-own-line`).
  That pair's overlap is decided on its bare length since, and no longer shows it. The answer
  that an undecided overlap gives is still left out of the record. (BOXFINISH)
- 2026-12-25 — **`stands::ladder` as `shell_witness::complex_side` reads it is
  one question** (BOXFINISH, `ShellWitnessRead::Side`): the parting measured
  above, of 2026-12-24. Its answer is a side, or that no witness found one,
  which its callers go on from; with a witness refused and none that finds a
  side it stands unanswered. **What the search for a face's point left undecided
  goes only where that point reads a side** (`stands::Route::Dropped`): the
  premise is about the points off the boundary, so a point that lies on it
  answers for no other. Rows: `boolean/shell_witness/complex_side_rows.rs`. Left as they are:
  `stands::witness_insides`, which asks no one question and keeps its route
  (`Route::Kept`), and `ladder_agreeing`, which checks the premise. (BOXFINISH)
- 2026-12-26 — **a parting that refused a whole study, in `rim_wedge::same_circle`,
  and the door for an identity ladder** (TALLY, PR 11416). The tour's cut plate has two
  holes of one nominal radius. Whether their rims are one circle reads the radii
  first: Zero at the nominal, open or signed over a box, whatever the centres 3.1 mm
  apart then answer. 0 of the study's 512 leaves certified for it.
  - `ladder::ask_identity` is `read_identity` inside a question, which records only
    whether the two are one, and hands back that and the joint margin. `rim_pinned`
    asks through it too. `certify_plane` keeps its own question, since its refusal
    names which datum is off the plane.
  - `read_identity`'s callers that are still raw: `carrier_eq`'s `data_rungs`
    (sphere, cylinder, cone), `torus_coincidence::tori_coincide`,
    `variety::read_piece` (from `census::line_on_quadric_carrier` and `slit`),
    `curve_pair::pose`'s `one_line`, and `pcurve_cache`'s three. Read, and none
    measured to part.
  - **Another site, measured open and not moved: `curve_face::pose`'s
    `harmonic_constant_as`.** A counterbore of radius 0.6 mm over a bore of 0.4 mm
    slides off its axis by up to 1.5 µm. `EdgeFacePose::Coaxial` is read ahead of the
    extremes and stays undecided over the box ([0, 1.5e-6] m), and `Ok(_) | Err(_)`
    goes on to the extremes, which can decide the same carrier. A drive of four
    leaves certifies 2 and refuses 2 on the budget there. It is an attempt ladder
    written by hand, so `any-climb-pins` does not hold it. That the extremes answer
    alike at every member of that box was not checked.
- 2026-12-26 — **`contact_verify`'s table at the two ends of a run is narrowed, not gone**
  (`at_both_ends`): where the two ends answer and record alike the near one is dropped (F99). Where
  they answer alike and record apart, as two refusals in band can, it is still
  spliced superseded, so the site keeps its citation of this row. (BOXFINISH)
- 2026-12-27 — **a run's walk within the band is one question** (`EndRunRead::Throughout`,
  `curve_face::carrier_distance::recorded_run`), for its three readers: the end rule, `between` and
  `run_on_curve`. A definite answer leaves one verdict and none of the bounds that were halved on the way.
  An undecided run is no answer, so its readings are still spliced, superseded where the reader refuses on
  what it is handed, and the site keeps its citation of this row. (BOXFINISH,
  `boxfinish/an-ends-run-is-one-question`)
- 2026-12-29 — **What is left, counted again on main** (`ab736d73a7`, by reading and by a
  search of callers; not each caller traced). A site is left where it goes past an
  undecided reading outside any question of the reader door.
  - **Written, not merged** (`attempts/ladder-answers-1`, then `-2`): `chart_singularity`'s
    `Sides::holds`, `sphere_region_material_sign`; `cycles_wrap`, `walls_cross`,
    `pairs_parity`, `gaps_apart`, `carried_alike`, and `link`'s `place`.
  - **`climb_paths` and `path_ring_side`** (`chord_join`), by themselves: a draw of
    two decided paths that differ comes first. If a member can have them differ, it is
    an agreeing ladder.
  - **The rest that go past any kept reading**: `either_has_width` (`chord_join`),
    `proper_crossings` (`chart_region`, whose `touches` is set beside the climb and has
    to be in the answer), `link::arc::common` with `common_from`,
    `face_nappe_reading` (its marker is a proof), `one_smooth_line` (`dihedral_side`),
    and `solid_contain::held_by` for `place` alone, its other reader being off the
    record (ledger row F101).
  - **The eight agreeing ladders leave this row** for
    `eight-agreeing-ladders-stand-outside-a-question` (P3), which says what each
    costs: the ladder itself parts no leaf.
  - **Held by hand and citing this row: 27, read one by one**, nothing measured. A box may
    go past an undecided reading and answer another way with nothing open, while its witness
    decided that reading and has it on its record. The shape allows it at 16:
    `contact::gathered`, `carrier_distance::superseded`, `curve_pair`'s `read_crossing`,
    `locus_of`, `outline_apart::read_past`, `foot_read_at`, `period`'s `not_over`,
    `both_reach_a_touch`, `coaxial_circle_typed`, `pair_verdict`, `wrap_band`,
    `tangent_table_at`, `tangent_pass`, `at_both_ends` (it supersedes on any two ends that
    answer alike, two decided rulings among them), `cover::constraint` and
    `release::settled`. They stay until partings with nothing open are counted over the
    corpus drives, and only a site that shows one moves. The other 11 leave this row, each
    with its reason said at the site (*Not yet*): `certify`'s four and `verify_distinct`
    only name or make a refusal; `first_pair` passes a decided Zero alone; `touch_of` and
    `wall_comes_back` name or keep what was open; `matched_area` names nothing where a later
    vertex is decided apart, and its caller's question (`ChartRegionRead::Shared`) drops
    that attempt's verdicts; `mesh`'s two splice whole.
  - **Known and left**: `pieced_arc`'s `contact`, `stands::witness_insides`, and
    `curve_pair::pose`'s `run_left_open`, the router's.
  - **Owe nothing**: `edge_wedge`'s `carry` (F95: `covers` logs one verdict a span),
    `link::second_order`'s `thorns` (an unread pair ends it, so none is kept), and
    `junction_end_boundary_clear` (its marker proves it).
- 2026-12-29 — **Part 2, the fourth group, in `topo`** (`attempts/ladder-answers-2`): six
  questions, `cycles_wrap` (`ShellRead::GroupWraps`), `walls_cross`
  (`MovedWallsCross`), `pairs_parity` (`RingPathRead::Parity`), `gaps_apart`
  (`ReplaceFaceRead::GapPast`), `carried_alike` (`CarriedAlike`) and `link`'s `place`
  (`LinkRead::InSector`). Each has a box row, red under a reading in band dropped at
  its site.
  - The parity and the place have three answers, and each is a verdict of its own. A
    place asked inside an attempt that is given up leaves nothing
    (`a_place_is_told_apart_and_goes_with_the_attempt_that_asked_it`).
  - At `carried_alike`'s two sides a fault that passes a side in band cannot answer: it
    has no image, and the next step panics on it. One that reads it as a side with no
    image does, and turns the row red.
  - *Left as it is*: `place` reads both turns of a wedge at once, so a wedge that one
    turn rules out leaves the other's reading open beside the answer, and a leaf is
    split for it. It was so before.
  - **A question refused on no margin leaves `DoorRead::Unanswered`, which ends a drive
    at its witness, and that is owed only where a box's width may have lost the
    reading.** Without a question the refusal left nothing. `place` is refused so at a
    corner's own point, its callers go past it and answer, and a gap held at nought
    between two cells that touch was refused at every width (PR 12244's review; on no
    main). `AttemptEnd::Decided` is a site's claim that every member is refused alike,
    and leaves nothing. `place` makes it by `Unsettled::lost_over_a_box`, and
    `pairs_parity` for a piece of no length. Rows:
    `a_refusal_that_every_member_shares_leaves_nothing_open`,
    `a_box_refused_with_nothing_open_is_refused_at_every_member`, and the drive
    `a_gap_held_at_nought_between_cells_that_touch_certifies_interval`.
