---
id: a-found-curve-beside-a-tangency-reads-a-crease-unless-the-tube-refuses-it
kind: issue
title: A curve found within ε of two faces that touch elsewhere reads a crease, and only C2's tube keeps it out
status: open
opened: 2026-12-23
priority: P2
cost: E
---

With ε = 1 nm, `z = 0` and `z = y²/2` touch along `y = 0`. The curve `y` = 40 µm lies within 0.8 ε of both. The faces' normals differ there by 40,000 ε at a reach of 1 m. So check 4's stations read a crease, and since `contact_over` has no method for such a curve, `WedgeWalk::covers` (`edge_wedge.rs`) carries the crease along the edge.

**What should stop it first:** an edge stated as the pair's crossing owes C2's third limb, a tube in which the surfaces' angle excludes zero. A tube wide enough to hold the true contact fails that, and a narrower one holds no arc (`ssi/one_arc.rs`).

**Not traced:** the descriptions that owe no tube, `Chart` and `OnPair`, and whether any door, import included, can store such a curve under one of them.

**First step:** a row with this curve, once as an `Intersection`, which should refuse, and once under each description without a tube. If any of them rests as a crease, this is P1.

Found by a designer. Read, not run.
