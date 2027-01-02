---
id: a-wall-that-gapes-by-a-few-eps-at-the-least-eps-runs-out-of-image-rounds
kind: issue
title: A spline wall whose sides stand a few ε apart runs out of image rounds at the least ε
status: open
opened: 2026-12-28
priority: P2
---

At ε 1.37e-12 a tube of eight parabolas, its last column moved 3 ε along `x`
from its first, does not list its section with the plane `z = 0.4`:

    Spent(RanOut { allowed: Cap { name: "image_rounds", size: 24 }, spent: 24 })

The same tube closed, its last column weighted 2, or half of it, reads at that
ε, and the gaping one reads at 1e-9 and 1e-6. Seen on main at 0a429e6f53a with
the pose alone; it read on main of 2026-12-26. The cause is not looked into:
the cap is `crates/geom-brep/src/carrier_image.rs`'s.

`an_open_wall_has_no_joints`
(`crates/geom-brep/src/pair_section/spline_implicit/seam_rows.rs`) holds the
pose, and lets that refusal pass at the least ε alone.

## Done when

The section lists at every ε, and the row asks it of the gap with no
exception.

**2026-12-30: the row is red at 1e-9 on main** (`f8bad2875f1`, local, opt level 1), where it asks for a reading and gets another refusal: `a gap reads whole: Escalated(SectionMargin { … predicate: "geom_brep::MarchRead::ClosureReturn" })`, with a margin of 3.000000026e-9 between the zero band at 1e-9 and the escalation at 1e-8. The gap is 3 ε, so the march's return is in the band. What moved it was not looked into.
