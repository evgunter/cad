# Delta read of PR 9598 (U2a) at `cf9c14c05c`

Read: the diff `d8cdc14a23..cf9c14c05c` (one commit, 11 files), the updated PR body, and the fix list `briefs/split-plane-claims-fix-1.md` @ `d9c93b555b`. My checkout was `cf9c14c05cb01924b14fb7f018c82b167d1dd875`.
Isolation: I read no other review of this PR, no review branch and no PR comment.

## VERDICT: APPROVE

Every fix-list item is fixed. The fix changed no split outcome on my probe. No MAJOR and no MINOR remains; four NOTEs are new, all on prose.

## Per fix-list item

| item | state | how checked |
|---|---|---|
| 1 (MAJOR-1), the arcs-between-known-points row | **fixed** | executed |
| 2 (MINOR-1), the compile-fail doctests | **fixed** | executed |
| 3 (MINOR-2), the band-edge poses as a class, and a filed row | **fixed** | probe executed; row read |
| 4 (MINOR-3), class 2 restated with counts | **fixed** | probe executed; body read |
| 5 (MINOR-4), which predicate names each refusal | **fixed** | read; grep; the row executed |
| 6 (MINOR-5), the two rendering tables | **fixed** | executed |
| S1, one sense read | **fixed** | read; rows and probe executed |
| S3, the bent slab | **fixed** as far as a crate-private fixture reaches | read |
| S5, S6, S7, stale sentences | **fixed** | read |
| S10, the widened assertion | **fixed** | read; row executed |
| NOTE-3, the fence | stated in the body, no change, as ruled | read |

**Item 1.** The row is my liftable row, with the predicate now asserted at each tilt (`split_sector_coplanar` at 1.3ε, `split_sector_coplanar_floor` at 1.3Kε). Unmutated, the 112 topo rows matching `splitting|face_reach|a_definite_sign` pass at ε 1e-9, 1e-12 and 1e-6. Mutant O1b (`face_region`'s cover is the hull of its known points): `112 tests run: 111 passed, 1 failed` at each ε, the failure being `parallel_face_rows::a_plane_face_is_in_the_plane_only_where_its_arcs_are_between_its_known_points`. Mutant M1 (vertices only): `109 passed, 3 failed` at each ε: that row, `a_plane_face_is_in_the_plane_only_where_its_arcs_are` and `rules::tests::an_unresolved_divider_goes_by_its_wall`. The body's mutant table names O1b and its killer.

**Item 2.** As committed, both blocks are `compile fail ... ok`. With both markers stripped, the first block reports one error, `error[E0451]: fields claim, normal, arm and plane_normal of struct ParallelFace are private`, and the second one error, `error[E0308]: mismatched types`. Each doc now says which error stable reports and that the code is not checked.

**Items 3 and 4.** I re-ran my plain-body probe on the new head: 3,080 splits at each of ε 1e-9, 1e-12 and 1e-6. Its output is identical, line for line, to the frozen head's at every ε, so the moved-pose counts against the base stand: 62 / 44 / 60. The body's class 2 gives 52 / 36 / 36 newly answering, and class 7 gives 2 poses at 1e-9 and 8 at 1e-6 with the two margins; both match my probe. The by-body split in class 2 is the implementer's own 220-pose grid, which I did not run. The sentence "no natural body…" is replaced by one that names class 7.

**The filed row** (`work/oneround/a-points-stand-off-read-by-the-vertex-classifier-and-by-the-plane-range-disagree-at-the-band-edge.md`): accurate. Its table is my table. Its two citations land where it says (`classify.rs:265` is the `geom::plane_offset` read under `split_vertex_side`; `readings.rs:270` is the plane arm of `stand_off_range`). `work.py lint` is ok. Two small things: "here by about `6e-17`" is the box's figure (the cylinder's is `1.4e-16`), and the cause is stated as fact where I had it by reading the two formulas, not by measuring each reading at those points.

**Item 5.** The module doc, `face_alignment`'s `# Errors` and the body's opening each name the rows: a plane face under `split_sector_coplanar` or `split_sector_coplanar_floor`; a wall under `split_sector_coplanar`, `split_sector_clear` or the straddle row. Class 8 is the lid's floor-row case. No caller matches on `split_sector_coplanar` alone: outside `parallel_face*.rs` the literal appears only at two test mints in `rules.rs`.

**Item 6.** Both readings are in both tables. Executed: the topo rules rows are in the 112; `cargo nextest run -p editor-core -E 'test(/refusal_concision/)'`: 18 passed.

**S1, `geom_brep::parallel_sense`.** It is the one sense: `ParallelNormal::sense` and `ParallelFace::material_side` both call it, and it is the only nonzero-gated read under `enters_material` in `geom-brep` and `splitting/`. It is not a door by another name:
- it returns `ParallelSense`, a plain public enum that no function takes as proof of anything;
- it mints no claim and no witness type;
- against `enters_material` (already public, same arguments) it differs only in refusing where that one answers `Tangent`, so a caller gains no verdict it could not already get.

Its precondition (the face held parallel by the caller's claim) is in its doc and not in its types. A caller without the claim gets a refusal or the sign `enters_material` would give. `material_side` reads the same arm gate and the same rise as before, and the rows and the probe did not move.

**S3.** `join::line_claim_rows` builds the slab through `parallel_face_rows::bent_slab`. The two integration tests keep their own copy, which a `pub(super)` fixture cannot reach, and the three headers now say so.

**S10.** `too_short_to_read` reads the refusing face's plane and asserts 0 for the face square to the plane and 1 for the others.

## New with the fix (all NOTE)

1. **PR body, "Also moved"**: it still says of `a_plane_face_too_short_to_read_its_sense_escalates_its_zero` that "the row accepts either". After S10 it asserts which. **sure.**
2. **PR body, mutant table, last row**: labelled "a curved wall's value handed to `goes_with_its_material`". The doctest shows two types are distinct, which the doc now says ("a type of its own"); the table's label still says more. **sure.**
3. **`crates/geom-brep/src/enters.rs`, `ParallelSense` and `sense_margin`**: their docs still call the enum "the verdict of `ParallelNormal::sense`" and the margin "the core `enters_material` and `ParallelNormal::sense` share". Both are now `parallel_sense`'s. **sure.**
4. **The filed row** has no `priority` or `cost` field, which its neighbours under `work/oneround/` carry. Lint accepts it. **sure.**

## Style declines

I dispute none. S2, S8, S13, S14, S15 and S16 are declined on scope or on the spec's naming, each with its line in the body. S12 is now held by the new row. S4 rests on the scoping note; I did not read the other lane.

## What I executed on `cf9c14c05c`

- The 112 topo rows unmutated at three ε: 112 passed each.
- Mutants O1b and M1 at three ε: 6 runs, all red on the new row.
- Both doctests as committed, and with markers stripped.
- The plain-body probe: 9,240 splits (3,080 at each of three ε), compared with the frozen head's output: no line differs.
- `geom-brep` rows matching `enters|parallel|normal_alignment`: 75 passed. `editor-core` `refusal_concision`: 18 passed.
- Gates with `GATE_BASE=c7a0fd77a3`: `bare-rounding-allowlist`, `known-point-fence`, `system-libm-calls`, `lever-doors`, `certification-doors`, `reporting-margin-door`, `least-band-on-a-door`, `raw-measure-door-sites`: all OK. `work.py lint`: ok.
- The hosted run on `cf9c14c05c`, when I wrote this: lint, test (app), slow set, corrupt input, closure tests, mesh budget meter, change filter and merge ref green; **test (kernel) still in progress**, so `gate ok` was not yet reported.

Not run: clippy, fmt, and the implementer's 220-pose probe. Read only: the rest of the body's fix-pass section.
