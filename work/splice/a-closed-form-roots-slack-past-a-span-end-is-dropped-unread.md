---
id: a-closed-form-roots-slack-past-a-span-end-is-dropped-unread
kind: issue
title: a closed-form root's slack window past a span end is dropped unread by the end rule
status: open
opened: 2026-12-17
priority: P2
cost: M
---


Filed by SPLICE lane I, 2026-12-17, from PR 9508's sweep (implementer discipline §5).

## The finding

PR 9508 has the subdivision's slack window carry the root it holds (`half_angle::Located`). `cross::place_past` then reads such a window by the end rule where it lies wholly past a span end, so a root joined to that end by a run on the surface is the end's meeting.

Two more doors build the same window, a refused root's `t ± slack`, but carry no root on it. So where it misses the span, `finish_tracked` drops it through `on_span` as main did:

- `curve_face/conic_quadric.rs`, the first-harmonic arm's `conic_quadric_first_root_slack`: `Walked { windows: refused.roots … (t - slack, t + slack) … }`, one window per refused root;
- `curve_face/line_quadric.rs`, the cone arm's `line_quadric_cone_root_slack`: `(t - slack, t + slack)` for each root `cone_roots_read` does not hold.

No pose has been built where either answers "no meeting" at an end standing on the surface: this is unprobed, a blind spot named, not a measured defect. The shape is the parent's (`a-conic-arc-starting-on-a-torus-beside-a-crossing-reads-no-meeting`).

## What would close it

Either:
- a pose showing each door's window past an end on a decided run, and the door carrying its root on the window (`Located`, or a closed form's own record) for `place_past` to read;
- or a probe showing these slacks never miss a span end while joined to it.
