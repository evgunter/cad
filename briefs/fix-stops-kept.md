# Fix pass: a near run's start is kept beside its edge (PR 10105)

Read `briefs/_common-1222.md` first (branch `embed/w3-briefs`), then the PR's body and comments, then the review: `analysis/reviewer-compare/embed/PR-10105-R1.md` on the branch `analysis/reviewer-compare/embed-1222`. Read no other file there. **Branch:** `embed/a-stops-start-is-kept`, at `15c2ed428c`; you are now its only writer. Fetch before each push all the same.

The review found the code right: no answer moves and nothing goes stale. What it asks for is a better final state, and a row that can go red.

**Take, as one change (style 1 to 4, 6, 7, 11, 12):** one type for an edge as a near run reads it. It lives in `geom-brep`, owns the carrier and the span, and holds its start, read at the first run that asks. The runs take it (`RunFrom`, `RunPart`), so an edge has one spelling and the slow path has none. `topo`'s `LiftedArc`, `Rim::arc` and `Part::arc` become it, or hold it. Then "held, then start" is right by shape, since the start is read inside the run, and the two arms that keep the order by hand go. If you find a reason against this shape, say it before you build another.

**Take with it (finding 2):**
- `read_to_face` starts every edge of the face again for every part: with one type it hands on the kept one. The feet's fix pass (PR 10051, `embed/rest-feet-run`) edits that function now, so do this part after you merge its final head.
- `clear_of_boundary` covers the same edge whole for every cell. If the start's own cover is that cover, use it, and show that no reading moves. If it is not, say why in the row.
- Anything else that you find starting one edge twice within a question: fix or file. Across questions is not this unit's.

**Take (findings 1 and 4):** the equality row gets an oracle of its own (the reviewer's probe holds the start as the base wrote it inline; or closed-form facts of a start: its span, the count and the ends of its pieces), at `f64` and `Interval`. A row that is red where a set's piece is started again. Every "red where" names a mutant that you saw red: re-run the reviewer's nine.

**Take**: style 5, 8, 9, 10. **Argued down**: style 13.

**The PR body is mine.** Tell me what is untrue in it at the end.

**Base.** Work on the branch as it is. `embed/rest-feet-run` conflicts with it in two files and is still in its own fix pass; its lane (`session_018u3gVGdFS8Ww6Wh9G3VeQs`) sends you its final head. Merge that once, then `origin/main`, then do `read_to_face`, and run on that head what the common rules ask for.

**Bars.** No verdict and no receipt moves. The slow rests at least as fast as the PR's table says, and `read_to_face`'s share (9 s of 70 on the tour) measured before and after on two bodies.

**Report** as `STOPS KEPT FIXED <head>`: each item, the checks with counts, the reviewer's mutants again, the times, and what is untrue in the PR body.
