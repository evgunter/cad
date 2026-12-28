---
id: a-site-between-a-hyperbolas-two-branches-ends-as-a-kernel-defect
kind: issue
title: A point within the band of both of a hyperbola's branches ends the Boolean as a desync, which it is not
status: open
opened: 2026-12-24
priority: P3
cost: E
---

Filed by `shell/open-conic` (2026-12-24). By reading; no pose reaches it.

A plane beside a cone's apex cuts both nappes, in two branches that stand
twice the apex's stand-off over the tangent of the half-angle apart. A
site in the band of both is on neither decidedly, and the reader that
names a site's component (`crates/geom-brep/src/pair_section.rs`,
"a site lies on no component of its section") ends `JoinDesync`, whose
words are a kernel defect's. What it should say is that the site is
undecided between the two.

The plane has to stand within a few band widths of the apex, off it. The
Boolean's coincidence pass reads the apex against the plane first and
escalates there, which is why no fixture was found: 400 draws of a plane
near a generator 0.01 to 100 mm from an apex, and planes along the axis to
1e-5 m from it at ε 1e-6, 1e-9 and 1e-12, end in no desync.

P3: a wrong sentence, on a pose nobody is known to reach.
