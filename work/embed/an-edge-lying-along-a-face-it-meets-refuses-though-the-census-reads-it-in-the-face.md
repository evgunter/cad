---
id: an-edge-lying-along-a-face-it-meets-refuses-though-the-census-reads-it-in-the-face
kind: issue
title: An edge lying all along a face it meets is refused by the embedding question, though the census reads it as lying in the face and a record could hold it
status: open
opened: 2026-12-23
priority: P2
cost: M
---

The rest ask (`embed/rest-ask-wired`) leaves this open.

**What a user sees.** A body refused where an edge of one face runs all along
another face it meets at a vertex or an edge, within `K·ε + ε` of it from one
end to the other: a wall folded flat back onto its neighbour, or a notch
closed until its lip rests on its floor. The refusal is
`EngineRefusal::Sliver` naming the edge (`StrangerPart::WholeEdge`,
`crates/topo/src/clearance.rs`): "the edge … was decided within 1.1e-8 of the
other face at every point of it".

**What is owed.** `crates/topo/README.md`, "The embedding question", says an
edge that is all head refuses, and that one the census reads as lying in the
other face is a contact and needs a record. The question is handed no
records, so it cannot tell a recorded contact from a sliver, and refuses
both. A pair with such a record is to be held apart by it, and the edge not
asked for a rest against that face. What a recorded contact means to the
question at all is
`a-recorded-contact-refuses-the-injectivity-question-until-contact-design-hands-it-off`.

**Why P2: nobody meets it yet.** The rests are asked at `f64`, and the doors
that ask the question today ask it at the box scalars, where no rest is: the
shell of its cavity (`crates/topo/src/shell.rs`, `CavityGate`), and the
self-intersection question over a parameter box
(`crates/editor-core/src/clearance.rs`, `self_intersection`). The at-rest gate
does not ask it (`work/embedgate/the-at-rest-gate-certifies-embedding.md`), and
that work settles how records are handed in. It is P1 the day the gate asks at
`f64`.

**A valid body it also refuses: an edge that leaves by less than the head's
level.** A head runs to `K·ε + ε`, 1.1 bands today, so an edge whose farthest
point stands between 1 and 1.1 bands off the other face is all head. The L of
`near_run_bodies::rows` (`the_l`, its narrow arm's end `m` bands over the
plate), at `f64`, ε 1e-9, in the five poses:

| `m` | main `581ee821dc`, no rest asked | with the rest ask, `476d87c13b` |
|---|---|---|
| 1.02, 1.05, 1.08 | `Embedded` | refused, `WholeEdge`, the pair and the body |
| 1.12, 1.5 | `Embedded` | `Embedded` |

The arm's own vertex is asked at the band and clears, so the body is refused
for up to one ε that the part ask lets pass. It is the level's own margin: a
head read at the band itself could not be decided where it ends.

**A second shape: a thin slab whose end wall leans out by `0.9ε`.** Its two
slant pairs, a cap and the end wall that leans out past it
(`crates/sweep/tests/a_thin_slabs_end_face_is_read_whole.rs`,
`Slab::slant`), stand `√(K² + 0.81)·ε` apart at the wall's far edge, 1.004
bands at the farthest at any width of slab. Asked alone in a turned pose,
main embeds both; with the rest ask both refuse at a `WholeEdge`, at `f64`, ε
1e-6, 1e-9 and 1e-12. At `Interval`, where no rest is asked, they are
embedded.
