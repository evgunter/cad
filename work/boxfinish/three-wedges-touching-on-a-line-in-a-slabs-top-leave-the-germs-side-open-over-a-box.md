---
id: three-wedges-touching-on-a-line-in-a-slabs-top-leave-the-germs-side-open-over-a-box
kind: issue
title: Two or three wedges that touch on a line in a slab's top leave GermOrderRead::Side open over any box, and at the nominal too
status: dispatched
opened: 2026-12-26
priority: P1
cost: M
---

**Found** driving PR 11747's documents. The slab is a prism over `x` in [-1, 5], `y` in [-0.5, 1],
6 m long. Three wedges stand on the line `x = 2, y = 1`: (2, 1), (1.5, 1.5), (1.5, 0.5) and (2, 1),
(2.5, 0.5), (2.5, 1) along its first metre, and (2, 1), (2.75, 0.5), (2.75, 1.25) from 0.5 to
1.5 + `s`. They are united in turn, and the lump is met with the slab.

Over `s = 0 ± 1e-6` and `± 1e-3` no leaf of sixteen certifies. The intersection leaves
`topo::GermOrderRead::Side` open, four times, and nothing else. `slab ∩ lump`, which asks nothing that
PR 11747 added, leaves it open six times. It is the same where the line moves with `s`.

`work/onehome/a-leaned-zero-reads-germs-far-apart-in-direction-as-one-line.md` is about the same
reading. **Not traced** which two germs these are.

**Done when** the document certifies over `± 1e-3`.

## The least pose, and one cause (2026-12-27)

An L, corners (0, 0) (4, 0) (4, 3) (2, 3) (2, 1) (0, 1) and 2 high, cut by the plane through its inner edge
at (2, 1) with normal (-0.15, 1, 0). It builds, and leaves `GermOrderRead::Side` open twice, at `f64` and over a
box of no width alike, on main and with the split's corners undivided. So no box of a plane that passes an
inner edge into the solid on both sides certifies.

The plane's trace on the floor runs straight on through the corner, so its two germs there are opposite. `place`
(`crates/topo/src/star/order.rs`) reads the sine of the two by `decide_nonzero`, whose zero is an escalation,
then finds by their sense that they are opposite and drops it (`Place::Opposite`). The zero was the answer,
and stands on the record as a refusal.

**A cure to try**: decide the sine, and take its zero as read where the sense says `Opposite`; it refuses only
where the germs lie along each other. Whether it cures the wedges is to be driven.

## Two wedges, and the cause (2026-12-27)

Two are enough. The slab less C, (2, 1), (1.5, 1.5), (1.5, 0.5), and F, (2, 1), (2.5, 0.5),
(2.5, 1), both over z in [1, 2] + `s`, builds over `s = 0 ± 1e-3` with the decisions and the names
that it has at each member
(`a_crest_keeps_its_names_and_its_record_as_the_wedges_grow`, `crates/editor-core/tests/`). The
drive certifies no leaf. The subtract leaves `topo::GermOrderRead::Side` open nine times, and as
often at the nominal. The first margin is an exact zero, `[0, 0]` and proved so
(`ZeroWord(1)`), refused for a question that wants a sign.

Read from the code: `order_sine` (`crates/topo/src/star/order.rs`) asks `decide_nonzero`, and takes
the refusal at a decided zero for its answer that the two germs lie on one line. The answer is
used and the refusal stays on the record, so a drive that asks for no open question refuses the
leaf. A reading with three answers would leave none. That moves the record of every boolean that
meets two germs on one line, so it is a unit of its own.

Not cured by `boxfinish/probe-whole-corners` (`0ed1a5cfd94`, corners no longer divided at a
direction that the kernel chose): the same nine there, and ten where one wedge ends inside the
other's length.

P1 since an everyday cut by two parts that touch along a line certifies over no box.
