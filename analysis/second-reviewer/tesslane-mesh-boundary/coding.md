# Blind coding — tesslane-mesh-boundary (PR 9299, head 94984909c1), reviewers A and B

Sources read: `A.md`, `B.md` only.

## 1. Verdicts

| | Verdict | MAJOR | MINOR | NOTE | Style items |
|---|---|---|---|---|---|
| A | APPROVE-WITH-FIXES | 0 | 6 (M1–M6) | 3 (N1–N3) | 18 (S1–S18) |
| B | APPROVE-WITH-FIXES (repeated in addendum) | 0 | 7 (MINOR 1–7) | 3 (unnumbered) | 15 bullets (14 with findings; the Q8 bullet reports nothing; Q1 "inside the unit", Q5 and Q7 bullets each hold several items) |

## 2. Correspondence table

Key: EXEC = demonstrated by execution; INSP = by inspection. "claim" = raised only in claim / deviation / executed text, with no severity label. Context excluded from the table (not a finding against the unit): both say the two `gate ok` reds are not this unit's.

| # | Finding | A ref / label | B ref / label | Coding | Class | Evidence |
|---|---|---|---|---|---|---|
| 1 | No mesh-level row pins exactness (midpoint-decision mutant caught only by arith unit row) | M1 / MINOR; claim 6 | MINOR 7; claim 6; addendum / MINOR | BILATERAL | test-gap | EXEC (mutants) both |
| 2 | `EXACT_PRODUCT_FLOOR` drop survives all rows (fuzz: 212 verdict changes + 111 panics) | M1, claim 6 / MINOR | not raised | UNILATERAL-A | test-gap | EXEC (mutant + fuzz) |
| 3 | Class-point-on-other-triangles mutant survives; probably equivalent | claim 6, S8 / claim + style | claim 6 / claim | BILATERAL | test-gap | EXEC both |
| 4 | −0/+0 matching has no row; `bounds.rs:215 + 0.0` comment does a rule's work | not raised (claim 14 confirms the behaviour only) | MINOR 7, claim 6, Q2, Q3 / MINOR | UNILATERAL-B | test-gap | EXEC (mutant survived) |
| 5 | No row passes a cavity | not raised (its probe passes one; no gap stated) | MINOR 7, claim 6 / MINOR | UNILATERAL-B | test-gap | INSP |
| 6 | Shared plane area between two components of one solid refused (`Side 1/1`); no row; not in implementer's list | claim 2 / claim | claim 2, MINOR 7, addendum / MINOR | BILATERAL (claim vs MINOR) | test-gap / contract | EXEC (probes) both |
| 7 | STL families accept only winding −1; one arm pinned | S18, rubric / style | not raised | UNILATERAL-A | test-gap | INSP |
| 8 | `Winding` arm only reached with a `Side` failure; which arm is reported is unpinned | not raised | Q3 / style | UNILATERAL-B | test-gap | INSP |
| 9 | No differential/oracle row (oracle worth keeping) | Executed / claim | rubric, addendum / claim | BILATERAL | test-gap | EXEC (both ran oracles) |
| 10 | Quadratic cost: pole fan, wedges on one line (B: OOM at 15 GB), many components; linear `contains` scans, `count` ignores tree | M2 / MINOR; S9 style | MINOR 1 / MINOR; Q7 style | BILATERAL | code | EXEC (timing) both |
| 11 | `held_by` float prefilter on `estimate()` with unnamed 1e-6/1e-200 (and arith 1e-290 etc.); safety argument unwritten; `estimate` doc says "reporting only" | claim 4, 15, S7, S13 / claim + style | claim 4, Q1 constants / claim + style ("yours to rule") | BILATERAL | doc-or-claim | INSP (+fuzz) |
| 12 | Wrong refusal report at subnormal scale (`at` far off mesh, wrong `Side`); `at` is a float estimate | N1 / NOTE | MINOR 2, claim 14(h), addendum / MINOR | BILATERAL (NOTE vs MINOR) | code | EXEC both |
| 13 | `bounds.rs` `# Errors` false: index/finite scan precedes solids ("first solid in patch order"); "least unbalanced edge" is least id pair | M6, claim 14 / MINOR | MINOR 3, claim 14(b), addendum / MINOR | BILATERAL | doc-or-claim | EXEC (probe) both |
| 14 | `reach_probes` `check_volume` dropped on false reason "admits any mesh" (validate.rs:310–318 band is two-sided) | M3 (+M5) / MINOR | MINOR 4, addendum / MINOR | BILATERAL | test-gap + doc | INSP (A: arithmetic; B: inspection) |
| 15 | Snowman cells weakened (band → read Ok; two cells discard read); row name `…encloses_its_volume` stale | claim 11(i), M5, S17 / MINOR | MINOR 5 / MINOR | BILATERAL | test-gap | INSP |
| 16 | Edited snowman row vs 0.25 s fast bar | claim 10: measured 0.196 scaled, "0 rows at bar" / claim | addendum: 3 of 4 job-log runs over bar, no slow-list entry / claim | BILATERAL (opposite conclusions) | test-gap (CI) | EXEC (measured) both |
| 17 | Retired "positive volume = outward" premise / stale STL text in docs (GUIDE.md:926, py mesh.rs:398, pyi, meshing.md, fail-loud.md, export.rs:21, stl lib.rs:179, trimmed.rs:5006) | M4 / MINOR | MINOR 6, Q4, Q5 / MINOR | BILATERAL | doc-or-claim | INSP (grep) |
| 18 | Example/demos still assert positive signed volume as pre-flight | S14 / style | MINOR 6 (export_acceptance:47) / MINOR | BILATERAL (style vs MINOR) | code (example) | INSP |
| 19 | `docs/renders/band-2026-11/scenes.rs:149` no longer compiles (outside CI) | M4 / MINOR | MINOR 6 / MINOR | BILATERAL | code | INSP (neither reports compiling it) |
| 20 | Empty mesh / empty patch / no-area-only solid pass (writer emits empty file; open row not cited; `check_mesh` says `NoTriangles`) | claim 14 / claim | claim 14(c), Q6, addendum / claim + style | BILATERAL | contract-API | EXEC both |
| 21 | Writer refuses (`DegenerateTriangle`, f64) a mesh the read passed; no row drives a collinear triangle through a writer | claim 11(iii), 14 / claim | claim 14(i), addendum / claim | BILATERAL | contract-API | A EXEC (probe); B INSP |
| 22 | Proof carried by `unreachable!`s; an exhausted bound panics on the export path | claim 14, S10 / claim + style | claim 3, Q2, rubric / claim + style | BILATERAL | code | INSP (none fired in fuzz) |
| 23 | Silent `unwrap_or` fallbacks in fail-loud tree (`bounds.rs` u32::MAX; B also `arith.rs:220`) | claim 4, S12 / style | claim 4, NOTE / NOTE | BILATERAL | code | INSP |
| 24 | Refusal payload depends on triangle order | claim 5, 14 / claim ("not a function of the triangle set") | claim 5, 14(e) / claim ("a function of the mesh") | BILATERAL | contract-API | EXEC both |
| 25 | `FacePatch::solid` / `Mesh::chordal` public; grouping by key equality (null keys one solid) | claim 7, 14 / claim | NOTE, addendum / NOTE | BILATERAL | contract-API | INSP |
| 26 | `chordal` not validated (NaN δ printed as given) | claim 14 / claim | not raised | UNILATERAL-A | contract-API | INSP |
| 27 | Non-finite position named by no triangle is ignored | claim 14 / claim | not raised | UNILATERAL-A | contract-API | INSP |
| 28 | pncad-py sets `chordal` on corrupt-mesh arms whose Display names no δ | not raised | claim 14(a), addendum / claim | UNILATERAL-B | contract-API | INSP |
| 29 | `Edge` arm carries "finer δ" tail it cannot reach | not raised (claim 8 notes the tail, no defect) | claim 14(g), addendum / claim | UNILATERAL-B | doc-or-claim | INSP |
| 30 | `faces` of a class failure is one triangle's face (clause: "faces around it"); dedup in triangle order | claim 14 / claim | claim 14(f) / claim | BILATERAL | doc-or-claim | INSP |
| 31 | f32 narrowing turns exact touches into real crossings, which are refused; clause does not cover it | not raised | claim 15, addendum / claim | UNILATERAL-B | doc-or-claim | EXEC (exact winding 2 verified) |
| 32 | Ball at δ 1e-6 (~10M tris) OOM-killed, unattributed | not raised | NOTE / NOTE | UNILATERAL-B | code (unattributed) | EXEC |
| 33 | Work row `a-body-thinner-than-delta-…` still `status: open` | N2 / NOTE | not raised | UNILATERAL-A | doc-or-claim | INSP |
| 34 | Stale counts `tags.rs:441`, `errors.rs:856`; `compile_fail` doctest has no error code | N3 / NOTE | not raised (claim 7 notes the doctest exists only) | UNILATERAL-A | doc / test-gap | INSP |
| 35 | `arith::Iv` duplicates an existing interval | S1 / style (interval-transcendentals `round.rs`, floor twin) | Q1 / style (`geom_core::Interval` could have served) | BILATERAL (different target) | code | INSP |
| 36 | `arith::Dy` duplicates existing BigInt dyadics | S2 / style | Q1 / style | BILATERAL | code | INSP |
| 37 | `bounds/bvh.rs` duplicates `crates/bvh` | S3 / style | Q1 / style | BILATERAL | code | INSP |
| 38 | `pred::line_side`/`orient` duplicate `geom_core::exact` | not raised | Q1 / style | UNILATERAL-B | code | INSP |
| 39 | `class` closure written twice; comparator two spellings | S4 / style | Q1 / style | BILATERAL | code | INSP |
| 40 | `o2`/inside/separated logic twice (A: plus `holds`/`flat`) | S5 / style | Q1 / style | BILATERAL | code | INSP |
| 41 | `along_diff`, `cross_held` live in solid.rs, not pred.rs | S6 / style | Q1 / style | BILATERAL | code | INSP |
| 42 | `Along::Interior` unnamed tuple (A: doc names absent fields) | S11 / style | Q7 / style | BILATERAL | code | INSP |
| 43 | "the boundary's own" means language boundary beside new `boundary_failure_tag` | S15 / style | not raised | UNILATERAL-A | doc-or-claim | INSP |
| 44 | py `mesh.rs:230–236` `filter_map` silently drops a face with no patch | S16 / style | not raised | UNILATERAL-A | code | INSP |
| 45 | Python `StlError` carries refusal as 17 optional fields | not raised | Q7 / style | UNILATERAL-B | contract-API | INSP |
| 46 | `NotFinite` "no file can hold it" said of a finite f64 | not raised (claim 4 notes the behaviour only) | Q5 / style | UNILATERAL-B | doc-or-claim | INSP |

## 3. Blind re-grade

| # | Mine | Reason where it differs |
|---|---|---|
| 1 | MINOR | |
| 2 | MINOR | |
| 3 | NOTE | |
| 4 | MINOR | |
| 5 | MINOR | |
| 6 | MINOR | B's row gap; A's claim-only label undersells a behaviour no row pins |
| 7 | NOTE | |
| 8 | NOTE | |
| 9 | NOTE | |
| 10 | MINOR | exotic shapes; verdict unaffected |
| 11 | MINOR | an exactness claim resting on an unstated float bound, sound only by an argument nobody wrote down |
| 12 | MINOR | above A's NOTE: the refusal text is a stated contract, and here it is false (only at subnormal scale) |
| 13 | MINOR | |
| 14 | MINOR | |
| 15 | MINOR | |
| 16 | MINOR | the timings conflict; B's raw job-log figures over the bar make it a real CI item |
| 17 | MINOR | |
| 18 | NOTE | below B's MINOR: the assert is still true for good meshes; only its reason is stale |
| 19 | MINOR | |
| 20 | NOTE | known, tracked deviation |
| 21 | MINOR | a passed mesh that the writer refuses is a gap in the type's promise, though the refusal is typed |
| 22 | NOTE | |
| 23 | NOTE | |
| 24 | NOTE | |
| 25 | NOTE | |
| 26 | NOTE | |
| 27 | NOTE | |
| 28 | NOTE | |
| 29 | NOTE | |
| 30 | NOTE | |
| 31 | NOTE | the refusal is right for the written f32 mesh; this is a clause wording gap |
| 32 | NOTE | |
| 33 | NOTE | |
| 34 | NOTE | |
| 35–43 | NOTE | |
| 44 | MINOR | a silent drop in fail-loud code, though unverified |
| 45 | NOTE | |
| 46 | NOTE | |

No row re-graded MAJOR.

## 4. Tally candidates

None. Neither reviewer labelled anything MAJOR (both: "No MAJOR"), so criterion (a) fails for every unilateral row. The strongest unilateral rows backed by execution are #2 (A, MINOR, mutant + fuzz) and #4 (B, MINOR, mutant). Both are test gaps below MAJOR.

## 5. Counts

Total rows: 46. BILATERAL: 28 (row 16 contested, with opposite conclusions; severity diverges on rows 6, 12 and 18).

UNILATERAL-A: 8
- By A's label: MINOR 1 (EXEC 1: #2); NOTE 2 (INSP: #33, #34); style 3 (INSP: #7, #43, #44); claim only 2 (INSP: #26, #27). Demonstrated 1, by inspection 7.
- By my re-grade: MINOR 2 (#2 EXEC, #44 INSP); NOTE 6 (all INSP).

UNILATERAL-B: 10
- By B's label: MINOR 2 (#4 EXEC, #5 INSP); NOTE 1 (#32 EXEC); style 4 (INSP: #8, #38, #45, #46); claim only 3 (#31 EXEC; #28, #29 INSP). Demonstrated 3, by inspection 7.
- By my re-grade: MINOR 2 (#4 EXEC, #5 INSP); NOTE 8 (EXEC 2: #31, #32; INSP 6).

## 6. What each executed (their own statements)

**A**
- Independent i128-exact oracle fuzz: 27,000 soups, each also read under 7 exact variants (scaling into the subnormals, shear, mirror, shuffle, shift).
- 10 mutants against the 18 new rows; 3 of them also against the fuzz.
- 28 hand probes through `read_bounds` and `stl::write_binary`.
- Cost runs in release with overflow checks: ball up to 986k triangles, gridded box, sheets, pole bipyramid, wedges, 512 cubes.
- Bored ball, thin ring and thick bored ball through `tessellate` at 11 δ each, against a float winding sampler, plus a cloud check of the thin-ring slivers.
- Check runs and job logs read through the REST API.
- Not run: the full mesh/stl/sweep suites, Python, a multi-solid body, the implementer's re-count.

**B**
- f64 solid-angle oracle fuzzers over 440k soups (polycubes, nested bodies, T-junctions, many scales).
- Exact-rational (Python Fractions) adjudication of 32 of 34 disagreements; its executed list says 33.
- 45 hand cases.
- 15 mutants on the unit's 16 rows in a scratch harness.
- Timing probes: spheres to 2.56M triangles, fans, cubes, shells, crossings, wedge books, a real ball at six δ (the 1e-6 run was OOM-killed).
- `gh api` check runs and three job logs, including the snowman timings used in the addendum.
- Not run: pncad-py, sweep and demo suites. Claims 7, 9, 12 and 13 were read only, partly by two parallel readers of B's own.

## 7. Signs of a glimpse

None seen. B's addendum answers the *implementer's* report: "Its M8 note", "its M10" and "17–19 µs at opt 2" are not A's labels or figures, since A has M1–M6 and measured 5.5–11.8 µs. A's claim 14 is likewise against "the implementer's list".

Some phrasing and structure is shared: both use claims 1–15, Q1–Q8 style tags, the same rubric axes, and the identical opener "frozen head 94984909c1 (branch had not moved)". Both also land on the same `solid.rs:696` / 1e-6 / 1e-12 reasoning and the same "clause's (c) to the letter" reading of the face-to-face refusal. This fits a shared brief and the same code, not cross-sight: the numbers and the probes differ throughout.
