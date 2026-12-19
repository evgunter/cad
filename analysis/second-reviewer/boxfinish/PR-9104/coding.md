# PR-9104 blind coding (A.md against B.md)

Inputs read: `A.md`, `B.md`, and `docs/SECOND-REVIEWER-PROTOCOL.md` rules 5 to 7 (lines 86-144). No code, PR or history was read. This coding records what the reports say. It does not judge whether any finding is correct.

## 1. Verdicts and self-labelled counts

| | A | B |
|---|---|---|
| Verdict | APPROVE-WITH-FIXES | NOT-MERGEABLE-AS-IS |
| MAJOR | 1 | 1 (M1) |
| MINOR | 9 | 6 (m1-m6) |
| NOTE | 10 bullets (5 of them only confirm that a claim holds: claims 3, 4, 5, 7, 8) | 3 (n1-n3), plus a separate "Claims with no finding" section |
| Style bullets | 14 (17 items: one bullet holds two, the off-target bullet holds three) | 12 (one is a cross-reference to m3, one is a process "class" bullet) |
| Rubric (idiom / tests / doc honesty) | 3 / 3 / 3 | 4 / 3 / 3 |
| Silent spec deviations listed | no differential; time-bar reds; `Held` red; seven hand views; `LoopEdge::lifted` | M1; m2; m4's seven; n1 |

## 2. Findings at MAJOR / MINOR / NOTE, de-duplicated

DEM means DEMONSTRATED and INSP means BY-INSPECTION, each as the report labels it. Where a report gives no label, the cell says so.

| # | Finding | Raised as | Coding | Sev A | Sev B | A evidence | B evidence | Severities agree? |
|---|---|---|---|---|---|---|---|---|
| 1 | The blanket `impl<T, X: MapScalar<T>> Reads<T> for X` lets the named reads carry any mapped record to another scalar, proof types included (`Proposal`, `Along`, `Bisected`, `Located`). This breaks `Proposal`'s pins and `Reads`' doc ("not a crossing"). At a dual the reads are also a second spelling of the projection. | A MAJOR 1 | UNILATERAL-A. Partial touch only: B m3 names "the blanket `impl Reads<T> for X`" as what is new behind the NaN defect (#3), and B's style Q8 says the blanket `Reads` gives `EdgeCurve`/`PcurveCache` reads whose image is a spec. Neither raises the crossing. See section 6. | MAJOR | — | DEM (probe compiles at head) | — | n/a |
| 2 | Row `geom-core::all enclosure_mints::every_enclosure_the_door_admits_inside_is_on_the_roster` passes on base and fails on head. Two public traits named `Encloses` exist after the merge (`solved.rs:307`, `lift.rs:198`). Hosted CI never ran the row, and no report names it. | B M1 | UNILATERAL-B. A ran a local baseline of the `geom-core`, `geom` and `geom-brep` per-PR set and reports "one red (the `Held` row)", but names no roster row. See section 6. | — | MAJOR | — | DEM (both trees run) | n/a |
| 3 | A named read into `f64` (`point_values`, `lower_ends`, `certified_points`, …, and public `Curve3::stated_lower_ends` on a line) on a record that holds a direction or frame at `Interval` panics in debug and gives NaN in release. That contradicts the reads' docs. No production caller reaches it. | A MINOR 1; B m3 | BILATERAL. B adds that `certified_points_whole` answers `Some` of NaN, and that the closed rigid-motion row's sentence is contradicted. | MINOR | MINOR | DEM (three rows red) | DEM (debug and release probes) | yes |
| 4 | "One spelling of the projection" is false: seven more public hand-written dual-to-base views exist (`ExtentBall`, `LeverBounds`, `Spread`, `OutwardNormal`, `ReferenceNormal`, `ConicBend`, `Lever`), each a second spelling that the derive could replace. Topo readings need `HoldsNoScalar` on a band or flag. | A MINOR 2; B m4 (bullets 1-2) | BILATERAL (the same seven names) | MINOR | MINOR | INSP | INSP | yes |
| 5 | `Size`/`Radius`/`HalfAngle`/`RingTorus(::SpindleSheet)::lifted` stay public and take the caller's lift. | A NOTE ("pre-existing … Likely"); B m4 bullet 3 ("claim 1's letter only") | BILATERAL. Split out of B m4. A adds `UnitVec2::lifted<U: PlaneUnitTarget>` targeting a dual from `f64`. B adds `try_lifted` and the remark that only three lifts can be built outside the crate. | NOTE | MINOR (inside m4) | none (prose, "Likely") | INSP (m4's label) | no, B higher |
| 6 | The named reads have no row that sees them decide: the mutant that answers a wide value's certified point by its lower end is caught only by the reviewer's own rows. | A MINOR 3 (second sub-bullet); B m6, B's mutant list, B's tests rubric ("the named reads had none") | BILATERAL. Split out of A MINOR 3. | MINOR | MINOR | DEM (mutants) | m6 has no label; B ran the mutant ("red only in my rows") | yes |
| 7 | Collapsing the bracket read at `Interval` turns five `geom` rows red but no `geom-brep` row: the crate's seven `read_brackets` sites are exercised on point intervals only. | A MINOR 3 (first sub-bullet) | UNILATERAL-A. Split out of A MINOR 3. B's same mutant ran on `geom-core` and `geom` only, and B says nothing about `geom-brep`. | MINOR | — | DEM (mutants) | — | n/a |
| 8 | The mutant that makes `NurbsCurve3<Interval>::bracketed` the identity survives: `a_bracketed_net_keeps_its_ends` compares ends only. | A MINOR 3 (third sub-bullet); B mutants "SURVIVES" plus style Q3 `likely` ("the two survivors' rows") | BILATERAL across tiers: B raises it only at style. Split out of A MINOR 3. | MINOR | style | DEM (mutant) | style; B ran the mutant | no, A higher |
| 9 | The hosted gate (run 50511687591) is red on the diff's own account: two `sweep` fast-set time bars (0.304 s and 0.285 s against 0.25 s), and the author's report does not say so. | A MINOR 4; B m1 | BILATERAL | MINOR | MINOR | DEM | DEM | yes |
| 10 | The PR body is stale. It still describes `SurfaceImage` and `stated_fixture_at`. | A MINOR 5; B n3 (part) | BILATERAL. A adds: an old CI run cited, rows that are not in the tree, a nonexistent work row, "22 sites" and "harmonic (3)", and the `map_approx` line. B adds: the inclusion count reads 11 where it is 12. | MINOR | NOTE | INSP | none (n3 has no label) | no, A higher |
| 11 | The PR reports no differential at all, which the brief required. | A MINOR 5 (bold sentence); A's silent deviations | UNILATERAL-A. Split out of A MINOR 5. B ran its own differential (claim 11) but says nothing about whether the PR reports one. | MINOR | — | INSP | — | n/a |
| 12 | `LoopEdge::lifted` (`props/mod.rs:358`) is a public closure crossing on no list. Its caller `quad_lane::certified_edge` reads one record two ways. | A MINOR 6; B m2 | BILATERAL. B adds `VertexPoints::map` and the caller `props.rs:5695`, and says the census swept by name, not by `Fn(T) -> U`. | MINOR | MINOR | INSP | DEM (an outside probe, f64 to Dual64) | yes |
| 13 | Work row `main-red-a-dual-interval-copy-out-row-overflows-…` is titled a main red (P1). It passes at CI's profile and on hosted, and overflows only at opt-level 0. | A MINOR 7; B m5 (bullet 2) | BILATERAL. Split out of B m5. | MINOR | MINOR | DEM | DEM (m5's label) | yes |
| 14 | The tier-3 row's site list or "22 sites" is stale after the merge (`certified_edge` is missing; `harmonic` has 2 calls). | A MINOR 8; B m5 (bullet 3) | BILATERAL. Split out of B m5. A also names `rim_face`, `ssi/certify.rs:2837` and `boxes.rs:172`. | MINOR | MINOR | INSP | DEM (m5's label; the bullet itself says `likely`) | yes |
| 15 | Row `knots-and-weights-lift-…` does not say the target can be a dual: `Knots::lift`/`Weights::lift` mint values that `new` refuses. | A MINOR 9 | UNILATERAL-A. B's claims 6-9 note says "nothing public mints a refused value beyond the P1 row's two", which acknowledges the row and does not address its wording. | MINOR | — | DEM (probe from outside the crate) | — | n/a |
| 16 | The PR's work row `main-red-the-pinned-corner-wall-at-interval-…` duplicates main's row, which PR 9519 closed; the test is not among hosted failures. | B m5 (bullet 1) | UNILATERAL-B. Split out of B m5. | — | MINOR | — | DEM (m5's label) | n/a |
| 17 | The author's report omits the red row `enclosure_mints::every_variant_of_held_is_a_named_mint` (main's, filed). | A NOTE (claim 13); B n3 (part) | BILATERAL | NOTE | NOTE | none | none | yes |
| 18 | `certified_endpoint_census` drifts in seven files (the same on base and head) and has no open row. | A NOTE (claim 13) | UNILATERAL-A. B reports the same drift and raises no finding about a missing row. | NOTE | — | none | — | n/a |
| 19 | Four production `.geometry()` removals are not itemised in the merge report. | A NOTE (claim 10) | UNILATERAL-A | NOTE | — | none | — | n/a |
| 20 | Four of main's doc lines above `stated_carrier` went with the clearance hunk; they were orphaned on main. | B n1 (claim 10) | UNILATERAL-B. B also lists n1 as a silent deviation. | — | NOTE | — | none | n/a |
| 21 | `Included` is open: an outside crate can derive `MapScalar` and `impl Included`. "Geometry only" rests on restraint. | B n2 | UNILATERAL-B | — | NOTE | — | DEM | n/a |
| 22 | `impl HoldsNoScalar for Closing` (`composite/walk.rs:957`) is a proof-mode tag, where the trait says no certificate is one. | A NOTE ("Unsure") | UNILATERAL-A | NOTE | — | none | — | n/a |
| 23 | The unit row was closed on 2026-12-13 inside an unmerged PR. | A NOTE ("Unsure") | UNILATERAL-A | NOTE | — | none | — | n/a |

**Agreed non-findings, not tallied.** Both reports say that claims 3 (sealed; dual target E0277), 4 (`bracket_read`, and `Sym` under an owed marker), 5 (certificates have no map), 7 (the `&X` impl is gone; the lifetime pin's message), 8 (`minted` goes through `Knots::map`/`NurbsCurve3::new`), 10 (the clearance block is identical to main's) and 13 (the slow set is 534/536) hold. Both also report the same differential corpus, identical between base and head.

**Splits made.** A MINOR 3 splits into #6, #7 and #8. A MINOR 5 splits into #10 and #11. A's claim-13 NOTE splits into #17 and #18. B m4 splits into #4 and #5. B m5 splits into #16, #13 and #14. B n3 splits into #10 (part) and #17, and its "and M1" clause is folded into #2.

**CONTRADICTED.** None coded. Section 6 lists the candidates that were weighed.

## 3. Style findings

Bilateral:
- `scalar_map.rs:19-24`: the doc says `ApproxSurface`'s spec is destructured by name, but `spec_at` (`approx.rs:275`) reads its fields by access.
- `lift.rs:175-183`: the `Walk` doc lists `ValueChannel` and a test recorder, but seven walks ship.
- `places.rs:124-133`: the `value_views!` `$read` arm has no user.
- `clearance.rs:5363`: `Lift::of` re-spells `lift::Brackets::of`.
- `clearance.rs:5372-5377`: `brackets` walks the record twice when one bracket is uncertified.
- `certify.rs:3255/3259`: a local `point` closure re-spells `CertifiedPoint`.
- About 167 (A) or about 140 (B) production `Interval::from_certified` lines sit beside `bracket_read`, with different decoration: two spellings of the bracket read.

A-only:
- `geom/src/scalar_lift.rs:176`: "A `Surface::Approx` projects to its spec" is stale. This is the same class as B's `pcurve_cache.rs:5823` item at a different site.
- `bracketed` caps decoration at `Def` while `read_brackets` at `Interval` does not. This partly overlaps B's "capped at Def / uncapped" remark, which concerns `from_certified` against `bracket_read`.
- `Line::without_tangent` and `ConicArc::without_tangent` are second names for `projected()`.
- `Arc2` derives `MapScalar` and keeps a public `map`.
- `scalar_map::Reads` and `curve_face::cross::Reads` share a name.
- Q7: the reads should be opt-in, as `Included` is, rather than blanket.
- The unit row's last line points at the PR body for the census.
- Off-target: `OffsetCertificate` has public fields.
- Off-target: `review_copy_out_1.rs:11-13` has a stale "RED on the reviewed head" comment.
- Off-target: `Knots::map` uses a plain `assert!`.

B-only:
- Two public traits named `Encloses` exist in `geom-core` (Q1; related to M1).
- `pcurve_cache.rs:5823` still says a surface maps to "an approximating surface's spec".
- The row for the surviving "walked description's base read off the fit" mutant (Q3).
- The `rigid_motion.rs:5981` label still reads "map_scalar" (Q4). The same bullet's rigid-motion row sentence is part of #3 and is not counted here.
- The blanket `Reads` gives `EdgeCurve`/`PcurveCache` seven reads whose image is a spec or a row image (Q8, unsure). See #1 and section 6.
- `copy_out.rs:150` has an `unreachable!` in shipped code (main's).
- Class: re-run the name sweep and the closure sweep at every merge of main.

Cross-tier, counted in section 2 and not here: B's Q3 survivor `bracketed`-as-identity (#8).

## 4. Tally

Each row is tallied at the highest severity either report gives it.

- **MAJOR**: bilateral 0, unilateral-A 1 (#1), unilateral-B 1 (#2).
- **MINOR** (14 rows):
  - Bilateral 10: #3, #4, #5, #6, #8, #9, #10, #12, #13, #14.
  - Severities agree on 7 of the 10: #3, #4, #6, #9, #12, #13, #14.
  - They diverge on 3: A is higher on #8 (MINOR against style) and #10 (MINOR against NOTE); B is higher on #5 (MINOR against NOTE).
  - Unilateral-A 3: #7, #11, #15.
  - Unilateral-B 1: #16.
- **NOTE** (7 rows): bilateral 1 (#17, agree), unilateral-A 4 (#18, #19, #22, #23), unilateral-B 2 (#20, #21).
- **Style**: bilateral 7, A-only 10, B-only 7.

## 5. Tally candidates (unilateral MAJOR)

- **#1, UNILATERAL-A MAJOR, DEMONSTRATED.** The blanket `Reads` impl lets the named reads carry any mapped record across scalars, proof types (`Proposal`, `Bisected`, …) included.
- **#2, UNILATERAL-B MAJOR, DEMONSTRATED.** `enclosure_mints::every_enclosure_the_door_admits_inside_is_on_the_roster` is green on base and red on head: two `Encloses` traits after the merge, and CI never ran the row.

## 6. Alternative dedup readings

- **#1 merged with B's style Q8, or with B m3's "New: the blanket `impl Reads<T> for X`".** This would make #1 bilateral at MAJOR against style, or MAJOR against MINOR, and remove it as a unilateral candidate. It is rejected here: Q8 concerns reads whose image is a spec on `EdgeCurve`/`PcurveCache`, and m3 names the blanket impl as the cause of the NaN defect. Neither raises a scalar crossing or proof types.
- **#1 as CONTRADICTED.** B writes "the doors hold from outside" and "6, 7, 8, 9: the carries stay at one scalar by signature". B's pushed row `a_dual_records_shadows_are_its_projection` also treats a dual record's reads equalling its projection as the contract, which is the reverse of A's "second spelling of the projection" sub-point. This was not coded: B's statements concern the carries and doors, not the named reads, and B never looked at the reads crossing scalars and called it fine.
- **#2 as CONTRADICTED.** A ran the `geom-core`/`geom`/`geom-brep` per-PR set locally at head and saw "5400 run, one red (the `Held` row)". If that set includes `geom-core::all`'s roster row, A saw it green. This was not coded, because A names no such row. A reader who takes A's baseline as an explicit look would code #2 CONTRADICTED.
- **#2 merged with A's `Reads` name-collision style item.** Both are two public items sharing one name. This was rejected because they are different names and different defects, and A ties no red row to its item.
- **#8 coded UNILATERAL-A**, with B's raising counted as style only. MINOR would then be bilateral 9 (7 agree; 2 diverge: #5 B higher, #10 A higher), unilateral-A 4.
- **#7 folded into #6, or #11 folded into #10.** Each fold takes unilateral-A MINOR down by one. Neither changes a MAJOR line.
- **#5 read with B's m4 bullet 3 as informational.** That bullet ends "claim 1's letter only". Reading it as NOTE-level makes #5 agree (NOTE/NOTE) and moves it to the NOTE tally.
