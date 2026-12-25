---
id: one-corner-in-band-of-the-other-surface-leaves-a-walls-side-unread-and-the-reading-open
kind: issue
title: One corner of a wall in band of the other surface leaves the wall's side unread, so its edges lose the rim's reading and a reading stays open
status: closed
opened: 2026-12-25
closed: 2026-12-25
pr: 11225
priority: P1
cost: E
---

**Read**, `read_cover_side` (`crates/topo/src/boolean/mod.rs`): the side of the other surface
that a face is on is asked only where that surface is known to have the whole of the face's
carrier on one closed side. It is read at three points of each boundary edge. The first in band
ends the reading with no side (`CoverSide::Unread`), whatever the others say, and stays open on
the record (`BooleanSiteRead::CoverSide`). The function's own doc says that one definite point
names the side.

**What it costs.** A rod whose wall runs 4.2e-5 past the rim over a stretch far from a bell on
its cap: the corners there stand 1.8 ε off the bell's torus. The wall then says nothing at the
rim, so its edges beside the bell are read against the torus, and the union builds with that one
reading open where main leaves none (`one_circle wall 421 1`,
`probes/review-one-circle/one_circle.rs` on `review/one-circle`, 65e7224815). Among 2,550
operations of that probe, 48 answer as on main and leave one more open. It is this reading in
all 48. No box over such a pose certifies.

**To do**: every point is a reading of one fact, so ask all, let those that decide name the
side, and let one in band go beside them (`geom_core::ladder::climb_agreeing`). Points that
decide opposite sides leave it unread as now. Where no point decides, the reading stays open.
Over a box a point left open may be one that a member decides, but it then decides the side the
others name.

**Closes when** the pose above builds with nothing left open, all six operations.

## Done (2026-12-25)

Every point is asked, and the record holds the side alone. A point left open, in the band or by a
box's width, goes beside one that decides, since the certificate holds the whole carrier on one
closed side at every member. Two points on opposite sides are a kernel fault. Where none decides
the side is unread and open, on a point that a smaller box may decide if there is one.
