# Design fork: the lattice-node rule as signed meshes two of the torus row's eight cells (TESSLANE, fork 12)

Protocol: `433c9b18c0` (`docs/DESIGN-FORK-PROTOCOL.md`).

Row: `work/tesslane/a-thin-torus-less-a-box-folds-past-its-rim-chord.md` (P2). Raised by the implementer lane of the rule Ev signed on `[ev]` PR 8761 (fork 11), in its first measurement report (2026-12-14T20:18Z, branch `tesslane/lattice-node-out` at `cb13b8ce26`).

## Draw (2026-12-14T20:19Z)

`od -An -N2 -tu1 /dev/urandom` → **135, 210**.
- First byte 135 ≥ 86 → two designers.
- Second byte 210, even → Opus is A, Fable is B.

Mapping: **A = Opus 5.5, B = Fable 5.2** (versions as dispatched; confirmed from each session's record below once they run).

## Dispatch (2026-12-14T20:20Z)

Both concurrently, same statement: `analysis/tesslane/fork12-problem/problem.md` on branch `analysis/tesslane/fork12-problem` at `3b36893bfd` (the problem, where to look, and the implementer's first report verbatim; no candidate answers of mine). Checkout: `tesslane/lattice-node-out` at `cb13b8ce26`.

- A: session_01BJC3B4epBwwKNpcdsaEjh5, configured model `claude-opus-5-5` (Opus 5.5).
- B: session_01BJC3B4j3vXTKvUJ84qa6cC, configured model `claude-fable-5-2` (Fable 5.2).

## First reports (recorded before any reconciliation; files `…-first-A.md`, `…-first-A-addendum.md`, `…-first-B.md`)

Addendum 1 (the implementer's answers on what "no change" compared and the r 0.05 numbers) went to both alike at 20:22Z, before either reported.

- **A (20:25Z).** Two questions, not one. Widen the trigger: every fold with a lattice node gives up its lattice nodes, a fold with none keeps the centre cure (the signed reason, "the one corner the lane can give up", covers every such fold; the signed trigger is narrower than its reason and the removal makes folds it then sends to a cure known to cycle). The r 0.05 cells stay pinned typed refusals under a row of their own, a later fork. Confidence: likely. Rejected the framing in part: corrected the statement's relayed claim that no third corner clears the chord at r 0.05 (it proves too much; the row's table has thinner cells meshing). Proposes changing ratified text: yes (the second paragraph of "The lattice keeps clear of the boundary").
- **B (20:29Z).** One question, and the answer is not a wider removal. Every refusing cell has the rim's chord count and the face's column count differing by one (computed for every tabled cell, no exception either way). Lay the lattice's lines across an axis through the chord points of a rim that runs along it ("one division"); keep the signed sentence as it is; asks whether the signed removal still earns its place under that. Confidence: likely (the predicate: sure, computed; that it meshes all eight: likely, not run). Rejected the framing: yes (one cause, at the sizing layer; the same correction to the r 0.05 claim). Proposes changing ratified text: yes (one sentence added to "Rim chords use the face's grid step" or to the clearance bullet).

Agreement on the recommended final state: **no**. Both correct the same premise.

## Round 1 (dispatched 2026-12-14T20:33Z)

Each handed the other's first report whole (A also B's; B also A's addendum), via `analysis/tesslane/fork12-problem/round1-for-{A,B}.md` at `bfa3d07e44`, with the list of measurements the implementer's probe is running (count predicate; columns at the rim's chord points hacked; the wide removal exactly; the columns hack over the suites; third corners; two rims chorded differently).
