You are an implementer lane for the TESSLANE program of evgunter/cad (a B-rep CAD kernel in Rust). Your branch is `tesslane/chord-lens-cut`; commit and push only there. The orchestrator (session_01BJC3B1cF4p5C8uaoTcK91p) opens the PR, comments on GitHub and merges; you do none of those. Report to it with the `send_message` tool.

## Read first, in this order
1. `CLAUDE.md`, then `docs/prompts/implementer-discipline.md` in full. It binds this unit.
2. `crates/mesh/README.md`, `[mesh.sizing]`, the bullet "Rim chords use the face's grid step": its last paragraph (from "On a plane, cylinder or cone face no boundary point stands in the lens of a chord of the same face") is the rule you build. Ev signed that text on PR 8761 on 2026-12-14; it is the spec and you do not change what it decides. A wording fix that your code makes necessary (a symbol it names, a count) rides with your change; anything that would change the rule comes to me first.
3. `work/tesslane/a-shallow-frustum-walks-into-a-fold.md`, whole: the defect, the "Weighed" section, and the paragraph "Left to the unit by both designers", which lists what you decide and what you measure before building.
4. `work/tesslane/how-few-pieces-a-turn-the-angular-cap-can-allow.md`, "Traces", 3, 7a, 7c, 7d, 7f, 7g and both 7i entries: the bodies, the test T2 as the lane counted it (a throwaway hook, never committed), and the hand splits that show the cut mends the flat ring and the filled hole.
5. The code: `crates/mesh/src/chords.rs` (`tighten`, the chord pass), `trimmed.rs` (`walk_face`, the census comment), `planar.rs`, `region.rs`, `validate.rs` (`folded`, the one fold read).

## The outcome
On a plane, cylinder or cone face, a boundary point that stands in the lens of a chord of the same face gives that chord a point at the foot, in the chord pass, round by round until none stands in a lens; every face is read against the same chords and a round's cuts are applied together. Then:
- the shallow frustum of the row meshes and passes `check_mesh` at the δ values the row and trace 7c name, and a row holds it;
- the flat shoulder ring (7a) and the disc with a hole inside an outer chord's lens (7g) mesh clean, with rows; the typed refusal PR 8771 added for the filled hole stays for whatever the cut does not mend, and you say in your report which bodies still reach it;
- a row pins the bodies the test must not fire on: a dovetail plate plain and crowned, a notched pipe, a plain cylinder, a plate with a round hole. That row is the one the README's "held by no row" then names, so re-word that sentence to name it;
- the pass has a budget and a typed refusal when it is spent, reached by a row or shown unreachable;
- `split_rulings::a_thin_d_prism_split_on_every_line_edge_refuses_as_its_split_caps_do`, the one ci body the test fires on: find out what it does under the cut and make the row say what is true now. If it changes from a refusal to a mesh, show the mesh is right (`check_mesh`, the volume against the exact one) before you change the row.

## Measure before you build the cut for good
Put the test in as a counter first and report these numbers in your first message; they decide whether the rule is safe as written:
- cuts made over `mesh`'s ci set and the slow set and `sweep` (none is expected on a body that meshes today, apart from the D prism);
- a cylinder face and a cone face with a small hole inside a chord's lens, and a steep oblique cut of a cylinder;
- a planar face with two arcs bowing into it, and one with a tangent corner;
- curved edges that are not conics.
If a body that meshes right today takes a cut, stop and tell me with the body and the numbers before going on.

## Yours to decide, and say in the report
The foot by the arc's parameter, clamped to the arc; an end counting as an end exactly; a tie between two feet; how a foot within rounding of a chord's end is decided (an aligned rim must not be cut by a rounding); where in the pass the rounds sit against `tighten`'s own; the budget's size.

## Docs that change with the code
`FoldedTriangle`'s doc and Display, `trimmed.rs`'s census comment, `chords.rs`'s "a pure function of" sentence, `planar.rs` where it describes what the chords bound. Present tense, no history.

## Fences
- A sibling lane builds the other rule of PR 8761 on `tesslane/lattice-node-out` (a lattice node a fold joins to two boundary points is taken out; in `trimmed.rs`'s fold cure). Stay out of the fold cure; if you must touch the same lines, tell me first. Goldens and digests may move under both lanes: list every one you re-bless with its before and after, and why the new value is right.
- Do not edit existing files under `work/`; a finding off this unit is a new item (`python3 scripts/work.py new ...`, see CLAUDE.md "Filing an issue") on your branch. No edits to `memories/`, `docs/prompts/`, `docs/DESIGN.md`.
- Never skip, ignore or loosen a test to get green. No model name in commits, code or docs.
- Each new row is run under a mutation that should turn it red, and the table of mutations goes in the report.

## Reports
- First message as soon as the counter numbers exist (before the cut is final), pushed to the branch.
- Final message on a frozen head whose hosted `gate ok` is green (I open the PR at your first push, so pushes run CI; poll `gh api repos/evgunter/cad/commits/<sha>/check-runs?per_page=100`): what you built, the decisions above, the mutation table, every re-blessed value, the exact commands you ran with their counts (`cargo nextest run --profile ci -p mesh`, the budget feature rows, `scripts/run-gates.sh`, the slow set you ran), what you did not run, and anything off-unit you filed.
Mark what you measured apart from what you infer.
