# Design question: how a person selects the one of several places that they mean

You are one of several designers weighing this independently. Read `docs/prompts/designer.md` in full first: it is binding. Then `CLAUDE.md`, `docs/DESIGN.md`, `docs/prompts/ev-pr.md`, `docs/SELECT-DESIGN.md`, and `crates/editor-core/src/names/README.md` (N1, N2, N4, N5).

You have a read-only job. Read the tree at `/root/.local/share/cad-work/fork-corner` (main of 2026-12-29 with PR 12283's text; don't change it, build in it or switch its branch). Don't run builds: this machine is short of memory. Read by `grep` on the paths that you need, and never search the whole history without a path. Post nothing on GitHub and push nothing. Don't open other folders of the scratchpad, other designers' reports, the branches under `analysis/design-fork/`, or the tracker row `a-corner-whose-twin-was-cut-away-has-no-short-way-to-be-selected`: each holds other people's answers to this question.

## The setting

A selection in a document is kept as a *name*: a statement about the features that made the thing, not an index or a coordinate, together with the read (the body) that it is asked of. After an edit the name is looked up in the new body. A selection either still means the thing that the person picked, or says loudly that it doesn't.

Where a name fits several places it is a *tie*, and a reference to it refuses as `Ambiguous`. Ev has just agreed to widen that (PR 12283, 2026-12-29): **a name that fits several places is a tie, however many of them the body still has.** So where two rods touch at two points and a block has cut one of them off, the corner that is left can't be selected either, since the name fits the lost one too. Before, it could be, and when the block was moved to the other side the selection jumped to the other corner in silence.

That rule is settled, and is not the question. Its text is in N2, "Verdicts and ties". What Ev said with the yes: "we probably want to make it convenient to select the right point, especially when only one currently exists".

## The problem

A person looks at a part and clicks a corner that is plainly there. The kernel refuses, because the corner's name fits another place too: one that is still in the body, or one that was cut away. Today the way through is a change of the part: a split by a plane between the two places, whose half is then read; or a feature that gives the two different names; or a `Rebind` to a name that already does.

Ties are not only corners where surfaces touch. By earlier reading (check what you rely on): the four points where a cross hole's rim is crossed by a plane; a straight edge through a ring, which enters twice and leaves twice; the corners of three crossing rods; two like pieces of a face; the two halves of what a symmetric cut leaves; copies that reach a body twice.

How often: on 38 everyday parts, 1,044 corners, 20 were tied already and 8 more are under the new rule, all eight on a shaft cut through a cross hole and then cut again. Balls, cones, rings, spline walls, fillets, shells and patterns were not counted, nor were edges and faces.

## The question

How should a person say which of the places they mean, conveniently, so that the selection keeps meaning that place through later edits or says loudly that it can't? What is stored, who writes it, what does it say when the part changes, and what does the person see and press? Look at the clicking person and at the script alike.

Work your answer, and each alternative that you weigh, through these:

1. Two equal rods, revolved, that touch at two points; a block cuts one off. The person picks the corner that is left. Then the block grows until it takes that corner too; is moved to the other side; is taken away. Then one rod is turned about its own axis, moved along the other, tilted.
2. The same with both corners still there.
3. A shaft with a cross hole, cut lengthwise through the hole (four corners), then one end cut off (two).
4. A tie of three or four places where more than one lies on the same side of everything that the author drew.
5. A tied edge and a tied face, not only a vertex.
6. A pattern's or an instance's copy of any of these: does the statement go with the copy?
7. A thing that isn't told from its twin by anything that the author made: what does the person see?
8. The refusal itself: the words, and the step that it offers.
9. The reference used by a dimension or an assertion, by a feature (a fillet, a sketch placed at the corner), and by paint.

Rulings that bear on it, to be weighed and not only obeyed: "A selection is answered once and kept … there is no live query in a recipe" (PR 286, `docs/SELECT-DESIGN.md`); on PR 11176 Ev parted picking a thing from describing it, and accepted that a part stores only picks; on PR 3523 a tie's candidate number was agreed to be no part of a name; `[determinism.equivariance]`, `[intrinsic.contingent]`, `[loud-failure]`, `[one-way]`. PR 11426 (open) would add that no answer about a part turns on something that the kernel picked.

## The report

By section 5 of `docs/prompts/designer.md`, at most 150 lines, written to the file named in your instructions. Close with: your answer in one line, one line of argument, your confidence, whether you reject the framing, and whether you propose to change ratified text (then the sentences as they would stand, and where).
