---
id: a-spindle-faces-cover-reads-no-azimuth
kind: issue
title: A spindle face's cover reads no azimuth, so a spindle wedge covers its latitudes all the way round and an apple wedge its carrier's whole region
status: open
opened: 2026-12-23
priority: P3
cost: M
---

Found by `boxes/one-chart-window` and by both reviews of its PR 10081.

**What.** `cover::ChartChannels::of` gives a spindle its `v` alone, so
`cover::window_cover` covers the face's latitude zone the whole way round.
A lemon wedge's cover is then a full turn of its latitudes. An apple
wedge's is its carrier's whole region, since the caps of its zone hull the
dimples in. A sphere wedge reads its `u` on a floor near its poles, with a
cap about each pole it reaches.

**The shape of a fix.** A spindle's `u` circle falls to a point at each
apex as a sphere's does at a pole, but there its radius is `|R + r·cos v|`,
which falls at the slope of the sheet's own cone and not at 1, so it needs
its own floor and its own bound on a cap's reach from the apex. `cover::ChartWindow` already carries a `u`
with its caps (`cover::Azimuth`), and `window_cover` hulls them in. The
embedding walk (`clearance::window_of`) reads the full turn on a spindle
and would need its cap outset too.

## The cylinder and cone arms read no window either

Their covers are the boundary's hull met with the carrier's wall or
frustum over the hull's heights (`cover::face_cover_in`), so a part wall
is bounded in azimuth by its hull and not by its chart. What the hull holds
past the wall is the chord side of its arcs. A cylinder has a window (the
embedding walk reads its `u`); a cone has none. No reader is known to need
either.
