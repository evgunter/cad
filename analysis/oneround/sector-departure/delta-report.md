# Delta read r2 of PR 7942 (`oneround/sector-departure`), the fix pass, at `200d80338f`

Reviewer lane r2, branch `oneround/sector-departure-review-r2`. Brief: `analysis/oneround/sector-departure-review/delta-brief.md` at `00c29c8bab`. I did not fetch, read or glimpse anything of the other reviewer's. Helpers: none. `CAD_FUZZ_SEED=20261204` on both sides of every comparison.

"Head" is `200d80338f`. "Merged base" is `5e2916dfda`, the head's merge base with its base branch. "Original base" is `d141a178a7`, the merge base of my first read.

## Verdict: NOT-MERGEABLE-AS-IS

The fix pass does what its table says on ten of eleven items, and both first-read MAJORs are answered: the three wedge callers decide my two pinch bodies as the base does, and the cut's corner reading is eager again. One thing stands in the way, and it is the one the brief asked me to build (E3): past a half turn the head serves a sector the base refuses, and on the body below the sign it serves is false of the arcs. By the brief's own rule that is a MAJOR. If the orchestrator rules it a row beside X9's (the same reading served by main a sixth of a turn-width further on), what is left is APPROVE-WITH-FIXES on D-m1 to D-m3.

## MAJOR

### D-M1 (E3). Past a half turn the head serves a sign main leaves in band, and on this body the sign is false. DEMONSTRATED, sure of the outcomes and of the geometry.

**The body** (`review_r2_e3::probe_e3_a_horn_at_an_arc_past_a_half_turn`; source `analysis/oneround/sector-departure/review-r2/delta/e3b.py`, pasted into `validate.rs`'s test module on each side). A square lamina less a circular segment. The segment's arc, radius 1 and `phi` degrees of sweep, arrives at `P` on the square's bottom side tangent to that side but for a turn `θ`. The corner of the face at `P` is the horn between the side's line `P → T` (length 3) and the arc. `Star::walk` at `P`, `θ = ±k·ε` for `k` from 4.0 to 8.0 in steps of 0.1, ε = 1e-9, K = 10.

The first `k` at which the star is served (below it: refused, `StarFault::Shape`, the straight rung's spike):

| sweep | head | merged base `5e2916dfda` | original base `d141a178a7` |
|---|---|---|---|
| 185° | 5.0 | 5.1 | 5.1 |
| 200° | 5.0 | 5.1 | 5.1 |
| 225° | 5.0 | 5.5 | 5.5 |
| 270° | 5.1 | 5.9 | 5.9 |
| 315° | 5.0 | 5.2 | 5.2 |
| 360° (a whole circle, first pose) | 5.2 | not run | 5.2 |

So the head's lever is the reach, 2 (served from `θ·2 > 10ε`), and the base's is shorter by up to 0.85 at 270°. At 270° and `k` from 5.1 to 5.8 the head serves and the base refuses. Both signs of `θ` move alike.

**What is served, and what is true.**

- `θ > 0` (the arc's tangent at `P` turned toward the side it bends to): the head reads the corner convex, 2 bounds, no divider. True: the horn opens that way and the arc's far point stands 2 off the line on that side.
- `θ < 0` (the tangent dips across the line, the arc bends back): the head reads the corner **reflex**, 4 bounds (a divider in each of the lamina's two faces): the face's material at `P` is nearly the whole turn. False. The arc is below the line only for arc length under `2|θ|`, by at most `θ²/2 ≈ 1.5e-17`; from there on it is above it, by up to 2. No point of the arc stands past the band on the side the sign says, and the point the lever is read at (the arc's far point, at distance 2) stands 2 off on the OTHER side. The face is the same thin horn as for `θ > 0`.

So over `k ∈ [5.1, 5.8]` at 270° (and narrower windows at the other sweeps) the head newly serves a definite sign that is false of the extent, where both bases refuse.

**What limits it.** Main serves the same false reflex from `k = 5.9` on: this is the reading the row `a-curved-edges-definite-sign-is-levered-at-a-chord-off-the-tangent-ray` already carries, and that row now says "the sign is read more often there". The window is the ratio of the two levers, at most 1.18 here. I reached it through `Star::walk`, a crate door; the cut and the split walk that star at such a vertex, and I ran neither on it.

## MINOR

### D-m1 (E2, E4). A suite body's validator answer moves, and nothing pins the gap that moves it. DEMONSTRATED, sure.

**The moved decisions are two rows.** I instrumented `WedgeSide::decide` (decide with the gap and without, log where they differ) and ran `topo`'s `ci` profile on the head at 1e-9: 30 decisions differ, every one `pm_census_overlap_corner_turn`, Zero without the gap and refused with it. 27 are in `census::arc_interiors::a_lens_across_the_band_is_never_read_apart`, 3 in `census::tests::a_transverse_declared_pair_holds_no_crossing_its_edges_hug`. That is the body's "Zero → refused 30" exactly, so nothing of that class hides in the 1.5 to 2% of dropped lines in `topo` (my log is one `write_all` per line to an append-mode file; no malformed line).

**One of them moves a public answer.** `a_transverse_declared_pair…` at its first pose (`sin α = 0.05`): `validate_pseudomanifold`'s findings, head against merged base, same seed:

- merged base: `SameSideInterference { a: FaceKey(6v1), b: FaceKey(9v1) }` ("an interference fit, which no declaration can make valid");
- head: no `SameSideInterference`; instead `CensusUndecidable { reason: MayOverlap }`, two `CensusEscalated` (`curve_pair_meet_stretch`) and one more `UnrecordedContact::VertexOnEdge`.

The other two poses are equal. The row passes on both sides because it asserts on three findings and none of these. The lens row's 27 outcomes are equal head against original base (27 printed readings, identical). With the gap dropped from the census's placed sides (mutant `gap_wedge`) the head gives `SameSideInterference` back, so the gap is the cause.

Which answer is right: the two faces lie in `x = −1`, and by my arithmetic they share a strip `2e-8` by at most `5e-10`, inside the band. I think the head's "undecided" is the more defensible and the base's hard finding the false one (likely). It is still a body the base answers and the head answers differently, through a public door, which the body's "no test outcome moved with them" does not say.

**Why the turn is refused.** The census places both halves of ONE edge from the same foot to the same `q` and sums their gaps (`validate.rs:9325`, `gaps(self.gap, other.gap)`). The two halves are collinear wherever `q` is; a common shift moves neither against the other. So a straight corner's own turn, exactly 0, is refused whenever `q` stands more than `ε/2` off the edge (`2g > ε`): the logged gaps are `1.8e-9` and `1.0000000000000003e-9`, the second refused by three ulps. And a contact point beside a VERTEX carries no gap at all (`census.rs:2073`, `WedgeSide::of`): the same offset is counted twice beside an edge and not at all beside a vertex. "The census's reading from q is the same mechanism" holds for the edge half of the cone only.

**Nothing pins it.** Mutant `gap_wedge` (`WedgeSide::placed` carries no gap): **survives** `topo` + `geom-brep` `ci`, 7,108 of 7,108.

### D-m2 (E4, E6). The gap and the arm's length are held by convention, not by the types. DEMONSTRATED, sure.

Probes in `crates/geom-brep/tests/review_r2_delta_probes.rs` (copy at `review-r2/delta/`), both green as written:

- **"`placed_at`'s output can only be read with its gap"** is false. `placed.outside_the_arm()` is `pub` and returns the widened bounds with no gap; `decide_at_lever` then decides them. Probe: a reach placed `5e-9` off, a reading of `1.2e-8`: refused through `EdgeReach::decide`, **Positive** through `outside_the_arm()`. The doc of `outside_the_arm` says so itself ("a reader of a placed reach carries it itself", `extent.rs:968`). In production no reader drops one today: `WedgeSide::of` (`validate.rs:9266`) drops it by construction and is only handed unplaced reaches.
- **"No length out" of the arm**: three ways remain. `decide_levered_reading(_, 1.0, _)` returns the margin it decided on, `1·l` (probe reads 2.0 from its diagnostic); `EdgeReach::decide` is `pub`, takes a closure and hands it each bound (no production caller: `rg` finds only its definition); and the arm is `a.outside_the_arm().min(b.outside_the_arm())`, every piece public.
- **`outside_the_arm()`'s readers**, by shape (`rg 'outside_the_arm\(\)'`, production): `validate.rs:9266` and `:9284` (`WedgeSide`), `census.rs:2983` (the line wedge's sheet), `splitting/neighborhood.rs:447`, `boolean/fate.rs:753-754` (`tip_wraps`). The doc's list is complete. One step on, `WedgeSide::reach()` (`validate.rs:9290`) hands the same bounds out again, to `census.rs:2271`.
- `of_edge` reads the far distance itself, as said. It takes whatever cover it is handed.

### D-m3 (E5). The pivot is typed, where the contract says this state panics. BY-INSPECTION, likely.

`piece_witness` (OnVertex): the argument holds. `overlap.rs:599` places `d` at the corner's own point, and each corner's two bounds are from one point (`vertex_corners`: the vertex; `half_plane`: `p`), so every `try_of` sees one point. Sure by reading. What it costs is in D-m1's mechanism: that `d` now carries `|q − v|` as a gap into every sign.

After the placements, a pivot mismatch at `star/walk.rs:289`, `sector_face.rs:557` and `reduce.rs:1962` pairs two departures of ONE vertex key: only a kernel bug can produce it. `docs/DESIGN.md` (the paragraph "The kernel panics on kernel bugs, and only on kernel bugs"): "A state that can only be a kernel bug MUST panic … downgrading one to silence, or to a typed error, launders a bug into a supported outcome." The fix pass moved it the other way: a typed error at every door and a new public variant `SplitReduceError::TornCorner`, whose message says "(kernel bug)", which no row can produce. My first read asked for a typed refusal where INPUT reaches the state; the two input callers are now placed and cannot reach it. There is precedent for typed kernel faults here (`ClassificationInvariant`, `ConsecutiveOnSectors`), so I rate it MINOR and not higher.

## NOTE

- **E1.** My two pinch probes are rows on the head with my fixture unchanged (`diff` of `pinched`: empty). On the head: the osculating circle passes check 9, the tilt reads `PinchCornerCrossed` twice. On the original base (first read): the same. Equal. `wedge_holds_named` has four call sites (`validate.rs:9361`, `section_cones.rs:199`, `census.rs:1848`, `:2985`), the base's four. Read against the base's body: the same signs at the same levers, the middle's `chord·ab/(a+b)` with below-with-below and above-with-above as the base's `zip`. Two differences remain: the product is spelled `n·(x̂×ŷ)·l` where the base had `n·(x×y)/|x|` (rounding only), and the census's cone at an edge (D-m1). I found no fourth caller and no pose at tier 3 or the split's cone corners where the head differs.
- **E2, the probed head.** "The merge changed no lever source on these sites": true for `census.rs`, `star/walk.rs` and `extent.rs` (I read `git diff 3ece61850 200d80338f` on them: the sibling's verdict plumbing, two rows, doc lines) and for `cover.rs` (the sibling's `reach_below`). Not checked for `validate.rs` and `sector_shape.rs` (37 and 33 lines).
- **E7.** X2: `beside_divider` and `AimReach::Divider` are gone (`rg`: no hit); the middle is on the base's lever. X3: `corner_holds` reads both sides before the turn (`corner.rs:283-301`). X8: the row `a_jet_is_decided_in_two_readings` pins In and its doc says the outcome is false; part B's row carries it for the cut's reading too (line 25). X11: read the row texts for the jet and the half turn only.
- **E8.** The merge commit `77dbee3d5a` against its second parent in `parallel_face_rows.rs`: the three re-spellings and the one re-posed reading, as the body says; `parallel_face.rs` is untouched by the unit; `rules.rs` carries the unit's own lines only (`real()`, `dir.get()`, `support().lever()`, the edge's middle for `p + along`). The re-posed reading is the row's prologue (the corner's arm reads Zero); what the sibling's row pins is its second reading, through the face's reach, unchanged. Mutants on the sibling's rows: see the table.
- **E10.** True of this head: one `struct EdgeReach` (`geom-brep/src/extent.rs:929`), no `decide_at_reach`, no `ReachBounds`; the tracker row is on the branch. `topo::wedge_reach` is on this head (main's module, without the other unit's `EdgeReach`); its doc says a dihedral is levered "never at how long the edge is", which is my first read's m6 on the census's line wedge, argued in the body as main's.
- **A wrong premise in the brief.** E3 says "(main's ratio 0.8)". On these arcs I measured 0.85 at the least (270°), and 1.0 on a whole circle.

## Mutants

Each: `topo` + `geom-brep`, `ci` profile, 1e-9, 7,108 tests, judged against the unmutated head's 0 red.

| mutant | whose | red rows |
|---|---|---|
| the census's placed sides carry no gap (`gap_wedge`) | mine | **none: survives** |
| each half given the other half's reach (`halves_swap`) | mine | 2: `fate::straight_corner_rows::a_straight_corners_bounds_each_reach_to_their_own_end`, `census::edge_halves_rows::a_point_inside_a_line_edge_reads_each_half_at_its_own_reach` (no body) |
| the census's middle at one side's reach, `chord·a`, not `chord·ab/(a+b)` (`middle_lever`, X2 undone in part) | mine | **none: survives** |
| `CornerArm::of_one` carries no gap | mine | none: survives (no production caller hands it a placed reach) |
| the gap on one side only, `m` and `m + g` (`gap_half`) | mine | 1: `geom-brep sector_shape::tests::an_arm_placed_from_another_point_decides_past_its_gap` (no body) |
| the wedge reads both sides before the turn (`wedge_eager`) | mine, re-planted | 1: `validate::tests::wedge_holds_escalates_in_band_only` |
| no placement in `Aim::placed_at` (`no_placed_at`) | mine, re-planted | 1 in these crates: `star::corner::tests::a_placed_direction_is_read_with_its_gap` (it survived the first read; the body's `sweep` row not run) |
| the sibling's face door with its two reaches swapped (`sib_swap`) | mine, on the sibling's rows | 1: `parallel_face_rows::a_tilt_within_the_band_at_one_reach_and_past_it_at_the_other_refuses` |
| the sibling's apex reading levered at the session box (`sib_apex_lever`) | mine, on the sibling's rows | 1: `parallel_face_rows::a_graze_at_a_cones_apex_is_read_along_its_ruling`, a re-posed row: it still pins its lever |

No mutant of mine reaches the other re-posed row (`a_face_a_hundred_deep_…`); I do not know the sibling's review's own mutants and planted none of them. Not re-planted: the author's fourteen. `wedge_no_bend` and `divider_bound_alone` of my first read have nothing left to act on.

Read against E9: three of my nine survive. Two of them are the two things the fix pass put in the census's corners (the gap, D-m1; the middle's lever, X2).

## What I executed, and what I only read

**Executed** (4 cores; one `CARGO_TARGET_DIR` per worktree, outside the checkout):

- `topo` + `geom-brep`, `ci` profile, head: 1e-9, 7,111 of 7,111 (7,108 of the unit's and my three probes); 1e-12, one red, `geom-brep pcurve_cache::ruling_reading_rows::a_true_ruling_keeps_the_closed_form_on_both_nappes`, which the body names as red on the base alike. Merged base, the same two crates with my E3 probe: at 1e-9, 7,090 tests exist on both sides and **none moves**; at 1e-12 the same 7,090, none moves, and the one red is that row on both.
- The E3 probe on head, merged base and original base; the lens row's 27 readings on head and original base; the transverse row's findings on head, merged base, and head under `gap_wedge`.
- The gap-instrumented `topo` run (4,397 tests, all passing).
- The mutants above.
- On a clean worktree at the head: `cargo fmt --all --check` clean; `python3 scripts/work.py lint` ok; `GATE_BASE=5e2916dfda scripts/run-gates.sh` exit 0 (70 gates OK).

**Not run:** clippy; the doc gate; the rosters; `sweep`, `editor-core`, `step-import`, `pncad-py`; ε 1e-6; mesh `--features budget`; the python suite; the author's per-decision probe; a boolean or a split on the E3 body. No hosted check exists.

**Only read:** `star/corner.rs` whole; `extent.rs` from `EdgeReach` to the doors; `sector_shape.rs`'s `CornerArm`; `validate.rs`'s `WedgeSide` and wedge; `census.rs`'s `edge_halves`, `face_cone` and `in_overlap_closure`; `cover::halves_reach`; the merge's diff in the sibling's files; the PR body; `probe-fix.md`.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7. Q6 and Q8 not exercised.

- **S1 (Q4, sure).** `star/corner.rs:1-5` still says `corner_holds` is "the one reading … taken by the cut's fate, its overlap's half-turns, the split's cone corners, tier 3's pinch corners and the census's corners alike". After X1 the last three read `wedge_holds_named`.
- **S2 (Q1, the structural-fix trap, sure).** X4 closed "two mechanisms for a reach read from another point" with one that the census uses beside an edge and not beside a vertex (D-m1), and whose gap is summed for a pair shifted together.
- **S3 (Q2, sure).** `extent.rs:968`: "a reader of a placed reach carries it itself" is an invariant held by a comment, written by the pass that closed "invariants held by comments" as taken.
- **S4 (Q3, sure).** `a_transverse_declared_pair…` asserts "nothing escalates for the crossing" by filtering on one predicate name, so two new escalations and a changed hard finding pass it. `compile_fail` doctests still carry no error code.
- **S5 (Q5, likely).** `SplitReduceError::TornCorner` is a public refusal that by its own doc cannot occur.
- **S6 (Q7, unsure).** `EdgeReach::decide`: public, no caller, the closure the arm's door was made private to avoid.

**Ratings, the unit as it stands**

- Idiom and structure: **3**. `Leaving` is now built in one module and the two corner readings are named as two; three doors and a gap that only one of the census's two cones carries.
- Test quality: **3**. The lazy cut, the pivot, the placement and the halves are each red on their mutants; the census's gap, which moves a public answer, is pinned by nothing.
- Doc and comment honesty: **4**. The body says what each finding became, lists its own unpinned sites and now says "no worse than main" only where it holds; the module doc of `star/corner.rs` and "can only be read with its gap" are the two false sentences I found.

## Confirming read of a31780dc0f

Second fix pass (Y1 to Y7), `git diff 200d80338f a31780dc0f`, read on the frozen head `a31780dc0f`, which does not hold its base. "Merged base" is still `5e2916dfda`. `CAD_FUZZ_SEED=20261204` on both sides. I did not read anything of the other reviewer's. Helpers: none.

### Verdict: APPROVE-WITH-FIXES

With E3 ruled the curved-edge row's (Y1), no MAJOR stands. K1 is as the author says: one finding on one suite body became a refusal, and a second pose I built answers alike on head and base. The fixes are C-m1 to C-m3, each small.

### K1. An answer became a refusal on one suite body: confirmed, and no second body found. DEMONSTRATED, sure of the outcomes; likely on which answer is honest.

**The suite body.** `census::tests::a_transverse_declared_pair_holds_no_crossing_its_edges_hug`, `validate_pseudomanifold`'s findings counted by kind, head against merged base: first pose, 12 findings each side, one differs: the base's `UnrecordedContact` (`VertexOnEdge{5v1,13v1}`, margin `5e-10`) is the head's `CensusEscalated(pm_census_overlap_corner_after_leaving)`. Second and third poses: 69 and 69, identical. `SameSideInterference` is back on the head, as the base. That is the author's claim exactly.

**Is the refusal honest, or a true finding lost?** Both, in this sense. The base's finding was true: the vertex stands `0.5ε` off the edge and nothing declared holds it. It rested on a definite side sign the row is built to put at the band's edge (its edges hug at `φ·sin α = ε/2`, `sin φ ≈ K·ε`). The head reads that side at a half's reach widened by the vertex's offset from its foot, and the two bounds straddle. A reading that close to the threshold from a point `0.5ε` off is not decided, so the refusal is honest; what is lost is one true finding on a body that stays refused by eleven others. One thing in the author's sentence is not shown: with the pair's gap dropped altogether (mutant `gap_dropped`) this row stays green, so the refusal there comes from the widened bounds, not from "the halves carry that offset" as a gap.

**Does the body validate clean on the base?** No. The base reports twelve findings on that pose, among them an unrecorded edge crossing, the contradicted declaration and the interference. No body that was valid now escalates there.

**Is it one body?** I built another (`probe_k1_a_vertex_in_band_off_an_edge_of_a_clean_stack`, source `review-r2/confirm/k1.py`): a square block under a diamond block, the diamond's bottom face on the square's top face, each bottom vertex of the diamond on the middle of a side of the square, and one of them moved `g` off its side in the plane, `g/ε` in {0, ±0.3, ±0.6, ±0.9, ±3, 30}, with the face pair declared and undeclared. Head and merged base print the same findings at every one of the twenty readings. Declared, the stack validates **CLEAN on both** at `|g| ≤ 0.6ε` and at `30ε`; at `0.9ε` and `3ε` both report the same undecided findings from other predicates (`bool_contact_vertex`, `pm_census_ee_span`). So a clean body with a vertex in band off an edge whose halves are placed stays clean. I found no second body that moves; I tried this one family.

**The table.** The author's own `probe-delta.md` lists `sector_reflex` Refused → Negative, 2, on the horn row: a definite sign gained on a body, by Y1's ruling. "No definite sign gained or flipped on a body" should say so.

### MINOR

- **C-m1 (K5, Y6). The doctests' error codes are not checked, and one is the wrong code. DEMONSTRATED, sure.** `cargo test -p geom-brep --doc CornerArm`: 4 passed. One of the four is `compile_fail,E0624` on `reach.bounds()` for an `EdgeReach` (`sector_shape.rs:200`), and `EdgeReach` has no `bounds` method on this head (the only `fn bounds` in `extent.rs` is `SideLength`'s, `:1137`): the real error is E0599. It passes because rustdoc checks a `compile_fail` code only on nightly, and the toolchain is stable 1.97. So the three codes pin nothing here, and a doctest that fails for any reason still passes.
- **C-m2 (K4). A placed side is read as unplaced through a public method. DEMONSTRATED, sure.** `SideLength::unplaced()` (`extent.rs`, "The same length for a ray out of the point it is read at") is `pub`, has no caller (`rg '\.unplaced\(\)'`: none), and keeps a placed reach's widened bounds while dropping where its ray leaves. Probe `review_r2_confirm_probes::probe_a_placed_side_is_read_as_unplaced`: a side placed `5e-9` off, a reading of `1.2e-8`: refused with its origin, **Positive** after `unplaced()`. `PlacedReach` itself gives no bounds out, as claimed, and `outside_the_arm()` has the two readers named, both unplaced. `SideLength::of_bounds` is `pub` over any `LeverBounds` too.
- **C-m3 (K2, K7). The row and the body say the census's `OnVertex` corners carry no gap; on this head they carry one. BY-INSPECTION, likely.** `WedgeSide::of` (`validate.rs`) builds its side with `leaving.reach().into()`, which is `Origin::At(from)`, and `Origin::gap_to` gives two sides `At(v₁)`, `At(v₂)` the distance `|v₁ − v₂|` whenever the points differ. So two solids' corners at band-coincident vertices are decided with that gap, by value. Part B's new bullet ("with no gap between their rays: the merge base's reading, not moved by part A") and the body's last unpinned line say the opposite. It is the better behaviour; the text is wrong, and no row pins it.

### NOTE

- **K2, is the gap a bound.** For two straight rays, yes in every pair: a point at length `l` on one ray stands off the other's line by `sin·l` plus the part of the origins' separation square to that line, which is at most their distance. Different feet, a placed side beside an unplaced one, and a side stated by length alone (`Origin::Here`, taken to leave the point the pair is read at) all reduce to that. For a curved edge's side it bounds the tangent rays, not the edge (the curved-edge row). Nothing checks that two sides are read at one point: the arm asserts it, the wedge's side does not (probe `probe_two_sides_read_at_two_points_make_a_pair`: two sides of one mint read 1000 apart decide Positive with no gap). Likely.
- **K3, the panic.** I found no input that reaches `CornerArm::of`'s assert. Its production callers: `star/walk.rs:287`, `sector_face.rs:550`, `reduce.rs:1961` pair two departures of one vertex key; `star/corner.rs:195-197` and `:310` are reached from `fate::places` and `overlap::corners_meet`, both of which place the aim at the corner's point first; `census.rs:2951` is `of_one`. A loop revisiting a vertex, a doubled corner and a zero-length edge each give corners of one key apiece. The one place two KEYS meet in one pair is `fate::places`' walk back past null edges to the corner's other bound (`fate.rs`, "the first edge before `h` that is not null scaffolding"): it is sound if a null edge's two vertices hold one point bit for bit, which the kernel makes and the suites exercise (all green), and which I did not prove. The merged base answered there with no check. Unsure only on that walk.
- **K5.** The horn row cannot be taken for a contract: its name ends `reads_reflex_which_is_false`, its two messages begin "today:", and it goes red on any correction (a refusal fails its `expect`, a convex reading its count of 4). The middle row is red on both its mutants (below).
- **K6.** `Shifted` is true of what the variant holds (a reach read for its ray moved to another point). The gate reads the boolean engine's own type names, and `Placed` already names two engine enums (`boolean/reduce.rs:5626`, `boolean/slit.rs:1753`), so it caught a real collision. The cost is three words for one thing: `placed_at`, `PlacedReach`, `Shifted`. Style, unsure that it matters.
- **K7, the body.** X1's sentence is corrected. Stale: the style list's "the pivot row now asserts `try_of`'s refusal" (`try_of` is gone, the row expects the panic); the unpinned line on `OnVertex` (C-m3).

### Mutants

`topo` + `geom-brep`, `ci` profile, 1e-9, 7,112 tests, against the head's 0 red.

| mutant | red rows |
|---|---|
| the old summed rule | 4, **a body**: `a_transverse_declared_pair…`; `a_pair_carries_the_gap_between_its_rays`, `a_placed_side_carries_the_gap…`, `a_straight_corner_beside_an_edge…` |
| the gap dropped | 4, no body: the two `geom-brep` gap rows, `star::corner::tests::a_placed_direction_is_read_with_its_gap`, `a_placed_side_carries_the_gap…` |
| the census's halves at the whole edge | 3, **a body**: `a_transverse_declared_pair…`; the two halves rows |
| a cusp read inside | 2, no body: `a_cusp_holds_no_direction`, `wedge_holds_reads_every_class` |
| the middle at `chord·a` | 1: `a_corners_middle_is_levered_at_the_harmonic_mean_of_its_reaches` |
| the middle's lever doubled | 1: the same row |
| the arm's pivot assert removed (mine) | 1: `sector_shape::tests::an_arm_from_two_points_fails_loud` |

Not re-planted: `no_placed_at` (its body row is `sweep`'s, not run), the greater-instead-of-distance mutant.

### Executed, and only read

**Executed:** `topo` + `geom-brep` `ci` on the head at 1e-9 (7,115 of 7,115, with my three probes) and 1e-12 (one red, `a_true_ruling_keeps_the_closed_form_on_both_nappes`, the base's); against the merged base 7,089 tests exist on both sides and none moves at either ε. The K1 stack probe and the transverse row's findings on head and merged base. Two public-surface probes. `cargo test -p geom-brep --doc CornerArm`. Seven mutants. On a clean worktree at the head: `cargo fmt --all --check` clean, `work.py lint` ok, `GATE_BASE=5e2916dfda scripts/run-gates.sh` exit 0.

**Not run:** clippy, the doc gate, the rosters, `sweep`, `editor-core`, `step-import`, `pncad-py`, ε 1e-6, the author's per-decision probe.

**Only read:** the delta in `extent.rs`, `validate.rs` (the wedge's side and the new rows), `sector_shape.rs`'s `CornerArm::of` and doctests, `star/corner.rs`'s `AimReach`, the two rows' new bullets, the body's Y table and unpinned list, `probe-delta.md`. Not read: the delta in `census.rs` (121 lines), `sector_face.rs`, `reduce.rs`, `parallel_face_rows.rs`.

### Style

Q1, Q2, Q3, Q4 exercised. The structural-fix trap, looked for on each Y: Y3 closed "a placed reach's bounds read without its gap" and minted `unplaced()` beside it (C-m2); Y6 closed "doctests that pass for any error" with codes the toolchain does not read (C-m1); Y2's one rule by value quietly changed the reading the row beside it says did not move (C-m3). Ratings as the unit stands: idiom and structure **4** (one gap rule by value, one arm constructor, no dead typed refusals); test quality **4** (every mutant planted is red, two on a body; the doctests are the exception); doc and comment honesty **4** (the body is corrected where asked; two sentences about `OnVertex` and one about `try_of` are false of the head).

## The merged head b1830b4dab

One bounded look at `b1830b4dab` (two merges of the base on `a31780dc0f`, then V1 to V5). Nothing of another review lane read. Helpers: none. `CAD_FUZZ_SEED=20261204`.

### Verdict: APPROVE

No MAJOR, no MINOR that should hold the merge. One MINOR and three NOTEs to carry on rows.

- **Claim 1, the joins. BY-INSPECTION, likely; the suites DEMONSTRATED.** `splitting/rules.rs` `edge_wedge` takes the turn lever's `edge_wedge_reach(..).bounds()` for every lever it uses (`classify_dihedral`, `folded_lever_arm`, `enters_material_at_reach`); from this unit it takes only the bound's unit direction and the edge's middle at an apex. No decision there pairs one unit's bound with the other's lever. `tied_vertex::read_tie` reads the same two lengths the base's `decide_agreed` read (`arm`, `reach`), as `LeverBounds::Between` through `geom_brep::decide_at_lever`: the same decision. I did not read tier 3's checks 2 and 4 beyond their two `.bounds()` calls (`validate.rs:8176`, `:8298`). Executed: `topo` + `geom-brep`, `ci`, 1e-9, **7,487 of 7,487** on the head. My K1 stack probe prints the same twenty readings as on `a31780dc0f`. I built no base for this head, so "no body's answer moved across the merges" rests on the green head, the hosted ε steps and that probe, not on a head-against-base run of mine. The author's per-decision table was not re-taken by me.
- **Claim 2, the cusp arm. DEMONSTRATED, sure for these two crates.** I planted a trace in the wedge's cusp arm and ran `topo` + `geom-brep` `ci`: it is reached 8 times, all from `validate::tests::a_cusp_holds_no_direction` and `wedge_holds_reads_every_class`. **No body in these suites reaches it on this tree.** With the cusp mutant planted, those two rows go red and all eleven `union_flush_onto_edge_contact` rows stay green, `a_dangling_null_edge_inside_another_along_one_end_builds_in_every_op` among them. So that body's answer is the same because it no longer asks the wedge that question, not because another arm of the wedge answers it. The arm is pinned, by two unit rows and by no production path I could find; `sweep` and `editor-core` not run.
- **Claim 3, `SideLength::unplaced()`. MINOR, BY-INSPECTION likely, the probe DEMONSTRATED.** Its one caller (`census.rs:2288`) is right where the corner is an edge's two halves: the halves are `Placed { mint: foot, at: q }`, the line is `Here`, and the pair's gap is `|q − foot|`, counted. Where the corner is a vertex's (`At(v)` sides), `Origin::Here` resolves to the point the OTHER side is read at, which is `v`, so the line through `q` is taken to leave `v` and the pair carries no gap. That is the base's reading; the door's doc ("the move is counted, never dropped") is not true of that case. The door is `pub` and no narrower than before: my probe still reads a refused placed side `Positive` after `unplaced()` on this head.
- **Claim 4. Read, not re-planted.** V1: the four codes are now the right ones (`E0599` for `EdgeReach::bounds()`), each with a `no_run` twin, and the page says stable rustdoc does not check codes. V3's row and V5's four notes read in their docs only. The nine mutants were not re-planted in this look.
- **Claim 5, hosted run 47488313342. Read from the run record, sure.** `test (kernel)`: every step green but step 15, four slow-set tests, the four named. Steps 11 and 13 (default ε; 1e-6 and 1e-12) and 16 (doc-tests; `geom_brep` 16 passed) are green. `lint`, `test (app)`, the corrupt-input and mesh-budget jobs are green; `gate ok` is red only for step 15. `live::…only_through_the_view` prints `census.rs:6811` (`curved_edge_at`) and `tied_vertex.rs:66` (`leaving`): both raw reads are on the base `10905a9713` already (`git show`), and this unit's diff adds no `get_curve_geom` to either file (its whole change to `tied_vertex.rs` is the door call). Not this unit's code. Each of the four has a `work/green/main-red-…` row on the tree.
- **A fresh instance? NOTE, sure.** The merge puts on one tree what the tracker row describes: two both-bounds doors (`geom_brep::decide_at_reach` beside `decide_at_lever`) and, after it, both units' reach types. That is the row's subject and is merged as it stands, named in the body. V2 kept a public door whose doc claims more than it does in the vertex case (above). I found nothing else minted.

**Executed:** the suite and trace above; the cusp mutant on thirteen rows; my K1 and public-surface probes; the hosted run's job and step records and the kernel job's log. **Not run:** a base build, ε 1e-12 locally, clippy, the gates, the rosters, the other crates, the nine mutants.
