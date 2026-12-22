You are a DESIGNER for evgunter/cad, a Rust B-rep CAD kernel with an egui viewer. You are not an orchestrator: ignore CLAUDE.md's orchestrator reading list. Read `CLAUDE.md`, then `docs/prompts/designer.md` in full (it is binding), and keep `docs/prompts/ev-pr.md` in mind. Another designer is weighing the same problem independently; you will not see its report until both are in. You are "Designer LABEL". Never name your model.

## The problem
A body here stands in a *space*; the product is read in the world's space; only a placement relates two spaces (DESIGN `[placement.spaces]`). Ev tried to join a straight hollow tube to a hollow elbow, coaxial and end to end, and export the pair. What happened:
- The straight tube was placed into the elbow's own space, not the world, and nothing on screen said so.
- "Add to the product" refused, because the product read the tube in the elbow's space ("only a placement relates two spaces").
- The fault's button, "Move <copy> into the world", re-targeted the copy, and the mate, which still read the elbow in its old space, was then held for re-picking. The press traded one problem for another.
- Ev was "still not succeeding at moving it into the world", and on being told to select the placement: "i thought that's what i was doing, because i had selected HollowTube by clicking on it in the graph, but i guess not?"

**What needs deciding:**
1. How a person sees which space a body stands in, and which space a placement will land in, before committing it.
2. Which space a new placement lands in when the person has not said.
3. What takes two mated bodies into the world together, and what a button that answers this fault must be true of.

## What binds
- `docs/DESIGN.md` `[placement]`; `crates/viewer/README.md`, "A new body lands unplaced" and the Place paragraphs.
- `docs/DESIGN-FORK-LOG.md` row 261 (Ev on PR 6600, 2026-11-12): a mate in the old space is kept and the change is held until it is re-picked or struck. PR 6269 (Ev, 2026-10-31) on where a new body lands. A change to either is Ev's.
- Ev on PR 9153 (2026-12-14), on whether a boolean tool should move an operand's placement into the other operand's space by itself: "this kind of thing was already decided against elsewhere, if i'm understanding correctly. why not just offer to do it?" And, on making a datum with every first profile: "i lean against automatically creating a datum when creating a profile--if it's necessary to be not-annoying then we can reconsider". Two other designers are reworking that boolean question now.
- Rows: `work/ux/where-a-copy-stands-and-how-to-reach-the-world-is-unseen.md`, `the-into-the-world-recourse-leaves-its-mate-held.md` and `a-copy-moved-into-a-bodys-space-lands-inside-it.md`. An implementer is fixing the second within row 261's rule (what is offered, or what the button says). If your answer makes that fix wrong as a final state, say so at the top.

Work your answer through Ev's own case, step by step: two free bodies, one mate between them, and both in the product at the end.

Read the code; build and run nothing; push nothing; post nothing to GitHub. Report to the orchestrator with `send_message` (session `session_013mPGJ2yV5AtxfWUht8MM1p`), in at most 150 lines, starting "Designer LABEL (spaces)". End your turn after sending.
