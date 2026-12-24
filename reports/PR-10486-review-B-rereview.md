# Review B, second read of PR 10486 at `56c7b091bf`

**Verdict: APPROVE-WITH-FIXES** (into the integration branch). The refactoring changed no stored class that I could find. The adjudicated fixes stand, except that B-M4 is only partly held: one door can still go back to the plain reach with every row green, and the pin row matches a spelling, not a reading. Two small facts in the order-of-operands row need correcting.

All at ε = 1e-9 on f64 and Interval fast rows. "Fast set" is the default nextest set of the crates named. I ran nothing at 1e-6 or 1e-12 this round, and no slow row.

## Findings

**M1 MINOR (B-M4, partly broken). A stored edge can still be certified at the plain reach with every row green.** `crates/topo/src/euler.rs` `SpecEdge::Minted`, `crates/topo/src/euler_kill.rs` (its `certify_edge_spec` call). DEMONSTRATED.
- The kill's `SpecEdge::Held(HeldEdge::Merged { edge, gone })` replaced by `SpecEdge::Minted { faces: edge_faces(self, edge) }` compiles, and the fast sets of topo, sweep and step-import stay green (9,351 tests; the one red is a source check that my other switches tripped). Editor-core was not run with it. I have no body whose class it changes.
- `Minted` takes any two faces, so nothing says that they are a new edge's. The pin row does not count `SpecEdge::Minted`.
- The same plant elsewhere is caught: in `split.rs` by 2 rows, in `attach.rs` at once (5 red when I stopped the run).

**M2 MINOR. The pin row counts two spellings.** `wedge_reach.rs`, `the_extent_alone_is_read_where_no_stored_edge_is_written`. DEMONSTRATED on 8 call sites in `offset_axial.rs`, `offset_together.rs` and `replace_face.rs`; every plant compiles:

| the revert is spelled | row |
|---|---|
| `extent_reach(body, edge_faces(..), ..)` | red |
| `WedgeReach::new(..)` with `.extent(` on the next line, as rustfmt breaks a chain | **green** |
| `WedgeReach::extent(&reader, ..)` | **green** |
| `use ..::extent_reach as plain` | **green** |
| `WedgeReach::new(..).unfinished(..)` | **green** (the unfinished-door row names three files and does not look here) |

- So it catches my thirteen in the spelling they had, but not the broken chain, which is the likely accident.
- For `sweep/blend/surgery.rs` and `step-import/adopt.rs` it is held by type: `extent_reach`, `extent` and `unfinished` are `pub(crate)`.

**M3 MINOR. An intersection refuses by operand order too, and no text says so.** `work/lever/two-doors-read-…md`, `crates/geom-core/README.md` ("a union or a difference") and the body. DEMONSTRATED by `every_operation_refuses_by_the_order_of_its_operands` on my branch. Of the 118 profiles typed to nine decimals, `P∪B`, `P∖O` and `P∩O` build for 118; `B∪P`, `O∖P` and `O∩P` build for 40 each. The other 78 refuse `GraftRecertify` in each operation.

**n1 NOTE. "146 rows red, every one of them on `ContactContrary`" is one too many.** I get the same 146 with the graft reading the finished run. 145 are on `ContactContrary`: 135 print it, and I printed the cause behind the other 10. The last is `the_operand_copied_second_refuses_its_own_tangent_join`, red because the operation now builds. That one is evidence for the cure, not against it.

## The adjudicated findings

- **B-M4: partly held** (M1, M2). Behaviour now holds more than in round 1. With all thirteen sites (and `replace_face.rs` 3382 and 4498) back at the plain reach, the fast sets of the six crates turn 2 rows red: `a_split_about_a_join_off_tangent_adds_up` and `the_operand_copied_second_refuses_its_own_tangent_join`. Site by site over those two rows, only `split.rs:282` turns them red. The other twelve are held by the pin row alone.
- **The `HeldEdge` variants are well held.** `Whole` in place of `Piece`, and `Whole` in place of `Merged`, each turned 6 rows red within the first few hundred tests, where I stopped.
- **`UnfinishedReach`: held.** It has no run to ask for, so the call that did nothing in round 1 cannot be written.
- **B-M3: confirmed.** The row matches what I measured in round 1, the *Not yet* is beside the rule, and my rows are in `a_doors_change_of_width_moves_an_edges_class.rs`. The cap's refusal is split off with its own cause, which is right: the class is the same before and after that move.
- **A-M1, B-M1, B-M2: confirmed**, with M3 and n1. Reproduced: 118 extrude and 78 refuse, by radius 9 of 29, 15 of 29, 25 of 30, 29 of 30; 13 at eight decimals; 55 extrude on the base, all building in both orders, which gives the 15. The three doors by reading. Not rerun: the cures of two and three doors, the 48, the 204.
- **A-M2: confirmed on this head**: 0, 0 and 3 of 120 at 7, 6 and 5 decimals (pinned on my branch). The base column (95, 119, 100) is A's and I did not rerun it.
- **Minors and style of both: fixed**, by reading: the closing lines of both closed rows, `describe_as_intersections` (it now panics on any other refusal), the lune row's dead arm, the jet probe's prints and name, the repeated short-arc closures, `walls_inside`, `TangentParallel`, `contact_verify`. The unfinished no-op is gone by type. `classify_dihedral_across` now has no caller in the tree at all; the body says that it goes in the final merge.
- **Review A's m1 and m2 now have rows**, `a_parallelism_within_the_band_from_below_alone_is_refused` and `a_piece_is_read_at_the_station_asked`. I did not replant either.

## Which edit gave my seven

In `impl ReadAcross for EdgeReach` (`wedge_reach.rs`), `fn above`, I made the closure of `run_above.get_or_init` return `None`. That is the provider, so every reader of the run from above loses it: 14 and 15 of the body's table together, and more.

**The count of 7 was my omission.** It came from a filter of 15 rows, not the suite; I stopped the full run and did not say so. Over the fast sets of the six crates the same edit turns **47** rows red on this head. So the bound's absence was well held before this pass, and A's edit (a Zero served without it) was the real gap.

## Did the refactoring change a class?

**No, on everything compared.** I counted each body's edges by stored description wherever tier 3 checked it, on `f704d6d0c1` and on this head, over the fast sets of topo, sweep, step-import and editor-core: 5,600 tests, 42,183 bodies. The counts agree test by test, apart from two tests whose dump lines were garbled by parallel writes.
- It compares counts per body, so two edges swapping class within one body would not show.
- My round-1 programs are in both trees and pass on both.

## The delta as new code

- **Sound by reading:** the shared reader in `graft_solids_impl` (the source is borrowed throughout, and an unfinished reach reads points only); `validate.rs`'s `else continue`, whose cases are unreachable after tier 1; `Across` given at construction.
- **`rider_reach`** passes `Held(Whole(edge))` with a face that the edge does not bound. It works by the fallback for an edge missing from a rim, and says so. It is a third meaning of a variant documented as "a stored edge". No failure found.
- **`reads_across` still falls to the plain reach without a word** where a boundary is not known whole. It has a row now.

## Claims touched

- Doors read as rest does: **held** on 42,183 bodies; its guard, **partly** (M1, M2).
- An unfinished door cannot ask for a run: **held**.
- The bound from above is held: **held**, 47 rows.
- The order gap's account: **held but for M3 and n1**.
- "The slow set was not rerun after the refactoring": true as stated, and still open. My comparison covers fast rows only.

**Deviations:** none that the body does not state.

**Scope and ergonomics:** right size. Call sites are shorter, and a door outside topo cannot go wrong. What is left is `Minted`, whose faces are the caller's word.

## Rubric

- **Idiom and structure: 4.** `UnfinishedReach` and construction-time `Across` remove the round-1 defect by type; `Minted { faces }` keeps a way round.
- **Test quality: 4.** The new rows fail for the reason they state; the pin row reads text and misses the line break.
- **Doc and comment honesty: 4.** The body reports what did not run and what it could not reproduce; one count is off by one, and one operation is missing.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q6.

- **[matters most] Q3, `crates/topo/src/wedge_reach.rs:1652`.** The row's doc says who reads the extent, and its body counts two strings. A reader who trusts the doc will think a new reader must show up here. Class: a source scan whose doc claims the property and not the pattern. *Sure.*
- **[matters most] Q1, `crates/topo/src/euler.rs:886`, `SpecEdge::Minted`.** The name says a new edge, and the payload is any two faces. The kill door can pass a stored edge's faces and it reads as correct. *Sure.*
- **Q4, `WedgeReach::for_runs`.** Its doc says that "a reader of reaches takes `Self::new`", and `graft_solids_impl` and `certify_rebased_run` now call `.unfinished(..)`, a reach, through it. It is harmless, since that reach reads no cover, but the doc forbids what two of its callers do. *Sure.*
- **Q4, `crates/topo/src/wedge_reach.rs:26`.** The module doc sends the reader to "`HeldEdge`'s two exceptions". `HeldEdge` states none; they are on `held_wedge_reach`. *Sure.*
- **Q2, `wedge_reach.rs`, `Across::Held`.** The variant's doc says a stored edge read at the station asked, and `rider_reach` uses it for a face that does not hold the edge. The explanation is at the caller only. *Likely.*
- **Q6, `crates/topo/src/boolean/contact_verify.rs:885`.** The edited comment was not wrapped again and runs well past its neighbours. *Sure.*

## Branch

`lever/line-hinge-review-b2` at `442df6a98b`: `crates/sweep/tests/line_hinge_review_b2.rs`, two rows, both green as pins. The order row takes 66 s in the test profile, so it wants the slow set or fewer sizes. Formatted; clippy and the gates were not run on it.
