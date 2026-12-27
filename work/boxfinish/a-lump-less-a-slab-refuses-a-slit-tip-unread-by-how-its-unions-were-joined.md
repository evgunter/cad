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

