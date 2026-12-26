---
id: a-fate-cut-touch-end-on-an-edge-of-its-faces-division-is-unplaced
kind: issue
title: A fate cut takes a kept edge as one chord or one edge of the division, so it refuses where the edge ends inside an edge of it or runs along several
status: closed
closed: 2026-12-26
opened: 2026-11-01
priority: P0
cost: M
refs: [a-fate-cut-placement-limit-refuses-in-the-voice-of-a-kernel-bug]
branch: boxfinish/a-crossing-arm-bounds-the-cells-near-its-edge
---


Split from `a-fate-cut-end-on-an-edge-of-its-faces-division-lies-in-no-piece`
in PR 6185's fix pass: the same reading at the other caller of
`fate::lies`, a separate unit.

## What

`fate::cut`'s touch placement (`End::Touch`) reads where the kept
vertex's point lies among the dropped face's pieces (`fate::lies`):
inside one piece it mints a lone vertex, at vertices of the division it
ends the chord there (PR 6185). On an edge of the division, at no vertex
of it, it refuses `ClassificationInvariant` "a fate cut's end lies on an
edge of its face's division" (`fate::Lies::OnEdge` at the touch
placement). No witness reaches it:
PR 6185's grids (two and three lumps touching along a segment or an
edge, flush partners, all poses, three ε) reach the pierced corner's
on-edge case only.

## Owed

A witness: a kept vertex resting on a dropped face, no record naming a
partner of it there, at a point inside an edge of the face's division
(another lump's imprint edge through it). Then end the chord on that
edge, split at the point (`semv` on the division's edge, not a lone
vertex, which `ring_vertex_in` cannot mint on an edge), or refuse as a
`fate::Limit`, the vocabulary the sibling row's fix uses, not as
`ClassificationInvariant`.

- 2026-11-03 — moved from CLEAVE to CLEAVETAIL by `git mv` when CLEAVE closed, id and body unchanged (CLEAVE had no dispatchable row above P2 left, and CLEAVETAIL is its own tail on the same ground; Ev, in chat).
- 2026-11-09 — **a witness** (SEAL's lane, PR for `a-vertex-piercing-two-declared-coincident-faces-reads-as-one`): the bolt `[-0.2, 0.2]² × [0.2, 1.2]` standing on the plate `[-1, 1]² × [0, 0.2]`, one body of two solids (`test_support::meeting::posed_boxes`, at rest), less the ledge `[0.2, 0.5] × [-0.5, 0.5] × [0.1, 0.4]` (flush on the bolt's side `x = 0.2`, sunk into the plate), refuses this row's `ClassificationInvariant` "a fate cut's end lies on an edge of its face's division", the touch placement in `fate::cut`. It does so with no records carried (`BooleanInputs::default()`) and with the seat's record alike, so it is not the seat's reading; `ledge − seat` and `ledge ∩ seat` build (volumes 0.06 and 0.03). The bolt's foot corners at `(0.2, ±0.2, 0.2)` lie on the plate's top, inside an edge the ledge's imprint divides it by, which is presumably the kept vertex this row names.
- 2026-12-26 — **Moved to BOXFINISH, whose lane has it, and P0** (BOXFINISH orchestrator). It is no
  rare pose. Of 2,100 drawn lumps of wedges cut by a slab, `lump ∩ slab`, 142 refuse with this text
  first, more than with any other, alike on main at 534930f8b2 and on the ring stack (PRs 11156,
  11167, 11263). Two triangles in 54 poses: 18 refuse with it, and the other 36 build and name right.
  The harness is `probe/face-names/` on `boxfinish/ring-probe-face-names`. Which of the callers of
  `fate::lies` raises it in these documents was not looked at.
- 2026-12-26 — **Measured on main at e3c2872b303, no cure yet** (BOXFINISH lane). It still refuses there.
  - **The caller is always the touch placement.** Only `cut`'s `End::Touch` arm says these words; a
    pierced corner on an edge refuses as `Limit::BesideNoPiece`.
  - **What stands there.** One operand is two lumps that touch, held as a contact record and no shared
    vertex. A corner of one lump rests inside the section edge that the *other* lump put on the dropped
    face. In all 140 cases below the point lies on two edges, one to each side of the null face between
    two pieces, and the dropped operand has no vertex at it.
  - **The least document:** the triangle `(y, z)` = (2, 1), (1.5, 1.5), (1.5, 0.5) over `x` in [0, 1],
    united with (2, 1), (2.5, 0.5), (2.5, 1) over [0.25, 0.75], met with a slab whose top is `z = 1`.
    `lump ∩ slab` refuses; `slab ∩ lump` builds 0.1875, which is 0.125 + 0.0625, the two lumps' parts.
    The post and ledge of 2026-11-09 is owed 0.96 − 0.03 = 0.93.
  - **2,000 drawn lumps** of 3 to 7 wedges about one line, met with the slab: 1,417 build, each with its
    volume checked; 140 refuse here; 68 refuse `Limit::NoCorner`.
  - **The 68 are the same fault.** In each, the kept edge runs along the division over more than one of
    its edges, or over a part of one, so no edge ends where it does and no corner holds it. `cut` takes a
    kept edge as one chord or as one edge that the face holds already.
  - **To split the edge at the point is not enough.** A local trial split the edge of the piece that a
    kept edge runs into, and let an edge found from one end stand for both. None of the 140 built: 87 came
    to `NoCorner` as above, 39 to `JoinDesync` "a section vertex has no null-edge copy" (`discarded` asks
    a section vertex for its kept copy, and the new one has none), 9 stayed, 3 `SlitFaceGlued`, 2
    `Limit::RingUnplaced`.
- 2026-12-26 — **Closed: a kept edge is laid along the dropped face as stretches** (`fate::lay`). An
  edge of the division that a kept edge ends inside is broken there on the one side, and kept edges
  that overlap along one line part each other (`fate::part`).
  - **Both refusals are gone** from the 24,000 operations of two drawn sets (4,000 lumps): 749 of the
    824 build, and 75 come to a refusal of another kind. Nothing that built is lost or built
    otherwise. On a small grid, 113,350 operations: 7,406 of 8,014 build.
  - **What they come to**, a row for each:
    `a-lump-met-with-a-slab-refuses-that-a-found-contact-of-two-faces-is-unread`,
    `a-lump-less-a-slab-refuses-a-slit-tip-unread-by-how-its-unions-were-joined`,
    `a-lumps-own-contact-goes-stale-when-a-slab-cuts-it`,
    `a-fate-cuts-chord-divides-nothing-where-a-lump-stands-inside-two-flush-ones`.
  - **Not this fault:** `a-fate-cuts-end-lies-in-no-corner-under-some-orders-of-a-joins-segments`, a
    pierced corner that is given two of the three vertices at its point.
