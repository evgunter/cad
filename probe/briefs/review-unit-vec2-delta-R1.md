DELTA REVIEW of PR 8364 (`boxfinish/unit-vec2`) at `589e55e7d4`, base `2247d94daf`. Reviewer branch `boxfinish/unit-vec2-review-1` at `79e35e5073` (the new head merged in; this text is `review/unit-vec2-r1/REPORT-delta.md`, tables beside it).

**Verdict: APPROVE-WITH-FIXES**, and the fix is not in the unit's code. I found no defect in the delta: every claim D1 and D3 to D8 held under probes and mutants. What stands between this head and a merge is D2: `gate ok` is red on this head, on two rows main is red on, which the fix pass's own file edits pulled into this PR's selection. One of them the body does not list.

## MAJOR

**G1. The hosted gate is red on this head** (run 47587495153, `gate ok` failure; `test (kernel)` steps 13 and 15). DEMONSTRATED (job log). sure.
- Step 13, ε 1e-12: `sweep::all self_intersection_proves_injectivity::a_flush_union_at_the_session_boxs_wall_holds`, `EndpointEnd` at `1.36e-12` against a band of `1e-12`. Listed in the body; payload is the GREEN row's. The diff does not reach it. It runs here because the fix pass edits that file (five helper bounds gained `PlaneUnitTarget`), which selects the file's ε rows.
- Step 15, slow set: `geom-core::all certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`. **Not listed in the body.** Counted on the merge ref: `topo/src/clearance.rs` 71/20 and `topo/src/injective.rs` 294/95; listed: 65/20 and 292/99. Main's tip carries the same stale list, and the diff touches neither file, so this is main's drift (BY-INSPECTION for main; I did not build main). On the branch alone the row passes (run), so the unit's own entry (`test_support.rs` 8/2) is right. It runs here because the fix pass edits the census file. No open GREEN row names these two topo counts that I found.
- Every other job that ran is green at step level: lint (tracker, ruff, actionlint, gates, fmt, clippy, rustdoc), `test (app)` (the old head's red is gone: the viewer row is in the slow set), `test (kernel)` fast set and doc-tests, python, viewer app and wasm32, mesh budget, demos.

## MINOR

**d1. The body's "what ran" and inherited-reds list do not cover the merge ref.** "2396 of 2399 pass, the three inherited" is true of the branch and false of what the gate tests (G1's census). sure.

**d2. One kernel doc still spells the table loop without saying what it gives up.** `profile/src/lib.rs`, `ProfileLoop`'s type doc ("The authoring door compiles … `let square: ProfileLoop<f64> = Open … .into();`"). The guide, `pncad`'s docs and the bindings no longer do (grep of `Profile::new(` and `: ProfileLoop<` over docs, READMEs, `pncad`, `pncad-py`). BY-INSPECTION. sure.

## NOTE

- **The constant jet (D1).** No shipped caller lifts a direction to a dual: `UnitVec2::lifted` has one caller, `ValidatedSegment::lift` (test-support), reached at `f64`, `Dual64`, `Interval`. What would stop one: nothing in the type (`lifted` is public and unconditional). The dual gate catches a file that names a concrete dual, not a generic `U: PlaneUnitTarget` caller (its stated gap 4). Such a caller would read a zero derivative for a direction that turns with the parameter. unsure it matters before a caller exists.
- **`compile_fail` doctests.** Two name an error code (`E0599`, `E0277`); stable rustdoc does not check codes (likely: I did not test it), and the two older ones name none. Each does fail for its stated reason today (read).
- **"The prescale is exact"** holds unless the two components of `d` are more than about `2^1000` apart at `f64`, where the small one underflows under the scaling; the image is then off by less than an ulp. My grid (17 × 17 edge values, both signs) found no non-unit, wrong unit or half poison.
- **The `UnitVec3` row.** Its production caller list matches my grep (the three other `dir.map_scalar` hits are `#[cfg(test)]` mounts). `RigidMotion::map_scalar` also takes a closure and is not named there. unsure it is the same hole (I did not read whether it re-measures). No `UnitVec2` is reachable through either: nothing converts a `UnitVec3` to a `UnitVec2`.
- **The tube window** drops a normalization, so a revolve window's stored frame can move by an ulp at `f64`. The body states the change, not that values move. The hosted fast sets are green.
- Over a box that spans magnitudes the makers' enclosures are valid and useless (`normalized` over `x ∈ [1e-200, 1e200]` answers `x ∈ [−5e-324, 1e200]`). Not a defect.

## Per claim

- **D1. Held.** From outside `geom-core` I found no way to a non-unit: no closure, no `Default`, no `From`, no public field; the sealed method's token is unnameable (private module, no re-export, no constructor); `geom_core::test_support` ships two predicates and no maker; every maker over my edge grid answers a unit or poison in both components. `Sym<f64>`, `Sym<Interval>`, `Dual<Dual<f64>>` do not compile as targets (the last found by my own probe failing to build). To `Interval`: holds a unit, at most `4ε` wide, a poisoned unit lifts to a poisoned box, and `spun_onto` of it holds a rotation's column. Nobody crossed to `Sym` before, so "a lift there mints again" describes `ProfileLoop::map_scalar` then validation, as on the old head. The gate's reason is true today (the constant jet reaches no topo door: one fixture caller).
- **D2. Red** (G1).
- **D3. Held.** The row passes on this head; under a mutant that restores carried directions on the table route (`canonicalize_loop` and `into_loop`) it is red on three of its four cells (`via cw` finishes, `bulge cw` and `split circle` go back to `MappedSource`), and four other rows are red with it (`a_verbs_loop_read_back_as_a_table…`, `a_tables_arcs_radials_are_minted…`, both far-pose rows). A cell that starts finishing fails `starts_with(stage)`.
- **D4. Held.** `f64`: 578 vectors × `normalized`, `chord`, four `reflected_across`, nine bulges of `from_chord_radials`, plus `of_angle` and `radial_from` at non-finite inputs: 0 findings. Where a direction is named the unit points along it, and the reflection is the reflection to `1e-12`. `Interval`: each box holds a unit or is unbounded; members sampled lie inside. `Sym<f64>`: all six makers' `x² + y² − 1` proven, the prescaled reflection included.
- **D5. Held.** 14 mutants, each alone, against `geom-core`'s fast set (1346 rows): all red in `geom-core`'s own rows (`mutants-delta.txt`). Enclosure widened by `1e-3` → `each_crossing_is_its_sentence`; quarter turn, sin/cos swap, sense ignored, `Neg` a no-op, turn the other way, reflection across the normal, both axis mutants → `each_maker_points_where_its_name_says`; the lift as points and a dual tangent of one → `each_crossing…`; `whole` a no-op and the reflection without its prescale → `a_maker_at_the_formats_edges…`; the chord lowering without its prescale → its own edge row. The bounds: `4ε` on the crossing is tight; `1e-14` on point boxes is tight; `1e-4` on `±1e-6` boxes lets a 50-fold widening pass, at one fixture per maker.
- **D6. Held.** The third pass cannot match a unit made without `sin_cos` (a literal axis, a quotient by a stored radius) handed to a door other than `spun_toward`. I looked: literal axis `Vec2`s in `profile`, `sweep`, `editor-core`, `geom` `src` are all `RevolveAxis { dir }` / the axis frame (`tube.rs`, `axis.rs`, `verbs/sweep.rs`), on the lathe row's ground.
- **D7. Held.** Every maker has a shipped caller except `lifted` (fixture only, as stated). The `Seg::unit` note is on the profile row, not at the site in `seg.rs`.
- **D8. Held.** The census disposition is true (six bare end reads, all in `box_holds_a_unit`); the corrected texts and three rows read right; shipped test support offers no door.
- **Unchanged against base:** my `f64` differential (45 documents, constructed route) is identical to base, 0 of 7668 lines; stages and counts over boxes are identical to the old head on all 60 cells; the far pose likewise.

## My findings on `da2c4afca8`

- M1 (gate, viewer row): fixed; the gate is red for other reasons (G1).
- M2 (`map_scalar`'s closure): fixed, by a sealed target list.
- m1 (table route unpinned, guide): fixed (row, guide); residue d2.
- m2 (three false doc sentences): fixed.
- m3 (non-units at the format's edges): fixed; re-probed on a grid.
- m4 (`carrier_tangent`'s arithmetic unlisted): stated in the body, unchanged in code, as it should be.
- m5 (rows do not pin what they name): fixed; every mutant now dies in `geom-core`.
- m6 (tube window): fixed.
- m7 (three stale rows): corrected.
- Notes: the fixture lift's narrowing is now a bound; `UnitVec2::new` gone; the line director's missing reader and the in-plane lift filed; the rocker narration fixed; `turned_by`'s drift unchanged (still covered by `measured_frame`).
- Style: the path test docs, the `seg.rs` message, the three hand quarter turns, `reversed`, the copied helpers and the dead mutant block: fixed or gone. The double hold of "a table carries none" and `Seg::unit`'s second division: filed, still there.

## Style (delta)

Exercised: Q1, Q2, Q3 (mutants), Q5, Q7, Q8 (`unit_vec2.rs` read whole).

- `unit_vec2.rs` module doc: "no shipped reader asks it" (of the dual jet's `x² + y² − 1`) is a claim about callers that nothing enforces and that the doc cannot keep true. likely.
- The seal is a token parameter rather than a supertrait because a gate reads a supertrait as an extra bound on `Real`: the design is bent around a lint's blind spot. It works; not how I would want it to be decided. unsure.
- `.config/nextest.toml`: the new slow-set note names PR 8364. unsure it is against the comment rule there (the file's notes are measurements).
- `PlaneUnitTarget` now appears in five test helpers' bounds and three fixture signatures in `sweep`; the cost of sealing a fixture door, paid in tests. unsure.
- `whole` tests finiteness only; "poison where zero" rests on `0/0` upstream. It holds (grid), by an argument no line states. unsure.

## Executed

Branch `boxfinish/unit-vec2-review-1` (the new head merged in). Run on this head: `geom-core/tests/review_unit_vec2_r1_probes.rs` (4 rows, rewritten for the new surface); the `sweep` differential and both new `sweep` rows; `certified_endpoint_census` on the branch; 14 mutants against `geom-core`'s fast set; one table-route mutant against five `profile` and `sweep` rows. Read only: the hosted logs, the guide, the gates, the filed rows. Not run: main's tip, the slow sets beyond the rows named.
