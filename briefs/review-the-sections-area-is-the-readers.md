# Review: the split's section and the sweep's contact cap ask the one reader which way a loop turns

Common brief: `briefs/reviewer-common.md`. Verification follows `docs/prompts/ci-and-merging.md`: run what can tell you something. The frozen head and the PR are in your prompt. Row: `work/scalar/a-mean-width-or-thickness-is-not-a-distance-margin.md`, unit 3, first half. Implementer's brief: `briefs/the-sections-area-is-the-readers.md`. Text: `docs/DESIGN.md` `[topology.operators]`, "Which way a loop turns"; the reader is `crates/topo/src/loop_winding/turn.rs` (PR 10435, on main, already reviewed: not in question here).

**In one line.** Two sites divided an area by a perimeter and held the mean width against ε. The split's join (`certify_section_area`) now asks topology alone whether a completed section bounds a region (`bounds_a_region`), and leaves the turn to the finish and the section query, which ask the reader. The sweep's contact cap (`which_is_the_ring`) asks the reader through a new method of `Construct`.

## Claims to falsify

1. **Nothing leaned on the refusals that are gone.** A section 1.5 to 10ε in mean width now goes on past the join. Walk what runs on it before its turn is read: the spurs' stripping, the frame (`section_loops::chord_frame`), nesting (`outlines_disjoint`), the finish's promotion of the null face, the section query. Which of them decides, divides or normalises by something that the old check kept away from zero? Build such bodies and follow them **to the verdict**, with the at-rest gate and the volume: strips and lenses, straight and curved, one end wide and one thin, two sections in one cut of which one is thin, a section with a thin hole in it. A panic, a defect refusal, or a body that passes and is wrong is a MAJOR.
2. **Every section's turn is read before anything rests on it**, on both ways out. Look for a third user of a completed section.
3. **No refusal got worse.** Where main refused at the join as degenerate or in the band, what does a person now read, from the split, the section query, a Boolean, a document and Python? Is the class right (undecided, degenerate, limit), does it name edges that the person has, and does the recourse help?
4. **A failed split leaves the operand as it was**, now that the refusal comes later.
5. **The spiric and spline refusal holds for the reasons that it now states**, and those reasons are true.
6. **The contact cap**: the two faces are told apart in either order, about a plane of either sense, with arcs; a loop that encloses nothing is rightly a defect. Does any cap that was told apart on main now refuse?
7. **The new door is as narrow as it can be**: `Construct::planar_loop_winding` and the types that travel with it. And the new bound `T: AtRestPolicy` on the blend: does any scalar lose a blend that it had (a dual, a symbolic one)?
8. **The rows pin it.** Mutants: `bounds_a_region` answering always yes; the finish not asking the turn; the cap's normal turned; the cap taking the first face; the reader's refusal told as a defect.
9. **The counts in the body** (sections and caps before and after, over the suites) come from an instrument that counts what they say.

The rest is yours: the style lane, and whatever the diff shows you that this list does not.
