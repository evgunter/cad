---
id: near-coplanar-tops-under-a-shallow-wall-refuse-their-names-in-some-orders
kind: issue
title: Two tops 0.3ε apart under a shallow wall: the union names in 70 member orders and refuses in 50, in band or as an emitter defect
status: open
opened: 2026-12-24
priority: P2
cost: M
design: true
refs: [two-lost-regions-that-meet-under-a-third-member-are-two-obstacles, borders-records-a-join-twice-and-reads-lineage-three-ways]
---


Found by the probes of the joined-edge fork
(`analysis/design-fork/borders-joined-edge`, `probe-r/report.md`), at ε = 1e-9,
over all 120 orders. The probe only adds a reader of face dividers; the refusals
below are the naming's own, raised before faces are read.

## What is wrong

One union names in 70 member orders and refuses `Naming` in the other 50. DESIGN
`[operations.operators]` calls an order that refuses where another builds a
defect, and NS4 calls a naming refusal on a legal body one.

- `a` = `[0,1]×[0,1]×[0,1]`;
- `c` = `[1,2]×[0,1]×[0, 1+0.3ε]`, so that its top is `a`'s within ε (the same
  with `c` from `x = 0.9`);
- `d` and `t` as in
  `two-lost-regions-that-meet-under-a-third-member-are-two-obstacles`;
- `m`, a prism through both tops whose two side walls lean, meeting `z = 1` at
  `x = 0.5` and `x = 1.5` at the angle in the table.

| angle of `m`'s walls to the tops | name | refuse in band (`NameRead::OnMemberEdge`) | refuse `UNCLASSIFIED_SIDE` |
|---|---|---|---|
| 90° | 120 | 0 | 0 |
| 3° | 70 | 50 | 0 |
| 1° | 70 | 20 | 30 |
| 0.3° | 70 | 0 | 50 |

`UNCLASSIFIED_SIDE` (`names/emit_union.rs`) is an `Emission`: it reports a defect
of the emitter, not of the drawing.

## Why, as far as is known

The 50 are the orders in which two of the rims at the two heights are joined
before `m` arrives. The join leaves one straight edge from `z = 1` to
`z = 1 + 0.3ε`, and `m` cuts that edge. Its wall is shallow, so the corner stands
up to `0.3ε/sin θ` from where it cuts the member's own rim: 14.3ε of the 57.3ε
at 0.3°, by the printed coordinates. The naming then looks for the corner on the
member's edge and does not find it there.

Not confirmed by switching the join off; the fork's next probe does that. If a
join only at the operator's end cures it, this row closes with that change.

**Closes when** the four angles name alike in every order, or refuse alike.

## Some shapes give two tables instead (2026-12-25, PR 10872's review)

Over random shapes of this kind, some publish two tables over their member
orders, in silence, on main and on PR 10872 alike. The finished bodies
themselves differ by order: a corner stands at 0 in some and about 30ε away in
others, so each table fits its own body. The cause is in the fold, and no reader
of the names can cure it.

One of them, at ε 1e-6, a union in 24 orders:
- `p` = an L, plan `(-3,0) (5,0) (5,4) (0.5,4) (0.5,1.5) (-3,1.5)`, `z` in `[0,1]`;
- `n` = `[-4,4]×[1.5,2.5]×[0.6,1.9]`;
- `m` = a prism over `y` in `[-1,2]` with the xz section
  `(0.118031627,0.998) (1.5,0.998) (1.5,1.002) (0.881968373,1.002)`;
- `q` = `[3,6]×[2,5]×[0, 1+0.3ε]`.

In the orders `n,q,p,m`, `q,p,n,m` and `q,n,p,m` the corner stands at
`x = 0.5 + 28.6ε`, and the left piece cites `n`'s wall `y = 1.5` as well. In the
other 21 it stands at 0.5, and the piece does not.
