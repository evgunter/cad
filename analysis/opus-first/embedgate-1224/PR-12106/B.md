
**Verdict: APPROVE-WITH-FIXES.** No body was found that finishes while crossing, and no door skips the question in production. The fixes are to rows and to two sentences of the body.


## Findings

**MINOR 1. The must-refuse row is red at ε = 1e-6** (sure, run). `crates/topo/src/injective/presentation_rows/second_axis_rows.rs:225`
- `a_curve_read_over_its_other_axis_hides_no_crossing` panics on its own premise, "1.5 ε: the inner circle is in the disc's cell".
- `h` is fixed at 1e-4 while `2·tube·lean` grows with √ε, reaching 1.1e-3 at 1e-6.
- It is green at 1e-9 and 1.37e-12. The row was added after `1b13fb3827d`, the commit that the body's three-ε table ran on.

**MINOR 2. That row cannot go red for the reason it gives** (sure, run). Same file, `:193-236`.
- I swept its fixture over 4 angles, 2 cell widths and 7 depths from 0.5 ε to 30 ε, on and off the axes. None of 112 cells certifies at any depth, 0.5 ε included.
- So a second reading that hid a crossing would leave the row green. It has no control that certifies.
- A fixture that does discriminate: a torus leaving the rim square to the disc (tube 1e-5 to 1e-3) and curling back through it. On the axes, the quarter-tube cell certifies with a second reading present, and every cell holding the return refuses, at 1e-9 and 1.37e-12 (the 1e-6 run stopped on my own fixture after a few cells). Turned off the axes, nothing certified, so that half shows nothing.

**MINOR 3. "Must refuse at 1.1 and 1.9 ε" holds for the plane, not for the pair** (sure, run). `second_axis_rows.rs:95-146`, `injective.rs:32195`
- `read_apart` under the `straight_net` plane does hold one sum. It refused 0.9+0.2, 0.2+0.9, 0.95+0.95, 1.1+0 and 1.9+0, with the edge 0.5 ε or 0.9 ε off as well, and read 0.7+0.2 and 0.4+0.4, at all three ε.
- `departure` certifies every one of those pairs, 1.9 ε included, because `graphs_part` holds the sides by membership.
- That is the known `each-face-of-a-pair-concedes-the-shared-cells-error-for-itself`, so I do not count it again. But the row asks only `parted_by_a_plane`, and the body's "one sum within ε" reads as the pair's.

**NOTE 4. A third way to a finished body, in test builds only** (sure, inspection). `crates/topo/src/lib.rs:1678`, `validate.rs:15657`
- `test_support::answered_unasked` is new in this merge (`e443fbc2399`). It returns values typed as finished with the question unasked, through a thread-local switch read in `solid_embedding_finding`.
- The gate's `built_unasked` stripped the type; this one does not. It is used in 14 test files.
- It is behind `any(test, feature = "test-support")`, and no non-dev dependency turns `topo/test-support` on.
- The body's "every door … asks" should name it.

**NOTE 5. The doors hold by type** (likely, inspection).
- `AtRestBody` is built in `validate` and `validate_assembled`, which both call `embedded`. `moved_by` builds an isometry's image and carries the verdict; `holding` and the bar setter keep the body.
- `whole` is filled only from a `T::Finished` or `T::Leaf` arrival under a `RigidMotion` (`finish.rs:663`, `:701`). A dual's copy empties it (`over_base.rs:287`). An edited instance is a `Body` and must finish again.
- The shell: `cavity_embedded` is an early ask. The result still goes through `finish_made`, then `validate` (`shell.rs:2623`), where the new faces are asked.
- I did not trace sweeps, lofts, draft, import, pattern or split door by door.

**NOTE 6. `settles_the_piece_it_met_on` never returns a body** (sure, inspection). `boolean/ops.rs:1314-1344`
- Every path after the match is an `Err`. `boolean_door` has one caller, so the wrapped finding cannot leave unsettled.
- Where the settling refuses, the caller gets the operand's census finding in place of `BoundaryMeetsItself`. Both refuse.
- Its row (`ops.rs:11614`) tests `pieces_meet` only; no row runs the settling.

**NOTE 7. The lifted refusal held on the family I ran** (likely, run). `tied_vertex/across_rows.rs:2024`
- The blade on the block, at slopes of ±1.1, ±2, ±10 and ±11 ε, ±1000 ε, ±1e-4 and ±1e-2 rad, 4 poses, by record and by key, at three ε.
- A tie was kept only where the sides read "undecided". Every dipping slope read "undecided" or "crosses", never "rests".
- The PR's rows jump from half a band to 0.3 rad. Only a straight edge in a plane face is covered; a curved edge in a curved face is not.

**NOTE 8. Dips, sampled** (likely, inspection).
- The dip is in the sum in `read_apart`, the carrier arm (`:31055`), `wall_row::held`, `tie_parts`, `held_from_apex` (`:28160`), the cut corner (`:28907`), `rim_cylinder_read` (`:29301`) and `contact_depth` (`:4826`).
- I found no new one-sided ε beyond the four known items. `departure_of`, `tangent_edges` and `edge_in_corner` were not read.

**NOTE 9. Hand resolutions, sampled** (likely, inspection).
- `clearance.rs`, stage 5: the gate's per-candidate first refusal survives as `AtDepth`; the `Decisions` naming is kept; main's `gridded` and `deep` are kept.
- New behaviour there: a bracket held at the depth budget walks on under `AtStall::Walks` and still has to prove the pair.
- `finish.rs` and `validate.rs`, stage 4: the union keeps both `parts` and `whole`.
- `census/ties.rs`: `read.unread` is kept; escalations go to `undecided`.
- `within_eps_along` and its row `a_sliver_wider_than_eps_at_a_corner_is_not_dropped` are gone. Main's `a_cell_past_a_corner_by_an_ulp_holds_that_part` is stricter and covers the tall face.
- By test name, no gate-only or main-only row is missing without a successor.

**NOTE 10. The body's sample reproduces** (sure, run, 1e-9).
- Losses, each `Departure` as stated: `a_single_cap_just_past_the_band_…`, `a_half_rods_rim_…`, `a_lune_within_the_band_…`.
- `halves_with_one_of_…` refuses `SecondOrder` as stated.
- The lune pinned between the band and the level, and the one just past the level: green.
- The gain, `a_cavity_that_passes_leaves_nothing_and_a_refused_one_its_battery`: green.
- `a_cap_and_the_cone_hold_across_a_long_hyperbola_…`: green, and it holds `splits < 1000`.
- **`a_boss_over_a_hole_by_pose` is green at the head.** The body says it was not run again after the mend.

## Ratings

- **Idiom and structure: 4.** The second reading reuses `present_curved_as` with `As::Over`, as `across_the_line` does, and the new plane goes through `Banded`. Nothing new is trusted.
- **Test quality: 3.** The straight-spline row is sharp and the cone row holds its count. The must-refuse row is vacuous and red at one ε, and the settling has no end-to-end row.
- **Honesty of docs and comments: 4.** The body lists its losses and they reproduce. It overstates "one sum" and omits the test door.

## Style

- **Q3, matters most:** MINOR 2 above. I would look for the same shape in other "hides no crossing" rows whose fixture is never shown certified.
- **Q3:** `second_axis_rows.rs:127` derives its expectation from `what.contains("bowed")`, a label. (sure)
- **Q3:** `two_arc_horn_rows.rs:531` asserts `read_alone || local`, which a regression to always-`Local` passes. The untied control beside it does the work. (likely)
- **Q1:** `planes_through`'s `straight` closure (`injective.rs:34110`) and the line edge's `about` (`:34188`) both spell "the bisector about the line", one as `Psi::Linear`, one as `Anchored::through`. (likely)
- **Q1:** `As::Over` now has three callers: `across_the_line`, `across_the_columns` and the one at `injective.rs:31835`. (unsure)
- **Q4:** `work/embedgate/a-cell-one-rounding-past-a-sheets-rim-at-its-meridian-corner-reads-local-at-every-depth.md:65` cites the dropped sliver row. (sure)
- **Q5:** `straight_net`'s doc says "off that line as far as `f64` tells". The test is `spline_plane` returning `None`, so a net 1e-300 off at the origin is "not straight", and its three-point plane is the faces' own when the bow lies in it. That is sound, and it loses the certificate. (sure, run)
- **Q6:** the body's cost figures (193.6 s against 190.8 s; 9,198 against 17,758 splits) have no register. Only the cone row's count is held. (likely)
- **Q7:** a thread-local that switches the gate's question off is not how I would let rows read a refused body. (unsure)

Exercised: Q1, Q3, Q4, Q5, Q6, Q7. Q2 and Q8 only in passing.

## Not checked

- Item 2: a seam, a pole, more than one shared edge or a visited vertex, by run. By inspection each reaches `graph_read`'s existing guards.
- Item 6: the embedding verdict itself on a tied body; I read `self_ties` only.
- Stages 1 to 3 and 6 to 12 of the remerge diffs, beyond the files named; `injective.rs`'s own resolutions; `edge_in_corner.rs`, `contain.rs`, `k_stats`, the viewer.
- The whole suites, the known reds against either parent, sweep at the other two ε, clippy, fmt and the gates.

## Left behind

- The probes were appended to two tracked files and went with the restore. Their outputs are in `r12106-run*.log` and `r12106-sweep.log` in the worktree.
- `target` is deleted and tracked files are restored.
