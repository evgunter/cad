---
id: two-curves-a-few-eps-deep-in-each-other-leave-a-corner-between-them-unread
kind: issue
title: Two curves whose nearest pass is one to ten eps deep are refused whole, and a corner between them is unread though which side each runs on past the stretch is plain
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Found by ATREST's `atrest/corner-in-a-touchs-arc` lane (PR 10814), in a survey
of corners at and beside touches.

Two curves cross at a small angle, or pass each other, and between the two
crossings, or at the nearest pass, they stand 1 to 10 ε apart. That is in the
band, so `curve_pair::meet` refuses: `EdgePairPose::Extreme` for a line or a
circle against either, and `CoplanarSubSide`, `CoplanarSubTouch` or
`Tangency` for two of which one is an ellipse. It says nothing else of the
stretch.

A corner reader at a point in the stretch then has no side to read
(`topo::touch_arc::about` answers `Undecided`), and the corner is unread
wherever that pair matters. Past the stretch the two are clear of each other,
and which side each runs on is plain there. Where the other pairs of edges and
those sides give one answer whatever the lens between holds, the corner could
be read.

**What it costs.** A refusal, never a wrong answer. In that survey (2,800
random pairs of faces an ε, most of them built within the arc of a touch or
beside a shallow crossing) it is most of the corners left unread: 5.5% of the
readings at ε 1e-9, 2.4% at 1e-6 and 4.7% at 1.37e-12. The rest are
`two-ellipses-half-an-eps-deep-in-each-other-read-past-the-zero`.

**Two curves that all but osculate are the same.** Where a circle and an
ellipse cross with one tangent, or nearly, and their curvatures are within a
thousandth of each other, the two are in the band over a long stretch, with a
crossing in it and no touch. The PR's second reviewer asked for 1,032 corner
readings at such points: about half are unread, 356 of them where the tangents
answered, and none is wrong.

**A fix**: beside the refusal, `MeetRefusal` carries the stretch as a touch's
`Parting` does, with its ends and the side that the two have at each, and says
that what is between is in the band. The corner reader takes a side from it
where the edge runs on out of the stretch, and tries both where it ends inside.

**Closes when** a corner of a circle and a chord that cross `3ε` deep, each
running on past the second crossing, answers as the faces lie past it, and is
unread where the lens itself is all that the two could share.
