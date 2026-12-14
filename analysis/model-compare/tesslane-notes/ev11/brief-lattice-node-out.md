You are an implementer lane for the TESSLANE program of evgunter/cad (a B-rep CAD kernel in Rust). Your branch is `tesslane/lattice-node-out`; commit and push only there. The orchestrator (session_01BJC3B1cF4p5C8uaoTcK91p) opens the PR, comments on GitHub and merges; you do none of those. Report to it with the `send_message` tool.

## Read first, in this order
1. `CLAUDE.md`, then `docs/prompts/implementer-discipline.md` in full. It binds this unit.
2. `crates/mesh/README.md`, `[mesh.sizing]`, the bullet "The lattice keeps clear of the boundary", whole: its sentences on a lattice node that a fold joins to two boundary points are the rule you build. Ev signed that text on PR 8761 on 2026-12-14; it is the spec and you do not change what it decides. A wording fix your code makes necessary (a symbol it names, a count) rides with your change; anything that would change the rule comes to me first.
3. `work/tesslane/a-thin-torus-less-a-box-folds-past-its-rim-chord.md`, whole: the body, the refusing cells, why it folds, the "Weighed" section and its "Left to the unit by both designers" paragraph.
4. `work/tesslane/how-few-pieces-a-turn-the-angular-cap-can-allow.md`, "Traces", 6, 7b, 7e and both 7h entries: the hack that dropped folded lattice nodes (never committed), the 12 faces that take fold rounds today, the 72-cell pole map, and why only a lattice node is taken out (a point the fold cure or the δ correction added comes back, and the two cycle: 21 of 48 pole cells regress).
5. The code: `crates/mesh/src/trimmed.rs` (`TrimmedFace::attempt`, `emit`, `folded`, `mid_cure`, `MAX_FOLD_ROUNDS`), `correction.rs`, `validate.rs` (`folded`, the one fold read).

## The outcome
In the chart lane's fold cure, a lattice node that a fold joins to two boundary points is taken out for good and the face triangulated again; no point is added for that fold. Every other fold keeps the centre cure and its refusal, a fold of boundary points alone included. Then:
- the torus of the row meshes and passes `check_mesh` at every cell the row lists as refusing (r 0.1 at c 0.55, 0.8, 0.85 and 0.54, 0.56, 0.58; r 0.05 at 0.85 and 0.58), and rows hold a representative few (say which and why those);
- the cells the row lists as meshing still mesh, and you report the fold rounds before and after;
- the removal has its own budget, and a typed refusal when it is spent, reached by a row or shown unreachable;
- the mesh with a node taken out still meets δ: show how the certificate covers the cell the node left (the correction pass, or the cell bound), by code and by a row.

## Measure before you build it for good
Report these in your first message; they decide whether the rule is safe as written:
- the removal on the 12 faces that take fold rounds today (7h names them) and on the 72-cell pole map: which mesh, which regress, rounds before and after;
- corrections left refused because the point they want is a barred node; and whether a correction should try its other free side once a point is barred (yours to decide; say what you chose and the count behind it);
- `mesh`'s ci set: any face whose mesh changes that did not fold before.
If a face that meshes right today regresses, stop and tell me with the body and the numbers before going on.

## Not yours
Row c = 0.95 on face 1v7 and c = 0.9 (the row says "not traced" / a panic in a scratch `unwrap`): read what they do once the rule is in and report it; do not chase them in this unit. Whether `a-thin-torus-less-a-corner-brick-refuses-folded-at-a-coarse-delta` is this class: run its body and report, no more.

## Docs that change with the code
`FoldedTriangle`'s doc and Display where they describe the cure, `trimmed.rs`'s module comment on the fold rounds, the budget's doc. Present tense, no history.

## Fences
- A sibling lane builds the other rule of PR 8761 on `tesslane/chord-lens-cut` (a chord takes a point at the foot of a boundary point in its lens; in `chords.rs`'s chord pass, on plane, cylinder and cone faces). Stay out of the chord pass; if you must touch the same lines, tell me first. Goldens and digests may move under both lanes: list every one you re-bless with its before and after, and why the new value is right.
- Do not edit existing files under `work/`; a finding off this unit is a new item (`python3 scripts/work.py new ...`, see CLAUDE.md "Filing an issue") on your branch. No edits to `memories/`, `docs/prompts/`, `docs/DESIGN.md`.
- Never skip, ignore or loosen a test to get green. No model name in commits, code or docs.
- Each new row is run under a mutation that should turn it red, and the table of mutations goes in the report.

## Reports
- First message as soon as the measurements exist (before the rule is final), pushed to the branch.
- Final message on a frozen head whose hosted `gate ok` is green (I open the PR at your first push, so pushes run CI; poll `gh api repos/evgunter/cad/commits/<sha>/check-runs?per_page=100`): what you built, your decisions, the mutation table, every re-blessed value, the exact commands you ran with their counts (`cargo nextest run --profile ci -p mesh`, the budget feature rows, `scripts/run-gates.sh`, the slow set you ran), what you did not run, and anything off-unit you filed.
Mark what you measured apart from what you infer.
