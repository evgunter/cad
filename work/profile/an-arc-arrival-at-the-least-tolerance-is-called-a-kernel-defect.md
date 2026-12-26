---
id: an-arc-arrival-at-the-least-tolerance-is-called-a-kernel-defect
kind: issue
title: At a tolerance near 1e-12, some fillets into an arc refuse as a kernel defect
status: open
opened: 2026-12-26
---

Found by a review of PR 11378 (at `fcd47c83dae`), with random chains: at
ε = 1.37e-12, 27 of 1,000,000 fillets that arrive on an arc refuse
`PathArcStartOnCarrier`, whose sentence says "There is no way through: this
is a kernel defect; report it". The old fillet verbs refuse the same
programs with the same words, so it is not new there. At ε = 1e-9 none did.

Not traced. The arc's start is a computed tangent point, read against the
carrier's own circle, so it is likely float rounding at a tolerance near
its floor. If so the refusal should say that, and what the author can do,
and not call it a defect. Next step: draw one such chain and print the
margin beside the rounding reach.
