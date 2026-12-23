---
id: two-cuts-ordered-against-each-other-are-read-at-the-wedges-far-side
kind: issue
title: Two cuts of one wedge are ordered against each other at the wedge's far side along each, past both cutting rays
status: open
opened: 2026-12-11
priority: P3
cost: M
---


Filed from the open points of `the-links-cone-takes-the-departure-record` (PR 8333). `Link::pieces` (`crates/topo/src/link.rs`) orders the cuts of a wedge by `Picture::turn` between two cuts, each a direction at the wedge's far side along it (`Picture::cut` for `Dir`, `crates/topo/src/link/picture.rs`): the turn is read at the lesser of those two far sides, past both cutting rays' own reaches, as the base read its cut points on the far side. Where a cutting ray is shorter than the wedge, the order is read where no point of that ray's face stands. Wanted: a row with two cuts by rays much shorter than the wedge, a hair apart in turn, and the order either read at the cutting rays' own reaches or argued sound at the far side.

- 2026-12-22: moved from ONEROUND (`work/oneround/`) to LEVER by `git mv`, id unchanged, when ONEROUND split along its question (Ev, in chat, 2026-12-22).
