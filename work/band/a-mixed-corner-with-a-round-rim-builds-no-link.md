---
id: a-mixed-corner-with-a-round-rim-builds-no-link
kind: issue
title: "blend: all three edges of a corner refuse where one is a round rim and the upright rounds unlike the rims"
status: open
opened: 2026-12-25
priority: P2
cost: H
refs: [a-corner-of-three-requested-edges-with-a-round-rim-builds-no-patch]
---

A round boss with a flat side, standing on a plate: its foot is hollow, and
its two upright edges are not. Asked for together, the fillet refuses
`UnbuiltEnd::RoundMixedCorner` and says to leave out the edge that rounds the
opposite way. The foot then builds, and so do the uprights alone where they
end at flat faces. The same corner stands where a half disc bulges out of a
block's side: the top rim rounds outward and the two uprights are hollow.

Between three planes this corner builds. The odd edge's band is cut off in
the face it does not lie in, and the other two run on through a link that
rests on that face and on the odd band, a torus for a fillet
(`open::planar::mixed_corner_plan`). Beside a round rim the odd band is a
cylinder still, since the upright is a line, and the face is a plane square
to it, so the link's torus is the same one. Each rim's band ends where its
ball comes to rest on the odd band; about a round wall that ball's centre
runs on a circle, so its rest is a circle's crossing with a circle and not a
line's foot. `battery::round_corner_at` is where it is refused.
