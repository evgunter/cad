---
id: a-pieces-midpoint-can-fall-inside-a-touchs-arc
kind: issue
title: A boundary piece's midpoint, probed for the other face, can fall inside a touch's arc
status: open
opened: 2026-12-24
---

Found by OVOID's `ovoid/meeting-kind` lane (2026-12-24), in its audit of
the readers of `curve_pair::meet`. Read in the code, with no pose that
shows it.

Two readings cut a boundary edge at its meetings with the other face's
edges and ask about each piece at its **midpoint**:
`arc_interiors_meet` (`crates/topo/src/census.rs`) and `edge_witness` with
`piece_witness` (`crates/topo/src/boolean/overlap.rs`). A touch gives one
cut, at the one point that the meeting reports. The two edges stay in the
band over the whole arc about it, about `√(2z/κ)` either way. Where another
cut stands within about twice that of the touch, the piece between them
has its midpoint inside the arc. There the midpoint places on the other
face's boundary and the corner reading takes the edges' tangents at it,
which part by about `√(2zκ)`. Two faces that kiss then read as sharing
material: a false `Ok(true)`. Which point of the arc the meeting reports
moves the midpoint, so it can move the verdict.

This is not a reading at the meeting's own point, which that lane's row
covers (`a-touchs-crossing-or-side-is-re-decided-from-tangents-at-its-one-point`).

**What a fix can use.** A touch now carries its arc
(`curve_pair::MeetingKind::Touch`), with its two ends where the curves
have parted by twice the escalation. A piece whose midpoint lies between
those ends is not evidence and can be passed over. Its neighbours past the
arc's ends say what the faces share, and the arc's own sides are read by
`touch_shares`. Cutting at the arc's ends as well is **not** a fix by
itself: two cuts closer than the band can order then refuse, where today
they read.

**Done when** a row stands another cut inside twice a touch's arc and both
readings answer as they do with the cut far away, for a kiss and for two
faces on one side.
