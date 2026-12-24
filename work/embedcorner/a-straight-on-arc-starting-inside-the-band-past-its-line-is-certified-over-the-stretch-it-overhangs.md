---
id: a-straight-on-arc-starting-inside-the-band-past-its-line-is-certified-over-the-stretch-it-overhangs
kind: issue
title: Two plane faces whose shared line runs straight on into an arc of each are certified by one face's carrier though one arc starts up to ε outside its line and both faces hold the line's continuation until it bends back
status: open
opened: 2026-12-24
priority: P2
cost: M
---


Filed 2026-12-24 from the reviews of PR 10399. It is on main without that PR: the pairs below are certified alike with its cut switched off, and its cut (`cut_apart`) parts none of them.

## Finding

Two plane faces share a line that ends at `V`. Each face's own arc leaves `V` straight on along the line, and one arc starts up to ε outside its face's side of the line, as an edge's end may stand off its vertex. That face then holds a stretch of the line's continuation past `V`, until its arc has bent back over it. The other face holds the same stretch where its own arc bends outward, so the two share it, off the shared edge, and the pair reads `Certified`.

**The arm** is separator 1 of `injective::departure`, one face's carrier with the other presented (`first_order`'s `carried` loop). The face whose arc overhangs is presented through its corner, its zero run on past `V` along the arc (`present_corner`), and the arc's height off the line is read one order up at the straight angle (`leaves_line`, `bends_onto_face`). `leaves_line` grants the arc's start its distance from the vertex within ε and proves that the height strictly grows from there.

**The depth is bounded by ε.** The height starts no lower than ε under the line and only grows, so the overhanging face reaches no farther than ε across the line anywhere, and what the faces share lies on the line. It is the vertex's own error, carried along the arc.

**The length is not bounded by ε**: an arc that starts `h` outside and bends at `κ` crosses back at `√(2h/κ)`. Measured at ε = 1e-9 in cells 2 mm across, on planes 0.01 to 2.5 rad apart:

| start outside | bend | shared past `V` |
|---|---|---|
| 0.5ε | 0.5 /m | 45 µm |
| 0.9ε | 0.01 /m | 424 µm |

The reviewers saw 0.8 mm. A pair whose two arcs both start outside is certified alike, each face's reach its own ε.

## What it needs

A decision, and then a sentence or a check. Either the module docs say that a rim read on past a shared vertex concedes its start's offset along the whole run to where it bends back (they grant a corner's error only within ε over a departure sine of the corner), or `leaves_line` holds the start of a straight-angle run to its part across the line at zero. The second would refuse bodies whose arc ends round to either side of the line, which every arc of a stored circle does.
