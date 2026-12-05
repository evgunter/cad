# Review of PR 8330 (`oneround/one-record-rule` → `oneround/ev-one-record-per-set`), stage 1 of `one-record-per-set-of-faces-is-built`

Frozen head reviewed: `f028d897f3be5600d45a1a7f063d9b30735fa5e6` (`git rev-parse HEAD` agreed at the start). Base: `877b48a052`.
Isolation: I read no other review of this PR, no review branch, no PR comment. Nothing glimpsed.

## VERDICT: NOT-MERGEABLE-AS-IS

One MAJOR, demonstrated: a class of valid bodies that builds on the base in every op refuses `NoRecordHolds` on the head. The PR body says no such class exists, and that statement is the condition Ev set. Everything else I ran held up: 1,374 other base-against-head results show no body that built on the base refusing on the head, the six newly-building bodies are the right bodies, the two hosted reds are inherited, and the demos lint clean.

## Findings

### MAJOR

**M1. A cut between two long faces of one operand that lean apart newly refuses.** `crates/topo/src/boolean/glue.rs`, `decided_glue` (the `NoRecordHolds` return after `Set::chained`). sure. DEMONSTRATED.

- **The body.** A is two slabs with a wall between them: a slab over `x ∈ [−50, 1]` whose top leans 0.3 ε per unit, a wall `[1, 2] × [0, 1] × [−1, 1]`, and a level slab over `x ∈ [2, 53]`. B is the wall's top, the block `[1, 2] × [0, 1] × [0, 1]`. B's bottom touches each slab top along one edge only.
- **Base:** `A ∪ B` builds (10 faces, volume 104, tier 3 green), `A ∖ B` builds (7 faces, 103), `A ∩ B` builds (6 faces, 1), `B ∪ A` and `B ∩ A` build, `B ∖ A` is empty. All six are the right answers.
- **Head:** all six refuse `NoRecordHolds { faces: [[1v1, 11v9], [2v1]], undecided: true }`.
- **Why.** B's small bottom reads Zero against each top's record, so both pairs are held and chain into one set through B's bottom. No one record holds the set: each long top reads 15 ε or more off the other's record and off B's level one.
- **Extent.** 33 of my 310 "walled" results cross from built (30) or empty (3) to `NoRecordHolds`: every pose at slab length 50 where one top leans 0.3 ε per unit, with the tool flush with the wall or wider than it, in both orders. At slab length 1 every pose builds on both.
- **What this contradicts.** The PR body: "No class of valid bodies newly refuses", and "`NoRecordHolds` … base refuses it too". The refusal is the rule Ev approved ("a set no record holds refuses"), so the code may be as intended; what is false is the report to Ev that the rule costs no body that built.
- **Command and output** (the probe is `review/PR-8330/review_probe.rs.txt`, group `review_probe_walled`, added to `crates/sweep/tests/all.rs` on both trees):

```
cargo nextest run -p sweep -E 'test(/zz_review_probe::review_probe_walled$/)' --run-ignored all --no-capture
base: PROBE walled len=50 s1=0.3 s2=0 wall-top-exact AB U | BUILT f=10 r=10 v=104.000000 t3ok
base: PROBE walled len=50 s1=0.3 s2=0 wall-top-exact AB S | BUILT f=7 r=7 v=103.000000 t3ok
base: PROBE walled len=50 s1=0.3 s2=0 wall-top-exact AB I | BUILT f=6 r=6 v=1.000000 t3ok
head: PROBE walled len=50 s1=0.3 s2=0 wall-top-exact AB U | ERR NoRecordHolds { faces: [[FaceKey(1v1), FaceKey(11v9)], [FaceKey(2v1)]], undecided: true }
head: (the same refusal for AB S, AB I, BA U, BA S, BA I)
```

- **As a row** (helpers are `one_record_per_set_probes.rs`'s own `slab`, `block`, `united`, `tol`; I ran the body through my probe, not this exact text):

```rust
#[test]
fn a_cut_between_two_long_tops_that_lean_apart_builds_as_on_the_base() {
    let left = slab(-50.0, 1.0, 0.3 * tol().eps());
    let wall = block("wall", (1.0, 2.0), (0.0, 1.0), (-1.0, 1.0));
    let right = slab(2.0, 53.0, 0.0);
    let a = united(&united(&left, &wall).expect("left ∪ wall"), &right).expect("∪ right");
    let b = block("the wall's top", (1.0, 2.0), (0.0, 1.0), (0.0, 1.0));
    for (what, out) in [
        ("A ∪ B", topo::union(&a, &b, tol())),
        ("A ∖ B", topo::subtract(&a, &b, tol())),
        ("A ∩ B", topo::intersect(&a, &b, tol())),
        ("B ∪ A", topo::union(&b, &a, tol())),
        ("B ∩ A", topo::intersect(&b, &a, tol())),
        ("B ∖ A", topo::subtract(&b, &a, tol())),
    ] {
        // Base: volumes 104, 103, 1, 104, 1, and empty.
        assert!(out.is_ok(), "{what}: built on the base: {:?}", out.err());
    }
}
```

### MINOR

**m1. The torus open case: the reader is the face cover, and the row misnames the pair.** `crates/topo/src/cover.rs`, `face_cover_in` (torus arm, `bounded_chart_window`); `work/oneround/a-moved-curved-face-on-a-clone-record-brings-a-pair-into-the-section-stage.md`. sure for the measurement, likely for the mechanism.
With the act at the door (my instrumented M9), B's torus face `3v1` has box `[−0.8, −0.5, −0.8, 0.8, 0, 0.8]` before the act and `[−1.3, −0.5, −1.3, 1.3, 0.5, 1.3]` after: the waist's box becomes the whole ring's. No other face's box moves. That is why the section stage meets A's cylinder `3v1` and A's plane `4v1` (at `y = 0.5`, tangent to the full tube's top, hence `pt_near_tube`). The torus arm's only trim is the chart window read off the loop's half-edge pcurves, so the likely cause is that the re-chart leaves the moved face without the pcurve rows that window reads. The row's "(A3, B3) is the glued waist pair" is wrong: the glued pairs are (A `5v1`, B `3v1`), the tori, and (A `6v1`, B `2v1`), the discs; A `3v1` is a cylinder.

**m2. The wedge and hundred-deep rows assert almost nothing about the bodies they newly build.** `crates/topo/tests/wedge_flush_on_a_block_top.rs` (the `k.abs() < 1.0` arm); `crates/topo/tests/a_face_a_hundred_deep_is_not_one_carrier_with_a_plane_its_corner_reads_flat.rs`. sure.
Both match `Ok(_) => {}`, so an op that returns Empty passes whichever op it is, and a built body is held to tier 3 only. The PR body's claims (standing ∩ empty, sunk B ∖ A empty, the rest the union or difference) are in no assertion. My probe checked them and they are right (below); the rows would not notice if they stopped being right. The wedge row also moved to the slow set.

**m3. Ten offer rows deleted where a re-tilt would have kept what they pinned.** `crates/topo/src/boolean/offer_rows.rs`. likely.
The `flat_wedge_*` rows executed the `CornerBound` offer at openings 2°, 20°, 60°, 90°, under Subtract and Intersect, tilted down, and sunk. Those poses still refuse `CornerBound` past the band (the wedge row asserts it at |k| = 1.2 and 2, at 5° only). What remains is `thin_wedge_in_band_over_its_faces`: one opening, Union, one sign. The offer on the other poses is now unexecuted.

**m4. A held pair whose verdict does not form is dropped from the glue silently.** `crates/topo/src/boolean/glue.rs`, `decided_glue` (`if let Some(verdict) = k.verdict_of(..)`), `KeptSet::verdict_of`, `SameCarrier::held`. likely. BY-INSPECTION.
`verdict_of` answers `None` both for "not this set's pair" and for a pair of the set whose regions do not enclose readably or whose face does not resolve. In the second case the set has already been acted on and the pair is left unglued with no refusal. Fail-loud says this should be an error.

**m5. Two sets whose moved closures overlap act twice on one face.** `crates/topo/src/boolean/glue.rs`, the act loop of `decided_glue`; `crates/topo/src/boolean/mod.rs`, `GluedPairs::glued_use`. unsure (not reached by a body).
Sets are disjoint in their own faces, not in their closures. If B1 and B2 are adjacent on one record and sit in two sets kept on two A records, the second act re-moves B1 off the record the first pair's verdict recorded, and `glued_use` then ends in `unreachable!`. `glued_pair_rows`' `brick_against_a_wall_on_one_record` shows such adjacent same-record faces exist as inputs.

**m6. The deferred seed's chart agreement is pinned by no row of the gate.** `crates/topo/src/boolean/ops.rs`, `OneRecordTokens::of_result` (`Seed::Deferred`, `Retired::new(r, *agree, moved)`). sure (a surviving mutant).
My mutant R14 (agreement forced true) survives the whole `ci` profile of sweep, topo and editor-core: `11028 tests run: 11028 passed, 2531 skipped`. No curved set in the gate has a retired record whose chart faces against the kept one's, so a wrong sense restated on a curved moved face would pass. The slow set was not run under it.

**m7. `[topo.one-record.merge]` now states a decision I could not find approved, and is untrue of a fold step at this head.** `crates/topo/README.md`. likely. **Ev's to approve.**
"The Boolean's own output merge joins only runs on one record … and refuses a run on more than one (`OutputRunOnRecords`)" is new text. The row's spec says the output merge "takes one-key runs only", which does not choose between refusing such a run and leaving it unmerged. And at this head a fold step's output merge does keep by the rule on value runs (interim 2), so the sentence is ahead of the code.

**m8. Three disclosed shortcuts have no schedule a successor would find.** `work/oneround/one-record-per-set-of-faces-is-built.md`. sure.
(a) The merge's one-key surgery after the door's act: "owed with stage 2, or on its own row" is in the PR body only; the row's stage-2 paragraph does not name it. (b) Interim 2's removal is not in the stage-2 paragraph either, which lists the n-ary sets, `SameCarrier::carried`, `GivenDecision` and the lineage. (c) The `Seed::Acted` deviation has no row. Interim 1 is scheduled by the row's `kept_of` line and interim 3 by its P1 row.

**m9. Stale and contradicting text.** sure.
- The hundred-deep row's name and first paragraphs say the pair "is not one carrier" and that the row is red where it "glues as a rest"; its last paragraph and its assertions say the door glues it and every op builds.
- The wedge row still comments "The door reads the pair in band and glues nothing" above a branch where the door glues.
- `GluedPairs::settled`'s panic doc: "nothing moves a record before the result's act". The door's act now does.
- `one_record.rs`, `OneRecord`'s doc: "Minted by the act's own census (`Self::retiring`)".
- The PR body and the new use row say a record moved after the check "is refused"; `glued_use` and `settled` panic through `unreachable!`.

**m10. The partial revolve's closing merge has a new refusal the PR body does not list.** `crates/sweep/src/revolve/partial.rs`. sure. SILENT.
`MergeCoplanarError::RunUnheld` is mapped to `RevolveError::MergeUndecided`, whose name says undecided also where `undecided` is false. On the base that path ended in the `unreachable!` below it, so this is an improvement, but it is a new public refusal route.

### NOTE

**n1. One pose builds in one order and refuses in the other.** sure. A plate `[−10, 10]` and a tool of the same length leaning 0.05 ε per unit: tool ∪ plate builds (volume 32), plate ∪ tool refuses `Escalated { Coincidence(Sectors) }`. The base refused both, so nothing regressed; but which record is kept decides whether a later stage can finish.

**n2. The fuzzer seed in the PR body is not the hosted run's.** sure. Run 47543137935 printed `seed=0x40d3a28754bb088a`; the body quotes `0x6c9ed2c06f13a5df`. The seed changes per run.

**n3. A third inherited slow-set red.** sure. `sweep germ_circle_torus::a_coaxial_seam_on_the_torus_is_placed_by_its_arc` fails on base and head alike ("A ∩ B: escalates at the merge: None"). The hosted run did not select it.

**n4. The torus witness reads the kept face too.** `crates/topo/src/record_reading.rs`, `torus_pair_witnessed` from `zero_against`. likely. The doc says `on` "is not read over", but the witness takes the kept face's boundary points against the moving face's torus. It can only rule a record out, so the Zero stays sound; it can rule out on points the moving face never reaches.

**n5. Several of my mutants die by one incidental row.** sure. R1 (a closure face unread at the door) is caught only by the sweep peg row, a curved set; no planar row has a closure larger than its set. R4 (the result's chart turn under ∖ dropped) is caught only by `holdings_rows::every_brick_booleans_face_holds_only_member_faces_on_its_plane`, 35 s. R9 (a member's records in reverse face order) is caught only by the margin row.

## Per claim

- **C1, stands with a reservation (read; mutants R8, R9 executed).** `first_held` is the one chooser and no other site picks a kept record outside interim 1. The holding predicate is written three times (style S1), and `Held` binds nothing (S2).
- **C2, stands (executed).** Written order, closure, and the set faces of the kept operand are each pinned: R2, R7, R8, R9 red; the PR's M1, M2, M11 read. n1 is the one order effect I found.
- **C3, stands (read; leaning probes executed).** The Zero is over the moving face's cover ball. n4 is the one place the reading looks past the moving face.
- **C4, the open case is answered (executed): m1.** The other listed readers take keys or face pairs (read only).
- **C5, the deviation's four claims stand (read; R4 red).** It is a shortcut with a stated reason, not an improvement on the ruling's letter, and it is unscheduled (m8).
- **C6, stands (read).** `used_on` has two production callers, both in `GluedPairs`. The row states the limit honestly except that a moved record panics and is not refused (m9).
- **C7, FALSIFIED (executed): M1.** 1,684 base-against-head results over planar, curved, merge and half-revolve bodies; the 33 crossings are all M1's class.
- **C8, stands (executed).** Wedge: standing gives ∪ = 18 + sin φ, ∩ empty, A ∖ B = 18, B ∖ A = sin φ; sunk gives ∪ = 18, ∩ = ½ sin φ, A ∖ B = 18 − ½ sin φ, B ∖ A empty, at all five openings and both tilts (120 results). Hundred-deep: ∪ = 200.49, ∩ empty, 199.99 and 0.5 (12 results). The slab pairs, the chain and the holdings body I read. Building the hundred-deep pose is right under the rule; the row's name no longer is (m9).
- **C9, stands (read) with m8.** Each interim function has the one caller claimed. No fourth interim found.
- **C10.** (a) not re-run in full; the hosted counts are 8,419 of 8,419 at the default ε and 4,738 of 4,738 at 1e-6 and 1e-12. (b) seven mutants of my own: six red, one surviving the whole `ci` profile of three crates (m6). (c) the half revolve's reading: 42 half-revolve results are identical on base and head, consistent with "unreachable in the box". The undecided-or-apart split and `OutputRunOnRecords`: no input of mine reached either. (d) m3. (e) m2.
- **C11, falsified in part (read): m7, m9.** No tree text still promises a deleted name; the hits are under `analysis/` only.
- **C12, stands (executed).** Step by step, the only failing step of `test (kernel)` is the slow-set step, with exactly the two named tests; doc-tests pass (sweep 2, topo 17 + 32). Both fail on the base with the run's seed, the offer row with the same one false offer. `demos/tour` and `demos/wild` clippy clean under `-D warnings`. Slow source walks of topo and sweep: 28 of 30 on both trees, the same two reds with the same messages.

## Spec deviations

- Reported in the PR body: the surgery not built; `Seed::Acted`; the use's body limit; three interims.
- SILENT: m10 (`RunUnheld` through `MergeUndecided`). SILENT in effect: M1, since the body states the opposite.

## Style

Questions exercised: Q1 (prose sweep and a read for undisclosed copies), Q2, Q3, Q4, Q5, Q6, Q7, Q8 (`glue.rs` read end to end, 1,342 lines).

- **S1 (Q1). The rule's holding predicate is written three times.** `glue.rs` `Set::kept`; `one_record.rs` `one_record_of_run` and `one_record_across`. Each walks a moved closure, reads `zero_against`, returns on a definite reading and folds undecided ones, in near-identical lines. The candidate list (records de-duplicated in face order) is written twice, and the grouping of moved faces into retired records twice (`KeptSet::retirements`, `one_record_of_run`). This unit exists to end "one rule written several times"; the chooser is once, the rule's body is not. sure. Also look at stage 2's n-ary door, which will want a fourth.
- **S2 (Q7). `Held` proves less than its doc says.** `one_record.rs`. It is `Copy`, carries nothing, and `retiring(kept, retired, held)` takes any keys beside it; `first_held([()], |_| Ok(()))` makes one. The seed carries it to the result, where kept and moved are computed afresh. likely.
- **S3 (Q7). The acted operands leave the door through an `Arc<Mutex>` slot on the input glue.** `boolean/mod.rs` `Glue::acted`, `keep_acted`; `ops.rs` `boolean_op_given`. Both operands are cloned a second time whenever a set acted, to reach `Holdings::of_records`. I would return them. likely.
- **S4 (Q1). Two readings of "these faces are one carrier" now stand side by side.** `carrier_pair_decided` (the ball of both) still serves the circle guard's `uncut` and `own` closures in `decided_glue` and the public door, while the glue decides by `zero_against`. The hundred-deep row asserts the first reads Apart and then that the op glues. unsure whether the guard should follow the rule.
- **S5 (Q2). Only interim 3 says in code that it is one.** `GlueCensus`, `of_given_census` and the `glued.given` merge branch read as permanent. likely.
- **S6 (Q5). `decided_glue` is about 270 lines** holding the circle guard, the given-verdict path, the pair loop, the set decisions and the act loop. unsure.
- **S7 (Q3). `a_set_no_record_holds_refuses_the_operation` ignores `undecided`** (`{ faces, .. }`), while the merge's twin asserts it. sure.
- **S8 (Q4). `first_held` is also the name of an unrelated closure** in `boolean/material.rs`. sure, trivial.
- **S9 (Q6). "No in-box body reaches a ruling-out" for the half revolve** is a measurement stated in the PR body only, not at `one_record_across`. likely.

## Rubric

- **Idiom and structure: 3.** One chooser and a clean root reading; three copies of the predicate, a mutex side channel, a nominal proof type.
- **Test quality: 3.** The door's rows pin order, chaining and margins well (six of seven of my mutants red); the two re-baselined rows assert nothing geometric and ten offer rows went.
- **Doc and comment honesty: 3.** The PR body is unusually candid about interims and survivors; its central claim on refusals is false, and several docs kept their old sentences.

## What I executed and what I only read

- **Executed.** Base and head built in separate target dirs (`Compiling topo` seen in both). Probes, each on both trees: planar 846, curved 486, half revolves 42, re-baselined rows 132, merge 360 (160 of them my own invalid profiles, panicking alike), walled 310. Mutants on the head: R1, R2, R4, R7, R8, R9, R14 against 264 to 710 targeted rows each, with an unmutated baseline, and R14 again against the `ci` profile of sweep, topo and editor-core (11,028 tests); M9 twice with instrumentation. The two hosted reds on base and head with the run's seed. Slow source walks on both. Clippy in both demos. The hosted run's job and step record and the `test (kernel)` log, read by a helper and spot-checked by me.
- **Read only.** The PR's own differential and its twelve mutants; `GluedPairs`' other readers; `Seed::Acted`'s key-only claim; the README clauses against the code; interim callers by grep.
- **Attachments.** `review_probe.rs.txt` (the battery) and `mutants.py.txt` (the mutants as text replacements).
