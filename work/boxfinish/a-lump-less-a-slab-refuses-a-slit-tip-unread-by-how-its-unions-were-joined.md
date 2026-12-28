---
id: a-lump-less-a-slab-refuses-a-slit-tip-unread-by-how-its-unions-were-joined
kind: issue
title: A lump of wedges less a slab refuses that a slit tip is unread, where main builds it, by the order that an earlier union was joined in
status: open
opened: 2026-12-25
priority: P1
cost: M
---

**Found** by the last look at PR 11156, on `wlong/11121` and `wlong/11804` of
the generator on `review/join-order` at f4306f3148, lump ∖ slab, `f64`,
default ε. Main at 8cbdcbd95a builds both. PR 11263's head 6c1454f54e refuses
both, `BooleanError::SlitFaceGlued` with `gap: TipUnread`
(`crates/topo/src/boolean/fate.rs`, `tip_wraps`).

All 40 drawn orders of the subtract's own join refuse, so the order it takes
is not what decides. The likely cause is the order that an earlier union of the
lump was joined in, which is another there than on main. **Not traced.**

Main refuses 26 other operations of the same seeds by the same name, so what
the tip's reading lacks is main's too
(`work/cleavetail/slit-face-glued-has-no-witness.md`).

**Done when** the two build with the lump's unions joined in any order.

## 2026-12-26 — a least document of the same refusal, on main too

From the unit `a-fate-cut-touch-end-on-an-edge-of-its-faces-division-is-unplaced`. The slab is `y` in
[-1, 5], `z` in [-0.5, 1], `x` in [-1, 5], and the lump is three wedges, united in this order:

| `(y, z)` | `x` |
|---|---|
| (2, 1), (2.5, 0.5), (2.5, 1) | 0 to 1 |
| (2, 1), (1.5, 1.5), (1.5, 0.5) | 0.5 to 1.5 |
| (2, 1), (2.75, 0.5), (2.75, 1.25) | 0.5 to 1 |

`lump ∩ slab` refuses `SlitFaceGlued { gap: TipUnread }`; `slab ∩ lump` builds 0.302083 (29/96).

That unit places the ends of more cuts, so more operations come as far as this reading: 357 of the
113,350 of a small grid of such wedges, where main has 178, and 9 and 7 of 12,000 drawn each came to it. None of
them built before.
