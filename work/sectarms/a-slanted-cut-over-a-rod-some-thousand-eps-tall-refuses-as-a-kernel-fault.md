---
id: a-slanted-cut-over-a-rod-some-thousand-eps-tall-refuses-as-a-kernel-fault
kind: issue
title: A post cut on a slant, touching a rod some thousand ε tall along a ruling, refuses as a kernel fault
status: closed
opened: 2026-12-29
priority: P1
cost: M
closed: 2026-12-29
---

## What

Two round posts of radius 0.5 m touch along a ruling. The long one's foot is
cut by a plane `z = -m·(y − y₀)` through the ruling at `z = 0`, and the other
is a rod 3e-5 m or 3e-6 m tall about that height. Several ops refuse with
`ClassificationInvariant`, which names a kernel's fault, on valid bodies.

Measured at ε 1e-9 over 960 operations (slopes 0, 0.3, 1, −1, 2; the short rod
under, over or about `z = 0`, or 1 m tall; each post's seams on the ruling or a
quarter turn off; every op, both orders). All 54 have a slope that is not zero:

| short rod, over `z` | refusal | operations |
|---|---|---|
| −3e-6 to 0 | "surviving record with an On code after srecledges" | 33 |
| −3e-6 to 0 | "odd number of surviving crossing records at a vertex pair" | 16 |
| −1e-5 to 2e-5 | "odd number of surviving crossing records at a vertex pair" | 5 |

The slope 0.3 with both seams on the ruling refuses every op of the rod from
−3e-6. With the rod 1 m tall everything builds.

**Older than PR 10478.** With `star::place` turned off none of the 54 builds:
the same bodies refuse as the first kind or as `BisectorSide`.

## What is traced

Slope 0.3, both seams on the ruling, the rod over −3e-6 to 0, `A ∪ B` to `A ∩ B`,
at the vertex on the slanted edge about 1e-5 from the ruling. The slanted edge is
split there, so one of its pieces is 1.04e-5 long. Over that length a wall
of radius 0.5 leaves its tangent plane by 1e-10, under ε. So in the touching pair
of the two walls (A2 with B3) both bounds of both sectors read `On`, the ruling's
direction and the slanted edge's too:

- the pair is left all `On`, and `on_bound` names no ray for it;
- an edge-sector event cancels only the records that name its ray, so this one
  goes through to the postcondition of `recl_edges`
  (`crates/topo/src/boolean/recl.rs`), which is the refusal.

In odd counts of the rod from −3e-6, with its own seams a quarter off, a pair
has one sector `On` whole and the other with one `On` that the first does not
hold. `spoken` (`recl.rs`) leaves such a pair as read, so that `On` still names
its ray. Three forms were measured on the 960:

- as read: 666 build, 54 refuse;
- the pair dropped: the same 666 and 54;
- the `On` silent: 650 build, and 16 that build on main do not, each refused
  as "surviving record with an On code".

So the pair is not all of the cause. What of a sector that is on the touch only
because it is short is the open part. The 5 odd counts of the 3e-5 rod are not traced.

**A second pair is left as read**, on no body known: one sector has an `On` that
the other does not hold, and the other has no `On` and is on both sides of the
touch, `(In, Out)`. By the rule the `On` is silent. Silencing it changes nothing
over the 960, the posts and the 90,700 operations of PR 12082's sweep, because
the pair never comes up there, so what it does to a body is not known.

## What would close it

Each of the 54 builds against its volumes, or refuses in band by a name that says
what is undecided. And `spoken`'s two *Not yet* cases name only a ray that both
sectors hold, or are said to have no other reading.

## Closed

The pair of walls is recorded as a touch, and the glue's one-sided cover (C4)
says which side of the one wall the other lies on, over the whole face. A sector
too short to leave the other wall by ε was lumped on its senses, as a pair of one
carrier is, against that record. It now takes the recorded side
(`sectors::tangent_lump`), and a pair whose two sectors are both on the touch
throughout is dropped (`recl_sectors`).

Of the 54, 49 build with their volumes. The 5 of the rod from −1e-5 to 2e-5 are
refused as `TouchEndsBesideEdge`: the slanted edge runs on a side where one of
the two walls ends, so the touch does not decide it, and the neighbouring face's
reading is
`work/heldrecords/a-zero-run-bound-holds-on-where-its-reader-cannot-reach-the-neighbouring-cell.md`.
The two cases of `spoken` are
`work/sectarms/a-touch-off-a-ray-that-the-other-sector-does-not-hold-can-still-name-it.md`.
