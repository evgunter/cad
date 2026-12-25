# Fix pass: a stop says which it was, part T (PR 10877)

The review of `3d1c51bda4`: APPROVE-WITH-FIXES, and **no answer was found to move**. Whole: `briefs/reports/review-pr-10877.md`. Rows: `scalar/review-stop-says-topo` @ `e313edc6b89` (two red on purpose, and the re-pin of point 1). The rule, as parts G and S state it: the floor is said where what stands at it refuses whatever the rest would say, and the cap otherwise.

1. **The pinned string** (finding 1, MAJOR). Take the re-pin in `sweep`'s `a_wall_against_itself_at_its_collapsed_side.rs:226`. It is a slow row, which the per-PR gate skips: run it, and the other slow rows that pin a refusal's `Debug` or words, yourself.
2. **`parts_no_finer` calls a cap a floor** (finding 2; the lens on the diagonal). One halving that takes nothing off does not say that none ever will. What no halving can take off is what a single point of the piece keeps: a wide carrier's box is as wide at one point, and the lens's is not. If a piece can tell its box at a point cheaply (it is asked only where the reading is already refused), ask that. If it cannot, the word is the cap wherever this is not known, and the doc says so.
3. **A bracket that goes idle as its pairs run out** (finding 3) says the pairs, as it says the depth in the same place: the pairs that were refused for the budget may be what would have narrowed it. The row's `BandGap` cell is then true as it stands.
4. **Two rows** (finding 4): the factor 2 in `parts_no_finer`, if it is still there, and the *least* bound over the pairs at the depth.
5. **One spent depth has one ending** (finding 5): an `Uncertified` that a depth budget stopped ends as `Budget` does. See who else ends these by hand (`draft.rs` reads the same function).
6. **`spent: None`** (finding 6): the field's doc says that `CUSP_DEPTH`'s stop is `None` too, and why.
7. **The collapsers of `Stopped`** (finding 7): add the four to the tracker row's list, with what each says. Nothing to build.
8. **Style.** S1 is the one that matters: the depth budget is called a budget everywhere in `clearance.rs`, the type, the predicate, `Uncut` and `floor_refusal` included, since floor means the other thing now; and the eight places in `injective.rs`. S2: the mesh sentence, and `pcurves_rings.rs`' doc. S3 and S4: a type that holds only what occurs, if it is a line or two; else say on the doc which arm cannot. S5.

`with_rings`, `merge_faces` and the rest say "not read", which stays true, so they stay.

**Not yours:** `pncad::all the_topo_layer_is_whole_but_for_its_construction_tier` (red on main since PR 10435; I mend it now, by renaming `topo::pcurves::LoopWinding` to `ChartWinding`, in `tier3.rs`, `lib.rs` and `ops.rs`), and `mesh`'s two `d9_mesh_goldens` rows (red on main since before your base).

Your runs at `2ce6a632903` have not reached me. Send what they said with the report, and compare any red with your merge base's own run. Merge main before the last push.
