---
id: a-joined-run-to-several-roots-is-not-walked-by-the-stretch-reading
kind: issue
title: A span end's run joining several roots is not walked by the stretch reading where the trim reaches it; the meeting carries only its first root's place
status: closed
priority: P2
opened: 2026-12-03
closed: 2026-12-25
pr: 10816
---


## Finding

Filed by GERM's lane `germ/u4d-spline-arms` (PR 8019), at the merge of
SPLICE's PR 8039.

### The ruling this records (orchestrator, 2026-12-03)

Under ruling C, a joined meeting (`OnSpan::Joined { end, run, several }`)
carries its run on the value channel. The place of its root is a
`Place<T>`, and a searched root (`Proposed`) holds no `T` (DUAL-DESIGN
DL5.3). 8039's `joined_on_face` walks a run the ball guard does not clear
at `T`, through `carrier_touch::Walk::read_run` over the `Body<T>`.

- **A, taken.** `joined_on_face`
  (`crates/topo/src/boolean/face_reading.rs`) reads a searched root's run
  inside `Place::decide`. `walk_joined` rebuilds the run as the end's
  parameter and the root's, calls `read_run` as main does, and answers
  `Result<Result<bool, CrossWhy>, &'static str>`. That type holds no
  `T`, and the seal admits `CrossWhy` and `&'static str` for it. A
  solved root is read by `walk_joined` directly. A first interim, D,
  refused searched roots, and it reddened
  `end_rule_rows::the_spline_count_reads_a_joined_end_through_the_trim`;
  A answers it as main does.
- **B, rejected:** a `T::Value → T` constant door is a new re-entry door,
  which DL5.3 and the from-f64 gate keep narrow.
- **C, not needed:** porting the walk and its placement to the value
  channel.

### What stays unbuilt

A run joining **several** roots carries the place of its first root only,
so its far end, the hull of every joined root, has no `T` there.

- Where the ball guard does not clear it, the reading refuses it as
  `PoseRefusal::Unbuilt` with the route `JOINED_RUN_UNWALKED`, which names
  this issue.
- Main's 8039 reads it through `read_run` and answers `Vertex` where the
  run is off the face.
- No row reaches the case: the 243 rows of 8039's sets and this branch's
  end-rule rows pass on the merged branch.

**What it needs:** the meeting to carry its run's far root (a place
beside the first, or every joined root's), so the run is rebuilt at `T`
through the door as A does. Then a row with several roots joined to an
end near the trim.

- 2026-12-23 — P2, unbanded until now: no body or row reaches it, and it
  refuses typed.

## 2026-12-24: no reader needs the far root (branch `splice/joined-run-boundary`)

The face reading no longer walks a joined run from its root. It reads the run from the end, whose place the body has (`face_reading::on_the_run`), and splits the span where that run meets the face's boundary. One root or several joined to the end read alike, and `JOINED_RUN_UNWALKED` is gone. What this row asked for, the far root's place on the meeting, has no reader left. No row poses several roots joined to one end near a trim: none was found that `cross` answers so.
