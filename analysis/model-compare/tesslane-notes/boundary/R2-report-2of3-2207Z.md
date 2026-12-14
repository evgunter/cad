REVIEW — PR 9299, part 2 of 2.

**Findings**
- MINOR 1, DEMONSTRATED — cost blows up on three shapes, and nothing states it. (i) `solid.rs:271 pairs` + `contacts`: memory quadratic in the triangles on one line: 4,000 wedges about one edge (16,000 triangles) was killed by the OOM killer at the 15 GB limit; 1,000 wedges took 13.7 s, 200 took 0.59 s. (ii) Time quadratic in a pole fan: fans of 500 / 2,000 / 8,000 (two bands) took 0.20 / 2.8 / 57 s. (iii) `solid.rs:757 classes` + `:721 count` (every class walks every live triangle, no tree): 64 / 216 / 512 / 1,331 disjoint cubes took 0.05 / 0.39 / 2.0 / 15.4 s (15,972 triangles), which is the shape of a solid with many voids. Real ball fans were small enough not to show at δ ≥ 1e-5.
- MINOR 2, DEMONSTRATED — a false `at` at subnormal scale. Two crossing boxes scaled by 1.12e-44 are refused (right) with `at` = [1.26e-26, 1.26e-26, 1.26e-26], eighteen orders off the mesh. `arith.rs:107-113 Iv::enclosing` replaces any magnitude under 1e-290 by (0, 1e-289), `pred.rs:58 estimate` divides the midpoints, and `held_by` then culls with it, so `stack`/`tris` on `overlap` and `line_failure` can be wrong too. Same scale, box counted twice: `at` right.
- MINOR 3, DEMONSTRATED — `bounds.rs:169-171` `# Errors`: "the first solid in patch order that fails" and "the least unbalanced edge". Solid 1 inside out plus a bad index in solid 2 names solid 2's index; the edge named is the one with the least corner-id pair, not the least imbalance.
- MINOR 4, BY-INSPECTION — `crates/mesh/tests/reach_probes.rs:250-257`: `check_volume` is no longer called where δ·area ≥ volume, with the reason "admits any mesh". `validate.rs:318` is still a two-sided band there, so an assertion that could go red was dropped on a reason that overstates; `validate.rs:312` carries the same sentence.
- MINOR 5, BY-INSPECTION — `crates/sweep/tests/snowman.rs:1549, 1571`: the band 0.5..=1 becomes ≤ 1 plus `read_bounds == Ok` (the work row planned this); `:1579` discards the read on the two remaining cells of a row now titled "bounds a region".
- MINOR 6, BY-INSPECTION — stale premises left standing: `docs/GUIDE.md:926-928` "Its signed volume is positive: the winding really is outward", forty lines above the unit's edit; `crates/stl/examples/export_acceptance.rs:47` asserts positive volume beside the new read; `docs/renders/band-2026-11/scenes.rs:149` still calls `write_binary(&mesh, ..)` and no longer compiles; `docs/guide/meshing.md:205-250` and `docs/guide/fail-loud.md:538-573` show the Python STL doors with no word of the new refusal.
- MINOR 7, DEMONSTRATED (mutants) — missing rows: −0/+0 matching; exactness at mesh level (a crossing only the exact arm decides); a cavity that passes; a face-to-face pair.
- NOTE — `Mesh::chordal` and `FacePatch::solid` are public, so the type proves "read", not "δ as asked" or "solids as the body's": one `SolidKey` per patch reads every face apart.
- NOTE — the ball at δ 1e-6 (about 10M triangles) was OOM-killed in my probe; I did not attribute it to tessellate or the read. The bored-ball and thin-ring timing cells died with it; their verdicts ride CI's two stl rows.
- NOTE — `bounds.rs:217` `unwrap_or(u32::MAX)` and `arith.rs:220` `unwrap_or(0)` are unreachable fallbacks written silently in a fail-loud tree.

**Rubric**
- Idiom and structure: 4. One polynomial written once over `Ring` and evaluated twice is clean; the proof's steps live in five `unreachable!`s, and the cost has no bound.
- Test quality: 3. Each arm fails alone and 12 of 15 mutants die, but the rows are 16 hand fixtures: no differential row, and four gaps (MINOR 7).
- Doc and comment honesty: 4. Module docs match the code; three overstated sentences (MINORs 3, 4) and stale neighbours (MINOR 6).

## Style
- Q1, sure — `bounds/bvh.rs` (109 lines) is a second box tree beside `crates/bvh` (`Bvh::build`, `overlapping`, closed boxes, already in mesh's graph through geom and topo; mesh would need a direct edge). Undisclosed.
- Q1, sure — `arith::Dy` repeats `geom-brep`'s `exact_dyadic::Dy` (same layout, decode and name; test-only and `pub(crate)` there); more private f64→BigInt decoders at `topo/src/props.rs:10551` and `geom-brep/src/ssi/compensated.rs:314`. A shared home would sit in geom-core, below both. A class: look for the next exact type too.
- Q1, likely — `pred::line_side` / `orient` against `geom_core::exact::line_side` / `triple_product`: one determinant, two exact homes. `Expansion` could not serve (normal range only); `geom_core::Interval` could have served as the filter but lacks the stays-a-point lane.
- Q1, sure — inside the unit: the `class` closure twice (`solid.rs:567`, `:914`); the `o2`/inside/separated logic twice (`:374-381`, `:810-816`); `along_diff` and `cross_held` are predicates living in solid.rs while pred.rs holds the rest.
- Q1 constants, likely — `1e-12`, `1e300`, `1e-290`, `1e-289` (`arith.rs:106-110`) and `1e-6`, `1e-200` (`solid.rs:698`) are unnamed and their mutual consistency is the unstated argument of claim 4.
- Q2, likely — `solid.rs`'s module doc is 28 lines and is not carrying too much; the argument is carried by `unreachable!` messages (`:595`, `:614`, `:631`, `:656`, `:684`, `:776`, `:794`, `:831`, `:847`, `:869`). If a step is wrong the STL door panics where the clause says it refuses typed.
- Q2, unsure — `bounds.rs:215` `+ 0.0` is a one-line comment doing a rule's work, with no row.
- Q3, sure — see claim 6: no row for −0, none for a passing cavity, exactness guarded only at the arithmetic level.
- Q3, likely — `a_point_winding_two_fails`' doc says (b) cannot fail alone; true, and it means the `Winding` arm is only ever reached together with a `Side` failure, so which arm is reported is a choice no row pins.
- Q4, sure — MINOR 6's five sites; doc rotted in each, code not drifted. Likely more: `pncad-py/src/py/mesh.rs` near 397 ("divergence-theorem"), `crates/mesh/src/trimmed.rs:5006`.
- Q5, sure — `bounds.rs:169-171` (MINOR 3). Likely — `stl/src/lib.rs:179` "outwardness is the mesh's guarantee" under a header that now gives it to the read. Unsure — `NotFinite` "no file can hold it" for a finite f64.
- Q6, likely — empty-mesh pass and the f64-normal/f32-read split are deviations with no scheduled follow-up; an open row exists for the first and is not cited.
- Q7, unsure — Python `StlError` now carries the read's refusal as 17 optional fields over four kinds; the one-call-to-change that the work row asks for is harder to see there. Unsure — `Along::Interior(Box<([LinePt; 2], [P; 3])>)` is an unnamed tuple.
- Q7, likely — `classes` uses `seen: Vec` with `contains`, and `count` ignores the tree the struct already holds.
- Q8 — read `solid.rs` end to end: the findings above; nothing else.
Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6 (in part), Q7, Q8.

**Executed**: the oracle fuzzers (440k soups), 45 hand cases, exact-rational adjudication of 33 disputes, 15 mutants on the unit's 16 rows, timing probes (spheres, fans, cubes, shells, crossings, wedge books, real ball at six δ), `gh api` check runs and three job logs. **Read only**: claims 7, 9, 12, 13 and the per-file classification of claim 11 (two parallel readers of mine; I spot-checked GUIDE.md:926, export_acceptance.rs:47, reach_probes and snowman diffs); pncad-py and the stubs were not run; sweep, pncad-py and demo suites not built. Nothing committed, pushed or posted; checkout clean at the frozen head.
**Kept in my container** (`/tmp/claude-0/s/177522676082/scratchpad/`): `probe/` (oracle lib, `fuzz`, `fuzz2`, `cases`, `perf`, `cubes`, `real`), `exact2.py`, `mutants.py`, `mutants.log`, `fuzz2_long.log`. The oracle is worth a permanent row only on dyadic coordinates; elsewhere it needs the exact adjudicator.
