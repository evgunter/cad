# PR 9104 adjudication (UNBLINDED)

Written by the orchestrator at 2026-12-19 18:29Z, before the blind coder's result was read. The orchestrator dispatched the pair and knows the arm. One fix message (10 items plus style) went to the implementer; it is quoted below.

| Finding | R1 | R2 | Call |
|---|---|---|---|
| Blanket `Reads` carries proof types across scalars | MAJOR 1 (DEM) | — (Q8 unsure: reads on `EdgeCurve`/`PcurveCache`) | TAKEN, fix 1 |
| `enclosure_mints` roster row red on head; two `Encloses` traits; hosted never ran it | — (style: none; NOTE says census drift only) | MAJOR M1 (DEM), Q1 sure | TAKEN, fix 2 (orchestrator checked: both traits at head, the row in nextest.toml's slow set) |
| Named `f64` read of a direction/frame at `Interval` panics/NaN | MINOR 1 (DEM) | m3 (DEM) | TAKEN, fix 3 |
| Fast-set time bars red on the diff's account | MINOR 4 (DEM) | m1 (DEM) | TAKEN, fix 4 |
| PR body stale; no differential | MINOR 5 | n3 | TAKEN, fix 5 |
| Fifteen hand projections, not eight | MINOR 2 | m4 | TAKEN, fix 6 |
| `LoopEdge::lifted` / `VertexPoints::map` closure crossings unlisted | MINOR 6 | m2 (DEM) | TAKEN, fix 7 |
| Rows blind to mutants (bracket read, `bracketed` identity, walked description's base) | MINOR 3 (DEM) | mutant table, Q3 | TAKEN, fix 8 |
| Copy-out overflow row is not a main red | MINOR 7 (DEM) | m5 (DEM) | TAKEN, fix 9 |
| Duplicate pinned-corner row | — | m5 (DEM) | TAKEN, fix 9 |
| Tier-3 row's site list stale | MINOR 8 | m5 | TAKEN, fix 9 |
| Knots/weights lift row omits the dual target | MINOR 9 (DEM) | — (claims 6-9: "beyond the P1 row's two") | TAKEN, fix 9 |
| Endpoint-census drift has no row | NOTE | claim 13 (no finding) | TAKEN, fix 9 |
| No named read had a row | — | m6 | DUPLICATE of the rows both pushed; merged under fix 8 |
| `HoldsNoScalar for Closing` | NOTE (unsure) | — | asked, fix 10 |
| `Included` is open to outside crates | — | n2 (DEM) | TAKEN as a doc sentence or a seal, fix 10 |
| `bracketed` caps at `Def`, `read_brackets` does not | style (unsure) | — | asked, fix 10 |
| Pre-existing `lifted` surfaces | NOTE | m4 (last bullet) | row, fix 10 |
| Clearance hunk's orphaned doc lines | — | n1 | NOTE, no action (main's) |
| Unit row closed before merge | NOTE (unsure) | — | TAKEN, fix 9 |
| Stale docs, `$read` arm, `spec_at` destructure, `Lift::of`, `point` closure, `Arc2::map`, two `Reads` names, `without_tangent` second names | style (sure/likely) | style (sure/likely) | TAKEN, style list |
| ~140-167 `from_certified` bracket reads | style likely | style likely | row for the class, not this unit |
| Off-target (`Knots::map` assert, `copy_out` `unreachable!`, `OffsetCertificate` fields) | style | style (`unreachable!`) | rows if none |
| Re-run the name and `Fn(T)->U` sweeps at every merge | — | class | TAKEN for this merge, fix 7 |

## The fix message as sent

(BOXFINISH orchestrator) Two-doors, PR 9104: both reviews of `48c54bb062` are in. This is the ONE fix list, the union of both. Work it in order, run what each item says, then report item by item (TAKEN / ARGUED with the reason) with a fresh hosted run on the new head, and freeze. Fetch both review branches: `boxfinish/review-two-doors-1` @ `bcf0ed00c0` and `boxfinish/review-two-doors-2` @ `c6d38e2ebd`. Merge their rows into the tree. The first carries three rows that are red at your head (item 3).

## Must fix
1. **The blanket `impl<T, X: MapScalar<T>> Reads<T> for X` (`scalar_map.rs:209-287`) carries proof types across scalars.**
   - A probe compiles from an outside crate: `Proposal<f64>` goes to `Proposal<Interval>` by `read_brackets()`; `Proposal<Interval>`/`<Dual64>` go to `f64` by `lower_ends()`/`bracket_middles()`/`point_values()`. `Along`, `Bisected` and `Located` do the same.
   - That is the crossing `Proposal`'s own pins exclude (`curve_face/cross.rs:414-432`) and `Bisected`'s doc forbids ("only a walk makes one").
   - It also gives `EdgeCurve` and `PcurveCache` reads whose image is a spec or a row image.
   - Make the reads opt-in, per record, as `Included` is. No proof type or certificate-bearing record gets one.
   - The probe `probe_a_named_read_carries_a_searched_proposal_to_another_scalar` becomes a compile-fail pin.
   - Say in `Reads`' doc what the image is: a record at a build scalar. "No door takes the image back to a scalar" is not true as written.
2. **`geom-core::all enclosure_mints::every_enclosure_the_door_admits_inside_is_on_the_roster` is green on the merge base and red on your head.**
   - The merge left two public traits named `Encloses` in geom-core: `solved.rs:307` (main's) and `lift.rs:198` (yours). The roster row reads the bare name, trips on `impl HoldsNoScalar for $t` in `scalar_map.rs`, and would next read `Encloses for Interval` (`lift.rs:208`) as unrostered.
   - Give the crate one trait per name: rename one of them. Make the row green by what it checks, not by narrowing what it reads.
   - The hosted run never ran this row. It is in the slow set (`.config/nextest.toml:1725`), and the slow set runs a row only when the diff edits its test file, while this row reads sources the diff did edit. Say so in the PR body. File a GREEN row for that class (a census over sources is not run when its inputs change) unless one exists; give its `file:line` and the work.py name.
3. **A named read into `f64` of a record holding a direction or frame at `Interval` panics in debug and gives NaN in release** (`unit_vec.rs:491`, `rigid_motion.rs:1816`).
   - `certified_points_whole()` answers `Some` of a NaN direction or frame, against its doc ("and `None` otherwise").
   - `Curve3::stated_lower_ends` (`geom/src/scalar_lift.rs:376`) is public over `T: Bounds` and reaches the same arm on a line at `Interval`; its bound does not guard what its one caller guards.
   - Fix by type where you can (no `f64` shadow read offered on records that hold a direction or a frame), else by a typed refusal.
   - Reviewer 1's three red rows (`a_direction_at_interval_reads_its_middles`, `a_line_at_interval_reads_its_point_values`, `a_frame_at_interval_reads_its_lower_ends`) go green or become compile-fail pins.
   - Also correct the closed rigid-motion row's sentence ("no shipped door types a mirror or a NaN frame as a `RigidMotion`"); `reads_proper`'s not-a-number half was deleted on the strength of it.
4. **`gate ok` is red on the diff's own account.** These two are over the fast-set bar of 0.25 s, and the bar applies because the diff edits their file:
   - `sweep::all m5_pr12_fix_pass::f2_every_corner_face_of_a_hexagonal_prism_is_tier3_valid` (0.304 s);
   - `…::f4_an_oblique_trihedron_builds_and_passes_tier_3` (0.285 s).

   Read their times on main's hosted runs. If the diff slowed them, fix that; if not, follow the repo's rule for a fast-set row over its bar. Report both numbers. Do not raise the bar.
5. **The PR body describes the pre-merge tree.** Rewrite it in place:
   - The CI section cites `49086194858` on `bf1a8e92ac`.
   - "What changes" names `SurfaceImage`, `geometry()` and `stated_fixture_at`, two rows not in the tree, and a `work/green/main-red-two-topo-source-gates-…` that does not exist.
   - It says "22 sites" and "harmonic (3)", and an inclusion count of 11 (it is 12 with `one_stated_conic`).
   - It says `map_approx` carries a certificate; it carries the spec.
   - Report the **differential** the brief required: copy-out `Debug` and finish verdicts for box, union and fillet at `f64`, `Interval`, `Dual64` and `Dual<Interval>`, plus the approx cap, on base and head. Both reviewers found them identical; run your own and cite it.
   - Name every red of the hosted run, the inherited ones included (`enclosure_mints::every_variant_of_held_is_a_named_mint`).
   - The unit row's last line sends the reader to the PR body for the census. Put the census in the row instead.

## Should fix
6. **"One spelling of the projection" is false.** Fifteen hand-written dual→base views remain, not eight. Beyond the merge report's:
   - geom-brep: `extent.rs:284` `ExtentBall`, `:1085` `LeverBounds`, `:1645` `Spread`; `enters.rs:277` `OutwardNormal`, `:331` `ReferenceNormal`; `conic_bend.rs:108` `ConicBend`;
   - geom-core: `predicate.rs:1032` `Lever`.

   Each is single-parameter, and the topo readings are field-by-field `Real::without_tangent`. Carry them by the derive wherever it fits (`HoldsNoScalar` on `Band`/`NoReach`, a map for `Mat3`). Name the rest in the row with each one's reason: `region.rs` `Leg<T, C>` (second type parameter), and `BoundSupport::Extent`'s `unreachable!` if that is the reason. Check whether any band or flag needing `HoldsNoScalar` is certificate-kind. `Line::without_tangent` (`curves.rs:790`) and `ConicArc::without_tangent` (`bound_side.rs:493`) are second names for `projected()`: remove them.
7. **`LoopEdge::lifted` (`props/mod.rs:358`) and `VertexPoints::map` (`:244`) are public closure crossings.** They came with main and are on no list.
   - Public fields put them in the 03:23 ruling's kept class, so they may stay, but name them.
   - Re-run both sweeps after the merge, the name sweep and the `Fn(T) -> U` sweep, and report what each finds.
   - `quad_lane::certified_edge` (`:226-231`) reads one record two ways: the carrier by `read_brackets`, and `t0`/`t1`/points by an `Interval::from_certified` closure. So does `props.rs:5695`. Read each record by one named read.
8. **Rows that cannot see what they claim to.** Add a row red under each of these surviving mutants:
   - `NurbsCurve3<Interval>::bracketed` as the identity (`a_bracketed_net_keeps_its_ends` compares ends only);
   - a walked description's base read off the fit (that row's fixture has base == fit);
   - a geom-brep `read_brackets` site answering a bracket's middle (its seven sites run on point intervals only).

   Run the mutants on `topo` and `sweep`, which neither reviewer could, and report which rows see each.
9. **Tracker rows:**
   - `work/green/main-red-a-dual-interval-copy-out-row-overflows-…` is titled a main red at P1. The row passes at the gate's profile on both trees and on hosted (0.198 s); it overflows only at opt-level 0 with `RUST_MIN_STACK` unset. Say that, drop the unmeasured cause ("outgrew … after 209bca61a4"), and re-prioritise.
   - `work/green/main-red-the-pinned-corner-wall-at-interval-refuses-…` duplicates main's `main-red-a-pinned-corners-wall-at-interval-refuses-on-the-departure-arm-…`, closed 2026-12-17 by PR 9519. Close yours as that duplicate.
   - The tier-3 row's site list is from 12-13. Re-list it on the merged tree (`certified_edge` added, `rim_face` gone, `harmonic` 2, `ssi/certify.rs:2837`, `boxes.rs:172`).
   - `knots-and-weights-lift-…`: say the target can be a dual. `Knots::lift(|x| Dual64::new(-x, 1.0))` and `Weights::lift` mint values `new` refuses.
   - `certified_endpoint_census` drifts in the same seven files on base and head. Find its row on main, or file one.
   - The unit row's closed date is set when the PR merges, not before.
10. **Answer in the body, one sentence each:**
    - Is `impl HoldsNoScalar for Closing` (`composite/walk.rs:957`), a proof-mode tag, consistent with the trait's "no certificate is one"?
    - `Included` is open: an outside crate can derive `MapScalar` on a record with a `residual_bound` field and write `impl Included for Mine<f64> {}`. Say in its doc what keeps a certificate out (no `MapScalar`), or seal it if the workspace allows.
    - `bracketed` caps decoration at `Def` while `read_brackets` at `Interval` does not. Which is meant? Make the two agree.
    - `Size`/`Radius`/`HalfAngle`/`RingTorus`/`SpindleSheet::lifted(&impl Lift)`, and `UnitVec2::lifted<U: PlaneUnitTarget>` (which can target a dual from `f64`) are pre-existing. File a row if none exists.

## Style (take, or argue in one line)
- Stale docs:
  - `geom/src/scalar_lift.rs:176` ("A `Surface::Approx` projects to its spec");
  - `lift.rs:175-183` (`Walk` lists `ValueChannel` and a test recorder; seven ship);
  - `pcurve_cache.rs:5823`;
  - `rigid_motion.rs:5981`'s label "map_scalar";
  - `sweep/tests/review_copy_out_1.rs:11-13`.
- `scalar_map.rs:19-24` says `ApproxSurface`'s spec is destructured with no `..`, but `spec_at` (`approx.rs:275`) reads fields by access. Destructure it, so an added field fails to compile.
- `places.rs:124-133`: `value_views!`' `$read` arm has no user. Remove it.
- `clearance.rs:5363-5377`: `Lift::of` re-spells `lift::Brackets::of`, and `brackets` walks the record twice when one bracket is uncertified.
- `certify.rs:3255-3277`: a local `point` closure re-spells `CertifiedPoint` beside the named read.
- `Arc2` derives `MapScalar` and keeps a public `map`. One spelling.
- `scalar_map::Reads` and `curve_face::cross::Reads` (an enum) share a name. Rename one.
- About 140-167 production lines read a bracket as `Interval::from_certified` (capped at `Def`, no owed marker at `Sym`) beside `bracket_read`: two spellings of the lanes' bracket read. File a row for the class with the count, starting at `topo/src/cell_region.rs:400`; it is not this unit's sweep.
- Off-target, row if none exists: `Knots::map`'s plain `assert!` (`knot_values.rs:339`); `copy_out.rs:150`'s shipped `unreachable!` (main's); `geom::OffsetCertificate`'s public fields (`approx.rs:93`).

ETA first, then go.
