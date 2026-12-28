# PR 11973, review at 57a2ec3b2f9: decisions of the orchestrator

APPROVE-WITH-FIXES, 0 MAJOR, 3 MINOR, 3 NOTE. Single FULL, on the lane's box. The report is below, whole.

| Finding | Decision |
|---|---|
| M1, the split's `Coincident` refusal leaves nothing on the record | TAKEN. One way out for every caller: the tie closures are handed the `OneLine` and refuse through it, at a zero bend and at a singular one, in `section_chords` and in `ring_struts`. A row checks the log at the 0.3 ε pose, one refusal and not two. |
| M2, no row holds the `Order` half | TAKEN. The two bricks against the sheared wedge, moving top, whole records. The reviewer's mutant 5 is seen red. |
| M3, the body's list of tie rules | TAKEN. The body says which ties answer with no reading of their own, and what they rest on. |
| N1, "a gate refuses, and the caller reads the rejected zero as an answer" elsewhere | TAKEN as the lane proposes: `reads_slit_tip_turn` and `zero_or` are run for an escalation left behind an operation that builds. One found is a tracker row, not a change here. |
| N2, `LinkRead::Wedge` for the slab less two wedges at ±1e-3 | TAKEN: the P2 row, named in the body. |
| N3 | Noted. |
| Mutant 7, `apart` never refuses | A unit row if one pose does it. Older than the PR. |
| Style, all eight | TAKEN. `OneLine` is not `Copy`, and what it does to the record is in its method's name; `order_sine` returns the `Turn`. The two measured documents get a row each where one is under 0.25 s, else the body says so. |

After the fixes: my read of the delta from 57a2ec3b2f9. No second review.

---

# Review of PR 11973 at 57a2ec3b2f9 (merge base 070f3ba4009)

## Verdict: APPROVE-WITH-FIXES

There is no MAJOR. In every pose I drew, a box that closed was every member's build. No operation changed at `f64`. Three MINORs:
1. The split's own coincidence refusal is no longer on the record.
2. Half of the change has no row that can fail.
3. The body's account of the tie rules is incomplete.

## MINOR

**M1. The split now refuses two coincident germs with nothing on the record.** DEMONSTRATED, sure.
- **Cause:** `section_chords` (`crates/topo/src/splitting/insert.rs`) drops the `OneLine` in its `along` closure (`|i, j, _|`). Its `curving` turns a zero bend into `Err(SectionGermsUnordered { Coincident })` itself, so `OneLine::refusal` is never called. The `pair` closure ends the same way, inside `before`'s `tie()?`.
- **Shown on** `split_through_an_apex::germs_within_the_band_or_on_one_line_refuse_typed`, the `0.3 ε` pose. With main's reading restored (mutant 4), the log holds one `GermOrderRead::Side`. On the head it is empty, with the same typed error.
- **It contradicts the body:** "It becomes a refusal, under the same name and margin as before, only where nothing orders the two: a tie rule that says nothing". So claim 5 fails for this caller.
- **It contradicts a stated premise too.** Read (1) in `classify_replay` (`crates/editor-core/src/drive.rs`) relies on an escalation that an op wraps in its own error being on the log.
- **Consequence is small** (by inspection): such a leaf falls to the `_ => Bisect(Failed)` arm instead of naming its question. Nothing certifies that should not.
- **Same path, by inspection:** a singular bend, in the split and in `ring_struts`'s `curving`, also returns before `refusal()`.

**M2. The half about germs along one direction (`Turn::Along`) is held by no row.** DEMONSTRATED, sure.
- The body says "The same holds for two directions that run the same way and are ordered by a tie rule".
- **Mutant 5** puts main's stray refusal back for `GermOrderRead::Order` zeros alone. All four new rows and the steep-lean unit row stay green. Main behaved that way and passed its suites, so I expect no older row to catch it either (likely).
- **It matters.** Over my 218 boxed scenes of a pinch line lying flat in a face, 139 certify at ±1e-6 on the head. Under mutant 5 only 57 do, and 97 scenes name `Order` as open.
- **A least pose for a row:** two unit bricks touching along the z axis, z 0.5 to 1.5, against the 80° to 190° wedge sheared by half a unit back along its 80° face, with the bricks' top moving. It is scene 0, move 0 of `ties.rs`.

**M3. The body's list of tie rules is not complete.** BY-INSPECTION, sure of the omission; the behaviour is sound where I could test it.
- `beside_order` does not always read by name. It answers `Zero` with no reading where a cut runs beside no edge, or at a cone's apex.
- The callers then go on from that `Zero`, where main had an escalation behind them:
  - `tied_held`: by `direction_sense`, by which way each run leaves (`leaves`), and by the far ends.
  - `end_before`: by the struts' In/Out codes (`x_holds`).
- Those rest on codes, entry indices and cell identity that earlier recorded readings produced. I found none that a box can answer otherwise than a member. The body should say so rather than "answers by a reading that is on the record, or refuses".
- "A strut's two directions: no tie rule" is also partial. `walk_faces_first` asks `cut_order`'s tie first.

## NOTE

**N1. No sweep is reported for the shape** "a gate refuses, and the caller then reads the rejected zero as an answer". By inspection, unsure. Candidates:
- `reads_slit_tip_turn` (`geom-brep/src/sector_shape.rs`)
- `zero_or` in `refused` (`topo/src/ring_path.rs`)

I did not check whether either leaves an escalation behind an operation that builds.

**N2. `LinkRead::Wedge` stays open for the slab less two wedges at ±1e-3.** The body discloses this and names no tracker row. Several rows mention that reading. I did not match one to this pose. Unsure.

**N3. Correction to the brief.** Its worry about a germ with nearly no length in the plane holds up. Such germs do read "opposite" at angles far from 180°, but the zeros then disagree with each other and the order refuses. The random hunt below found no order wrong past the germs' own noise.

## The claims

1. **Callers.** The callers of the order's doors, traced by hand:
   - `star::germ_order`: the split's `section_chords`, and `vtxfac::germ_order`.
   - `star::before`: `strut_order`, from `walk_faces_first` and `tie_breaks_after`.
   - `star::turn`: `walks_after`, then `cut_order`, `walks_before`, `beside_order`, and on to `tied_held`, `end_before`, `strut_anchor`, `leads` and `held_cut`.
   - `same_sense`: also `direction_sense`.

   No tie answers from something a box could read differently. See M1 and M3.
2. **`same_sense` after a zero.** Holds. It is `decide_nonzero` on the same members, it is always asked after a `Side` zero, and its zero or band refuses.
   - Random hunt: 200,000 sets of 3 to 6 germs with drawn leans and arms. 102,214 answered, none wrong past the noise. 99,225 boxes closed with no member parting.
3. **`f64` unchanged.** Holds. 1,392 runs, main against head: splits and all three ops, in both operand orders. The answers, volumes and full verdict lists are identical. Only the escalation counts differ.
4. **A closed box is every member's build.** Holds in all of these, comparing whole records and marks at the ends, the middle and other points. Volumes agree with counts of my own, by points or by exact cells, except for the L with an arc wall, which I did not count.

| Poses | Result |
|---|---|
| L cut, and L with an arc wall (germs along the curved edge) | certify wherever no other reading is open |
| Two, three and four ridges through one vertex, split, or united, met and subtracted with a slab | certify at ±1e-6, up to 8 germs |
| Germs opposite at the nominal only | open on `Side` at ±1e-6; certify at ±2e-10, where every member is within the zero |
| Plane along the L's wall or a vertex's edges | certifies where the plane is fixed, open where it tilts |
| Pinch lines flat in a face | 139 of 218 certify at ±1e-6, none parts |
| 30,000 drawn brick documents (`f64`), boxed at ±1e-3 where a germ zero is read | 27 of 104 certify, none parts, no volume wrong |

   An early "parts" result on the arc wall was my probe recording its own volume measurement. It went away once fixed.

5. **The refusal that is left.** Once, with the same name and margin, through `before`, `place` and the pierce ring. Not through the split (M1).
6. **Mutants**, eight, each alone:

| # | Mutant | New rows red |
|---|---|---|
| 1 | the refusal is not recorded | `opposite_germs…` |
| 2 | sense ignored, always "along" | all four |
| 3 | an in-band sine taken as zero | `a_box_that_is_opposite…` |
| 4 | main's refusal on every zero | all four |
| 5 | main's refusal on `Order` zeros only | **none** (M2) |
| 6 | refusal logged at every "along" | `opposite_germs…`, three wedges |
| 7 | `apart` never refuses | **none**; only my random hunt |
| 8 | the pierce ring logs a refusal before its tie | three wedges |

   Mutant 7's guard predates this PR.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 only for `star/order.rs` and the callers. The first two matter most.

- **`OneLine::refusal` writes to the record, and neither its name nor its doc says so** (`star/order.rs`, `OneLine`). It reads like a conversion, the type is `Copy`, and two calls log two refusals. Dropping it silently is M1; calling it too early is mutants 5, 6 and 8. "Once, and only where nothing orders them" is held by convention alone. Sure. (Q7)
- **`order_sine` returns an answer as an `Err`** (`star/order.rs`). `Result<Result<NonzeroSign, OneLine>, OrderRefusal>` keeps the old shape although the PR's point is that a zero is no error. `Turn { Off, Along }` is already that type, and `turn` only renames one into the other. Sure. (Q1, Q7)
- **`Reading` is now `GermOrderRead` without `Sense`, plus a `name()` that maps it back** (`star/order.rs`). The old match gave it a reason; the single `decide_reported` call takes the name as a value. Likely. (Q1)
- **"Two germs decided on one line" promises more than is read** (`OneLine`'s doc). The sine is scaled by the smaller lean, so a steep germ 60° off reads zero too, as the steep-lean unit test in that file shows. Likely. (Q5)
- **`Turn` describes one case two ways**: the enum says "along one direction", the variant "along one line". `turn` asks no sense, so only the second is true of it. Its callers rely on both germs lying in one half-turn or one convex sector. Likely. (Q5)
- **`star.rs`'s module doc says the refusals are "`GermOrderRead` in band"**; rejected zeros refuse too. It predates the PR. Sure. (Q2)
- **The new test file's header tells history**: "which it then was at `f64` too". The discipline asks for the invariant. Sure. (Q2)
- **Two of the body's four measured documents have no row**: the slab less two wedges, and the V-block. The body says neither is held. Sure. (Q6)
- **Q4:** M1 is the one place I found that relied on the zero being an escalation.

## Ran and read

- **Ran:** everything above marked demonstrated, at the default ε only, optimised, in a crate outside the workspace. `work.py lint` is clean (0 problems, 1 unrelated warning).
- **The new rows** all pass, but not in topo's own test binaries. topo's unit-test build was killed for memory, so I exposed `star::order`'s test functions through `test-support` and ran them from my crate, with the new integration file included by path. 39 existing rows from four of topo's test files pass there too, on the head's code plus inert probe hooks.
- **Partial:** the ±5e-10 and ±1e-3 ridge hunts hit their time limits (130 and 174 of 176 poses printed). At ±1e-3, 71 of those are panics; those I looked at were my fixtures refusing to build over a box that wide.
- **Only read:** the driver, `beside_order`'s callers, the other candidates in N1.
- **Not run:** topo's, sweep's and editor-core's suites, clippy, the body's third and fourth measured documents, any other ε.

Probes and the mutants (`MUT=1..8`) are commit d72d7f9ffc6 in `/home/user/rv-11973`, under `probe/rv-11973/`. It is not pushed. `ties.rs` and `bricks.rs` there are worth keeping for the M2 row.
