---
id: path-recourses-spell-the-builders-methods
kind: issue
title: path refusals' recourses spell the builder's methods (.tangent(), line(len), Start.arrives_tangent()), which the viewer shows to an author who picks verbs
status: closed
opened: 2026-12-10
priority: P2
cost: E
branch: smooth/recourses
closed: 2026-12-25
pr: 11115
---


## Finding

(UX, from `adding-a-path-step-breaks-the-profile`.) The viewer shows
the kernel's path refusals verbatim on a profile's badge and in the
profile editor, and an author there picks verbs from a row's menu;
they never type a method. The junction-cusp refusal's recourse said
"author .cusp()" and now reads "declare a cusp (the `cusp` step)"
(`PathError::tell`'s `JunctionCusp` arm in `crates/profile/src/path.rs`),
which names the step every door spells its own way: `.cusp()` on the
builder, the `cusp` verb in a program and in the viewer's menu.

A sweep of the non-test prose of `crates/profile/src/path.rs` and
`crates/profile/src/fillet_recourse.rs` for builder calls finds the rest
of the class still spelling the builder:

- `path.rs` `PathError::tell`, `SeamArrivalOffDirection`:
  "(Start.arrives_tangent())" and "FILLET (.angle(theta).fillet(r).to(Start))".
- `path.rs` `PathError::tell`, `ContinuationTargetOffRay`: for
  `line_to(Start)` off its ray it says to move the target, which is the chain's own entry: what can
  move is the direction, or the point the leg leaves from.
- `path.rs` `PathError::tell`, `NonpositiveLeg`, for a target behind the
  departure: it speaks of a leg's negative length, where the author wrote
  a point and no length. It could say the point is behind the way the leg
  heads.
- `path.rs` `PathError::tell`, `NoCornerForFillet` (`CarriersTangent`):
  "author the tangency: .tangent()".
- `path.rs` `PathError::tell`, `ArcLegOnBoundArrival`:
  ".angle(θ).to(p).tangent() in place of .at(p).angle(θ)".
- `fillet_recourse.rs` `FILLET_TURN_INBAND_RECOURSE` and
  `FILLET_ANCHOR_TURN_RECOURSE`: "construct the tangency (.tangent())".
- `fillet_recourse.rs` `JUNCTION_TURN_LEVER`: "declare .tangent() in
  place of the director, or, where the leg aims itself,
  .tangent().line(len) or .tangent().arc_to(End { p })".
- `fillet_recourse.rs` `SEAM_TURN_RECOURSE`: "Start.arrives_tangent()".

Blind spot: the sweep read the two files' string literals for a dotted
call or `line(len)`; prose elsewhere in the crate (the `program.rs`
lattice `Refused` sentences name verbs by identifier, which is
door-neutral) and editor-core's own recourse texts were not read.

Tests pin several of these spellings
(`crates/profile/tests/arc_onto.rs`, `arc_fillet.rs`,
`path_property.rs`, `junction_turn_lever.rs`), so a rewording moves
them with it. `tangent_arc_to` and `continue_to` have retired, and
`JUNCTION_TURN_LEVER` offers their spellings after `.tangent()`; naming
each step by what it is, with its step name in parentheses ("declare
the joint tangent (the `tangent` step)", "a `line` after it for a
straight continuation") rather than by one door's call, would serve the
builder, Python and the viewer alike.

**`JUNCTION_TURN_LEVER` fits Python worse since PR 10860.** It tells a
Python author `.arc_to(End { p })`, where Python writes `.arc_to(End(p))`.
The spelling before it, `.tangent_arc_to(p)`, was valid in both.

## Met again in an exploratory drive (2026-12-23)

`JUNCTION_TURN_LEVER` is met on an ordinary profile (`drive.rs`, main at `0561d22df`): a slot's end, a
side that leaves an arc along its tangent. Points (0, 0), (30, 0), a tangent
arc to (30, 15), then `line to` (0, 15) and close. The refusal is shown three
times and says

> … if smooth, declare it: .tangent() (.tangent().tangent_arc_to(p) for an
> arc), or, to continue straight, .continue_to(p) or line(len); …

The menu's words for these are `continue smoothly`, `continue straight to`
and a length. None of them is in the sentence. The first one named,
`continue smoothly` before the same `line to`, is refused in turn ("the
LineTo verb is not a legal continuation of tip state DirectedIncoming"),
which `a-tangent-tip-is-its-own-state-and-line-to-is-checked-from-it` will
let build. `continue straight to` works. This was the longest stop in the
drawing of the profile.

```
window 1280 800
settle
click "Add"
click "New profile"
settle
click "m"
click "mm"
click "Add path loop"
settle
click "pick a verb"
click "start at"
settle
click "☰"
click "Insert step after"
settle
click "pick a verb"
settle
click "line to"
settle
click "10 mm"
type "30"
key Enter
click "☰" 1
click "Insert step after"
settle
click "pick a verb"
settle
click "continue smoothly"
settle
click "☰" 2
click "Insert step after"
settle
click "pick a verb"
settle
click "tangent arc to"
settle
click "☰" 3
click "Insert step after"
settle
click "pick a verb"
settle
click "line to" 1
settle
click "30 mm" 2
type "10"
key Enter
click "0 mm" 3
type "-10"
key Enter
click "☰" 4
click "Insert step after"
settle
click "pick a verb"
settle
click "line to" 2
settle
click "point" 3
settle
click "Start (close)"
settle
click "10 mm"
type "0"
key Enter
click "-10 mm"
type "15"
key Enter
settle
click "Extrude"
settle
type "8"
key Enter
```

## A bare leg end refuses `End` without naming its remedy (2026-12-24)

From the review of PR 10846, placed here by PR 10860. At a leg end,
`arc_to(End { p })` is refused with the advice to write `Bulge`, `Via` or
`Center`. The author almost surely wants `.tangent().arc_to(End { p })`.

The refusal cannot tell that `End` was the mode refused:
`ReplayErrorKind::Transition` holds the tip state and the verb only
(`crates/profile/src/path/program.rs`), and both sentences are made from
that pair, `Refused::recourse` (`Takes`) there and `Order::recourse`
(`Instead`) in `path/words.rs`, which the viewer and editor-core show. So
the remedy needs the refused `ArcMode` in the pair, or a clause that is
true of every bearing-taking mode: `End`, `Sweep` and `ArcLen` each need a
bound direction first. Python refuses it before the kernel, as a
`TypeError` from reading the argument (`PointSpec` in
`crates/pncad-py/src/py/path.rs`), whose text is a third place
(`test_paths.py`'s `test_an_arc_known_by_its_end_needs_a_bound_direction`
holds that it raises).

## So does every verb that takes a bearing (2026-12-25)

From `continue-to-and-the-bare-leg-end-rows-retire`. At a leg end, a
fused verb with `Radius`, `End`, `Sweep` or `ArcLen` is refused with the
specs that are legal there (`Center(Point)` and the rest), and not with
`.tangent()`. The remedy is the same clause: each takes a bearing, so a
direction has to be bound first. `line`, `fillet` and `fillet_arc` do name
it, since `Tangent` is in the list of what binds one
(`crates/profile/tests/arc_spec_census.rs`,
`a_bearing_taking_step_off_a_leg_end_is_refused_at_that_step`).

## A fused leg that aims itself has no smooth spelling offered (2026-12-25)

From the review of PR 11049. `JUNCTION_TURN_LEVER` is also what a fused
verb's refusal says at its opening junction (`arc_fillet` and
`arc_fillet_arc` with `Bulge`, `Via` or `Center` off a leg's end). The
spellings that it offers a leg that aims itself, `.tangent().line(len)`
and `.tangent().arc_to(End { p })`, are the sharp legs' own. The fused
one is `.tangent().arc_fillet(End { p }, radius)`, and no text names it.
