# Review brief: PR 10241, a reached cap is a refusal of its own, with one work factor

- **The PR:** 10241, branch `scalar/a-reached-cap-is-a-class-of-its-own`, FROZEN HEAD `@@HEAD@@`. Diff: `git diff 84b4e6235505154b56c284ba8c5f115963256ae1...@@HEAD@@`; compare with main at `84b4e6235505154b56c284ba8c5f115963256ae1`. The PR body is the author's account, and what it says ran is a claim.
- **Unit row:** `work/scalar/a-reached-cap-has-no-typed-refusal-of-its-own.md` (on the branch): "The design (2026-12-23)", and "Unit 1 (built 2026-12-23)". This is unit 1 of eight.
- **Implementer brief**, on `scalar/briefs`: `a-reached-cap-is-a-class-of-its-own.md`.
- **Tier:** DUAL, letter M: if you find something major, a second reviewer reads the whole unit on the repaired head. The class and the argument that every public door now takes are what seven later units build on, so a wrong shape is dear.
- **Ratified text:** `docs/DESIGN.md` `[failure]` ("Every traversal is bounded" and "A cap decides whether there is an answer, never which", Ev, PR 10010), `[failure.taxonomy]` row 6, `[tolerance.recourse]`, `[tolerance.measure]`.
- **Your rows** go on `scalar/review-reached-cap-@@LABEL@@`, pushed. Commits there carry no trailer of any kind, the attribution lines of your session's reminder included. Your report names no model.

About 170 files change, and most of them only pass `WorkAllowance::ONE` on. The substance is in `geom-core/src/{work,descent,ladder}.rs`, `geom-brep/src/offset_fit.rs`, `editor-core/src/eval/mod.rs` (`EvalOptions::allowance`, `PriorSeat`, `RecordBinding`), `topo/src/{replace_face,shell,validate}.rs` and `pncad-py`.

## Claims to falsify

Each is my belief about the head, not a finding. Where one is marked as a doubt, I believe the opposite may be true.

1. **A larger factor never changes an answer.** A fit, a shell or an evaluation that answers at factor 1 gives the same bits at every larger one: geometry, names, records, certificates, the decision log, what is served from a cache. Look for a place that reads the factor, or the `limit()` it makes, and decides anything but "run another round or refuse".
2. **`Capped` is said only where refining still narrowed the bound.** `Descent::capped` asks `idle == 0` and a finite lowest bound. Check it at the edges: the first round (nothing to compare with), a bound that has just become finite, an equal bound, a NaN, and a round whose marking had to be widened.
3. **A doubt: only a loop with a stall rule can make a `Capped`.** The module says so, and a `compile_fail` holds that no literal can. But `Descent::after(None, 1.0, ()).capped(token)` makes one out of any token whose cap a factor reaches (`ladder.rs`'s own test does), and `Descent::<()>::not_begun` out of any with nothing spent. The author found no cheap shape that closes this, and says in the type's doc what the types hold and what stays a rule for whoever writes a loop. Is there such a shape, at a fair price? And does every other sentence (`work.rs`, the ladder's "which only a loop with a stall rule makes", the README's "which alone can say") say no more than that?
4. **A seed over the cap is a cap reached** (`SeedOverCap`), for all that no round narrowed anything. The author argues that a fit that never started has not stopped narrowing. Is that the clause's reading? At a factor that admits the seed, does the first round then run, and does the refusal name a factor that would admit it, or let a script find one in a few doublings?
5. **A cap met on one idle round is the kernel's limit** (`IdleAtWall`). Its words now say "with its last refinement no better than the one before and its strongest not tried". But a larger factor would run the round that the cap refused, and it may well answer. Find such a fit, if there is one. Is the refusal true for it, and is its advice good? The clause says that a search that cannot tell the two apart says the limit, so the classification follows it.
6. **The cache.** A capped node is asked again at a larger factor and is not handed its stored refusal: through `prior`, through a drive's store (`PriorSeat::refused_at`), through a build of record (`RecordBinding`: a record that ran out at a smaller factor is not that run's record), and through a part evaluated under another document's run. Try each. Is there another place that keeps a refusal: a part store, a viewer's fold, a clearance replay, a memo in `topo`? And does a run at a smaller factor keep the values it is handed, or lose a whole store by the comparison `made_at != allowance`?
7. **Every match on `Refusal`, `Rung` and `Ending`** has the new arm on purpose. Look for a catch-all that swallows it, and for a door that flattens a `Capped` to a limit or an abort on its way up (`validate::classify_offset_fit`, `ReplaceFaceError::refusal`, `NodeErrorKind`'s renderers, `pncad-py`'s classes, the viewer's sentence).
8. **`Capped` ranks first among kept refusals.** A ladder that kept a limit on one rung and a cap on another now says "allow more work". Is that right where the limit alone would still stop it at every factor? The design chose it. Say whether a caller can be sent round a loop that never ends: a retry that doubles until `capped` is `None` must stop.
9. **A factor never wraps** (`Allowed::limit`, `Counter`), on 32 bits too, and a huge one costs nothing by itself: no allocation, no loop, is sized by the limit.
10. **The allowance is opaque.** `WorkAllowance` says that a question reads no number, so that a shared pool could take its place without a new signature (the row's unit 8). `factor()` is public. Who reads it? Would a pool survive those readers?
11. **The other loops did not move.** The hull subdivision, the cover, the section refinement and the quadrature state `Allowed::fixed` caps: same sizes, same stops, same words. `Descent` moved from `geom-brep` to `geom-core` unchanged.
12. **At rest a fitted face is measured, not fitted again**, so its check takes no factor. Check that tier 3 only reads the stored fit, and say what verdict the new row in `validate.rs` pins: that a face minted at a larger factor and one fitted at 1 get the same answer, and that the certificate is derived there and not carried. The injectivity question and the clearance walk, which checks at rest ask too, have pair budgets of their own that stay fixed in this unit. Does any sentence claim more?
13. **What an author reads.** The refusal names the cap, how far the search got and the factor in force, in Rust, in Python and in the viewer, in words that say what to do. "Allow more work, with a work factor above 1": the number named is the factor in force, by the author's account: check it at 4, and where the product saturates.
14. **Python.** `work_factor=` refuses 0, a negative, a float and a bool with a clear error; `ReachedCap`'s fields are what the stub says; the documented retry loop runs as written and stops.
15. **The docs say what the code does**: DESIGN's *Not yet* says only what is left, and nothing else of the clause changed; `crates/geom-core/README.md`'s table; `docs/GUIDE.md`; `docs/QUAD-MEASURE-SPEC.md`; the crates' READMEs. The PR says where it meets PR 10159, which changes what a volume claim says when its refinement stops first.
16. **Each new row reddens under the mutant that the PR names for it.** Try mutants of your own on claims 2, 6 and 8.

## Out of scope

The other caps (units 3 to 7), a shared pool, a control in the viewer (filed: `work/vseam/the-viewer-cannot-allow-more-work.md`), and the sections between two fitted walls of a shelled loft, which refuse at every factor. Report a defect there as a NOTE.

## Running things

- Do not wait for hosted jobs.
- A shell whose walls are fitted costs one to four minutes in a release build, and much more unoptimised. Test the fit itself where you can (`geom-brep`'s `offset_fit` rows).
- Red on main today: `the_public_surface_door_is_read_only_outside_the_crate`, `every_decided_name_is_read` (on `far_edge`), `the_lanes_record_alike_at_the_nominal_interval::loft_prism`, and `random_near_passes_answer_windows_…` at some seeds. Where another red looks as if it has nothing to do with a cap, run it on the base before you call it the PR's.
- Leave out the seven `a_rod_crossing_a_cones_side_at_a_tangency` tests (28 to 53 minutes each), `every_poked_crowns_crossing_faces_are_never_read_embedded` (over an hour), and the parity rows `cut_cylinder` and `die_composed_tour` (22 GB). The parity rows need `RUST_MIN_STACK=8388608`.
- Build with `CARGO_INCREMENTAL=0`, one target directory for each tree, and fewer jobs if a build is killed.
- Aim to report within about an hour and a half. If a claim is not settled by then, say so and what would settle it.
