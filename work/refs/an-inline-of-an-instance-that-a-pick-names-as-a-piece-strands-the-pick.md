---
id: an-inline-of-an-instance-that-a-pick-names-as-a-piece-strands-the-pick
kind: issue
title: an inline of an instance that is a piece of an assembly leaves every pick of that piece naming nothing
status: closed
closed: 2027-01-02
pr: 11500
opened: 2026-12-25
priority: P2
---


Found by PERF's fix pass on PR 10961. `x` instances a part, `u` is
`⊔(x, y)`, and a cut reads the pick of the piece `x` out of `u`. An inline
of `x` applies, and the cut then refuses with `NoSuchPiece { pick, at: 0 }`.

A pick is a path of reads (`VarDef::Pick { placement, of }`), and the piece's
key in `u` is the read of `x`. The inline re-points `u`'s member to the new
placement, whose read is another, and re-points the picks **of the instance's
own copy** (`refactor.rs`, `picks`), and no pick whose path names that copy
as a piece of something else.

Loud, and not the names' doing. Read as main's too: PR 10961 touches no line
of `refactor.rs` that handles a pick. Not run on main.

**Wanted:** each pick whose `of` holds the read of what goes is defined over
the read of what takes its place, as the member is.

A split does the same, and has a row of its own:
`work/refs/a-split-strands-a-pick-whose-path-starts-at-what-it-cuts.md`.

## Closed

Fixed for an inline by `MovedReads`
(`crates/editor-core/src/refactor/moved_reads.rs`): a step of a pick's path that
names the instance's copy is a read of it, and is written again as the member
is. Test: `a_pick_whose_path_passes_through_the_instance_is_kept`.
