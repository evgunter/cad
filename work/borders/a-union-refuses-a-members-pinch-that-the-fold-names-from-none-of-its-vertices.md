---
id: a-union-refuses-a-members-pinch-that-the-fold-names-from-none-of-its-vertices
kind: issue
title: Three wedges that meet at a point refuse their names as a kernel bug in two of six orders, since PR 11379
status: open
opened: 2026-12-27
priority: P1
cost: M
---

A union of a union refuses:

> a member of a union is pinched at a point, and the fold's name for a finished
> vertex there descends from none of the member's own

It is `PINCH_UNSAID` in `crates/editor-core/src/names/emit_union.rs`, which came
with b906677a050 (PR 11379).

## The document

Three wedges along `x`, each with a corner on the line `y = 2, z = 1`, united as
`(a + b) + c`. Two of them end, and one starts, at one `x`, or the other way
round. Each profile is in `(y, z)`. This is `wedge/14`:

| | `x` | corners |
|---|---|---|
| a | 0.5 .. 1.625 | (2, 0.5042124798226838), (2, 1), (1.4961744166015944, 0.4961744166015948) |
| b | 1.625 .. 2.5 | (2.393104108488652, 1), (2, 1), (2, 0.5481367005328179) |
| c | 1.25 .. 1.625 | (2.4725048529621185, 0.5274951470378815), (2, 1), (2, 0.34838927943266274) |

and `wedge/2070`:

| | `x` | corners |
|---|---|---|
| a | 1.25 .. 1.5 | (2, 1), (1.2286974625909488, 1), (2, 0.392040506382868) |
| b | 1.5 .. 2.5 | (2, 0.6151375707436594), (2.3804754151507885, 1), (2, 1) |
| c | 1.5 .. 2 | (2, 1), (1.4278960739614628, 0.4278960739614628), (2, 0.18033339743810317) |

Both refuse in the orders a, b, c and b, a, c, and are named in the other four.
a and b lie on two sides of `y = 2` and of the plane where one ends and the other
starts, so they touch only along the stretch of the edge there that both have,
and its top end is the point. `a + b` is the pinched member that c is united to.

## How often

Of 2,100 drawn documents (five to seven wedges, then a slab), **21 that were
named on 2026-12-26 at 00:42 UTC refuse so at 3dffda8e3f0**: 14, 136, 263, 314,
359, 480, 514, 763, 775, 803, 899, 940, 1095, 1369, 1404, 1485, 1711, 1845, 1892,
1971 and 2070. The same 21 do on PR 11263's branch. In the same time 13 that
refused came to be named.

**The refusal replaced a right name in all 21.** Each was cut down to the three or
four wedges that still refuse, and its table read on the parent of b906677a050
(f1fd798af82). The finished body has one vertex at the point: the last wedge's corner and both
of the pinched member's run together there. The name was the `Merged` set of
those three, each once, which is what N3 asks for.

## Not the row beside it

`two-members-tips-that-meet-on-a-joined-floor-refuse-their-names.md` has two
vertices from two members, brought together by a joined floor, and another
message. Here the two vertices are of one member, no floor is needed, and it is
`descended` itself that refuses: the fold's name for the finished vertex cites
neither of them. By reading,
and not traced: the fold names that vertex from c's corner alone, so `descended`
is left with none of `a + b`'s two, where the one finished vertex is both.

## Done when

Both documents are named in all six orders, with one table, and the 21 too.

Drivers `names.rs` and `pinch.rs`, their documents, and the scripts `red2.py` and
`rd3.py`:
`probe/ring-stack/` on `boxfinish/ring-probe-face-names`.
