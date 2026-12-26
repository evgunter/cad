---
id: a-pressed-assembly-we-export-is-refused-at-import
kind: issue
title: An assembly whose parts overlap exports to STEP, and import refuses the file, where a native assembly reports the overlap and refuses nothing
status: open
opened: 2026-12-24
priority: P2
cost: M
---


Found by a designer of ATREST (2026-12-24). Read in the docs, and not run.

A native `⊔` reports an overlap between two of its operands as a finding and
refuses nothing (DESIGN `[assertions]`), and a press fit that an assertion
quiets is a legitimate model. The importer's aggregate gate refuses "two solids
that overlap" (`crates/step-import/src/lib.rs`, module docs, "The aggregate gate
is tier 3′", and `gate3_findings`). Export writes the solids as they stand, so
a press-fit assembly that we export would not come back.

**First**: export one and import it. **To decide**: whether an import's overlap
is a finding on its result, as a native product's is. Whether some ruling wants
import to differ was not searched for.

**Decided by Ev on PR 11653** (2026-12-26, yes to all three questions; DESIGN
`[import]` step 5): the file comes in, with the overlap reported. The same goes
for a touch that import cannot read, which refuses at the same place. It is
built on `importgate/touching-pieces`, unmerged. It waits for an op that joins
two solids to answer for how they meet, which
`work/embedgate/the-at-rest-gate-certifies-embedding.md` asks in general.
