# Review r2 of PR 7942 (`oneround/sector-departure`) at `9ddf29ccd9`

Reviewer lane r2, branch `oneround/sector-departure-review-r2`. Brief: `analysis/oneround/sector-departure/review-brief.md` at `b7b4f6a487`. I did not fetch, read or glimpse anything of the other reviewer's.

## Verdict: NOT-MERGEABLE-AS-IS

The record, the arm type and the door are built as described, the suites do not move, and the gates are green. But the unit also changes **what tier 3's pinch corners, the census's overlap corners and the split's cone corners decide**, which the PR body does not say and its measurement could not see, and that change makes a body the merge base accepts refuse on the head (M1, a red probe on a body). By the row's own acceptance that goes to the owner before the unit lands. M2 is the brief's main question answered on a body: a definite first-order sign of this unit's is false of the extent, on the head and on the base alike.

Every count below says what it is judged against. "Head" is `9ddf29ccd9`; "base" is the merge base `d141a178a7`.

## MAJOR

### M1. Tier 3 newly refuses a pinched face, on a second-order sign that is no point's stand-off. DEMONSTRATED, sure.

`validate::wedge_holds_named` was its own predicate on the base: first-order signs only, a direction along a bound "not inside", a cusp "not read" (`git show d141a178a7:crates/topo/src/validate.rs`, `wedge_holds_named`). On the head it is `corner_holds(...) == Holds::In` (`crates/topo/src/validate.rs:9232`), and `corner_holds` reads a direction that leaves along a bound **one order down**: `parting(κ − κ_b, û, l)`, that is `(κ − κ_b)·û·l²/2` at the lesser reach (`crates/topo/src/star/corner.rs:219-231`, `236-243`). So three callers that never read curvature now do: tier 3's pinch corners (`validate.rs:9151`), the census's overlap corners (`census.rs:1846`) and the split's cone corners (`splitting/section_cones.rs:199`).

**What that bound from below is a bound of:** nothing. `l` is the lesser of two far distances from the vertex; `κ`, `κ_b` are the two curvatures AT the vertex. `Δκ·l²/2` is the height difference of the two osculating circles at chord `l`. It is the edges' own separation only where both are circles. For an ellipse the curvature at the vertex says nothing about the edge at distance `l`.

**The body** (`crates/topo/src/validate.rs`, `tests::review_r2::probe_parting_reads_an_osculating_circle_into_the_corner`, on my branch). A planar lamina whose one loop passes `P = (0,0)` twice:

- corner A, between the line `x = 0` arriving and an arc `E` leaving along `+x`, the face above `E`. `E` is the ellipse of semi-axes 10 (along x) and 1, from the end of its minor axis: curvature 0.01 at `P`, running to `x = 5`;
- the second pass along a circle through `P` tangent to the x axis, curvature `0.01 + 1e-8`, the face below it, running to `x = ±5`.

What is true (computed in the probe over 500,000 stations): the circle stands above the ellipse, inside corner A, only for `x < 0.02`, by at most **5.1e-13**; past that the ellipse rises away from it, **8.9e-3** above the circle at `x = 5`. The circle is outside corner A over the part where both run. The face is a valid pinch at any band above 1e-12.

| | check 9 says |
|---|---|
| base `d141a178a7` | `[]` (passes) |
| head `9ddf29ccd9` | `PinchCornerCrossed` on both faces of the lamina |
| head, control (`δ = −1e-8`) | `[]` |

The head's reading: first-order side Zero, straight Positive, then `Δκ·l²/2 = 1e-8 · 5² / 2 = 1.25e-7`, Positive, "inside". Same at ε 1e-9 and 1e-12 (the probe is the only test of 7,023 present on both sides whose outcome moves, see "What I executed").

**Why the unit's measurement did not see it.** (a) The per-decision probe logged "the sign at the star's old lever beside the signs at both bounds" (PR body): it compares levers. Swapping `wedge_holds_named`'s body for another predicate is not a lever move and cannot show there. (b) The author's own table (`analysis/oneround/sector-departure/probe-1e-9.md`) lists `pinch_corner_bend` 379 decisions, carriers `line` only; `split_cone_corner_bend` 100, `line` only; `pm_census_overlap_corner_bend` **59,461** decisions, circles among them. None of those predicates exists on the base, so each of those decisions is a new reading, and the curved pinch case is reached by no suite body in five crates. (c) Mutant `wedge_no_bend` (the wedge's three callers stripped of their bends, i.e. the base's behaviour at this point): **survives** the `ci` profile of `topo` and `geom-brep` (7,015 run, 0 red but my own probe-wiring row; judged against the unmutated head's 0).

**Not in the PR body.** It says "`validate::wedge_holds_named` is its reading as a `bool` (`Holds::In`)" and, under the defects row, "two implementations of one question: closed". It does not say that one of the two implementations read less than the other, nor that the three wedge callers therefore read something new. "No class of valid bodies newly refuses" is true of the suites and false of this body.

**The same reading on the cut's ground is on main alike**: `fate::corner_holds` had the parting on the base. So for the boolean this is no regression, and it is the same unsound sign: an ellipse edge against a circle (or another ellipse) leaving along it is decided by `Δκ·l²/2` at a length the curvature does not hold over. `Holds::Tied` is its Zero side: two edges whose curvatures read equal at the vertex are "coincide and never part", which the variant's own doc says is false for an ellipse against its osculating circle (`corner.rs:160-166`); `boolean/overlap.rs:618` acts on it as "the corners meet".

### M2. A definite first-order sign between two curved edges is false of the extent. DEMONSTRATED, sure. On main alike.

C7's own statement is right and this is its consequence on a body. The first-order sector signs are `sin θ · l`, `θ` between the two TANGENTS at the vertex, `l` the lesser far distance. The bound from below of a curved edge's reach bounds how far some point of the edge stands from the vertex. It bounds no point's stand-off from the other direction's line, because the edge leaves its tangent.

**The body** (`tests::review_r2::probe_tilt_reads_a_crossing_arc_into_the_corner`). The same pinched face, with `E` an arc of the circle of radius 2 bending down from `P`, and the second pass a circle of radius 1, also bending down, leaving `P` tilted `θ = 1e-6` above `E`'s tangent: the two arcs leave at a small angle and bend toward each other.

What is true: the second circle stands above `E` (inside corner A) only for arc length under `2θ/Δκ = 4e-6`, by at most **1.0e-12**; past that it is below `E`, by **0.35** at `x = 0.9`.

| | check 9 says |
|---|---|
| base | `PinchCornerCrossed` |
| head | `PinchCornerCrossed` |

Both read `sin θ · l ≈ 1e-6 · 0.95`, definite, "inside". So "no worse than main" holds for this reading: it is the same wrong refusal on both. What the head's type adds is a name (`CornerArm`, "the lever of a verdict on the turn between a corner's two bounds, used over the part where both run") for a product that decides neither a Zero over that part (two tangent arcs with `θ = 0` part by `Δκ·l²/2`) nor a definite sign over it (this body). Between two line edges it is exact. The repair text on PR 7948 says as much; nothing in this unit's types tells a line corner's arm from a curved one's.

**Where the head IS worse than main on a curved edge:** M1 (the wedge callers' new second-order reading), and nowhere else that I found. Where it is better: an arc past a half turn, and an ellipse, are levered at the reach and not the diameter (the author's worked pose; I did not re-derive it).

## MINOR

### m1. Two reaches read from different points panic through a public constructor. DEMONSTRATED at the door, likely that it is the wrong kind of failure; unsure whether a third caller is reachable.

`geom_brep::sector_shape::CornerArm::of` and `beside_divider` are `pub` and `assert!` (`crates/geom-brep/src/sector_shape.rs:196`, `226`). Probe `review_r2_arm_probes::probe_an_arm_from_points_one_ulp_apart`: two reaches minted through the public mint from `1.7144164703288824` and `…827` (the census's own pair): **panic**.

`docs/DESIGN.md` D9: "a bug panics, as early as it is detectable; an input never panics and gets a typed refusal" (line 274) and "No input should be able to lead to a known panic" (2217). The condition was reached from INPUT twice while this unit was built (two solids' vertices an ulp apart; two operands' vertices within the band), by rows that happened to hold such poses. That is evidence the condition is input-shaped. The check is by tag: nothing in a caller's types says its reaches share a point, so the next caller is found the same way, by a pose.

A candidate I could not close either way: `boolean/overlap.rs:634-651` (`piece_witness`). `mine` is read from `q` (`half_plane(x.0, he, q)`, `piece_reach_bounds(.., p)` at `:563`); for `FaceContainment::OnVertex(v)` the other face's corners are read from the vertex's own point (`vertex_corners` → `fate::departure` → `Departure::of`, `:478-501`). `place` holds `q` in the band of `v`, not at it. If `place` ever answers `OnVertex` for a piece's middle, `corners_meet` asserts. The comment says `q` is "a point inside it that no cut of `y`'s boundary reaches"; I did not build a pose and did not show it unreachable.

### m2. The arm type's three conditions hold less than the body says. DEMONSTRATED, sure.

- **(iii) "no accessor".** `CornerArm::decide` is `pub` and hands its closure the `Lever` at each bound. Probe `probe_the_arms_lengths_leave_through_its_own_door` reads both lengths out. They are also `a.bounds().min(b.bounds())`: `EdgeReach::bounds` (`extent.rs:902`) and `LeverBounds::min` are public. The `compile_fail` doctest (`sector_shape.rs:172`) pins that a private field is private and carries no error code, so it passes for any compile error.
- **(ii) "one mint".** `EdgeReach::of_edge(carrier, span, vertex, above)` returns `Exact(above)` for a line or a circle: the reach IS the argument. Probe `probe_the_one_mint_takes_a_line_reach_as_an_argument`: a unit segment minted with `Lever::session_box()` reaches 1000, `Exact`. `vertex` is not checked to be a point of the edge. What makes a reach the edge's is the two callers in `topo/src/cover.rs`, held by a ledger line, not by the type.
- **`EdgeReach` is attached to directions that are not that edge.** `census.rs:2941` gives each SHEET direction (square to the edge, in a face) the edge's own reach; `census.rs:2232` gives a line direction "the corner's first bound's" reach; `corner.rs:91` (`reversed`) gives the direction back along an edge from an interior point the whole edge's far distance, labelled `Exact`, where the edge runs that way only to its nearer end (`census.rs:1960-1983`, `census/curved.rs:216`).

On the brief's question (would a sealed trait or predicates in `topo` be simpler): I offer no design. What I can say is that the type as built does not hold (iii) at all and holds (ii) by its callers.

### m3. `read_from` re-homes any reach to any point, and the door does not add what the datum reads there. DEMONSTRATED for the first half, BY-INSPECTION for the second; sure / likely.

- `EdgeReach::read_from(at)` is `pub`, takes any `at`, and nobody asks how far (`extent.rs:921`; its one production caller `corner.rs:107`, reached from `fate.rs:644` with `at_point` a vertex of the `at: &[VertexKey]` its caller hands in). Probe `probe_read_from_silences_the_pivot_check_at_any_distance`: two reaches 1000 apart make an arm, bounds `[0, 1000]`. The widening itself is sound from both sides (the triangle inequality); a far `at` degrades to a bound from below of 0, so to a straddle or an agreed Zero, not to a wrong definite sign.
- Only the reach is re-read. The direction and the bend stay the other vertex's (`placed_at` touches `reach` alone; the census's `Leaving { reach, ..d }`, `census.rs:2031`, likewise). The door decides `x·l` alone (`extent.rs:1014-1035`): the offset between the two points, up to the band at `fate::places`, is what the datum reads at the site and is not in the sum. So on this ground the door decides the two apart (C6's second question). Within one vertex the offset is zero and the product is the whole sum.
- Two mechanisms for one defect: the census re-mints from `q` (exact for a line or a circle), the cut widens. No reason is given why the cut cannot re-mint from the corner's point too.
- **Rows.** Mutant `unwidened` (the bounds kept, the tag moved): red only on `geom-brep sector_shape::tests::a_reach_read_from_another_point_widens_by_their_distance`, the function's own unit row. Mutant `no_placed_at`: **survives** `topo` + `geom-brep` `ci`. So in those two crates no body row is red on an unwidened re-read or on its absence; the author names one `sweep` row, which I did not run.

### m4. The cut's corner predicate became lazy, and no fate row pins it. BY-INSPECTION plus a mutant, sure.

On the base `fate::corner_holds` read both sides with `?` before the turn (`git show d141a178a7:crates/topo/src/boolean/fate.rs`, the deleted body). On the head a side the turn does not need "refuses nothing" (`corner.rs:255-272`). The PR body calls this "the old wedge's laziness, kept". For the wedge it is kept. For the cut's fate, its overlap and `piece_beside` it is **new**: readings that refused on the base now answer `In` or `Out`. Each such answer is logically sound if its signs are. It is still a class of moved outcomes on the boolean's ground that the body does not report. Mutant `eager` (both sides read before the turn): red only on `topo validate::tests::wedge_holds_escalates_in_band_only`; no fate, overlap or sweep-free boolean row in `topo` goes red.

### m5. After the sibling unit lands, three lines of its new rows do not compile against this unit, and one claim of the body is false. DEMONSTRATED by reading, sure.

Sibling head read: `7630072845`, only `crates/topo/src/splitting/parallel_face_rows.rs` (its first 30 lines and the three lines below) and `rules.rs` at the four names.

- `geom_brep::normal_alignment(COPLANAR, plane.normal.get(), n_top, sector.arm, band)`: reads `Sector::arm` as a `Lever`. Here it is a `CornerArm` with no length out. The row is built to show what the sector's arm decides against the face's reach, so it needs the arm AS A LENGTH. The body's "No site on this ground needs an arm as a length" and "no second whole-face coupling site" both stop being true; the only translations are `sector.seam` (the old lever, a seam this unit calls temporary) or the closure of m2.
- `star.bounds[k].real && star.bounds[k].dir.y == 0.0` and `let ruling = star.bounds[short].dir;`: `real` is a method here, `dir` a `UnitVec3`.
- `rules.rs`'s three sites are textually the base's on the sibling and merge as this unit changed them.

### m6. Census readers levered at a length that is not the extent the turn moves. BY-INSPECTION, likely. On main alike.

- **The line wedge** (`census.rs:2897-2907`, C9's "the whole edge, the edge's length"). The turn is about the edge's line. A tilt about a line moves a point by the tilt times its distance FROM THAT LINE: the face's width off the edge, not the edge's length. A face 10 long and 1e-3 wide reads a dihedral of 1e-9 rad as `1e-8`, definite, where no point of it stands more than `1e-12` off the other sheet. The base levered at `e.len` too.
- **A corner at an interior point of a line edge** (`census.rs:1960-1983`): both ways along the edge carry the far distance from `q` of the WHOLE edge, `Exact`. The head's lever is shorter than the base's (the edge's length) and still not the short side's.

This is the reader C9 asks for: it acts on a turn over an extent its lever does not measure. I did not build a body.

### m7. The defects row closes items its own acceptance does not let it close. BY-INSPECTION, sure.

The row says "closed" means "names the row that is red on the old behaviour".

- `p + along`: "closed … **No row reaches it**". Closed without a row.
- "two implementations of one question: closed", pinned by `a_side_is_levered_at_the_lesser_reach`. That row pins a lever. Nothing pins that the two implementations decided the same thing, and they did not (M1, m4).
- `SlitTips`' key, "wrong answer not shown": the row says "was not checked by a row: left standing here, by inspection". It is an absence of a search, not a search that found nothing. I did not search either.
- `SectorFault::UnderflowedChord` "cannot arise once a reach is read through the chord's prescale". The row for it (`geom-brep sector_shape::tests::a_chord_out_of_the_squares_range_keeps_its_length`) builds its reach with `EdgeReach::of_chord`, which is `test-support` only. The production mint reads the cover's far distance and, for a curve, `(x − pivot).norm()` (`extent.rs:1067`), and the row's own first line asserts that `norm()` underflows there. Whether production keeps the length I did not trace (unsure); the row does not show it.

### m8. What the measurement leaves unshown. Sure.

- The per-decision probe was not re-taken on the frozen head and I did not re-take it (its instrument is not on the branch as code I could run in the time; `RUNS.md` has it as text). So unshown on the head: the lever ratios per site after the three conditions, and every decision through `read_from` and through the census's reach from `q`.
- By its design it cannot show M1 or m4 (it compares levers at `CornerArm::decide`).
- The author's "Unpinned" list should gain: a curved `pinch_corner_bend`, a curved `split_cone_corner_bend`, `beside_divider`'s arm (mutant `divider_bound_alone` **survives** `topo` + `geom-brep`), and `placed_at` within `topo`.

## NOTE

- **n1. C1, one record.** `Departure` is one record with one door (private fields, `Departure::of`; sure, by reading `star/departure.rs` whole). Inside it the old form survives beside the new: `Behind::CurvedEdge::extent` (the diameter) beside `reach`, `Divider::seam` and `Sector::seam` beside `Sector::arm`. Readers of `support()` outside tests: 13 call sites in 7 files; of `.seam`: 6 in 4 files (counted by `rg`, judged against the body's list, which names the same grounds). Each seam names its row at its site. Part B's row names `seam`, `tip_wraps`, `UnderflowedSectorChord` and the bisector; it does not name `AimReach::Bare` by that name.
- **n2. C6, monotone.** Every production call through the door (`rg` for `decide_at_lever`, `CornerArm::decide`, `decide_levered`: `corner.rs:215`, `:224`, `sector_shape.rs` (topo) `:179`, `:310`, `:382`, `:398`, `sector_shape.rs` (geom-brep) `:402`, `:416`, `:456`, `fate.rs:469`, and `offset_axial.rs`'s five, not this unit's) is `x·l` but `corner.rs:224`, the parting, `∝ l²`. None is non-monotone. Sure.
- **n3. C8, the divider.** A corner's arm along its divider is not in the face in general: in a triangle with two sides `a` from the vertex at angle `θ`, the bisector leaves the face at `a·cos(θ/2)`. At 170° the arm is 11 times the face's run along the divider. A Zero there is conservative; a definite sign is levered at a point outside the face. No body built; likely.
- **n4. C4, which levers moved.** (a) a vertex corner's sides: by the two ulps between vertex and `q`; (b) a line through an edge's interior: from the edge's length to its far distance from `q`, shorter by up to 2; (c) `Corner::middle`: from `a·b/(a+b)` against the other bound's own length (the base's `off(x, y)` levered at `y`) to `min(bound, min(a, b))`, longer or shorter by up to 2 or more. No suite row moves. I judged no moved outcome individually.
- **n5. C2/C9, `chart_normal_beside` and `held_at_corners`** read the corner's convexity over its neighbourhood (the positive cone of the bounds); I found no wrong lever there. `held_at_corners` reads line chords only, exact.
- **n6. A premise of the brief.** C7 reports the ruling "no worse than main there". That is right for the first-order signs and wrong for the three wedge callers (M1).

## Mutants

Each run: `cargo nextest run -p topo -p geom-brep --profile ci --no-fail-fast`, my probes filtered out, 7,015 tests, judged against the unmutated head (0 red). One row of mine, `geom-brep::all every_suite_file_is_aggregated`, is red in every run below for a reason of my own (my probe file was not yet declared in the aggregate when the mutant worktree was cut); it is not counted.

| mutant | whose | red rows |
|---|---|---|
| the wedge's callers stripped of their bends (`wedge_no_bend`) | mine | **none: survives** |
| `beside_divider` returns the bound's reach alone | mine | **none: survives** |
| `placed_at` does not re-read | mine | **none in these two crates: survives here** |
| both sides read before the turn (`eager`) | mine | 1: `validate::tests::wedge_holds_escalates_in_band_only` |
| `read_from` keeps the bounds (`unwidened`) | mine | 1: `sector_shape::tests::a_reach_read_from_another_point_widens_by_their_distance` |
| the census's sides keep their own vertex's reach (the census fix undone) | mine | 11, each the pivot panic: `census::arc_interiors` ×3, `coincident_line_wedges` ×3, `a_vertex_through_a_declared_seat`, `mate9_crossing_rung`, two `review_census` probes, `two_copies_filling_one_volume` |
| the bound from below alone (the door) | the author's | 12, every one a straddle row built at a stated arm (`fate::corner_bounds_rows` ×2, `offset_axial` ×6, the slit-tip row, the worked pose, `validate`'s and `geom-brep`'s both-bounds rows); no body |
| the bound from above alone | the author's | the same 12 |
| the pivot check removed | the author's | 1: `sector_shape::tests::an_arm_from_two_points_fails_loud`, the row that expects the panic; no body row moves without the check |
| a straddle served as Zero at a slit's tip | the author's | 1: `topo sector_shape::tests::at_a_slit_tip_a_straddle_is_no_whole_turn` |
| `CornerArm::of` takes its first reach alone, not the lesser (my spelling of "the greater reach") | the author's | 8: `geom-brep` `a_corners_arm_is_the_lesser_of_its_reaches`, `degenerate_arm_refuses_named`, `a_gate_refusal_is_the_funnels_escalation`, `a_chord_out_of_the_squares_range_keeps_its_length`; `topo` `a_cut_beside_a_long_bound_is_read_at_the_shorter_of_their_reaches`, `a_departure_known_from_both_sides_refuses_where_its_readings_disagree`, and two bodies, `shell_role_reader::a_boolean_leaving_a_turned_needle_builds_it_in_every_pose`, `sliver_shell_role::a_sliver_lump_six_bands_thick_refuses_at_the_strut_side_in_both_orders` |

Not re-planted: the diameter put back in the one mint.

Read against C11: the author's mutants are red as claimed. Three of them are red only on rows that state an arm outright (`CornerArm::fixture`, `Leaving::fixture`): no body in these two crates has an arm known only between two bounds whose bounds disagree, which is what the author's "3 straddles, all in rows built to straddle" also says.

## What I executed, and what I only read

**Executed** (this box, 4 cores; `CARGO_TARGET_DIR` per worktree, outside the checkout):

- `cargo nextest run -p topo -p geom-brep --profile ci`, head and base, ε 1e-9 and 1e-12. Head: 7,030 passed of 7,030 at 1e-9 before my probes were added. With my probes on both sides: 7,023 tests exist on both; **none of the unit's moves at either ε**; the one that moves is my parting probe (base PASS, head FAIL). Base red: my tilt probe only. Head red: my two probes only. `sweep`'s rows, `editor-core` and `step-import` were **not run**.
- My probes: two body rows in `crates/topo/src/validate.rs` (`tests::review_r2`), run on head and on base; four public-API rows in `crates/geom-brep/tests/review_r2_arm_probes.rs`.
- The mutants above.
- On a clean worktree at the frozen head: `cargo fmt --all --check` clean; `python3 scripts/work.py lint` ok (0 problems); `GATE_BASE=d141a178a7 scripts/run-gates.sh` exit 0; `cargo clippy -p topo -p geom-brep --all-targets --all-features -- -D warnings --force-warn clippy::disallowed_methods` clean.

**Not run:** clippy for the other nine crates of the scope; the doc gate; the recourse rosters (slow set); `sweep`, `editor-core`, `step-import` suites; ε 1e-6; mesh `--features budget`; the python suite; the demos' clippy; the per-decision probe. No hosted check was read.

**Only read:** `star/departure.rs`, `star/corner.rs`, `geom-brep/src/sector_shape.rs` (production part) whole; the diffs of `extent.rs`, `cover.rs`, `star/walk.rs`, `topo/src/sector_shape.rs`, `validate.rs`, `census.rs`, `census/curved.rs`, `boolean/fate.rs` (changed lines), and `boolean/overlap.rs`, `boolean/reduce.rs`, `splitting/section_cones.rs` around their calls. Not read: `boolean/sectors.rs`, `bound_side.rs`, `splitting/{insert,neighborhood,rules}.rs`, `sector_face.rs`, `ring_path.rs`, `rows.rs`, `recourse_roster.rs`, the gate ledgers' diffs.

**Helpers:** none.

## Style

Questions exercised: Q1 (prose sweep and a data sweep over `star/`, both `sector_shape.rs`, `extent.rs`, `cover.rs`), Q2, Q3, Q4, Q5, Q6, Q7. Q8 only in part: the largest files touched are `census.rs` (23,798 lines) and `validate.rs` (19,266); I read neither whole. I read `star/corner.rs` and `star/departure.rs` end to end.

- **S1 (Q1). Three spellings of "a direction with no reach of its own".** `AimReach::Divider(arm)`, `AimReach::Bare` (`corner.rs:145`, `CornerArm::of(bound, bound)`), and a borrowed `AimReach::Edge(w.from.reach)` (`census.rs:2236`), beside the census's sheets carrying their edge's reach (`census.rs:2941`). The unit closed "four forms of how an edge leaves a vertex" and minted these. Class: look at every `Leaving { .. reach: .. }` literal outside `star/` (`fate.rs:453`, `:1211`, `overlap.rs:571`, `:576`, `census.rs:1960`, `:2031`, `:2232`, `:2941`, `census/curved.rs:217`): nine hand-built records beside the "one door". Sure.
- **S2 (Q1). Two levers for one bound, now inside one record.** The body says `fate::Leaving` "beside the star's lever (two levers for one bound)" is closed. `Departure` holds `reach` and `Behind::CurvedEdge::extent`; `Sector` holds `arm` and `seam`. Temporary and named, but the same shape the unit closes. Sure.
- **S3 (Q4). A doc the change falsified.** `validate.rs:9020-9022`, on tier 3's residue: "two sides leaving along one tangent, and a cusp corner whose own two sides do: first order cannot order them" and so are "Silent". On the head two sides along one tangent are ordered one order down (M1). The code moved and the sentence did not; I think the sentence is the intended contract and the code drifted from it. Sure that it is stale, likely on which way.
- **S4 (Q2). Comments holding what nothing enforces.** `extent.rs:916-919` ("for a direction … placed against a corner at a point the band does not tell apart from it"); `extent.rs:986` ("`vertex`, a point of it"); `census.rs:2229` ("The line runs as far as the corner's first bound does"); `census.rs:2937` ("Each sheet runs the edge's length, and so does the direction read"). Likely.
- **S5 (Q3). Tests that cannot fail for production.** The `compile_fail` doctest with no error code (m2); the underflow row through `of_chord` (m7); `an_arm_from_two_points_fails_loud` pins the panic, which is the behaviour D9 asks not to be reachable. Likely.
- **S6 (Q5). Names against contents.** `EdgeReach`: "how far an edge reaches from the point it is read from", carried by sheets, dividers' neighbours and reversed directions (m2). `CornerArm`'s doc: "A Zero decided at an arm is a neighbourhood Zero: nothing parts within that part", false between two curved bounds (M2). `Holds::Tied`: "coincide and never part", with its own exception in the next clause. Sure.
- **S7 (Q6). Deviations.** The cut into parts A and B and the link: scheduled (two rows). The gate not added: scheduled (a row). mesh `--features budget` incomplete and the python suite not run: disclosed, **no schedule** and no statement of who runs them before the merge. The per-decision probe not re-taken on the final head: disclosed, unscheduled. Sure.
- **S8 (Q7).** `CornerArm { bounds, finite: bool, from: EdgeReach }`: a flag computed at construction beside the value it describes, and a whole `EdgeReach` (with bounds nobody reads) stored to remember a point; `beside_divider` then overwrites `from` with the bound. Not how I would hold either. `corner_holds` takes seven arguments, two of them closures, and returns through a `Result<Sign, E>` kept unread on purpose: hard to follow, and the place m4 hides. Unsure that it matters.
- **S9 (Q1, the structural-fix trap).** The unit closes "a vector scaled per bound" and keeps one as the link's seam (`census.rs:9950`, `departure.dir().get() * departure.support().lever().length()`), named and with a row. It closes "two corner implementations" by making one, and the one it kept decides more than the one it dropped (M1). Sure.

**Ratings**

- Idiom and structure: **3**. One record and one door, really; nine hand-built `Leaving` literals and three reach-less spellings beside them.
- Test quality: **2**. Three of my six mutants on what the unit changed survive two crates' suites, and the row for a removed fault runs a test-only constructor.
- Doc and comment honesty: **3**. Seams are named with their rows and the unpinned list is offered unasked; the wedge's change of meaning and the cut's new laziness are not in the body, and tier 3's residue doc is now false.
