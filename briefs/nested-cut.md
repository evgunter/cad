# Lane `heldrecords/nested-cut` — P1, a cut over a nested ⊔ piece reads the piece's records, not its census

Row: `work/heldrecords/a-cut-of-a-nested-assemble-piece-reads-its-own-records-not-its-census.md` (P1, M), read in full. It predates PR 7124 (merged 2026-11-30), which moved records onto the finished body (`Built`, `CompletedAssembled`, `AtRestPolicy::finish`): **first re-read the row against main** — `distribute::Operand::units` and `Carry::kept` may have changed shape or the defect may be gone. If gone, write the row it asks for as a pin, say so, and close.

Branch `heldrecords/nested-cut` off `origin/main`; PR base `main`.

Owed: the row `((bolt ⊔ plate) ⊔ c) − t` decides the seat as `(bolt ⊔ plate) − t` does, `t` clear of the seat; both member orders of the outer `⊔`; also the meet (∩) twin. State the cost of any nested census the fix makes a cut run (timed on the row, and whether any fast-set test crosses 0.25 s). Prefer the shape where a piece's census-kept records are what the piece holds (one home), over a reader that re-runs a census per cut, if the code allows: that is the final-state question, say which you built and why.

Review tier: single FULL review (Opus this sitting).

Standing rules: `briefs/common.md` on this branch.
