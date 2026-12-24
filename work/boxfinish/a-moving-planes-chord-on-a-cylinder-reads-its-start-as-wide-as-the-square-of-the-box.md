---
id: a-moving-planes-chord-on-a-cylinder-reads-its-start-as-wide-as-the-square-of-the-box
kind: issue
title: The chord a moving plane cuts on a cylinder reads its start off its curve by about 3.6 times the square of the box's half-width, where it lies on it at every member
status: open
opened: 2026-12-24
priority: P3
cost: M
---

Found closing `interval-oblique-join-frame-ties-on-its-own-circles`, on main
32621a4ac at eps 1e-9: the unit cylinder (radius 1, z 0 to 1) cut by a plane
through (0, 0, 0.5 + t), over a box of t, at the 62 integer normals with
components in -2..2.

**What happens.** At t within +-1e-4 the split refuses
`DescriptionUncertified` on `CertifyRead::EndpointStart` for 32 of the 62
normals. At normal (1, 1, 1) the distance reads 0 to 3.62e-8 against a zero of
1e-9. A chord starts on its own curve at every member, so this is the
reading's width.

**A smaller leaf decides it.** At +-1e-6 the same cut answers. So a drive
certifies by cutting the box into about ten leaves a side, and the cost is
leaves alone.

**Not traced:** which of the chord's two spellings of its start loses the
identity.

**Done** when normal (1, 1, 1) answers over +-1e-4.
