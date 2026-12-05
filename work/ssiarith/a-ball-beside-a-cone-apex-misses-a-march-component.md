---
id: a-ball-beside-a-cone-apex-misses-a-march-component
kind: issue
title: a small ball whose circle passes 1e-6 from a cone's apex trips march_cone_ruled's coverage assertion
status: open
opened: 2026-12-05
---


Found by TESSLANE's near-pole unit (branch `tesslane/near-pole-circle`), on its way to a mesh row; outside its fence.

**Pose.** A cone of base radius 1.2 and half angle 30° about `y` (apex `(0, 1.2/tan 30°, 0)`), and a ball of radius 0.05 centred `0.05 + d` from the apex down a meridian turned 0.7 about `y` off the seam, so the two meet in a circle passing about `d` from the apex. `topo::boolean::union(cone, ball)` builds at `d` = 1e-2 … 1e-5. At `d = 1e-6` it panics in the debug-assertions build (`cargo nextest run --release -p mesh`, whose profile keeps them on):

```
panicked at crates/geom-brep/src/ssi.rs:3742:9:
the ruling angle's cells Err([4.804547669906882, 4.804571638356693]) hold meetings inside the ball
the march ends at and in no found branch's tube: the count missed a component, or a tube is not its branch's
```

That is `ssi::march_cone_ruled`'s coverage check (DESIGN's error taxonomy, row 5). A release build without debug assertions would not check it, so the boolean may return a section missing a component near the apex.

**Reproduce.** `mesh`'s `chords::tests::near_a_cones_apex_the_count_does_not_grow_as_the_distance_shrinks` builds the pose; change its `count(1e-5)` to `count(1e-6)`.

**Not measured.** Whether the missed cells hold a real branch (a second arc near the apex) or the tube's width near the apex is under-read; and at which `d` it starts.
