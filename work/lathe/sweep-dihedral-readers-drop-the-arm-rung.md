---
id: sweep-dihedral-readers-drop-the-arm-rung
kind: issue
title: An extrude or revolve sliver words an unreadable arm as an unreadable wedge, and offers a smaller tolerance where that cannot help
status: open
opened: 2026-09-29
priority: P2
cost: E
---

An extrude or a revolve that cannot tell whether two walls meet at a corner
refuses `SliverJoin` or `SliverRim`, and the refusal now carries which
reading escalated (`geom_brep::WedgeEscalation`). `sweep::swept::sliver_text`
words nearly every rung by its own question. Two gaps are left:

- **The arm still reads as the wedge.** `WedgeRung::Arm | WedgeRung::Wedge`
  share one sentence, "is neither a definite corner nor definitely
  smooth". An arm (a length, undecided or collapsed) is a different fact:
  the edge or its faces are too short there for an angle to be read.
- **The tolerance offer is false at one of two sites** (review of PR 4450).
  At the witness classification a smaller tolerance can settle the edge
  either way and build. At the must-carry stations, after a witness that
  read smooth, a smaller tolerance reads the wedge transverse and the edge
  refuses `SmoothJoinRefuted`. The type-level fix is a decision per site,
  as `sweep::blend` has (`BlendDecision::ContactArm`, `ContactWedge`,
  `ContactSecondOrder`).

Found by ENCL's sweep (PR 3431).

**2026-12-24 (tracker clean-up):** Trimmed to what remains; E, from M, now that the rung reaches the text.
