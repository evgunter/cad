---
id: a-fixture-digest-pin-moves-on-a-debug-respelling
kind: issue
title: A fixture::digest pin goes red when a geometry type's Debug spelling changes, with no value moved
status: open
opened: 2026-11-22
priority: P3
cost: M
---


`fixture::digest` (`crates/editor-core/tests/fixture/digest.rs`) feeds
geometry in through `Debug`. A change that only respells a type,
such as PR 7131's `Plane { origin, normal, u_ref }` to
`Plane { frame: Frame { origin, axis, u_ref } }`, moves every digest
that walks a plane. Those reds fall outside each pin's stated *Breaks if*.
The kite moat's pin (`split_pinch_keeps.rs:1606-1616`) was red for
that reason alone. PR 7400's STYLE review established this by dumping
the digest's chunks on both sides of 7131: the dumps differ in 227
lines, all of them `Plane` respellings, and each side is byte-identical
to the other after rewriting into the old spelling. The doc at
`fixture/digest.rs` does not state this cost, and no one owns a
respelling map. Every future `Debug` change on a geometry type
therefore costs a hand bisect.

The fix could digest point bits and curve parameters directly instead of
their `Debug` text, or keep `Debug` and state the cost where the doc
says geometry enters. Either way, the choice belongs to whoever owns the
fixture.

The same pin caught a real value move later. PR 7411 (`3547fe5764`)
changed `plane_offset` to a `Dot2` read. That moved 102 of the 2061
chunks: 96 certificate `max_residual` readings, 2 vertex bits and 12
plane–plane line chunks. Every move was toward the exact value. PR
7597 re-pinned it to `0xfe07_0805_06b3_9e32`, with the evidence on
`main-red-the-kite-moats-digest-moved-in-value-at-pr-7411`. Telling
the two kinds of move apart took a chunk dump and a Python replay
against exact fractions. Any fix should keep the value channel and
shed only the spelling channel.

**PR 7501 narrowed this** (`43bbb7277f`, ciw/census-digest-goldens).
`fixture::digest` now reads a `Debug` through `canonical`, which keeps
every value and type name and drops field names. It feeds no arena keys
or mint ids, and reads `max_residual` only as finite or not
(`fixture/digest.rs:48-56`). That changed every digest. The kite moat
moved to `0x5533_9c14_5231_454e` on 7597 and no value moved (U15's
bisect, runs 45260170421 and 45260183312).

What remains of this row is a restructure. 7131's respelling nested a new
type (`Plane { frame: Frame { … } }`), and type names are still fed, so
a change of that shape would still move every plane digest. The row's
fix narrows to stating that cost in the doc, or to dropping type
nesting as field names were dropped. Since 7501, the 96 residual moves
from 7411 would no longer show at all. That is by design: the doc says
a change to a check's arithmetic moves no digest.

**The same channel reaches names and resolutions, and adding a field
counts as a respelling there too** (PR 8505, REPEAT,
`a-profile-piece-name-carries-its-member`). `ProfileEdgeRef::Piece` and
`ProfileVertexRef::Piece` gained a `member` field that is empty outside
a block. The derived `Debug` printed `member: []`, which `canonical`
keeps, because it drops field names but not values. No value moved,
but four pins went red: `seat4_verb_lowering`'s and
`seat8_split_lowering`'s committed evaluation digests (through
`fixture/digest.rs` `named`), `m4_pr4_ci::diagnosis_corpus_is_golden`
(its own `{res:?}` FNV) and `asm2b_multisolid` row 5. To keep them
still, the PR had to hand-write a production `Debug` (`piece_debug!` in
`names/role.rs`) that omits an empty member. So the cost is no longer
confined to geometry types. Any field added to a type that a name or a
resolution holds moves these digests, and the way to keep them still
is to bend production `Debug`. A fix in this row's direction would let
a name enter the digest through its wire text or its content key, not
its `Debug`. That would also cover the name-side pins, which do not go
through `fixture::digest`: `m4_pr4_ci.rs` and `asm2b_multisolid.rs`.
