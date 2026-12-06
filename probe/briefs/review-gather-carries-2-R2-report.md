Time: about 4.5 hours of wall time (fresh container, three mutants and the corpus count each needed a topo or editor-core rebuild).

# Re-review r2 of PR 7723 at frozen head fd79522365 (unit diff against f56fb4e1ea)

**Verdict: NOT-MERGEABLE-AS-IS.** There is one MAJOR, DEMONSTRATED. A `⊔`'s box-scalar replay carries its arrivals' kept verdicts unmoved when the replay is moved. So its taker certifies the moved body with tier-3 facts that belong to a different pose. The fix is small and local to `Replay::moved_by` (move the kept verdicts as `Assembled::keep` does, or drop them so the taker derives), but it needs a row.

## Gate
- **The frozen head never ran PR CI.** Its only run is `merge ref` 47604576484, which fails "does each open PR from this branch merge with its base": the `.config/nextest.toml` conflict the brief names.
- **Its code twin `86b50730ad` (CI run 47586048890)** is red on one step in each of two jobs: the default-ε step in test (kernel) and in test (app). Both reds are the fast-set time bar:
  - `topo at_f64_a_carried_gather_is_what_a_finish_derives` at 0.275 s;
  - `editor-core a_product_of_finished_members_under_a_boxed_joint_finishes_at_the_box_scalars` at 0.495 s.
  - These are exactly the two rows the frozen head moves into the slow set. Every other job was green.
- **After the freeze,** `62e53d57d8` (main merged in) has CI 47609854091 green. That is outside what I reviewed.

## MAJOR
**M1. A moved `⊔` replay carries its arrivals' verdicts unmoved, so its taker certifies a body with another pose's facts.** DEMONSTRATED, sure.
- Where: `crates/topo/src/finish.rs`, `Replay::moved_by`, around line 990. It moves the body but clones `assembled` (`ReplayedAssembly { kept, .. }`) unchanged. `Replay::assembled()` then hands that `kept` to the taker's `finish_assembled`, whose carried arm assembles it over the moved body.
- Probe: `crates/sweep/tests/review_gather_carries_r2_moved_replay.rs` on my branch.
  - Body: a plane tangent to a hole's wall, which keeps four tied vertices.
  - Steps: a `⊔` of it as the scalar's leaf (`leaf_assembled`), then `LeafBody::moved_by` (a 0.7 rad turn about z), then `topo::take`. The tie facts are compared against the same arrival moved as a finished body.
  - At f64: equal, because the leaf is finished at its door and its move finishes the image again.
  - At plain `Interval` (a point box): the taken body's ties keep the UNTURNED ray `[0,-1,0]` and parting `[-1,0,0]`, where the moved arrival's are `[-0.644,0.765,0]` and `[0.765,0.644,0]`. The vertices are at the turned points.
- Attribution:
  - Under mutant "the replay drops its kept verdicts" (`Replay::assembled` gives `kept: None`, so the taker derives), the probe goes green.
  - Under the derive mutant it is also green.
  - So the carry is the cause, and it is new in this unit.
- By inspection, the kept sign runs' `about` points are stale in the same way. A reflection's side swap (`Tier3Facts::moved` with `reflected`) is skipped too, so a mirrored `⊔` replay names unswapped tie sides.
- Reach (by inspection): the evaluator's `wire_mirror` and the twist move a held leaf (`Held::moved_by` → `LeafBody::moved_by`), and at a box scalar a `⊔` is held as a `Replay`. So a mirror or twist of an assembly at `Interval` or `Sym<Interval>`, later taken by a Boolean or the product, carries the wrong facts. The embedding question reads those facts.
- What it falsifies:
  - claim 2 (carried ≠ derived at the box scalars, both answer);
  - claim 5's guarantee and `AtRestBody`'s doc ("a kept verdict cannot be carried to any body other than the one it was derived on", `validate.rs` around line 11037).
- None of the sixteen rows can see it: no row moves a `⊔` leaf at a box scalar before its taker.

## MINOR
- **m1. Docs that are now false.**
  - `props.rs` around line 8504 (`AtRestPolicy::finish_assembled`): "tier 3 over the graft, then the census".
  - `validate.rs` around line 11179 (`validate_assembled`): "Tier 3 over a `⊔`'s graft". Both now carry where every arrival came finished.
  - The AtRestBody doc line in M1. Sure.
- **m2. `Tier3Facts::absorb` (`rest_facts.rs`) adds a plain `assert!` in non-test code** for a kernel-bug state. `[failure.taxonomy]` wants a `debug_assert!` there. `SignCertificate::assembled`'s asserts are main's. Sure.
- **m3. The new "Tier 3 is local" text (`validate.rs`, `validate_geometric` doc) overclaims its guard.** It names `at_f64_a_carried_gather_is_what_a_finish_derives` as "the row that goes red when one is added". It goes red only where the new two-solid check refuses one of the matrix's grafts. A check that reads two solids and passes there would be skipped by every carrying gate without anything going red. Likely.

## NOTE
- **n1. Moved `⊔` lanes part, and that predates this unit.** My row `review_a_moved_gather_logs_one_vector_at_every_lane` (two bricks, a `⊔` leaf turned 0.02 and then taken) logs 1,757 verdicts at f64 against 312 at `Interval` on this head. Under the derive mutant (main's path) it is 1,757 against 2,069. So moved-`⊔` lane parting exists on main too; this unit changes its size. The leaf doc's claim that a moved leaf's f64 record "is what the box lane's taker decides of the same body" does not hold. This is outside the fence and should be filed (switch row or HELDRECORDS).
- **n2. The inversion-as-`RigidMotion` row** (`rigid-motion-map-scalar-carries-a-mirror-as-a-rigid-motion.md`): with the carry, a `⊔` grafted through `map_scalar(|x| -x)` carries finished where main's derive refused (`PoisonedSurfaceDatum`, the row's own measurement). Filed, P2; correct that it is outside the fence. I did not re-measure it on this head.
- **n3. The census lane difference behind "the `⊔` stays a leaf"** (`chart_region_carrier_tilt` logged at `Sym` and not at f64) is reached through a value-dependent fallthrough: `carrier_agreement`, `chart_region.rs:1461`. That is consistent with "main's census's own lane difference". Staying a leaf keeps main's placement and ships beside it rather than hiding anything new. It was unfiled at the freeze and was filed afterwards on CHARTTAIL (`62e53d57d8`).
- **n4. The carry-or-derive predicate has two spellings:** `Assembled::carries_its_arrivals` and `kept.filter(|kept| !kept.is_empty())` in `validate_assembled`.

## Per claim
1. **Held**, except M1. The decision is made only from `Assembled.kept`, built by `keep` from `graft_finished`/`graft_leaf`, and read in one place, `validate_assembled`. `of_solids` gives `None`. At f64, `graft_leaf` with the const false gives `None`, so the gate derives at every lane. The replay passes `kept` on; that is where M1 lives.
2. **Broken at the box scalars (M1).** At f64 the author's matrix covers it (I did not re-run it). Carried run lengths are the arrival's own-frame numbers. Every reader decides against a band, so a last-bit difference flips an answer only where a reading lies within ulps of a band edge. I found no such reader exercised by the suites. Unsure.
3. **Held** by reading. Checks 1–12 are entity- or solid-local, and check 12 reads two faces across one edge. The census runs after either arm exactly as before.
4. **Held for the shapes drawn** (the author's matrix: turned, turned over, cavity, two solids, a `⊔` of a `⊔`). Broken for a moved replay (M1). The mirror and inversion case is filed (n2). Dropped runs cannot yield a body: `SignCertificate::assembled` asserts the face arena is partitioned. The author's mutant reds 13 rows; I did not re-run it.
5. **The forge is closed.**
   - `KernelOnly` has a private field, and no public closure receives one.
   - `KeptVerdict`'s fields are private.
   - `Assembled`'s fields and its kept list are private, with no constructor that takes a verdict.
   - `Tol` is the one process-wide witness, so arrivals and gate cannot disagree on tolerance.
   - The 11-28 probes no longer compile (`FinishedBody::gathered` is gone); I retired them on my branch.
   - The remaining `unreachable!`s are reached only from internal keys.
   - Not closed: the carried verdict can be wrong for its body (M1).
6. **editor-core `src` is unchanged** (no `editor-core/src` path is in the diff), and **`session_box.rs` is main's** (not in the diff; the brief named it).
   - validate.rs: the carried arm, `kept_verdict`, and the docs.
   - lib.rs: two new exports, `BOX_SCALAR_LEAVES_ARE_FINISHED` and `KeptVerdict`.
   - finish.rs: the kept list on `Assembled` and `Replay`, which holds M1.
   - All of it sits in EMBED's gate, as described.
7. **The `⊔` does stay a leaf.**
   - The replay's kept verdicts are unread by the replay, but a move does not move them (M1).
   - An unmoved `⊔` logs the same at every lane (the author's rows; my mutant B reds both of them when the replay drops).
   - A moved `⊔` does not log the same, on this head or under the derive mutant (n1).
   - The census lane difference is main's (n3).
8. **The bound change.**
   - `Replay`, `Assembled` and `CompletedAssembled` now admit f64, `Probe`, `Interval`, `Sym<Interval>` (more precisely `Sym<T>` with `T: Certifies + CertifiedBounds + AtRestPolicy`) and the duals that meet `Dual<T>`'s `AtRestPolicy` bounds.
   - They exclude `Real`-only scalars such as `Sym<f64>`, `Sym<Probe>` and other duals.
   - No caller lost a scalar: the workspace builds, and the code twin's build steps were green. The only adjustment was sweep's test helper `common/enclosure.rs`.
9. **Counts held.**
   - Clean head: `corpus_finish_count` with the pin at 0 reads 369, per document exactly the PR body's "here" column.
   - Under the derive mutant: 391, exactly the "main" column.
   - I did not take the whole-suite differential (hours of runs), so that rests on the author's account.
   - Nothing found that refused on main and passes here, beyond M1 and n2.
10. **Three mutants re-run, all as claimed.**
    - derive forced: 6 red (3 topo, 3 editor-core), and the corpus reads 391;
    - dropped facts: 2 red (the matrix and the `⊔`-of-a-`⊔`);
    - the replay drops its kept verdicts: 2 red (the box-joint product and one vector at every lane), and msolve14 stays green.
    - No row catches M1.
11. **Docs:** m1 and m3. DESIGN is untouched. No sentence in the diff changes a ratified decision.
12. **Shared ground and filed rows.**
    - The registrations row only gains a dated note; this head does not touch `product.rs` or the scope.
    - The GREEN duplicate is right: `work/green/main-red-the-unminted-m7-8-cube-is-not-a-finished-body.md` names exactly the two `review_cleave_nurbs_lane` rows.

## End-to-end
Placing the carry inside main's gate is the right shape: one door, editor-core untouched, and corpus finishes down by one per product census. The gap is the box-scalar replay's life between door and taker: a value that moves (mirror, twist) carries a verdict about where it used to stand. Every row builds and takes a `⊔` in place, so none sees it.

## Style
Questions I worked through: Q1, Q2, Q3, Q4, Q5, Q6 and Q7. Q8 I did not do (no whole-file read).
- **Q1:** two spellings of carry-or-derive (n4). likely.
- **Q1:** `KeptSign::grafted` and `Tier3Facts::grafted_into` re-key in parallel. They are acceptable as two types, but the motion half is done once in `Assembled::keep` and nowhere for `Replay` (M1). This is the Q4 class: a premise ("kept verdicts are in the body's frame") that a sibling door, `Replay::moved_by`, does not keep. sure.
- **Q2/Q4:** the "Tier 3 is local" invariant is stated in prose at two sites. Its guard row is weaker than the prose says (m3). likely.
- **Q3:** no row exercises a moved `⊔` leaf at a box scalar. The lane row in topo compares f64 against a zero-width `Interval`, unmoved. sure.
- **Q5:** the props.rs and validate.rs gate docs (m1). sure.
- **Q6:** the withdrawn DESIGN re-wording is right on this head. The moved-`⊔` lane parting (n1) has no schedule. likely.
- **Q7:**
  - `keep`'s `let Ok(..) else { unreachable! }` around a `Result` that can only fail under a reflection which this call never passes. A narrower API would say that by type. unsure.
  - `Replay` now holds verdicts it "reads none of", a state that only matters to a taker. unsure.

## Rubric
- **Idiom and structure: 3.** One door and a clean merge into it, but the kept list is frame-dependent state carried on a value whose move ignores it.
- **Test quality: 3.** Every row I mutated went red under its claimed mutant, but no row covers the replay's move.
- **Doc and comment honesty: 3.** Two gate docs are stale, the AtRestBody guarantee is falsified, and the guard row is overclaimed.

## Spec deviations
- **Reported by the author:** the door merged into main's gate; stay a leaf; DESIGN re-wording withdrawn; the dropped debug check (rows instead).
- **SILENT:** a moved replay's kept verdicts (M1); the plain `assert!` in `absorb`.

## What I ran
- **Branch `boxfinish/review-gather-carries-r2`, tip 8d84c3156f6.** It merges the frozen head in (diff against fd79522365 is my files only), retires the 11-28 probes, and adds `crates/sweep/tests/review_gather_carries_r2_moved_replay.rs` with three rows:
  - the ties row at f64: green;
  - the ties row at `Interval`: red on this head (M1);
  - the moved-`⊔` lane log: red here and under derive (n1).
- **Mutants, local:** derive, dropped facts, replay drops.
- **corpus_finish_count:** head and under derive.
- **CI:** the frozen head's and the code twin's runs, read at the step level.
- **Read only:** the diff, PR body, filed rows, the GREEN row and the chart_region site.
- Nothing is running.
