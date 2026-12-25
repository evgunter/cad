---
id: a-touch-whose-place-turns-on-an-end-in-the-gap-names-the-graze-not-the-end
kind: issue
title: a tangent touch whose place turns on a run to an end in the band's gap refuses as the pose's graze, and does not name the end
status: open
opened: 2026-12-24
priority: P3
cost: M
---

Filed by the unit
`an-end-refused-in-the-bands-gap-reads-the-crossing-lever-not-the-ends`,
2026-12-24.

## The finding

A carrier tangent to a surface has one touch, which the pose places on
the span by the end rule (`reaches`,
`crates/geom-brep/src/curve_face/pose.rs:930`). Where that place turns on
a run to an end whose own point is in the band's gap, `Span::place_root`
says so by type (`RootGap::End`), and `reaches` drops it: the refusal is
`PoseRefusal::InBand { rung: PoseRung::Kappa, diag }`, whose words are
the coincidence's or the graze's, while the reading it quotes is the
end's distance. A crossing refused for the same reason names the end and
its vertex (`CrossWhy::End`).

The case is posed in `crates/topo/src/splitting/classify.rs:981`: a dip
in the zero band beside a far end in the gap refuses on `Kappa` with
`EndRunRead::Off`.

What is not checked is whether moving that vertex alone settles the
reading: the touch is also in the zero band, so on some of these the
graze's own lever may be the right one.

## What would close it

Either `PoseRefusal` carries the end, and `cross` answers `CrossWhy::End`
for it as it does for a crossing, or the pose's words are shown to be
what the user can act on there and the arm says so.
