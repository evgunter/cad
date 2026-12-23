---
id: a-leaf-whose-blocking-margin-needs-more-halvings-than-the-leaf-budget-is-refused-without-bisecting
kind: issue
title: A leaf whose blocking margin's first-order form centres in the band and needs more halvings than the leaf budget has leaves could be refused without bisecting
status: open
priority: P2
cost: M
opened: 2026-12-19
design: true
---


A drive policy one reviewer of the read door (PR 8459) proposed, filed
on the orchestrator's A3 ruling for the designers and then Ev.

**What it answers.** With the read door open, a leaf the door carries
far and that will not certify costs the build the door lets go on. R2's
filleted bracket at `1e-3` at a zero term budget
(`editor-core`'s `read_door_cost_interval::read_door_zero_budget_bracket`)
is refused at the leaf budget in all 512 leaves with the door open or
shut. At CI's profile the reviewers measured 0.34–0.36 s shut against
17.6–20.1 s open, about 50×. A refused door-carried leaf costs about
34 ms, against 290–420 ms for a certified leaf on the brief's four
drives. A cap on door decisions was ruled out (it would refuse leaves
that certify: certified leaves in the slow set need 80, 88 and 160).
The door stays open at a zero budget.

**The policy.** Where the margin that blocks a leaf has a first-order
form (`sym::read`'s `Affine`) whose centre lies inside the band, and
whose radius needs more halvings to clear the band than the leaf budget
has leaves left, refuse the leaf without bisecting it. On the
zero-budget bracket this is one refusal in place of 512.

**Open for the designers**: whether a refusal on such a forecast is
sound as a verdict (it names a margin no member decides within the
budget, not a defect), how the halvings are counted per axis, and what
the refusal's reason names. (BOXFINISH read-door lane)

- 2026-12-20 — moved from BOXFINISH to READREACH by the track split (BOXFINISH log, 2026-12-20).
