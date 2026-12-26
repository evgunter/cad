---
id: a-claim-about-a-part-stays-with-the-body-from-before-a-feature
kind: issue
title: A claim about a part goes on reading the body from before a feature that is added to it
status: open
opened: 2026-12-26
priority: P1
cost: M
design: true
---


A person claims something of a whole body (`solids(x) = 1`, a clearance,
or the release and the least draft of PR 11373) and then adds a feature to
that body. The feature makes a new body, the product shows the new one, and
the claim goes on reading the old one (`crates/viewer/README.md`, "Where a
new body lands"): it can hold for ever after of a body that nobody sees. So
a slot cut into the side of a part that was claimed to leave its mould is
not heard of.

Read off the page and not run. The first step is a test that shows it.

The page already has the like for copies: a feature on the body itself
"offers to point each source that copies the old one at it", and the offer
stands as long as it is true. One answer is the same offer for a claim.
It should not move in silence, since a `solids(x) = n` may be there to
quiet a finding at `x`. Python has the same gap for an edit to a loaded
document, and none where the script is run again.

Found while PR 11373's fork was weighed. (NEWVERBS orchestrator)
