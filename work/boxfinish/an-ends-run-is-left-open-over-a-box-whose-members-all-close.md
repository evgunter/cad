---
id: an-ends-run-is-left-open-over-a-box-whose-members-all-close
kind: issue
title: An end's run is left open over a box whose members all decide it, and keeps the leaf open
status: open
opened: 2026-12-26
priority: P1
cost: M
---


**`curve_pair::meet` answers over a box at `Sym<Interval>` and leaves `EndRunRead::Run` open beside the
answer, where every member tried decides it.** The reading is `run_on_curve`'s
(`crates/geom-brep/src/curve_face/carrier_distance.rs`), asked by `joined_to_ends`
(`crates/geom-brep/src/curve_pair.rs`): whether the run from an end lies in the zero of the other curve
all along. `Sym<Interval>` is the scalar at which a leaf is certified, and a leaf that holds an open
reading is not, so such a box stays open.

**Counted 2026-12-26** (on main at e0cfd50b5d2, ε = 1e-9), over 2,500 drawn pairs: a short arc whole in
the zero of a long line or arc, one of the two sliding or turning.

| members, of five, that leave it open too | boxes |
|---|---|
| all | 153 |
| two or three | 15 |
| none | 8 |

The answers agreed with the members' in all 176. Where a member leaves it open too no box about it can
close by this reading. The eight are the finding.

**A pose of the eight.** The unit circle about the origin, its angle from `+y` towards `-x`, over
`(-3.113178678366828e-5, 1.409391565476268e-5)`; and a circle of radius 2 in the same plane about
`(0, -0.9999999999589250, 0)`, over angles of ±0.5 from its zero direction. That direction is `+y` turned
by ±8.624178474699935e-6. The larger circle is the first of the pair.

**Not known**: whether a smaller box decides it, and whether any document meets it. Not looked at: a
line's run, splines, ellipses. The reverse is
`a-member-can-leave-an-ends-run-open-in-a-box-that-closes`.

**First step**: the pose above over halved boxes.

**Closes when** a box whose members all decide an end's run decides it as they do, or a smaller one does.
