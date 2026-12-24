
**Verdict: APPROVE-WITH-FIXES.** I found no overlap past the README's concession that a body with true records can certify. The fixes are to one premise that is false where a tie cuts an edge, and to the text around it.

Head c18538663f. Everything marked "run" used scratch code at opt 1, at ε = 1e-9 unless another ε is named.

## Findings

**1. MINOR, sure, run. At a cut, the ends check compares a point with itself.**
- `crates/topo/src/injective.rs:26710-26716` and `:26757` say that "the two faces' own points at each end are decided one point". The body says the same.
- Where one edge is tied along only part of the other, `clearance.rs:7924` (`out.vertices.insert(c.name, c.at)`) gives the cut face the *resting vertex's* point, which is the other face's own vertex. The distance is then zero wherever the cut edge really lies.
- I built the notched body with a filler whose flat edge is shorter, or longer, than the notch's. I moved only the far end over the face, and asked with the ties read off the unmoved body.
  - From 1.5 ε to 1e4 ε (1e6 ε at 1e-12), the new reading certified both corner pairs, with no refusal from the ends check.
  - With both ends tied vertex to vertex, the same move was refused by the check 73 times.
- Two other guards limit the damage:
  - `census::self_ties` re-reads the overlap of the two lines and drops the span. That starts at 1.5 ε for the shorter filler and 2.5 ε for the longer one.
  - Another face pair refused from 1.5 ε (shorter) and 3 ε (longer).
- The longer filler at 2.5 ε, asked with the stale ties, read `Embedded`. That is about 1.6 ε deep at the notch's far vertex, by geometry. On its own ties the gate refuses it.
- So this is no hole at the gate. But the comment's claim is false for one of the two shapes the union row certifies, and no row guards it. Either compare with the cut edge's own carrier at the cut, or say that the span's reading in `self_ties` is what holds there.
- Meetings are sound, since each face holds its own carrier's point. A key missing from one boundary reads as "not parted".

**2. MINOR, sure, run. "Within ε of each other all along" leaves out the end pins** (`injective.rs:26714`).
- The check is on stored vertices. Each edge's carrier may stand a further ε off its own vertex, so the two true edges can be up to 3 ε apart.
- With pins just under ε and vertices tied within ε, the new reading certified a true overlap **2.15 ε** deep.
- The README holds the shared vertex's or edge's error "within ε separately", and the existing readings concede as much or more. So the behaviour is allowed, and only the sentence is wrong.
- The body's "conceded once … which nothing else here grants again" should name the pins.

**3. MINOR, sure, inspection. The list of separators was not updated.**
- `departure`'s doc (`injective.rs:25701` on) calls itself "the one place they are listed". It still says the arc pencil comes "last of all" (`:25721`). The new reading comes after it and is not in the list.
- That doc also says every piece is asked against every piece of the other face as presented once, which no longer describes this path.
- The acute quadrant's note (`:11778`) is a list "kept by hand", where each new arm of `first_order` must be argued. This arm presents a face against one edge while the pair is near two, and is not argued there. The note's reasoning does cover it.

**4. NOTE, sure, run. False records on a straight corner still certify, as before this PR.**
- With both shared edges on one line (180°), an older reading certified fixture overlaps up to 1e5 ε, with the new reading on or off.
- So "the question should not lean on a record being true" now holds for this reading only.
- The turns row's name says "at every turn", but its list (`filled_corner_rows.rs:77`) goes from 179 to 200 and skips the one angle where its must-refuse half would probably fail (likely; I did not run the row at 180).

**5. NOTE, likely, inspection. PR 10264 and this one do different work.**
- 10264 asks *every* piece of both faces near one edge. At a filled corner, the piece off that edge still meets a partner of more than a half turn, so nothing parts it. Its body says it does not part two pieces of one plane.
- This one takes a different edge per piece, needs the full presentation first, and reads planes only. So it does not reach 10264's strip, which has no full presentation, or its cylinder corner.
- They should share the step "this edge, with the near vertices that end it". Both write it out (`parted_near_one` there, `own` here).
- 10264 runs in `departure_of`, after `first_order` splits, and calls `first_order` again near one edge. The new arm returns at once there, so the two do not nest.

## Claims that held

- **Coverage.** In 3.3 million sampled face points, none fell outside the pieces. That covers presentations against either edge alone and against both, at 8° to 352°, with short sides, third edges close by, and cells on and off the vertex. Slits and vertices passed more than once I only read.
- **Oracle.** I drew 1.05 million cell pairs with random polygons, poses, shifts, lifts and leans. The overlap was computed in closed form from the two polygons.
  - The new reading certified 117,976 pairs, 12,718 of them over a real overlap. The deepest was **1.000 ε**.
  - With the ends check off, it certified overlaps of about 1e5 ε, so the oracle can see a failure.
- **Order.** The walk searches for a crossing only after a split, so a certificate does pre-empt it. No certificate by the new reading hid an overlap past what is conceded. Every typed refusal inside `first_order` returns earlier. The refusals in `departure_of` come after a split, so the certificate replaces only "not parted" answers. One face against itself near two edges never gets here.
- **Records.** I found no Boolean or import that makes false ones. The public `Built::recording` accepts any record, but the gate reads their sides. A chain of vertex ties can put valid ends up to 2 ε apart; the check then refuses, as before the PR.
- **Cost.** It is negligible:
  - under 1 µs a call where the ends check refuses, and 25 to 50 µs where it certifies;
  - 0.16 to 0.27 ms in total on bodies refused after 200 to 340 splits.
  - The three brick unions now finish. Two are faster than their refusal was, and one is slower (160 ms against 95 ms), as it now completes.
- **The six breaks.** All 24 cells match the body's table.
- **Budgets.** The slow rows took 8.4 s and 0.86 s here, against 11.6 s and 1.1 s stated. The counts of ten, 38 and eight bodies are right. Both filled-corner rows pass at 1e-6 and 1e-12.

## Ratings

- **Idiom and structure: 4.** It reuses `present`, `each_piece` and `pieces_parted`. But it is a third hand-built "present again against a smaller `Near`", beside `parted_at_its_vertex` and the one-vertex arm.
- **Test quality: 4.** Every break is caught and the refusals are real. A partial tie moved off its line, and 180°, are missing.
- **Honesty of docs and comments: 3.** The measurements are candid and reproduced where I ran them. Findings 1 to 3 are false or stale statements.

## Style

- **Q1 (parallel roles), sure:** `parted_at_its_vertex` and `parted_edge_by_edge` are one argument with two re-presentations. The soundness text is nearly repeated. **This matters most**, since 10264 adds a third.
- **Q2 (comment doing code's work), likely:** about 50 lines of doc defend about 65 of code. The bullet on the ends is the one that is wrong. The invariant "a boundary's vertex is the face's own point" is not in the type of `Boundary::vertices`, so other readers may assume it too (unsure where).
- **Q3 (can it fail), sure:** yes for all four rows. In the bodies row, `refused && !Embedded` checks two separate guards in one assertion, and its message prints both.
- **Q4 (stale premises), sure:** see finding 3.
- **Q5 (promises), likely:** `every_piece`'s doc is still true. The function's doc reads well to a newcomer, but "the partner's zero is held to the same edge" needs `past_read` open beside it.
- **Q6 (deviations), sure:** the leftover shape has its own tracker file. "Planes alone" is stated but has none.
- **Q7 (would I do it so), unsure:** `near.edges` is searched by key to recover an index the piece could have carried.

## Not checked

- The PR's tables of question counts, the 84 unions, and the leftover tracker issue's body.
- The brick test and the slow rows at other ε, whole suites, sweep, clippy and the doc build.
- Slits and tied arcs by running.
- How PR 10264 and this one behave merged.

