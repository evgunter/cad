# Correspondence coding: PR 10099 at 954846265e4, reviews A and B

Inputs: `A.md`, `B.md`, `RULES.md`, and cited lines read with `git show 954846265e4:<path>`. Nothing was built or run. "Demonstrated" means that the report itself shows an execution.

- "Passing": the other review states the point only in a claims, deviation or run section.
- "Restates": the item repeats a finding of the same review. It is not counted again.
- Headline counts as reported: A 1 MAJOR, 4 MINOR, 7 NOTE. B 1 MAJOR, 5 MINOR, 4 NOTE.

## 1a. Findings of A

| Id | Severity | What it says | Correspondence | Class | Evidence |
|---|---|---|---|---|---|
| A-F1 | MAJOR | The first run bound (farthest boundary point from the whole carrier) is not a per-station run. `run()`, and the max in `run_at`, over-read where the face is narrow at the station, so in-band wedges read as creases and build valid. | BILATERAL: B-M1. MAJOR / MAJOR | code (also a false doc claim) | DEMONSTRATED (triangle and flag extrusions, measured runs) |
| A-F2 | MINOR | `sector_shape.rs:359` doc link was retargeted to the module `parting`, but the code calls the function `parting`; fn and module share a name. | UNILATERAL | doc | inspection |
| A-F3 | MINOR | `crates/topo/README.md:508-512` still carries the "*Not yet*" for check 4. | BILATERAL: B-m1. MINOR / MINOR | doc | inspection |
| A-F4a | MINOR | `extrude.rs:420-428` and `:1014-1026`: `SliverRim` prose still describes the extent lever and "no admitted input is known to reach it". | BILATERAL: B-m5a. MINOR / MINOR | doc | inspection |
| A-F4b | MINOR (part) | `extrude.rs:46`, "levered at the walls' extent", is stale. | UNILATERAL (same class as B-m5, line not cited by B) | doc | inspection |
| A-F5a | MINOR | Much of the meter is unpinned: 12 mutants survive three suites, the tangency side among them. | BILATERAL: B-m4. MINOR / MINOR. Mutant by mutant in 1c | test-gap | DEMONSTRATED (surviving mutants) |
| A-F5b | MINOR (part) | Nothing pins that R is the narrower face's: max-over-faces in `run_at` survives. | UNILATERAL as a gap. B reports "farther face for narrower" as killed (passing, contrary result) | test-gap | DEMONSTRATED (surviving mutant) |
| A-F5c | MINOR (part) | Helper `named()` accepts any finding that names the edge, so the strip row passes on a different refusal. | UNILATERAL (B-S8 makes the same kind of point about another helper) | test-gap | DEMONSTRATED (row passes under the mutant) |
| A-N1 | NOTE | The `SliverJoin` text calls two different readings an "enclosure" and offers "subdivide the parameter box", which does not apply at f64. | BILATERAL: B-m2. NOTE / MINOR | contract-API (message text) | DEMONSTRATED |
| A-N2 | NOTE | The body's 1.3e-17 for the thin slab is the ε=1e-6 figure, and the body does not say so. | UNILATERAL | claim | not shown |
| A-N3 | NOTE | Rows that lost their subject: bool5r1/bool5r2, `fixed_self_loop_dihedral…`, `survives_sliver_dihedral…`, `near_run_bodies`, the shallow dome. | UNILATERAL (B-n3 makes the same kind of point about a different row. B claim 7 calls that row the only one) | test-gap | inspection |
| A-N4a | NOTE | `no_run_is_past…` allows a 1e-3 overshoot and covers only full closed conics. | UNILATERAL | test-gap | inspection |
| A-N4b | NOTE | A's own arc and polygon probes found no over-read by the across run; least read/truth 0.128. | BILATERAL: B claim 3 (passing) for no over-read, B-n4 for reading short. NOTE / passing and NOTE | code (no defect claimed) | DEMONSTRATED |
| A-N5 | NOTE | `lever_over` returns NaN for run = ∞ (bend 0 or 1) and for bend = ∞ with run 0; reachability not established. | UNILATERAL (B claim 1 says infinite inputs were checked by reading, and reports no NaN) | code | DEMONSTRATED for the values |
| A-N6 | NOTE | The contact reader's crossing at a folded arm and a crease dipping into the band between stations are filed; same class as F1. | BILATERAL in part: B claim 5 notes that the PR files the contact reader's crossing. NOTE / passing. The between-stations part is UNILATERAL | code (already filed) | inspection |
| A-N7 | NOTE | `a_rigid_turn_keeps_a_slivers_volume.rs` picks its floor by comparing formatted text with "1e-9". | UNILATERAL | test-gap | inspection |
| A-S1 ★ | Style Q5 | `ReadAcross::run` and `parting.rs` docs claim a station-level guarantee. | Restates A-F1. BILATERAL: B-M1 | doc | inspection (behaviour shown in F1) |
| A-S2 ★ | Style Q3 | `named()`. | Restates A-F5c. UNILATERAL | test-gap | DEMONSTRATED in F5 |
| A-S3 | Style Q4 | README and `extrude.rs` stale prose. | Restates A-F3, A-F4. BILATERAL: B-m1, B-m5a | doc | inspection |
| A-S4 | Style Q1 | fn/module `parting`, link moved to the wrong one. | Restates A-F2. UNILATERAL | doc | inspection |
| A-S5 | Style Q1 | `dihedral.rs:1253` and `:2995` compute the sine by hand beside `parting::sine`, without its cosine fallback. | UNILATERAL | code | inspection |
| A-S6 | Style Q3 | `no_run_is_past…` overshoot and coverage. | Restates A-N4a. UNILATERAL | test-gap | inspection |
| A-S7 | Style Q7 | Floor chosen by formatted text. | Restates A-N7. UNILATERAL | test-gap | inspection |

## 1b. Findings of B

| Id | Severity | What it says | Correspondence | Class | Evidence |
|---|---|---|---|---|---|
| B-M1 | MAJOR | The first run bound is not a bound at a station. `decide_parting` stops on it and `run_at`'s max discards the across run, so L-shaped, flared and arc-wall slivers are blessed as creases. | BILATERAL: A-F1. MAJOR / MAJOR | code (also a false doc claim) | DEMONSTRATED (public-door bodies, valid) |
| B-M1' | MAJOR (part) | With `run_across` alone, two rows redden and slivers near their tips are refused; whether a tip is judged at the station or over the edge has to be settled. | BILATERAL: A-F1, "Context for weighing" (by reasoning; A reports the same mutant as surviving its suites) | code | DEMONSTRATED |
| B-m1 | MINOR | `crates/topo/README.md:502-512`, the "*Not yet*" is false. | BILATERAL: A-F3. MINOR / MINOR | doc | inspection |
| B-m2 | MINOR | `SliverJoin`'s recourse misleads: no parameter box, and the two numbers are not an enclosure. | BILATERAL: A-N1. MINOR / NOTE | contract-API (message text) | DEMONSTRATED |
| B-m3 | MINOR | A strip through a boolean or split is refused only at the finish, as `ResultInvalid`, though the `BooleanError::LineWedges` doc calls such a finding "otherwise a kernel defect"; the operation reads the farther reach and never sees the sliver. | UNILATERAL (A claims 4 and 8 quote the same tier 3 text and call refusals truthful; they do not raise the kind) | contract-API | DEMONSTRATED for the text |
| B-m4 | MINOR | Several guards are pinned by no row that B ran, chiefly "a tangency is read from above". | BILATERAL: A-F5a. MINOR / MINOR. Mutant by mutant in 1c | test-gap | DEMONSTRATED (surviving mutants) |
| B-m5a | MINOR | `extrude.rs:421-428` and `1012-1030` describe the old lever. | BILATERAL: A-F4a. MINOR / MINOR | doc | inspection |
| B-m5b | MINOR (part) | `splitting/rules.rs:558-561`, "the lever tier 3's check 4 reads it at", is stale. | UNILATERAL | doc | inspection |
| B-m5c | MINOR (part) | `edge_wedge.rs:3528`, "D1 meters `sin θ · r(t)`", is stale. | UNILATERAL | doc | inspection |
| B-n1 | NOTE | Past a radius of curvature the meter reads up to twice the true parting; no public door found that builds such a case. | UNILATERAL | code | inspection (arithmetic) |
| B-n2 | NOTE | Vertex readers are listed as "moved to the meter" but use the farther reach. | UNILATERAL | claim | inspection |
| B-n3 | NOTE | `a_wedge_in_band_at_its_vertices_…_straddles` has largely lost its subject. | UNILATERAL (see A-N3) | test-gap | inspection |
| B-n4 | NOTE | `run_across` is safe but often short: 174 of 8,505 under half the truth. | BILATERAL: A-N4b. NOTE / NOTE | code (precision) | DEMONSTRATED |
| B-S1 ★ | Style Q1, Q5 | Two bounds share the name "run from the edge", and the first is used as a floor. | BILATERAL in part: the floor's use is A-F1 / A-S1. The naming point is UNILATERAL | doc | inspection |
| B-S2 ★ | Style Q2, Q3 | `section_run.rs` invariants argued in prose with no failing row: wrapped window, "no crossing found", even-use. | Restates B-m4. Even-use is BILATERAL: A-F5a. The other two are UNILATERAL | test-gap | DEMONSTRATED (surviving mutants) |
| B-S3 | Style Q1, Q7 | The "too wide" switch at an unexplained 2 is written three times. | UNILATERAL | code | inspection |
| B-S4 | Style Q7 | Logs managed by hand over five exits in `decide_parting` and `at_run`. | UNILATERAL | code | inspection |
| B-S5 | Style Q7 | `station: None` silently swaps the narrower run for the farther reach. | UNILATERAL (adjacent to B-n2) | contract-API | inspection |
| B-S6 | Style Q2 | `OWN_DOUBLINGS`, `OWN_CUTS`, `OWN_REST` have no stated reason. | UNILATERAL | doc | inspection |
| B-S7 | Style Q3, Q6 | `a_refused_pairing_ends_as_the_pairing_decision` now accepts refusals where it required success. | UNILATERAL | test-gap | inspection |
| B-S8 | Style Q3 | `narrow()` in `bisector_nodes.rs` accepts any `SliverDihedral` or `NotTransverse`. | UNILATERAL (same kind as A-F5c, another helper) | test-gap | inspection |
| B-S9 | Style Q8 | Over-long comment lines and doubled blank lines. | UNILATERAL | doc | inspection |

## 1c. The mutants inside A-F5a and B-m4

The two reviews ran different row sets, so results can differ without either being wrong. I did not rerun any.

| Mutant | A | B |
|---|---|---|
| Tangency side read off the wrong bound | survived (`bend.below` for `bend.above`; `run()` for `run_above`) | survived (tangency accepted off the lower reading) |
| `sine` without the cosine | survived | survived |
| Plane pad zero | survived | survived |
| `one_conic` off | survived | survived |
| Even-use edges kept | survived | survived |
| `section_above` weakened | survived (×1e-3) | survived (`2r + D` arm dropped) |
| Farther face for narrower | **survived** (in `run_at`) | **killed** |
| Old bound dropped, `run_across` only | **survived** | **killed** |
| Bend from above without its min | **survived** (without the min with `\|k1\|+\|k2\|`) | **killed** (each term alone) |
| `any_way` max for sum; `across` not stripped without a station | survived | not reported |
| Wide-bend fallback; wrapped window pieces; "no crossing found means zero" | not reported | survived |

## 2. Tally under RULES.md

The candidates are the MAJORs. Each review has one.

| Candidate | (a) unilateral MAJOR | (b) class | (c) dedup | (d) demonstrated | (e) fair pair | Enters |
|---|---|---|---|---|---|---|
| A-F1 | **No**: MAJOR, but B-M1 is the same defect | code: yes | one defect with A-S1 and B-M1 | yes, measured wrong values | see below | **No** |
| B-M1 | **No**: MAJOR, but A-F1 is the same defect | code: yes | one defect with the floor part of B-S1 and A-F1 | yes, bodies built valid | see below | **No** |

**Tally: A 0, B 0.**

On (e): neither report says that it was interrupted or truncated, and both reach their final sections. B says that a wider `sweep` pass and some suites timed out; A lists suites that it did not run. The logs were out of bounds, and `RULES.md` holds only items 6 and the start of 7, so the "item 4" condition was not checked. If (e) failed, the pair would be excluded and the zeros would be missing data.

## 3. Severity divergence and unilateral MINORs

**Bilateral, with different severities**

| Point | A | B |
|---|---|---|
| Misleading `SliverJoin` recourse (A-N1 / B-m2) | NOTE | MINOR |

Two more pairs set a NOTE against a passing mention: A-N4b (B claim 3) and A-N6 (B claim 5). The other bilateral pairs agree: F1/M1 MAJOR, F3/m1 MINOR, F4a/m5a MINOR, F5a/m4 MINOR, N4b/n4 NOTE. The verdicts differ: A APPROVE-WITH-FIXES, B NOT-MERGEABLE-AS-IS.

**Unilateral MINORs**

| | Whole findings | Unilateral parts of bilateral MINORs |
|---|---|---|
| A | **1**: F2 (doc) | 3: F4b (doc), F5b (test-gap), F5c (test-gap) |
| B | **1**: m3 (contract-API) | 2: m5b (doc), m5c (doc) |

Mutants that only one review tried are left in 1c and are not counted as parts.

## 4. Judgement calls I was unsure of

1. **A-F1 = B-M1.** The bodies differ (A extrudes a triangle and a flag; B cuts L shapes and arc walls), and A allows that the fix may be to the words alone. I coded one defect because both name the same bound, the same max in `run_at`, and the same early stop in `decide_parting`. I am confident of this one; it decides the tally.
2. **B-m3 as unilateral.** A saw the same tier 3 text on a strip and judged it truthful. That could be coded "passing, contrary view", which would leave B with no whole unilateral MINOR.
3. **A-F5b as unilateral.** B tried a mutant described the same way and killed it, so the reviews disagree on a fact. It may be a difference in rows run or in how the mutant was made.
4. **A-F5a = B-m4.** Coded bilateral as a class ("guards unpinned"), since both single out the tangency side. The exact mutants overlap only in part.
5. **A-N3 and B-n3.** Same kind of point, no row in common, so coded unilateral each way.
6. **A-N1 / B-m2 class.** Coded contract-API because the text is a refusal's recourse; doc is arguable. The tally does not depend on it.
7. **A-N4b / B-n4.** A gives the short reading as a fuzz figure and not as a complaint. "Passing" would also be fair.
8. **B-S1.** Split between the floor's use (bilateral) and the shared name (unilateral).
