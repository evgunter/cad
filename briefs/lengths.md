# A length is the min or max of an offset or a distance

Read `briefs/lane-rules-2027-01.md` on `lever/briefs` first.

**The rule** is ERROR-DESIGN E3 on main, which Ev approved on PR 11282
(read its body and its comments). **The work** is
`work/lever/a-measure-is-read-where-its-faces-carriers-are-stored.md`.
It goes to **main**, and not to the integration branch.

It is larger than one PR: the document's words, the kernel's readings, the
findings that mint a measure, the viewer's tools and Python all change. So
**plan first, and report before you build anything large.**

1. **The contact rows.** Go through every kind of contact that the kernel
   records, and show which form says it, and by which end. No designer
   did this, and the item asks for it first. A row that no form says is a
   design finding: give the orchestrator the pose and what you would do.
2. **The cut.** Which PRs, in what order, each leaving main coherent: no PR
   in which two vocabularies for one length both work and mean different
   things. Say for each what is hard to change later, since those get two
   reviews.
3. **What exists.** `lever/measure-arm` (PR 11261, draft) has the formulas
   over a ball, which its review refuted (`reviews/PR-11261.md` on
   `lever/briefs`). Say what of it you keep. It is far behind main, so
   starting afresh is likely cheaper: then the old PR is closed by the
   orchestrator.
   Main also gained a diameter measure since (`newverbs/diameter-measure`).
   REFS builds the least and greatest offset of a face, an edge or a
   vertex from a plane, on `reads/offset-selector` (PR 11359). One
   read serves both, so find out what it has and whether you can take it.
4. The items in `work/tally/`, `work/clear/` and `work/atrest/` that this
   row names, or that answer the same question: which close with which PR.

Steps 1 to 4 come to the orchestrator as one report of at most 150
lines, committed to your branch under `analysis/lengths/` so that the next
lane has it. Then go on with the first PR, unless step 1 found a design
question that it stands on.

**Your branches:** `lever/lengths` (the plan, then the first PR), and
`lever/lengths-<n>` for those after it. Push to no other.
