# PR 9225 — fix list after the review (P0)

**Read `docs/prompts/implementer-discipline.md` in full** if you have not this session. Its foreground rule binds you:
- never arm waiters or background chains for your own builds or tests;
- launch any job that outlives a 600 s foreground call `setsid`-detached, then poll it in the foreground.

The review is in: **APPROVE-WITH-FIXES, no MAJOR.** It is reproduced verbatim at the end of this file. The fix pass runs on your branch, `scalar/a-stretched-line-keeps-its-general-image`, from `65505b6f8`. Every item below is TAKEN unless it says otherwise.

## 1. Port the reviewer's rows

They are on `scalar/review-stretched-line-r1` at `df968a327`, one commit on your frozen head:
- `sweep` `…::review_a_stretched_lines_closed_form_rows_are_restated_not_dropped` (finding 1: nothing pinned that a closed-form row on a squared line is carried);
- `step-import` `…::review_a_body_jogged_through_the_finished_door_keeps_its_row` (70 s, slow set);
- `step-import` `…::review_a_reflection_that_squares_the_diagonal_mirrors_the_body` (44 s, slow set);
- `geom` `review_9225_knots_scaled::review_knots_scaled_keeps_the_curve_over_every_knot_shape`;
- `geom` `review_9225_knots_scaled::review_knots_scaled_refuses_a_collapsing_scale`.

Bring them in by merging that branch, merge-only. Then drop the `review_` prefixes and the `review_9225_` file name so they read as ordinary rows. Keep the `bare-rounding-sites.tsv` and slow-set entries in step with any renames.

Where a step-import row rebuilds the same expensive fixture as yours, merge them into one test with labelled assertions (implementer discipline §8).

## 2. Pin the joint removal (finding 2)

Write a row that reds when the joints are kept: both kept, or only the outgoing one. The reviewer's lead is an off-iso line on a spline wall closed in `u`, where the deck element is not the identity.

If after a real attempt no fixture can make it red, say why at the removal site, in one sentence, and file a P3 row for the pin. Report which you did.

## 3. "A move that drops nothing runs no completion" (finding 3, style Q5 and Q6)

The map knows exactly which half-edges it dropped (`Mapped::dropped`). Today the door reads that only as `is_empty()`, then completes the whole body. The leaf's `moved_by` discards it as `_`.

**Make the door's completion read what the map dropped.**
- **Preferred:** if completion can be scoped to a set of half-edges, run it over `dropped` and nothing else. A mirror still owes the whole body; say so in the type rather than with a `true`. "No completion on a plain motion" then holds by construction, and no counter is owed.
- **Otherwise:** state the reason it cannot be scoped at the site, in one sentence. File a P4 row for a counter or the scoping.

Either way, fix the step-import comment "so the finished door owes no completion for it" (style Q3). Its assertion reads `transform_rigid`'s output, so either the comment changes or the assertion goes through the door.

## 4. One home for "nothing maps a net row" (style Q1 and Q2)

Today the rule lives in one `matches!` at one call site, `transform.rs`, and is explained three times in one function. Meanwhile the public `PcurveCache::stretched` will restate a `General` row and carry its certificate for any other caller, which is what the rule forbids.

**Put the rule on the row.** `PcurveCache::stretched`, or whatever replaces it, answers for a net row by saying it is not carried. The call site reads that answer.
- The answer must keep apart "this row is a net, drop it" from "this closed-form image cannot be restated". The second is a refusal, item 7.
- `Pcurve::stretched` keeps its `General` arm for a description's stated image. Its doc says it does not decide what a row may carry.
- Then cut the three explanations down to one, on the row.

## 5. Prose the change falsifies (finding 4)

Fix every sentence the reviewer lists:
- `transform.rs`'s module contract;
- `MoveError::under_a_motion` ("a motion re-mints no row");
- `MoveError::NotFinished`;
- the `NotFinished` / "under a reflection" sentences in `finish.rs` and `validate.rs`;
- `editor-core` `eval/framed.rs`;
- `pncad` `export.rs`.

Then sweep for the class: sentences saying a motion cannot re-mint or refuse for rows. Look beyond the listed sites, including `work/` rows and README pages that cite `Unmovable`. Put the hit list and its disposition in the PR body (discipline §5).

## 6. The PR body

- **"Every matcher" (finding 5):** complete the list with every site the reviewer names:
  - `combine.rs` `graft_placed` → `framed.rs` `GraftIn::Moved`;
  - the two `moved_by` bodies' second `Map`;
  - `framed.rs` and `wire.rs`, a twist → `NotFinished`;
  - `export.rs` `ComposeError::NotFinished`;
  - `witnesses.rs`.

  Name your sweep's pattern and what it could not match.
- **"What moved" (finding 5):** add the reader that meets the image before any completion: `separation.rs` `read_apart` on `transform_rigid`'s image.
  - Say what it did before (`Corrupt` → `.ok()` → "meets") and what it reads now.
  - Say why a row gap is safe there, citing `cover.rs`.
  - A row that pins it is welcome but not owed.
- **The `SharedRow` drift (finding 6):** say it is rounding-size, `(k − 1)` being a few ε. Say that the rows pin the mechanism the ruling chose, not an observable.
- **The joint removal:** name its row or its filed row (item 2).

## 7. The residual refusal (finding 7, style Q5)

Two causes can still reach `Corrupt { found: UNSTRETCHED }`: a `Chart` description holding a `Fitted` image, and a knot scale that refuses (two adjacent floats). "a line's chart image is not affine in its parameter" is true of neither.

Give each cause a refusal whose text is true of it, and whose kind is true of it too. A collapsing knot scale is a limit of the representation, not corrupt input. If an honest kind needs a new variant, add it and map it at every matcher.

Whether a description should be able to hold a `Fitted` image at all is a separate question. If you think the type admits a state no door should mint, file it (P3); do not change it here.

## 8. The new P2 row (finding 8, and the reviewer's adjacent observation)

- Cross-link it with `a-lifted-rows-shift-rounding-is-charged-by-no-reader` in both rows' `refs`, and say in one line how they differ. Do not merge them.
- Correct its text:
  - a net row is now dropped, so the carried certificate covers closed-form rows only;
  - its Size section is per squaring, and a chain rounds again at each.
- Add the reviewer's adjacent observation as evidence, marked unsure and predating this PR: frame axes squared with the length discarded (`geom-core` `linalg/rigid_motion.rs`), with a cylinder's chart `v` running along its axis.

## 9. Style items

- **Q1:** `knots_scaled` and `on_domain` (`geom` `nurbs.rs`). Each doc names the other, and says why the product form is kept separate.
- **Q3:** the `SharedRow` row's oracle is `before.stretched(k)`, the function the arm calls. Add an independent oracle: the restated image read at the new parameter agrees with the old image at the old parameter, to rounding.
- **Q7:** `NonZeroUsize::new(m).unwrap_or(NonZeroUsize::MIN)` (`nurbs.rs`). A zero multiplicity cannot happen, so fail loud, or make it unrepresentable.

## Checks, then report

- Rebuild, and run the PR's rows and the ported rows.
- Run `scripts/run-gates.sh` and clippy `--all-features`. Run `(cd demos/tour && cargo clippy --all-targets -- -D warnings)` and the same in `demos/wild`, if a public signature moved.
- Run the editor-core and pncad rows that read the refusal you changed.
- Push. Confirm a hosted run is RUNNING on your head (`gh api repos/evgunter/cad/actions/runs?branch=...`). Poll it in the foreground to its end.
- Report in ≤150 lines:
  - each item's disposition;
  - the rows filed and where;
  - the CI result, with every red step attributed (yours, or main's with its GREEN row).
- Then hold. The orchestrator commits the state-sync.

---

## The review, verbatim

# Review — PR 9225 "A stretched line keeps its general image" at `65505b6f8` (SINGLE FULL)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. The fix does what it says: every mutant the PR body names goes red, and a body jogged through the finished door across three squarings (and through a squaring reflection) keeps its row and passes tier 3. The fixes owed are three guarantees no row pins (one of which I pinned), stale prose the change falsifies, and an incomplete "every matcher" list.

Rows pushed: `scalar/review-stretched-line-r1` @ `df968a327` (one commit on the frozen head, no trailers).

## Findings

**1. MINOR — DEMONSTRATED (sure). "Drop every row on a stretched line, `IsoLine` included" passes every row in the tree.**
Mutant: `transform.rs:744-747`'s `matches!` widened to every row. The PR's five rows stay green, and so do topo's and sweep's whole fast sets (`--profile ci`): 8,146 of 8,147, the one red being the row I added. So nothing pinned that a closed-form row on a squared line is carried by the map. The finished door hides it (completion derives an `IsoLine` again), but `transform_rigid` would hand out a body with rows missing that it could have carried.
Row: `sweep` `a_jogged_shared_row_line_is_restated::review_a_stretched_lines_closed_form_rows_are_restated_not_dropped` (0.08 s), on the review branch.

**2. MINOR — DEMONSTRATED (likely). The joint removal is unpinned.**
Mutants: keep both joint elements (`transform.rs:749-752`), and keep only the outgoing one. Both are green on the PR's rows, on my door-chain probe, and on the 8,147 fast-set tests. "What moved" item 1 states the joints go with the row; no row reds without it. On the fixtures' non-periodic walls the deck element is the identity either way, so a pin needs an off-iso line on a spline wall closed in `u`. By inspection removing them is right (`mirror.rs:123-124` does the same). I wrote no row for it.

**3. MINOR — DEMONSTRATED (sure). "A move that drops nothing runs no completion" is unpinned.**
Mutant: `owes_rows = true` always (`finish.rs:1380-1385`). Green on every row and on the 8,147. The PR body discloses "no counter" and pins the outcome instead, but its pin goes through `transform_rigid`, not the door, so it cannot fail for the door. This is cost, not correctness: completion keeps every stored row. Measured on the tetrahedron: the slowest door move is 0.001 s plain and 0.011 s at a squaring step. Owed (style Q6): a counter, or a written reason at the site, and a `work/` row; none is filed.

**4. MINOR — BY-INSPECTION (sure). Prose the change falsifies.** Behaviour is right at each; the sentences are not.
- `crates/topo/src/transform.rs:28-32` (module contract): "its half-edges' pcurve rows are read on the stretched parameter". Net rows are now dropped.
- `crates/topo/src/finish.rs:739-741` (`MoveError::under_a_motion`): "(a motion re-mints no row)". A squaring motion now does.
- `finish.rs:734` (`MoveError::NotFinished`): "the session box, or a leaf's finish".
- `finish.rs:684`, `:697`, `:1304` and `crates/topo/src/validate.rs:12201-12204`: `NotFinished` "holding the session box's finding", completion's refusal named only "under a reflection".
- `crates/editor-core/src/eval/framed.rs:224-227` and `crates/pncad/src/export.rs:233`: the same premise one layer up.

**5. MINOR — BY-INSPECTION (sure). The "every matcher" list is not whole (claim 5).** Missing from the PR body:
- `topo/src/boolean/combine.rs:382` `graft_placed` → `PlacedGraftError::Move` → `editor-core/src/eval/framed.rs:643` `GraftIn::Moved(under_a_motion)`;
- the two `moved_by` bodies' second `Map` (`finish.rs:1319`, `validate.rs:12213`, `moved_kept`);
- `editor-core/src/eval/framed.rs:229` and `wire.rs:932` (a twist → `NodeErrorKind::NotFinished`);
- `pncad/src/export.rs:243` (`ComposeError::NotFinished`);
- `editor-core/src/eval/class/witnesses.rs:267-268`.
None misreads the moved case: each carries the findings generically. The substance of the claim holds; "listed whole" does not.
Also missing from "What moved": **a reader that meets the image before any completion**. `topo/src/separation.rs:376` reads `transform_rigid`'s image directly through `read_apart`. Before, the squared case was `Corrupt` → `.ok()` → "meets". Now a body with a row gap is read. Safe by inspection: a spline face's cover is its boundary cover and reads no rows (`cover.rs:468`), and a loop with a row gap abandons its chart window (`cover.rs:1777-1783`). Not executed.

**6. NOTE — DEMONSTRATED (sure). End to end, leaving the net row untouched is invisible.**
Mutant: skip the row entirely (old span, old knots). My door-chain probe stays green through three squarings, tier 3 after each, and tessellation. Only the structural assertions red (`step-import` row line 319, `topo` row line 442). `k − 1` is a few ε, so the rows pin the mechanism the ruling chose, not an observable. It also sizes item 4 of the body: the `SharedRow` "silent drift of `(k − 1)·t·rate`" is rounding-size, which the body should say.

**7. NOTE — BY-INSPECTION (likely). The residual `Corrupt { UNSTRETCHED }` (claim 3, last bullet).**
Two ways remain (`transform.rs:812-818`): a `Chart` description holding `Fitted`, and a knot scale that refuses. No kernel constructor states a `Fitted` description: `Fitted` is built only for rows (`pcurve_cache.rs:6604`, `:10280`), and `ChartCurve` is built at `certify.rs:5295` from a caller's stated image or from `chart_pcurve_over` on an analytic chart. So real input reaches it only if a caller states one. If reached, "a line's chart image is not affine in its parameter" is false of it, and it surfaces as `Unmovable`: the same mislabel this PR removes for rows. The knot refusal needs two adjacent floats (`2 − 2ε`, `2 − ε` under `k = 1 + ε`; pinned in my geom row).

**8. NOTE — BY-INSPECTION (likely). The rounding class (claim 6).** Not a duplicate of `a-lifted-rows-shift-rounding-is-charged-by-no-reader`:
- that one is an additive whole-period shift applied at read time, uncapped in `k`, closed by a reader's tracked arithmetic;
- this one is a multiplicative restatement stored at map time, bounded at a few ε per squaring, closed by a charge on the carried certificate.
Cross-link them; do not merge. Two corrections to the new P2's text: with this PR a net *row* is dropped, so "`PcurveCache::stretched` carries the row's certificate" now covers closed-form rows only; and its Size section is per squaring and says nothing of a chain (each squaring rounds again).

## Claims

1. **A squaring move keeps the body — held.** Demonstrated for the finished door: three squarings in a 71-step chain (steps 26, 47, 71), `General` row present after every step, tier 3 after each squaring, tessellates. Demonstrated for the mirror door (a squaring reflection at step 25, normal `(0, 1, 1)`). By inspection for the rest: `transform_rigid` and step-import's placement are finished afterwards (`step-import/src/lib.rs:1071-1085`); `session_box` reads points only; the leaf's `moved_by` finishes as a leaf; `separation.rs:376` as finding 5.
2. **A move that drops nothing changes nothing — held by inspection** (every new branch sits behind `stretched`); **"runs no completion" is unpinned** (finding 3).
3. **The knot scale — held, demonstrated.** My geom row: full-multiplicity interior knots, a cubic, domains straddling and below zero, degree 1 far from zero, rational and not, `k` at ±few ε, 0.37 and 2.9. Knots are `old·k` bit for bit, the net is kept, a sub-span stays inside the scaled domain. `1/k` reds (`topo` row line 435, off by 9e-16). `Fitted` → `None` is pinned (mutant red at `pcurve_cache.rs:19674`). Reachability of the `Fitted` description: finding 7.
4. **`SharedRow` was the only other arm — held by inspection.** Witness is re-pinned; `TangentIntersection` re-minted; `Scaffold`/`Declared` `MappedCurve::range` is a normalized `[0, 1]` sub-range (`geom-brep/src/mapped.rs:142-145`); `Structural` has the one variant (the match is exhaustive); `Tier3Facts` holds lengths and keys.
5. **The refusal listed whole — substance held, list incomplete** (finding 5). No test asserts the old refusal; no Python tag or viewer message changes wrongly.
6. **The rounding — not a duplicate** (finding 8). A carried certificate is true of the restated image to rounding only, which is what the P2 says.
7. **The rows pin the contract — partly.** Table below. Slow set: listed (`.config/nextest.toml:1418`).
8. **The sweep is complete — held by inspection** for parameter rescales. One adjacent observation (unsure, not this PR's): frame axes are squared with the length discarded (`geom-core/src/linalg/rigid_motion.rs:701`, `:721`), and a cylinder's chart `v` runs along its axis. It is the same rounding-size class and predates this change.

| Mutant | PR's rows | Wider |
|---|---|---|
| keep the net row, restated by knot scale | red (step-import:319, topo:442) | |
| keep the net row untouched | red (same two) | door-chain probe green |
| drop, but report nothing / no completion at the door | red (step-import:326) | door-chain probe red |
| skip the knot scale | red (geom-brep:19645, topo:427) | |
| knots by `1/k` | red (geom-brep:19645, topo:435) | |
| skip the `SharedRow` stretch | red (sweep:124) | |
| map a `Fitted` image | red (geom-brep:19674) | |
| **complete on every motion** | **green** | green on 8,147 |
| **drop every row on a stretched line** | **green** | red only on my row |
| **keep the joints (both, or the outgoing one)** | **green** | green on 8,147 |

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 partly: I read `transform.rs` lines 1–900, not its tests; `pcurve_cache.rs` (19,700 lines) only around the diff.

- **Q1 (likely).** `crates/topo/src/transform.rs:744-747` and `crates/geom-brep/src/pcurve_cache.rs:1762`, `:6372`. "Nothing maps a net row" lives in one `matches!` at one call site. `Pcurve::stretched` now restates a `General` image, so the public `PcurveCache::stretched` will restate a `General` row and carry its certificate for any other caller, which is exactly what rule 1 forbids. Its doc does not say so.
- **Q1 (unsure).** `crates/geom/src/curves/nurbs.rs:544` beside `:580`. `knots_scaled` and `on_domain` are two re-expressions of one knot vector with different rounding. The product is what keeps span ends bit-equal, so it may need to be separate; neither doc names the other.
- **Q3 (sure).** `crates/sweep/tests/a_jogged_shared_row_line_is_restated.rs:116-124`. The oracle is `before.stretched(k)`, the function the arm calls. The row pins that the arm calls it, not that the image reads right at the new parameter (the fix brief's wording). That part rests on the geom-brep row.
- **Q3 (sure).** `crates/step-import/tests/an_off_iso_line_on_a_spline_wall_imports_its_general_row.rs`, the comment "so the finished door owes no completion for it". The assertion under it reads `transform_rigid`'s output, so it cannot go red for the door.
- **Q4 (sure).** Finding 4. Class: sentences that say a motion cannot re-mint or cannot refuse for rows. I would also look at `work/` rows and README pages citing `Unmovable`; I grepped `crates/*/README.md` and `docs/DESIGN.md` for "stretched" and found none bearing on this.
- **Q5 (likely).** `crates/topo/src/transform.rs:655-661` and `finish.rs:1495-1497`, `:1625`. `Mapped::dropped` is a `Vec<HalfEdgeKey>` read once, as `is_empty()`. `moved_body` hands back a bare `(Body, bool)`, and the leaf discards it as `_`. The door then runs tiers 1–2 and completion over the whole body although the map knows exactly which half-edges it dropped.
- **Q5 (likely).** `transform.rs:735`. The surviving refusal text, "a line's chart image is not affine in its parameter", no longer describes either case that can still produce it (finding 7).
- **Q6 (sure).** The "no counter for completion" claim is disclosed and unscheduled (finding 3).
- **Q7 (unsure).** `crates/geom/src/curves/nurbs.rs:548`. `NonZeroUsize::new(m).unwrap_or(NonZeroUsize::MIN)` turns a zero multiplicity, which cannot happen, into one silently; the house style elsewhere is fail-loud.
- **Q2 (unsure).** `transform.rs:726-733` and `:801-807` each explain the net rule at length, and the `Mapped` doc explains it a third time. Three statements of one rule in one function is mild evidence it wants one home (the Q1 point above).
- **Fresh instance of the defect closed?** No new refusal of a normal body found. The nearest is finding 7's residual `Corrupt`.

## Executed

- Built the frozen head (`CARGO_TARGET_DIR=/home/user/rv-9225-target`).
- The PR's five rows: green, on the clean build (step-import row 44 s).
- Twelve mutants behind one env switch in a scratch build (never committed), each against the PR's rows and my probes; then the three green ones against topo's and sweep's fast sets under `--profile ci` (8,147 tests each).
- Five review rows, all green on the clean build, all on the review branch:
  - `sweep` `…::review_a_stretched_lines_closed_form_rows_are_restated_not_dropped`;
  - `step-import` `…::review_a_body_jogged_through_the_finished_door_keeps_its_row` (70 s, listed in the slow set);
  - `step-import` `…::review_a_reflection_that_squares_the_diagonal_mirrors_the_body` (44 s, slow set);
  - `geom` `review_9225_knots_scaled::review_knots_scaled_keeps_the_curve_over_every_knot_shape`;
  - `geom` `review_9225_knots_scaled::review_knots_scaled_refuses_a_collapsing_scale`.
- `scripts/run-gates.sh` on the review tree: green once the geom row was listed in `bare-rounding-sites.tsv` (in the commit).

**Not executed:** editor-core, viewer, pncad-py and mesh suites; the ε 1e-6 and 1e-12 rows; clippy; `scripts/check-slow-set-names.py` (it wants a nextest listing on stdin); geom-brep's and step-import's whole fast sets under the mutants; a periodic-wall probe for the joints; `separation.rs` on a squared relative motion. Hosted CI was taken as given.

## Deviations

- **Disclosed, better than the brief.** Rule 1 said the row is derived "on demand" by `pcurve_of`; the lane built `Mapped { dropped }` and completion at the door, per the ruling in the review brief. Every finished-door reader then sees a complete body.
- **Disclosed, owing a follow-up.** No counter for "no completion on a plain motion" (finding 3). No `work/` row schedules it.
- **Silent, acceptable.** The `SharedRow` row asserts equality with `.stretched(k)` rather than "reads its image at the new parameter to rounding" (style Q3).
- **Silent, owing a line in the body.** The joint removal ships with no row and no mutant named (finding 2).
- **Disclosed, fine.** The measurement rows are `#[ignore]`d evidence; the side finding is recorded as a dated note in the embedsmooth row.
