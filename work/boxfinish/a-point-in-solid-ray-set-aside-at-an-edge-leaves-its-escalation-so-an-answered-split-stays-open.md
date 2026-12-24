---
id: a-point-in-solid-ray-set-aside-at-an-edge-leaves-its-escalation-so-an-answered-split-stays-open
kind: issue
title: A point-in-solid ray set aside at SolidPointRead::Edge leaves its escalation on the leaf's log, so a split that answers over the box is left open, on some storages of one body and not on others
status: open
opened: 2026-12-24
priority: P1
cost: M
---

Found comparing splits of plates with star-shaped holes over a box, main
32621a4ac against the branch that retires the split's join order
(`boxfinish/a-second-cuts-ties-are-ties`), at eps 1e-9, judged by the drive's
rule. The generator is not committed; a pose is below.

**What happens.** The split succeeds over the box, but
`SolidPointRead::Edge` (`crates/topo/src/solid_contain.rs`) is on the log
undecided, so the leaf is refused (seen on the pose below; the other draws
were read by the leaf's verdict alone). A later ray answered the same question. By
ERROR-DESIGN E6 an abandoned attempt leaves no escalation.

**It follows storage.** Of 1,600 plates drawn on both trees, 40 are open
here on both, 5 certify on main and are open on the branch, and 4 the other
way. The bodies are the same
and the faces are stored in another order. That the rays' aims follow that
order is inferred from this, not traced.

**Not traced:** which reader of the split asks, and why the reader door
(`work/attempts`) does not take the ray's escalation with it.

**Pose, open on main** (coordinates rounded to four places from the one
measured, and not measured again as rounded). The plate of thickness 1 with
outline (-6, -4), (6, -4), (6, 2.2026), (1.202, 2.4), (-1.631, 7), (-6, 7) and
the holes

- (-3.7557, 0.5681), (-2.5137, 0.8258), (-3.6933, -0.0484), (-3.0584, -1.4162),
  (-4.0587, -0.6154), (-4.9473, -0.6159), (-4.3808, 0.1276), (-4.8461, 1.6016);
- (-0.2291, -0.8413), (-0.4229, 0.3459), (0.1527, -0.4066), (1.13, 0.1458),
  (0.545, -0.8923), (1.3365, -1.3706), (0.2655, -1.3062), (0.5385, -2.8427),
  (-0.1699, -1.7798), (-0.9739, -2.093), (-0.5382, -1.2189), (-1.4712, -0.711),

the corner (-0.5382, -1.2189) sliding +-2e-5 along x, cut at
(-0.8984, -0.1615, 0.5) by the normal (2, 1, 0.7914).

**Done** when a ray that is set aside beside an answer leaves the leaf's log
clean, on either storage.
