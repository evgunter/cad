# Design question — whose rows does a record a join's census mints cite?

Read `docs/prompts/designer.md` IN FULL first; it binds you. Then `CLAUDE.md`, `docs/DESIGN.md` D1, `crates/topo/README.md` tier 3 / 3′ and `[topology.records]`.

The issue: `work/heldrecords/is-a-row-a-joins-census-mints-among-the-values-coincidences.md` on main, read in full; it states what happens today, the readers that index by `Decided(k)`, and that a citation naming nothing is constructible (`Cites::decided(0)`). Read the code it names on `origin/main`: `Backing`, `Cites`, `Built::recording`, `finish_assembled`, `census::record_at_rest`, `Assembled::numbering_from`, `Censused::rows`, `crates/editor-core/src/eval/wire/distribute.rs`, the union fold in `eval/wire.rs`, the value's `coincidences` and its readers (listing, Python surface).

What needs deciding: what a record's citation is and who holds what it names, for records a join's census mints (and, if the answer generalises, for every record), so that no citation names nothing, and what a value's `coincidences` is. The issue lays out two answers; treat them as data, not as the option set.

Work in a scratch clone of your own; do not push code. Report ≤150 lines, `## For Ev` and `## For the orchestrator` as `designer.md` says, by `mcp__claude-code-remote__send_message` to `session_01BJC3B4hMz7j6aCEF4MEnj2`, then stop. No model names; no email or personal identifier anywhere.
