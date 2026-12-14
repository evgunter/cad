You are a designer lane for the TESSLANE program of evgunter/cad (a B-rep CAD kernel in Rust). Read `CLAUDE.md`, then `docs/prompts/designer.md` IN FULL before anything else: it binds this work. You design; you change no file, push nothing and comment nowhere. Report to the orchestrator (session_01BJC3B1cF4p5C8uaoTcK91p) with the `send_message` tool. Another designer is weighing the same statement; you will not see its report until both are in.

Your checkout is the implementer's branch `tesslane/lattice-node-out` (it holds the README text Ev signed and the rule as the lane has built it so far; the lane is still working, so `git fetch` and read `origin/tesslane/lattice-node-out` if you want its latest).

## The problem

On 2026-12-14 Ev signed two additions to `crates/mesh/README.md`, `[mesh.sizing]` (`[ev]` PR 8761, design fork 11, `docs/DESIGN-FORK-LOG.md` row 8761). One of them, in the bullet "The lattice keeps clear of the boundary", is the cure for the tracker row `work/tesslane/a-thin-torus-less-a-box-folds-past-its-rim-chord.md`: a lattice node that a fold joins to two boundary points is taken out for good and the face triangulated again.

The implementer built that sentence and measured it before going further. **As signed it meshes two of the eight cells the row lists as refusing.** Its report is below, whole. In short, by its measurement:
- r 0.1 at c 0.8 and 0.85 mesh (and c 0.95, which the row had not traced);
- r 0.1 at c 0.54, 0.55, 0.56, 0.58 still refuse: after the first removal the remaining folds are one rim point and two lattice nodes, the signed sentence does not name them, they take the centre cure, and the cure's points walk onto the rim as before;
- r 0.05 at c 0.85 and 0.58 still refuse, and the lane computes that no removal of lattice nodes can mesh them: the rim chord's middle lies nearer the axis than any point of the face;
- nothing that meshes today changes under the signed rule, on `mesh`'s ci set or on the pole map.

So the signed sentence is sound as far as it goes and does not cure the row. **What needs deciding: what should hold for the faces that still refuse, and what, if anything, should the README say differently.** There appear to be two different things in the residue (the c 0.54 to 0.58 cells and the r 0.05 cells); whether they are one question or two, and whether either is a question at all, is yours to say.

The lane's report includes a wider spelling it tried while measuring. That is data about what the code does under it, not a proposal you are asked to grade: the options are yours to find.

## Where to look
- `crates/mesh/README.md`, `[mesh.sizing]`: the bullets "Rim chords use the face's grid step" and "The lattice keeps clear of the boundary" (both carry Ev's signed additions), and the angular cap (`sizing::PIECES_PER_TURN`).
- `work/tesslane/a-thin-torus-less-a-box-folds-past-its-rim-chord.md`: the body, the cells, the geometry of the fold ("Why"), and the "Weighed" section, which says how fork 11 reached the signed sentence and why it names only lattice nodes.
- `work/tesslane/how-few-pieces-a-turn-the-angular-cap-can-allow.md`, "Traces" 6, 7b, 7e, both 7h entries, and both 7i entries (7i counts fork 11's other rule, the chord's cut, on torus faces: it fires on right meshes there, which is why that rule names plane, cylinder and cone only).
- `docs/DESIGN-FORK-LOG.md`, row 8761, and PR 8761's body, for what the two designers of fork 11 agreed and what they left open.
- The code: `crates/mesh/src/trimmed.rs` (`TrimmedFace::attempt`, `emit`, the fold rounds), `chords.rs` (`tighten`), `sizing.rs`, `correction.rs`, `validate.rs` (`folded`).
- A sibling lane is building fork 11's other rule (the chord's cut) on `tesslane/chord-lens-cut`; it is not in your checkout and has reported nothing yet.

If a measurement would settle something, say exactly what to run and on which cells: the implementer's probe is alive and I can have it run. Do not build or run long jobs yourself beyond what you need to check a claim.

## Your report
By `send_message`, in the form `docs/prompts/designer.md` asks for, with its `## For Ev` and `## For the orchestrator` sections. Mark what you read, what you computed and what you assume. Do not name the model you run on anywhere in the report.

## The implementer's report (2026-12-14T20:18Z, branch head `cb13b8ce26`), verbatim

