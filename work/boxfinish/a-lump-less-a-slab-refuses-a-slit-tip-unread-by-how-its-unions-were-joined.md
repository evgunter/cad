---
id: a-lump-less-a-slab-refuses-a-slit-tip-unread-by-how-its-unions-were-joined
kind: issue
title: A fate cut refuses TipUnread on a ring that turns back at a slit's tip and at a spur, since only the sum of its half-turns is read
status: closed
opened: 2026-12-25
closed: 2026-12-28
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

## Traced (2026-12-27, on main 8ecefde7ed2)

In both documents `tip_wraps` meets a ring with **two half-turns, one each way**: 17
straight runs in 11121, 12 in 11804. One is a tip, which the face wraps, and one a
spur, which holds nothing. It reads the loop's other corners' turns and so the sum
of the half-turns, which is 0 here, and says which they are only where all turn
one way. So what is missing is a reading of each half-turn by itself.

**The guess above was right about the order.** Turning the join of the fourth union
makes the subtract build in both documents, and of the fifth in 11804. None of
the turns tried of the others does (by 1, 2, 3 and 5). That union's own body is the same, face for face, in 11121,
where it was compared. So the order decides whether that ring arises, and not
whether it is read.

PR 11747 rebuilt the code beside it and did not take this.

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

## 2026-12-28 — each corner is read by itself

The least document's ring turns back at `(0.5, 2)`, between two lobes that share the stretch to
`(1, 2)`, and at `(0, 2)`, the end of a slit. One half-turn each way, so the sum says neither.
`tip_wraps` (`crates/topo/src/boolean/fate.rs`) asks one corner instead, on the stretch that its two
bounds share: it is a tip exactly where the loop's other runs leave the face on both sides of the stretch
beside the corner. Its doc has the rule, and where it is silent: a second slit along the same stretch
with the face on both sides, which no body of the sets below comes to.

- The least document builds `lump ∩ slab` at 29/96, as `slab ∩ lump`, and is a row
  (`a_loop_that_turns_back_at_a_slit_and_at_a_spur_is_cut`).
- `wlong/11121` and `wlong/11804` build. Of `wlong` 0 to 800 and 10000 to 10800, 16,330 answers, main
  refuses 18 by this name: 13 build, and 5 go on to `CarryRefused`. No other answer moves.
- Of 8,000 drawn lumps of three or four wedges against a slab, 5,635 reach the operations and main
  refuses 8 by this name: 6 build, and 2 go on to `CarryRefused`.
