# Design question — how does editor-core name a coincidence row keyed in a Boolean result's own cells?

Read `docs/prompts/designer.md` IN FULL first; it binds you. Then:
- `CLAUDE.md`; `docs/DESIGN.md` (`[topology.records]`, `[coincidence]`, D1, and whatever governs editor-core naming);
- `crates/topo/README.md` (contact records, tier 3′) and `crates/editor-core/README.md` (naming, if it has a page; DESIGN.md's companion table lists the pages);
- the row `work/heldrecords/editor-core-cannot-name-a-partings-result-cell-row.md` on `origin/main`. Its "Options" were written by the lane that hit the panic. They are evidence of what it saw, not the candidate set. The answer may be neither, or may sit at another layer.
- the parked row it blocks, `work/heldrecords/plane-lines-cite-the-partings-own-row.md`, and the closed `the-booleans-slit-and-pinch-lanes-write-no-edge-edge-record.md` with its dated sections (PR 8628).

**The situation.**
- The Boolean's parting (`crates/topo/src/boolean/slit.rs` `edge_on_face`) mints a decision row of the edge it parts (`DecisionSite::ArcOnFace`, `LineOnCurvedFace`). That edge exists only in the result, so the row is keyed in `RowCell::Result` cells.
- editor-core names every row a node's value carries (`crates/editor-core/src/coincide.rs` `name_rows`, via `eval/wire.rs` `recording` and the union fold) into `NamedCell`. It has no result variant, and it reaches an `unreachable!` whose text asserts that only the at-rest census produces result cells.
- That assertion has been false since PR 7481 (`ArcOnFace`). No suite reaches the panic on main.
- PR 8628 kept plane lines citing their deciding records (`line_backing`: `Unbacked`/`Structure`) to avoid it. HELDRECORDS step 3 (removing the census's shared-bounds exemption) needs an answer for `Structure` by then.

**What needs deciding.** What a coincidence row that a node's value carries may be keyed in, and how editor-core names it to the user. That includes:
- whether a door may mint a row keyed in its own result's cells at all;
- where the panic's premise ("only the census produces a result cell") should have been enforced, or whether it was the wrong premise.

Say what each final state means for the rows the user sees and for `NamedCell`'s readers. Say whether it changes ratified text (and so needs Ev).

Check claims against the tree at `origin/main`. Measure where you can; a minimal editor-core repro of the panic on main would be valuable, so say if you found one, and how. Work in a scratch clone of your own (not `/tmp` scratchpads shared with others); push nothing. Report ≤150 lines, with `## For Ev` and `## For the orchestrator` as `designer.md` says, by `mcp__claude-code-remote__send_message` to `session_01BJC3B4hMz7j6aCEF4MEnj2`, then stop. No model names; no email or personal identifier anywhere.
