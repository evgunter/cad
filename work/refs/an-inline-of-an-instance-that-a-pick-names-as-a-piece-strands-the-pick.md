---
id: an-inline-of-an-instance-that-a-pick-names-as-a-piece-strands-the-pick
kind: issue
title: an inline of an instance that is a piece of an assembly leaves every pick of that piece naming nothing
status: open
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

**A split does the same** (2026-12-29, run on main and on PR 11250's branch).
Of a kept `⊔(x, y)`, `x` goes into the part: the split returns `Ok`, and a pick
whose path starts at `x` then names no piece at step 1. The cure is the same.
