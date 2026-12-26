---
id: a-pressed-assembly-we-export-is-refused-at-import
kind: issue
title: An assembly whose parts overlap exports to STEP, and import refuses the file, where a native assembly reports the overlap and refuses nothing
status: open
opened: 2026-12-24
priority: P2
cost: M
design: true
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

**Asked of Ev on PR 11653** (2026-12-26), with the touches that import cannot
read, which refuse at the same place. What the answer waits on in the kernel is
`work/embedgate/the-at-rest-gate-certifies-embedding.md`: an op that joins two
solids has to answer for how they meet.
