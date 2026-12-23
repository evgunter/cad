---
id: a-chord-past-a-vertex-of-its-own-line-is-not-divided-there
kind: issue
title: A section chord along an operand's undivided edge passes a vertex that stands on it, and the union is refused
status: open
opened: 2026-12-23
priority: P2
cost: M
---

Found reviewing PR 10104 (its fuzz, seed 5086).

## What

Three wedges touch along one line, `y = 2, z = 1`: two over
`x ∈ [0, 1.5]` and a third over `x ∈ [0, 1]`. Their union holds one edge
`[0, 1.5]` undivided, beside two coincident edges divided at `x = 1`,
where the third ends. Against a slab whose top holds the line:

- the pierce at `x = 1` is served by a ring vertex of the slab, tied to
  the lumps' vertex there and to nothing on the undivided edge;
- the chords along the divided edges run `1.5 → 1 → 0`, and the chord
  along the undivided one runs `1.5 → 0`, past the vertex at `x = 1`.

So the slab's ring run goes out along two collinear edges and back along
one chord. It bounds nothing, its area reads Zero, and no record says that
the vertex stands on the chord, so `join::folds_back` answers no and
`lumps ∪ slab` refuses `JoinDesync` ("a ring run's area reads as nothing,
and no record says that it goes back along its chord"). `slab ∪ lumps`
refuses `LineWedges`, as both orders did before PR 10104.

Red scene: `FROM=5086 TO=5087` of
`fuzz_ops_along_one_line::slit_slabs_against_touching_lumps`
(`crates/topo/tests/`). The other four ops of that seed: `slab ∖ lumps` and
both intersections build, and `lumps ∖ slab` refuses
`ClassificationInvariant`.

## Fix

No record holds the vertex on the undivided edge, because both are one
operand's: the reduction divides an edge only where the *other* operand
meets it. The slab's ring vertex at `x = 1` lies on the lumps' undivided
edge, and the pierce that minted it is decided after the edges are
divided. Either divide the undivided edge there, so that all three chords
break at one place, or record the ring vertex on the edge and let the join
divide the chord. `join::folds_back` then reads the run with no rule of
its own. Whether the result holds for `LineWedges` is the next question.
