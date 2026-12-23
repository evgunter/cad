# Round 2: which way a loop runs, while an operation is still building

All the first reports are in, under `briefs/fork-loops-direction/round-1/` on this branch: `A.md` and `A-addendum.md`, `B.md` and `B-addendum.md`, `C.md`. Yours are the ones under your label. Read the others' in full. The same rules hold: read-only, and `docs/prompts/designer.md` binds.

**Where you agree**, and nothing below re-opens it unless another report moved you:

- `2A/P` stops deciding, at every site. Its Zero is not "encloses nothing", and today's callers use it as that.
- An edge that a loop runs both ways is dropped first, by topology.
- How thin a *face or a result* is, is not a loop's direction. The frame round a hole is thin because two loops come close, and each loop has a direction.
- No interval arithmetic at `f64`, and no bound on the area's rounding.
- `certify_section_area` and `loop_sense` are one reading and not two.
- The copies of the sum (`fate::ring_winding`, `sweep`'s `loop_turn`, `certify_section_area`) go.

**Where you split:** what makes a direction determined. A and C: the loop goes round a point whose distance to it is definite, and no such point means the record or a refusal. B: the sign of the area, trusted, of a loop that structure and the records say bounds a region, and no site refuses for thinness.

## Facts, checked by the orchestrator

1. **Ev has ruled on this question for a solid** (PR 5119, 2026-10-15, "this sounds good!", which followed "huh, i thought we were getting rid of V/A entirely"; the text is DESIGN `[coincidence.booleans]`, "A shell's role is read from outside it"). Which side of a shell is material is read off a ray aimed at one of its faces, by the signed count of its crossings. A ray that meets an edge within the band counts half a crossing for each face there. It refuses *only* on two faces that do not meet whose crossings lie in band of each other; one that meets a corner or a wedge reads nothing. Where no ray reads, the volume's sign decides, by its enclosure alone and never against the band, "so how thin a result is gets judged by its pairs alone". B cites its second half, and C its first.
2. **PR 4690** (Ev, 2026-10-12): "a boolean's result is too thin only when a pair of its cells is in band". The same PR weighed *depth*, the largest ball inside, and dropped it: such a ball touches the boundary on two cells at most `2r` apart, so depth is the pair reading at another threshold, a second reader of one fact.
3. **Check 9's contact half does not run off a plane**, nor on an `Ellipse`, `Spiric` or NURBS edge (`validate.rs`, the not-yet-checked list; `work/restfront/check-9-meeting-arms-silent-off-a-plane-and-on-ellipse-spiric-nurbs-edges.md`, open, P3, on the ground that no verb is known to mint the shape).
4. **No door asks the embedding question at rest yet.** `work/embedgate/the-at-rest-gate-certifies-embedding.md` is P0 and being built.

## Answer each

1. **One dimension down.** State your answer as the plane's case of fact 1, clause by clause: what the ray is, what it refuses on, what decides where it reads nothing. Where yours differs, say why a loop should be read otherwise than a shell. If it should not be, take the ruling's form and say what falls out of your design.
2. **The runs with a record.** C counts 24 runs with a recorded tie *and* a definite region, 15 of them where the tie's order contradicts the geometry; and 80 with a tie and no region, 6 of them where the area's sign contradicts the tie. B asks the record first, A and C the geometry. Look at what a tie records (`PierceRingRecord::ties`, `tie_winding`) and settle the order. If the record should come first, say exactly what it must hold that it does not today. If the geometry should, say what a run needs before a record may answer for it: A asks that the run lie within ε of what the record names, and C does not.
3. **A second judge of thinness?** (A, C) Fact 2 and B's objection are one argument. Is there a loop whose every pair of edges that do not meet is definitely apart, and which your reading refuses? A says up to 1.73 times stricter, at an equilateral triangle; C finds 28 fixtures at the band's edge. If there is one, say what its author is told, and why an operation should refuse what the gate would pass. If the refusal can be made to fall only on a pair, say how.
4. **A guess?** (B) A sliver 0.3ε wide, with no record: a movement within ε swaps its sides, and `[intrinsic.no-guess]` says that the kernel does not pick where the geometry does not determine an answer. You read the sign of the *stored* geometry. What is built on that sign before any gate sees the result, and what does a person see if it was the wrong one? `[verdicts.consumers]` lets a structural act refuse "at the reading or at the result's finished-body gate": is that enough?
5. **Check 6 and the face.** A exempts an undetermined loop there. C asks for a point clear of the face's whole boundary, and refuses without one. B leaves it to the embedding question. Is C's sentence a judgement of thinness, and is it wanted beside the embedding question? What does the frame round a hole end as, in your final state, and at which check?
6. **The sites off the operations**: `chart_region`'s orientation, the `props` signs, `face_extent`, `chart_region_area`. You are close. Give one answer for each, taking the best of the three, and say which caller you traced and which you did not.
7. **Before the embedding question lands.** For your final state, which refusals of today go, and what then ships that should not? Say what order of work avoids it, or why it does not matter.
8. **The words.** One text, in one place: A puts it in `[topology.operators]`, B in `[topology.tiers]`, C in `[verdicts]`. As short as it can be and still bind, the principle first and the means marked as today's. `CLAUDE.md`, "Ratified text states a principle".

**Then the plan:** the smallest first unit that is right by itself, what it touches, what each later unit is, and what waits on what. Say what in the first unit would have to be undone if Ev rules against you on any one point.

Begin your report with what moved you, and which of your own earlier arguments is answered. End with your final state, in one paragraph, and what is left for Ev, as questions that Ev can answer without reading the code. Name no model. At most 150 lines. First line: `ROUND 2 <your label>: a-loops-direction`. Send it with `send_message` as before.
