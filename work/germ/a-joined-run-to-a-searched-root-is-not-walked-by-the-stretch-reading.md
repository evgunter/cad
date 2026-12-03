---
id: a-joined-run-to-a-searched-root-is-not-walked-by-the-stretch-reading
kind: issue
title: A span end's run joining a root a search found, or several roots, is not walked by the stretch reading: the reading walks a run at T over Body<T>, and the run is on the value channel
status: open
opened: 2026-12-03
---


## Finding

Filed by GERM's lane `germ/u4d-spline-arms` (PR 8019), at the merge of
SPLICE's PR 8039. This is a design fork for designers, not a fix to make
in a lane.

Under ruling C, a joined meeting (`OnSpan::Joined { end, run, several }`)
carries its run on the value channel, and its one root's place is a
`Place<T>`: `Solved { t, point }` from a closed form, or `Proposed` from a
search, which holds no `T` (DUAL-DESIGN DL5.3).

8039's `face_reading::joined_on_face` reads a run the ball guard does not
clear through `carrier_touch::Walk::read_run(y, face, surface, span, run:
(T, T), band)`, and then reads the root at `T`. That walk runs over the
`Body<T>`:
- the boundary pass, `geom_brep::curve_face::located_stretched`, over the
  face's edge spans at `T`;
- each run's foot placed by `contain::placement_on_carrier(y, face,
  Point3<T>)`.

The interim (ruling D, orchestrator, 2026-12-03), at
`crates/topo/src/boolean/face_reading.rs` `joined_on_face`:
- **A solved single root** rebuilds the run at `T` exactly, as the hull
  of the end's parameter and `t`, which is the run `cross` hulls. It is
  read as 8039 reads it.
- **A proposed root, or several roots**, whose run the ball guard does
  not clear, refuses as `PoseRefusal::Unbuilt` with the route
  `JOINED_RUN_UNWALKED`, which names this issue. Several roots are here
  because the meeting carries only the first root's place, so the run's
  far end has no `T`.

That gives up 8039's reading for searched roots (the spline composite,
the line × spline chart, the bisected conic × quadric/torus doors) at a
joined end the trim reaches, and for several roots joined to one end.

## The candidate designs

- **A: read the run inside `Place::decide`.** The closure gets the root's
  `(t, point)` at `T` and rebuilds the run as the hull of the end's
  parameter and `t`. It walks it with `read_run`, and hands back only a
  selection. That is the door's own purpose: a reader that only decides.
  - Cost: the closure must answer a sealed `Selection`.
    `RunOutcome`, `JoinedRead`, `BooleanError` and `BoundaryRefusal` are
    not selections. Either the reading is encoded into the sealed set (a
    `Result<Option<bool>, Indeterminate>`, plus `&'static str` reasons,
    which the seal would have to admit), or the seal admits a topo
    type, which the seal exists to forbid.
  - Several roots still need the far root: the meeting would carry it, or
    the hull would be rebuilt from every joined root's place.
  - At a dual the walk sees the iterate's tangent, and only answers leave.
- **C: port the walk to the value channel.** `read_run`, `stretch_reading`
  and `located_stretched` would run on `T::Value`, over the face's
  boundary lowered by `value_view`, with a value-channel placement of a
  run's foot.
  - Cost: there is no `Body<T>` lowering and no value-channel
    `placement_on_carrier`. Either one is a large change in
    `contain`/`live`.
  - It is the shape most faithful to the census ruling: the run's readers
    only decide, so the run is on the value channel.

Rejected:
- **B: a `T::Value → T` constant door** (`Real::from_value`). It is a new
  re-entry door, which DL5.3 and the from-f64 gate exist to keep narrow,
  and adding it changes a ratified decision (Ev's call).

## Rows

- `face_reading_rows::a_joined_run_to_a_searched_root_near_the_trim_refuses_as_unbuilt`
  reaches the interim's refusal with a searched root.
- Whatever design closes this should turn that row into an answer, with
  an oracle.
