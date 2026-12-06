---
id: a-union-folding-the-handle-onto-the-spouted-teapot-refuses-a-keys-only-mint
kind: issue
title: A union folding the teapot's handle onto the spouted pot refuses a keys-only pcurve mint; the handle-first order builds
status: open
opened: 2026-12-06
priority: P0
cost: M
---

Filed by the SPLICE unit that ships the joined teapot (branch
`splice/teapot-joined-pot`). P0 because `curved-demo-joins-build`, a P0
row, waits on it (teapot wall 4).

## What

The whole teapot as one `Node::Union` of the opened vessel, the placed
spout and the placed handle (`demos/tour/src/teapot.rs` `build_doc`,
`wall4_probe`) builds or refuses by MEMBER ORDER:

| ε | `[vessel, spout, handle]` | `[vessel, handle, spout]` |
|---|---|---|
| 1e-9 | refuses: `FoldStep { member: 2, refusal: Boolean { error: Join(BooleanJoin(Euler(PcurveMint { face: FaceKey(18v3), refusal: KeysOnly }))) } }` (evaluate 763 s) | builds; tier 3 clean (167 s); 1 solid, 1 shell, 29 faces; meshes closed and wound at δ 2e-4, 62862 triangles (5.7 s); evaluate 773 s |
| 1e-6 | the same refusal (253 s) | builds; tier 3 clean (42 s); meshes closed and wound, 62864 triangles; evaluate 310 s |
| 1e-12 | refuses at the vessel × spout judgement, wall 3's stop (`Escalated { check: PlaneNurbsHullValue }`, 1.0138e-12) | the same |

Measured 2026-12-06 on main at `2202db67a` plus the measurement, one
release run per cell. `(spout ∪ vessel) ∪ handle` spelled as two nodes
refuses the same way at 1e-6 (`PcurveMint { face: FaceKey(18v3),
refusal: KeysOnly }`, at the pair judgement), and `(handle ∪ vessel) ∪
spout` builds and meshes at 1e-6 like the handle-first union.

So the handle joins the bare vessel, and the spout joins the bare vessel
or the handled one, but the handle does not join the SPOUTED vessel: a
step of that join reaches a keys-only Euler door (one that refuses
`SiteRowRefusal::KeysOnly` where the face it lands rows on owes a
re-mint) where its band-taking twin is owed. A union whose outcome turns
on member order is a defect in its own right: D9 makes the order data,
but the material is the same.

Not yet localised. A candidate, unconfirmed:
`crates/topo/src/boolean/fate.rs` `rehome` holds a band and moves the
rings a division's new face takes through the keys-only
`Body::ring_move`, where `ring_move_minting` exists
(`crates/topo/src/euler_ring.rs`). The handle's root loops sit on the
belly's sphere, which the spout's section has already divided.

## Fix

Localise the door (a backtrace at the refusal's construction on the
spout-first fold, ε 1e-9), give the join the band-taking door there, and
pin the order-independence with a unit fixture. Then `teapot::wall4_probe`
fails as built: spell the scene's joined teapot vessel, spout, handle
(the order its parts are named in), retire wall 4 and its
`walls::CURVED_JOIN_STOPS` entry, and take it out of
`curved-demo-joins-build`'s `blocked_on`.
