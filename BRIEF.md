# Brief: `shell/inset-with-other-faces`

You implement one unit of the SHELL program of evgunter/cad. Read in full first: `CLAUDE.md`, `docs/prompts/implementer-discipline.md`, `docs/prompts/ci-and-merging.md`, and the unit's row, `work/shell/a-wall-face-that-an-inset-uses-up-beside-a-cut-refuses.md`.

**Branch**: `shell/inset-with-other-faces`, off `main`. Push after each meaningful commit. Commits have no Co-Authored-By trailer.

**What is wrong.** PR 11443 lets an offset door take a round wall's straight cuts off, move the wall and lay them again (`crates/topo/src/cuts.rs`, `moved_cells.rs`, `replace_face::move_without`). It asks that the moved wall has the faces the wall had, each once. Where the inset parts a face, joins two or uses one up, the shell refuses, though the inset solid is an ordinary one. The more arcs a rod's outline has, the more often: about half of the review's rods of five and six arcs.

**What done is.** Those bodies shell to the volume of the body less its drawn inset, closed and read back from STEP, with a map that says for every face of the cavity which faces of the operand it is of, and for every operand face which it became, none included. The names that the editor gives follow from the map alone.

**Before you build, report.** Send at most 60 lines: how the map says a face that is gone, parted or joined; what `ShellNaming::inner`, `MovedCells`, the editor's `Inner` names (`crates/editor-core/src/names/README.md`) and every other reader of `inner` then say; what a saved reference to such a face does; and what the alternatives were. The names page is a design page: if what you want changes what it decides, rather than describing a new case by its rules, say so plainly, since that is a question for Ev. Go on with the kernel part meanwhile.

**Seams.** `shell/keyed-shaft` gives the axial door the same take-off and laying at the same time, and will call your code: keep the entry points of `cuts.rs` stable, and tell me before you change one. PR 11528 and PR 10930 change `shell.rs` and the rim's names. Do not touch the rim. Merge main in when I say that they landed.

**Checks.** Probe runs wait for hours, so do not use them: run locally, one build at a time, and let the PR's own gate be the check at the default ε. Rows are held to volumes that no offset made, and to an oracle of the map like `origins_stand` (`crates/topo/src/test_support_origins.rs`). Name the mutants that turn them red.

**Reporting.** Report to the session that created you, with the `send_message` tool of the Claude Code Remote server. Open a draft PR once there is something to read. The review is dual: say nothing in a commit, the PR or a report about what model you are. Text on GitHub names no account, address or session.
