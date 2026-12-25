---
id: a-spline-spans-crossing-over-a-box-leaves-its-slope-and-bracket-open
kind: issue
title: A spline span's crossing of an analytic face leaves its slope and its bracket's side open over a box, and a member may refuse beside it
status: open
opened: 2026-12-25
priority: P2
cost: H
---

Found while closing the composite's prunes
(`a-cut-or-united-lofts-searches-leave-their-prunes-open-at-f64`), from its draw of boxes against members.

**What happens.** In `geom-brep`'s `curve_face/composite/walk.rs`, a box that answers with a crossing leaves
`CompositeRead::BracketSide` undecided (`closed` halves until a middle straddles zero, so every enclosure
does) and often `CompositeRead::Slope` (a piece not one-signed is cut). So no leaf with such a crossing
certifies.

**Why they were not dropped with the prunes.** In 4,288 boxes about where the `f64` answer turns, 205
answered with one of the two open and no end in the gap. No member answered otherwise, and in 80 a member
refused: near a tangency `f64` reads a crossing shallow, closes it by the band, and its candidate reads just
off the surface (`RootOn`, −1.0000e-9 at ε = 1e-9), where an enclosure closes it steep and answers. Dropping
the bracket's readings let a box certify beside such a member.

**Settled on the same PR (11030)**: the enclosure asks the pose that `f64` asks (`walk.rs`, `posed`). Before,
it closed a crossing steep where its members read it shallow, and answered beside members that refuse. On
that cure no drawn box answered beside a refusing member. The bracket's and the slope's readings still stay
on the record.

**Also route, and still on the record**: which share `cut` takes, and so how many pieces' slopes and ends
are read. Where a box and a member take different shares their records part, though the answers agreed in
every box drawn.

**Done** when a box with a transversal crossing leaves nothing open, and no member refuses beside it.
