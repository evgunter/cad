---
id: a-closed-branch-that-one-seed-cannot-certify-refuses-the-section
kind: issue
title: A closed branch that will not certify from its first seed refuses the section, though another seed's may
status: open
opened: 2026-12-27
priority: P2
cost: M
---

`Banked::closed_loops` (`crates/geom-brep/src/ssi/handle.rs`) marches each
seed that no branch holds. Where the march closes, it certifies the branch by
`ends.finish(..)?`: a refusal there is the whole section's. An arc between two
nodes is kept among the refused instead, and stands down if another seed's
branch holds its seed later. The reason given there holds for a loop too: any
refusal but the tube's is of the samples that the carrier was fitted through,
which another seed settles elsewhere, and which may certify.

**What it costs.** A rod grazing a bulged strip or wall across its long axis,
main against the head that filed this (PR 11950), 288 poses at each ε. Five poses
that main answers with one loop refuse `CertificateEscalated`:

```
strip  1e-6  k30  h0.1  r 0.02  depth 100
strip  1e-6  k100 h0.1  r 0.02  depth 100
strip  1e-9  k100 h0.4  r 0.02  depth 30
wall   1e-6  k3   h0.02 r 0.2   depth 100
wall   1e-9  k10  h0.4  r 0.02  depth 30
```

`k` is the chart's stretch, `h` the height of the bulge's middle control point,
the depth is in ε. On main the first seed's march refused at its closure, and a
later seed's branch certified. Now the first march closes, and its branch is the
one that is asked. The refusal is common: 175 of 864 poses with the rod across
the strip end in it, over the three ε, and 54 of 864 with it along the strip.

## Next

Keep a closed branch's refusal as an arc's is kept, and count what it answers
and what it costs: where the tube refuses, every seed on the loop would climb the
whole ladder, so the seeds on a refused loop wait as those on a refused arc do.
