PR 11747: the reviewer's second report, word for word below. Hosted fast on the head edb62bf9a35: 14,466 of 14,466 (run 52093231116); the body has it. N3 is done already (the body gives 1 lost of 18,000). I take N1 (a row), N2 (first whether it is real), and the two docs now, and send you the delta.

---
# PR 11747, second pass, at afc286f6ca8 (base 2bc5d4b5330)

**Verdict: MERGEABLE, once the body is corrected and one refusal is filed.** M1 is cured. Over 307,560 operations against the new base:
- no volume, outline or operand-face name changed;
- 2,465 refused operations now build;
- **6 that built are refused**, all by one in-band question that neither the body nor a row names (N1).

I found no code fault that has to be fixed first. N2 should be fixed or filed, and is by inspection only.

Probes are commit 63dde4d242d on the detached head of `/home/user/rv-11747`, not pushed: `probe/review-11747/` (new `gen3.py`, `d.lost`, `d.gap`, `mutants2.patch`) and the two examples. The base worktree and its target are removed.

## MAJOR

None.

## MINOR

**N1. A second in-band refusal is lost against the base, and is not filed.** DEMONSTRATED, sure.
- **What:** a corner of one solid stands 1.1 to 9 ε from the edge of another, both flush on the slab. Body ∖ slab refuses `Escalated` on `FateRead::RunOn`.
- **Least document** (`gap apex2.4r` in `d.gap`), one body, both `z` in [0, 0.5]:
  - the triangle (0.5, 2.4 ε), (0.75, 0.5), (0.25, 0.5), written first;
  - the block `[0,1] × [-0.6,0]`;
  - less the slab `[-2,2]² × [-0.5,0]`. The base builds 0.3625.
- **How often:** 6 of 307,560 drawn. In a sweep built for it (252 documents, 1,512 operations) 10 are lost, at 1.1, 1.5, 2, 2.4, 3, 4, 5, 6, 8 and 9 ε.
- **It is an accident of the base, not a sound answer lost.** In all 6 drawn cases and in the sweep, the base refuses the same solids written the other way round. The head refuses both ways, so an order dependence is gone. I think the refusal is right.
- **What is wrong is the record.** The filed row (`three-blocks-in-band-of-one-line-…`) is about `WedgeAfterLeaving` only. This class needs a row, or a sentence in the body.

**N2. A region lost later is not joined to those that bordered a part of its seam.** BY INSPECTION, likely. `editor-core/src/names/borders.rs`, `Obstacles::record` and `walls`.
- `earlier` now takes in the seams of `partly`, so a later discard gets such a seam in its `touches`.
- `walls` resolves `touches` only against `seams` (`join_by(…, |d| &d.seams, |d| &d.touches)`). The `partly` loop after it reads neither `touches` nor `meets`. So the link is computed and dropped.
- Before the change the two were one obstacle. The module doc still says they are ("a later step discarded the region across an earlier step's seam").
- Where the later region covers the whole seam, it certainly meets both parts. A missed link can lose a divider, but only where lines are not read (curved carriers, corners).
- I built no wrong name from it. The new row covers one step only.

**N3. The body's figures are behind the head.** Sure.
- The "21 lost, and open" were counted before the two corner commits. The filed row says 1 of 18,000.
- "0 lost" for the review's 17 sets still holds at the head.

## NOTE

- **Two refusals can never be reached.** BY INSPECTION, sure at this band. `Touched::holds` ("one of two points that are one place, and clear of the other") and `touch` ("two places that are apart") need two points clear of each other and both within 1 ε of a third. Clear means 10 ε. A row of three always ends in the escalation, as the tests show. No operation of mine reached either, and both mutants survive.
- **`part`'s "vertices of two names" refusal** was not reached in any set either. Its mutant survives. Unsure whether it is dead.
- **`slit.rs`, doc of `pass_into`:** it still promises a refusal where "a corner's two bounds are one ray". A direction decided inside both bounds is now answered before that is asked. See `corner_holds` below.
- **`material.rs`, `Lost::whole`:** "the material's edges that it bordered end to end" is untrue after a join, since `lost_after` copies `reaches` onto the longer joined edge. The base linked these too, so no answer is worse; the new doc overstates. BY INSPECTION, likely.

## Your four questions

**1. The sets.** See the table. All six losses are N1.

**2. The mutants.** See the second table.

**3. My findings.**

| finding | state |
|---|---|
| **M1** | **Cured.** All 120 + 4 + 17 lost operations build, and the 8 in band. In the clean sets both written orders of the solids give one outcome in every pair, save 3 of `tilefar` that part on the base too. |
| **m1** | **Cured for one step.** `reaches` is true at both ends: about 215,000 stretch ends checked against where the lost edge stands, none wrong, 867 of them ends that it does not reach. Across steps, see N2. |
| **m2** | **Cured.** The `unbroken` filter turns `a_broken_edge_is_paired_by_its_place_in_the_loop` red. The coincident-stop code is gone. |
| **m3** | **Done.** Six conditions are gone, and nothing changed for it. `is_line()` stays as a guard, and says so. |
| the sampled-name mismatch | **My sampler's fault, not the kernel's.** Its tolerance was 1e-7, and the faces stand 20 ε apart. |
| `fallback_fates` | Done: destructured, with the reason. |
| Q1, one reader for "one place" | Taken, and sound. |
| Q1, `leaving_inside` | Taken: goes through `straight_corner`. |
| Q1, `lies` against `Run::stands` | Taken: each says its question. |
| Q7, `cut` and the lists | Taken. By reading, 8a6ea5d6b4f moves and changes no behaviour. |
| Q5, the words | Taken, and they read well. |

**4. New ground.**
- **`Touched` and its mean point:** no fault found. Reading the first point in place of the mean changes one row (three corners in a row, 0.45 ε apart).
- **Several solids in band:** N1, and the filed class. Of 7,200 pairs in each in-band set, 3 to 7 differ by the order of the solids. Those I traced ask `WedgeAfterLeaving`, `WedgeBeforeArriving`, or readings outside the cut. The filed row names only ∖; unions meet it too, on the base as well.
- **`corner_holds`: no decided answer changed, only refusals went away.**
  - I compared the old and new rule over all 192 combinations of the signs, undecided ones and a refusing `wraps` included: 170 are the same, 22 go from refusal to an answer, none from one answer to another.
  - `overlap.rs` passes a `wraps` that never refuses, so it only loses in-band refusals.
  - `slit.rs` passes one that always refuses. There a direction inside both bounds of a cusp (bounds along one ray, parted by their bends) is now answered *inside*, where it refused. By geometry that is right.

## The sets, base against head

"Rows only" is the same body and names with other discard rows or fragment counts.

| sets | operations | newly built | lost | volume, outline or name changed |
|---|---|---|---|---|
| solids tiling a slab's top, at rest and tilted far off (new, both written orders) | 28,800 | 1,050 | 0 | 0 |
| the same, corners and edges up to 30 ε off (new) | 76,800 | 262 | 6 | 0 |
| solids along a line, clean and in band (new) | 52,800 | 110 | 0 | 0 |
| solids along a line, two blocks, 0.3 to 50 ε (first pass) | 25,584 | 268 | 0 | 0 |
| bolts, fans, arcs, conics, grid, second operations and the rest (first pass) | 123,576 | 775 | 0 | 0 |
| **all** | **307,560** | **2,465** | **6** | **0** |

- 2,062 operations are "rows only". In 239 a face that the base left uncut is now cut and named.
- No sum of parts is off.
- **Join order:** 260 documents in 6 drawn segment orders each gave no other body and no refusal. Only the number of fragments varies, as on the base.
- **Over a box:** my 17 documents give 54 of 98 drives whole in one leaf, the same at base and head. No certificate is lost, and none is contradicted by its members.

## The mutants on the new code

Judged by my copies of the rows' `f64` documents, with their stretch check, and by 557 drawn documents.

| mutant | rows | drawn |
|---|---|---|
| places by record only; by equal numbers | red | red |
| first point for the mean | red | – |
| direction not read from the place | red | – |
| corner's turn always asked | red | red |
| `part` without `held`; stops out of order; shared vertices not skipped | red | red |
| `Tied` on the wrong side; `whole` not walking back; `unbroken` filter off | red | red |
| `lies` without copies; `back_to` always no | red | – |
| `back_to` always yes | red | red |
| `reaches` always true in `finish` | red | not checked |
| `reaches` always true on chords; walked part ignored; parted ends said to reach | red | red |
| **`is_line()` in `lay` off** | survives | survives; a guard, and said |
| **only the first point of a place asked** | survives | survives; the unit row in `fate.rs` should kill it, by reading |
| **`leave` by the place's first record only** | survives | survives; I could build no document that tells |
| **the three refusals under NOTE** | survive | survive |

For the last of those three (a mixed answer tolerated), only the rows count: its drawn run did not finish.

## What I did not do

- I ran no test as a test. The rows' `f64` documents went through my example, and the two `Interval` rows, the unit rows and the `borders.rs` row I only read.
- No mutant on `borders.rs` or `material.rs`, and no document for N2.
- No body of several solids over a box in editor-core. My drives have single lumps.
- I did not re-measure the body's tables, the 824 or the author's 18,000.
- I did not look at the slow set, which the body says has not run on this head.
- The machine was heavily loaded, so I took no timings.

# Decisions of the orchestrator (2026-12-27 11:37Z)

- **N1**: a row, P2: the least document, the ten bands, and that the base refuses the same solids written the other way round. The body names it beside the filed class, and the filed row says that unions meet it too.
- **N2**: first whether it is real, in an hour at most. A link that is computed and dropped is wrong either way: read `touches` against `partly` as well, with a row of two steps, or, if no divider can be lost by it, don't compute it. The module doc then says what is so.
- **N3** and the two docs (`pass_into`, `Lost::whole`): taken.
- **The refusals that no document reaches** (`Touched::holds`, `touch`, `part`'s two names): they stay as loud refusals, each with the one line that says why nothing reaches it at a band whose K is 10. No document is owed.
- After that, my own read of the delta is enough.
