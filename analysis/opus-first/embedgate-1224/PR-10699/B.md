
**Verdict: APPROVE-WITH-FIXES.** I found no tie on the wrong side, end or arm, and no crossing deeper than one ε that was certified. The fixes are rows for unguarded code and stale docs.

All runs are on dbe6bf1d30e at ε = 1e-9 and `f64`. Scratch tests and run-time mutants were in one crate build.

## Falsification, by claim

1. **The tie's two sides: holds (run).** My oracle reads tangent, curvature, vertex and extent at the end of the piece each tie names, in every face's boundary. Every tie it could resolve agreed.
   - Bodies: both rims cut (three poses), one rim cut twice, three rims at one point, a two-vertex class with either or both vertices recorded on the edge, and two bricks tied along a span whose edges run opposite ways.
   - Each was read as built, turned, mirrored, and mirrored twice.
   - The question embeds every pair I asked of the first four.
2. **The arm: only strong (inspection, plus the oracle's arm check).**
   - The question cuts at resting vertices and meetings alone. Span and slit ends are always one of those, and punctures cut nothing, so `ties_at_feet` knows every cut.
   - An undecided order keeps no tie. A longer arm only makes a tie easier to keep. The certificate still rests on the reader's own bend sign and depth.
3. **What is conceded: at most one distance in everything I ran.**
   - The deepest crossing certified was 0.9 ε, exactly the foot's distance. I tried offsets across the edge, along it and out of the surface.
   - A 90-pose fuzz of leans and offsets embedded 74, the worst at 0.52 ε.
   - I then used near cuts (arms of 1.6e-4 to 3e-4), so that a real lean stays below the ray's band. Leans of 0.5 to 1.1 ε of depth, with and without the foot off by 0.9 ε, all refused, some with both ties kept.
   - `crates/topo/README.md` holds the shared point's error "separately" from the order-two depth. On paper that allows up to 2 ε for a pair. I could not reach it.
4. **Third order (inspection).** The sagitta is a fact of the point, not a bound over the arm. The reader holds the rest: `bent` and `sides_parted` decide the bend's sign over the whole cell. Cut edges are only lines and circles; the vertex's own side may be anything.
5. **`Facts::recording` (inspection and its row).**
   - Contradicting ties hold nothing in `held_to_facts`. `tied_apart` takes any tie, but it decides the bend from the sides' own jets, so a false tie certifies nothing there.
   - With no vertex inside an edge, `feet` is empty and nothing changes.
6. **Turned and mirrored: holds (run)** for both sides inside, the second only, and the first only (the image of the second).
   - A harness trap: `mirror_body` drops the chart rows, so ask the question of a mirrored body only after `complete_in_place`.
7. **Foot against vertex (run).** Nine poses with four face pairs each got the same kind of answer whether the rim's own vertex was at the touch or away from it.

**Mutants I ran**

| mutant | author's rows red |
|---|---|
| meetings passed over in `cuts` (the one the body says was not run) | 1, the meeting row |
| a way runs to the edge's end | 2 |
| a vertex's own side ignores the cuts on its edge | 1 (meeting row) |
| distance dropped | 1 |
| no foot-to-foot ties | 1 |
| lunes not skipped | 1 |
| a foot's piece named on the other side | 1 |
| `reverse()` dropped | 1 |
| brought tie replaces tier 3's | 1 |
| rims cut at a foot or meeting treated as whole in `is_pieced` | 2 |
| **`leaving_end` names the edge's other end** | **0** |
| **`leaving_end` ignores `turned`** | **0** |
| **the `a != b` filter removed** | **0** |

## Findings

**MINOR 1. `leaving_end` is unguarded: `clearance.rs:7554-7562`. Sure, demonstrated.**
- This is the fault the body lists first under "What I would attack": a fact about the wrong end. Naming the other end leaves every author row green.
- The code is right. Only my body with the resting vertex's own rim also cut goes red, both in the oracle and in the question (`Embedded` lost).
- That body is one more drum and would be a cheap row. The body's "the body rows and the `swapped` mutant are what hold it" is not true of this half.

**MINOR 2. The question is never asked of a foot-to-foot tie, nor of an edge cut twice. Sure, demonstrated.**
- `faces_tangent_at_a_vertex_inside_an_edge_are_embedded_by_their_tie` (`across_rows.rs:988`) has one cut and one side inside. The other rows only inspect what `ties_at_feet` returns.
- Both cases work: I asked three pairs with both sides inside, and four on a twice-cut rim.

**MINOR 3. A tie at a cut rim's own vertex is still missed. Sure, demonstrated; it predates this PR.**
- Foot ties are named by piece. Tier 3's own ties and those across two vertices keep the body's edge keys (`injective.rs:1757`), which a cut rim no longer holds.
- Witness: a unit drum with one small drum touching at its rim's own vertex, recorded as a vertex pair. That pair embeds. Add a second small drum resting elsewhere on the rim, and the first pair refuses (`Budget`, at the rows' 512-pair control) while the new touch embeds.
- It is fail-closed. It is filed as `a-cut-rims-minted-key-is-compared-with-a-ties-body-edges`, which says "no body or fixture shows it". This one does. The PR makes such bodies likelier and should name the row.

**MINOR 4. Docs that no longer hold. Sure, inspection.**
- `crates/topo/README.md:709` lists what the gate keeps for the question, and `:721` covers a vertex inside an edge. Neither mentions this tie, though it is a new kind of fact the certificate rests on. The PR does not touch this design page.
- `tied_vertex.rs:32-39`: the module doc has a section for each other reading and none for `ties_at_feet`.
- `clearance.rs:7074` (`Named::ties`: "the ties the face's tangent meetings bring").
- `injective.rs:1542` (`Tie`: "brought by a record at a point that is none") and `:24930` (`held_to_facts`).
- `rest_facts.rs:210` (`from_start`: only "at a point inside both").
- `tied_vertex.rs:498` (`read_tie_off`'s list of what the gap may be).

**NOTE 5. The `a != b` filter at `clearance.rs:7750` has no row.** Its precedent for ties across a record has one. Sure, demonstrated.

**NOTE 6. `tied_vertex_order` is asked of uncut edges too** (`tied_vertex.rs:1042`): end against start, by the speed at one end. The audit row says "exact on a line or a circle, the only edges cut". For an uncut ellipse or spline side it is neither exact nor needed, and a spline whose speed vanishes at the vertex would lose its tie. Fail-closed. Likely, inspection.

**NOTE 7. "Cut there once, at the first one's foot"** (`tied_vertex.rs:971`) means first in record order here. `PointTies::cuts` keeps the cut lowest along the edge. They differ by about the band. Sure, inspection.

**NOTE 8. At a slit's end, a tie between the slit's edge and another edge is not given to the slit's face.** `bounds_face` is false for both, so the `a != b` filter drops it. Fail-closed. Unsure, inspection.

## Style

- **Two paths for one fact (Q1; matters most).** Ties across two vertices reach a face through `FaceFacts::ties`, and foot ties through `boundary_of` and `recording`. Each has its own rule for a face's own edges (`rest_facts.rs:1437` and `clearance.rs:7750`) and its own edge naming. MINOR 3 follows from that split. Likely.
- **The pairing loops (Q1).** `ties_across` and `ties_at_feet` each find classes, collect sides, test for a lune and pair up. The lune test is spelt two ways. Likely.
- **Cuts built twice (Q1, Q7).** `ties_at_feet`'s `cuts` closure and `PointTies::cuts` each list which ties cut an edge. They are kept in step by prose, and nothing fails to compile if a new kind of cut reaches only one. `is_pieced` is a third list, beside `cuts_face` and `pieced`. Sure.
- **Length (Q2, Q7).** `ties_at_feet` has about 45 lines of doc over 150 lines with six nested closures, and `cuts(e)` is rebuilt for each side. Unsure whether it matters.

## Ratings

- **Idiom and structure: 3/5.** Sound and fail-closed, but it adds a parallel path and a second list of cuts.
- **Test quality: 4/5.** Real bodies, sharp edges on both sides of the band, and a good "other way" control; `leaving_end` is unguarded.
- **Honesty of docs and comments: 4/5.** The body is candid, and each mutant I repeated goes red as it says. The README and several type docs were left behind.

**Style questions exercised:** Q1, Q2, Q3, Q4, Q5, Q7, Q8.

## Not checked

- ε of 1e-6 and 1e-12, and `Interval` beyond reading the author's row.
- The three boss tests, sweep, step-import, and the on/off counts in the body.
- Any body through the finish door; all mine were asked of the question directly.
- An ellipse or spline side by running, and a pieced edge's end on a turned span piece.
- The merge with the moved gate, and clippy. `work.py lint` passes (one unrelated warning).

