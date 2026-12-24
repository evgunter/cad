---
id: a-finger-under-sixteen-bands-wide-is-refused-at-rest-at-any-depth
kind: issue
title: A face pair on both sides of an edge about 16 ε long or shorter is refused at rest at any depth of split: a steep ellipse's 12 ε finger
status: open
branch: embedgate/steep-ellipse-pin
opened: 2026-12-24
priority: P3
---


## Finding

`sweep`'s `band_apart_partners_on_a_steep_ellipse`: a leaning unit cylinder meets a block's flat top in an ellipse of aspect `k`, and the block has a finger between two notches. The finger and the notch beside it are 12 ε wide at `k = 60`. `A ∩ B`, `B ∩ A` and `A ∖ B` are refused at rest at ε 1e-9, 1e-6 and 1e-12: `Uncertified`, `Departure`, the cylinder's wall against the block's top, at or beside the finger's arc of the ellipse. `B ∖ A` and the union build.

That arc is 1.2e-8 m long at ε 1e-9. The edges it meets at its ends are 0.41 and 0.48 m, and the two arcs beyond it on the ellipse about 42 m.

**The bodies are valid.** The refusal is typed, and pinned by `a_twelve_band_finger_is_refused_at_rest_beside_its_short_arc`.

## Where it starts to certify

The narrowest finger at which every operation builds, at ε 1e-9, by the finest cell the walk may split to past its depth floor (`clearance::FINE_CELL`, PR 10274). Widths tried: 11, 12, 14, 16, 18 to 22, 24, 28, 40 and 100 ε.

| finest cell | `k = 10` | `k = 60` |
|---|---|---|
| 16 ε (what ships) | 21 ε | 28 ε |
| 4 ε | 16 ε | 16 ε |

- At 12 ε, a finest cell of 1 ε and a million splits past the floor change nothing. So below about 16 ε depth is not what stops it.
- **A finest cell of 4 ε would take the limit down to 16 ε.** PR 10274 measured 4 ε against 16 ε on its own bodies and found no difference there; this is one.
- With no split past the floor at all, `k = 10` is refused at its 24 ε too.

## Why, inferred and not traced

A cell in the middle of an edge that short stands within the band of both its ends, and what is within the band is not decided clear of the cell. So it holds both corners at every depth, and no presentation reads two corners at once.

## Not worth a reading now

Such an edge turns up where a cut lands a few ε from another. Ev doubts that very short edges are wanted (PR 10175), and a typed refusal names the pair. A reading of both ends of a short edge at once would be the fix, if a body ever needs one.
