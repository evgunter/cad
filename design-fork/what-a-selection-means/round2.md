# Round 2

Both first reports are beside this file: `A-round1.md` and `B-round1.md`.
Each of you now reads the other's. You may also read what the first round
asked you to leave: PR 10510 (its body and all its comments, by
`gh api repos/evgunter/cad/pulls/10510` and `.../issues/10510/comments`),
its diff on `origin/perf/an-operation-costs-what-it-changes`, and the
experiments on `origin/perf/probe-insertion`
(`crates/editor-core/tests/perf_probe_insertion.rs`; the last three commits
tried twelve pairs of operations in both orders, and a union in the run).

You agree on the diagnosis and on the direction: a name says what made a
thing and not the route by which it came, at every operation, unions
included. The proposal on PR 10510 is narrower: it takes the wrapper off
the operations that continue one body, and leaves it where bodies are
gathered. Neither first report knew of it.

Say first whether you hold your recommendation, move to the other's, or
take a third, and what moved you. Then these, where the reports differ, or
where neither has shown that the answer works. Read the code that a point
depends on, and say what you found; a claim about an emitter needs the
emitter read. If a small experiment would settle a point, say which, or run
it.

1. **Telling bodies apart where they are gathered, without the read.** Work
   through, name by name: a union of two placements of one body; a body
   minus a turned copy of itself; a union of two *different* bodies that
   both come from one plate (`cut(plate, a)` and `cut(plate, b)`, united or
   intersected in place), where one plate face arrives twice, in different
   pieces; the same tool used in two cuts; two instances of one part; a
   part's names beside this document's own where their ids collide
   (`Doc::spelled_at`); a member of a family less a member. In each: which
   names are equal, is that one thing or two, and who says so?
2. **The copy mark.** What exactly carries it: the placement's variable, its
   node, an id? What does re-pointing or inserting something before or after
   the placement do to it? What happens to a selection when a copy is made
   of an already cut body, against a cut of a copy?
3. **Several cells from one selection.** Both of you lean to yes. Argue the
   other side as well as you can, with Ev's words: a pick must not "land on
   something that the author did not mean", and "a pretty strong stance
   against automatically mutating things like this". Name the reader for
   which it goes most wrong. Is it part of this decision, or a separate one
   that can come later?
4. **Grown.** A selected face that merges with a flush neighbour refuses in
   both reports. Is that right for a boss set flush on a painted or shelled
   face, or a fillet's edge that runs on? A keeps carrier readers alive.
5. **Pieces.** A tells pieces apart by the sides of dividers, accumulated
   over the body; B keeps today's qualifiers, it seems. Which is needed for
   the direction, and which is a change of its own?
6. **Meets.** "F meets G" without the operation that made it meet: what
   breaks (two curves of one pair, a seam that a later operation re-makes, a
   tie), and is it needed now?
7. **What reads the operand off the name.** A says that `coincide.rs` and
   `checks/at_rest.rs` peel `From` to learn which operand a cell came
   through. List every reader that needs it, and what each asks instead.
8. **The order of building it.** Is the proposal of PR 10510 a step on the
   way, whose work stays, or a detour? If the end state is yours, what is
   the smallest first unit that is right by itself, and what follows it?
   What would be thrown away?
9. **What is asked of Ev.** The decisions, as few as possible, each
   answerable in a word, with the rule behind it.

Still: read only, no pushes and no comments. Do not open `draw.md`. Do not
name a model. At most 150 lines.
