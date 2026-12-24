
**Verdict: APPROVE-WITH-FIXES.** Head c18538663f. The covering argument held against my oracle. The new check on the two ends reads nothing where an edge is tied in part, and three comments claim more than the code does. I found no body that the gate would wrongly pass.

## Findings

**1. MINOR (sure, demonstrated): the check that the two ends are one point is empty at a cut.** `injective.rs:26757`; `clearance.rs:7316`, `7924`.
- Where a record rests vertex `v` inside an edge, both faces' boundaries store `v`'s own point under that name. `one_point` then compares the point with itself. Whether the cut edge passes there is never asked.
- I planted the ties of an exact body whose filler's edges run on past the notch's far corner. The union row has this same shape. I then turned the filler's edge over the notched face, with the corner exact.
- The two in-plane faces asked alone read `Embedded` at every offset I tried, from 1.1 ε to 1e6 ε. Every asking fired, and the result is the same with the check removed. With the reading off, the pair refuses.
- The whole body, over the same planted tie, reads `Embedded` at 1.5 ε. The end-to-end version refuses there. From 3 ε up another pair (the filler's wall) refuses it.
- The gate is not fooled: `self_ties` leaves that record unread from 1.1 ε, the first offset I asked past ε.
- So the doc's "the two faces' own points at each end are decided one point" and the body's "the question should not lean on a record being true" hold only for edges tied end to end.
- The bodies row has no partial tie moved over the face. Either read the cut edge's own point there, or state the exception. Add the row either way.

**2. MINOR (sure, demonstrated in fixtures): "the two sides are within ε of each other all along" is false.** `injective.rs:26710-26716`.
- The check compares stored vertices, not edges. Each edge may miss its own vertices by a further end pin, so the bound is about 3 ε.
- With pins up to 0.95 ε, the oracle certified in-plane overlaps up to **2.44 ε** deep, with the vertices 0.89 ε apart. With coincident vertices it reached 1.82 ε.
- So a point of true overlap 2 ε deep can certify.
- The module docs allow three residuals near a vertex (`injective.rs:330`). The README holds the shared point's error separately from the depth. The function's doc and the PR body should give the real sum.
- With no pins, the deepest overlap certified was 0.999 ε.

**3. MINOR (sure, inspection): `departure`'s separator list is stale.** `injective.rs:25701-25723`.
- It calls itself "the one place they are listed", and says the arc pencil is read "last of all".
- The new reading now runs after the pencil and is not listed.

**4. NOTE (sure, inspection): two mechanisms, with a piece to share.** PR 10264's `parted_at_one_edge` presents both faces against one edge for the whole pair.
- It cannot read a filled corner, since no one edge's separator parts it.
- This reading cannot do 10264's work: a strip near both its long sides is not presented at all, and curved faces are barred.
- Neither subsumes the other.
- Both build the same thing, a `Near` of one edge and its near ends (`parted_near_one` there, `own` here). That should become one helper when they meet.
- In 10264 a pair is asked near one edge, so this reading returns at once and the two do not nest.

**5. NOTE (likely): records.** I found no Boolean-made body whose records are false the way the check guards.
- At lean 0, unions with the filler moved 0 to 0.9 ε either built, with every recorded vertex pair 0.00 ε apart, or refused in the Boolean. From 1.1 to 5 ε they refused before the gate. At 30 ε the gate refused.
- The outcome was the same with the check removed.
- `step-import` never names `ContactRecords`, so an import appears to carry none.

**6. NOTE (sure, run): cost is small.** The filled bodies' questions asked it 2 to 6 times, about 0.2 to 0.3 ms each in an unoptimised build; one question took 10 ms in all. I did not count askings on a pair that goes on splitting. By inspection each asking makes at most one new presentation per piece, and the ends are checked before any.

## The claims to falsify

1. **Soundness.** Holds. The oracle asked about 109,000 random filled corners near both edges.
   - Turns ran from 3° to 357°, in general poses. Moves were in plane, lifted, tilted and mixed, from 0.05 ε to 1e7 ε. Cells were about and off the vertex.
   - The new reading certified about 42,000 of them. No unpinned overlap over 1 ε certified, and no common point appeared out of plane.
   - By inspection, a strip's end, a straight corner with both edges shared, or a piece with no zero gives `own` nothing, so the pair is refused.
2. **Ends.** End to end, both ends of the same edge are read. A missing key refuses. A meeting's name is a real check, as each face stores its own edge's point. A vertex resting in an edge is finding 1.
3. **Concession.** See finding 2. A filler lifted by up to ε certifies.
4. **Oracle.** As above.
5. **Placement.** It is asked before `shown_to_cross`, but it cannot sign apart a pair that crosses clear of what is shared. Every earlier typed refusal in `first_order` has already returned. It does pre-empt `departure_of`'s later refusals, which is harmless where the certificate is sound.
6. **Records, 7. mechanisms, 8. cost.** Findings 5, 4 and 6.
9. **The six breaks.** All reproduced.
   - Each turned red every row that the body names.
   - "A piece passed over" also reddened the turns row in my version, which skips the ends check along with it.
   - A seventh break, checking only the ends near the cell, is red on the turns and bodies rows.
   - The row names are honest. The counts in the `nextest.toml` note (10, 38 and 8) are right. All four rows took 52 s together in my unoptimised build, so I did not test the stated 11.6 s.
10. **Docs.** Findings 1 to 3. The rest of the function's doc reads well cold.

## Ratings

- **Idiom and structure: 4.** It reuses `present`, `each_piece`, `every_piece` and `pieces_parted`, and adds no separator.
- **Test quality: 4.** Seven breaks all go red. The missing case is a partial tie moved over the face.
- **Honesty of docs and comments: 3.** Careful and mostly exact, but two soundness bullets overclaim and a list that calls itself complete is out of date.

## Style

- **Q1** (likely): `own`'s `Near` and 10264's `parted_near_one`, as in finding 4. The re-present-then-part loop is also close to `parted_at_its_vertex`'s tagged arm (`injective.rs:27033`), with an edge in place of a vertex. The two docs repeat one soundness argument.
- **Q2, Q4** (sure): finding 3. The quadrant's "This list is kept by hand" note in `present_plane` is another place that asks to be revisited when an arm is added. I believe it still holds.
- **Q3** (sure): "a partial tie, false" is a premise that no row tries.
- **Q5** (sure): the "The edge is one edge" bullet promises more than `one_point` does.
- **Q7** (unsure): the ends check sits inside `own`, whose comment says only "the one shared edge `q` rests on". A premise of soundness is easy to miss there.
- **Q6, Q8**: exercised, nothing found.

## Not checked

- ε at 1e-6 and 1e-12.
- Unions at lean 0.3: I stopped that run.
- The PR's table of 47,000 questions, its brick test and its suite results.
- Slits, several corners in one cell, and a third edge close by: inspection only.
- Interval bodies.
- PR 10264 merged with this one.

