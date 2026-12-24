---
id: adjacent-same-typed-arguments-are-the-same-swap
kind: issue
title: Adjacent same-typed arguments in viewer/src can be swapped without a compile error, at about six sites
status: open
opened: 2026-09-06
priority: P3
cost: E
---



PR #2055 names this class as its sweep's blind spot — *"same-typed
non-`bool` adjacencies (two `usize`, two `RecipeNodeId`), which are the
same class one type away"* — and stops there. A blind spot that is
named but never counted is not a negative result, and the count is not
small: parsing every `fn` header in `crates/viewer/src` for adjacent
same-typed parameters finds roughly a dozen, and the argument #2055
makes for `Outstanding` applies to each of them unchanged. Two of them
are worse than the `bool` pair the unit fixed, because their swap
survives further.

**The worst: two `[Expr; 3]` relayed positionally over two hops.**

    crates/viewer/src/combine.rs:453
    pub fn transform_node(input: RecipeNodeId, translation: [Expr; 3],
                          rotation_axis: [Expr; 3], rotation_angle: Expr)

    crates/viewer/src/session.rs:1825   fn add_transform(… same four …)
    crates/viewer/src/session.rs:1836   combine::transform_node(input, translation,
                                                               rotation_axis, rotation_angle)

A translation vector and a rotation axis have nothing in common but
their type. Swapped, the call compiles, the node is built, the
evaluator accepts it and the body lands somewhere plausible — a
placement is exactly the kind of output a reader checks by looking at
it, which is #2055's own "the chrome it produces is plausible"
argument. The relay means one transposition at either hop is enough.

**The others**, with their swap consequence, because the class has a
gradient and a fix pass should not treat it as flat:

- `session.rs:1785` `add_boolean(op, a: RecipeNodeId, b: RecipeNodeId)`
  — both seats are kind-gated to `Body`, so nothing catches a swap and
  `Subtract` is not commutative.
- `session.rs:1811` `add_split(target: RecipeNodeId, tool: RecipeNodeId)`
  — swappable, but caught: the gate wants `Body` then `Plane`. Worth
  recording as the shape that is already defended, not as a hit.
- `session.rs:1767` `add_revolve(profile, axis)`, `display.rs:335`
  `derives_from(doc, node, source)`, `session/refuse.rs:344`
  `self_instance(open: DocumentId, id: DocumentId)`.
- `platform.rs` `prefs_path_in(config_home: Option<&OsStr>,
  home: Option<&OsStr>)` — swapped, preferences are written under
  `$HOME/pncad/` or `$XDG_CONFIG_HOME/.config/pncad/`, and the
  test row at `crates/viewer/tests/prefs.rs` names its two readings
  positionally the same way the chooser row does.
- `pickindex.rs:422`/`459` `address(node, body: u32, position: usize,
  flat: usize)`, `bounds.rs:376` `midpoint(valid: f64, invalid: f64,
  …)`, `camera.rs:980` `clamp_distance(distance: f64,
  scene_radius: f64)`, `sketch.rs:1000` `arc_points(radius: f64,
  theta: f64, chord: f64)`.

## The test used

`rg` cannot read a multi-line signature. Every `fn` header under
`crates/viewer/src` was parsed, its parameter list split at top-level
commas, and every adjacent pair with textually identical types
reported. **What it cannot match**: parameters separated by another
argument, positional tuple-struct and struct-variant construction
(`Node::Boolean { op, a, b }` is field-named, but a tuple struct over
two same-typed fields is not), same-typed pairs behind differing
generic spellings that resolve to one type, and pairs whose types
differ but are freely inter-convertible.

## Two of this item's own blind spots, checked (#2055's fix pass)

Re-running the same parse with the gaps this item names, so that two of
the four are negative results rather than open questions:

- **Parameters separated by another argument.** One hit in
  `crates/viewer/src` over `bool`: `bounds.rs:323`
  `observe(&mut self, offset: f64, ok: bool, seed: f64, integral: bool)`
  — which also pairs `offset`/`seed` as `f64` at the same gap. A
  private method, and the two `bool`s are separated by an `f64`, so
  transposing them is a deliberate reordering rather than the
  adjacency slip this class is about. Recorded as a hit of the gradient's
  low end, not fixed.
- **Positional tuple-struct construction over same-typed fields.**
  Zero hits: no tuple struct in `crates/viewer/src` has two adjacent
  fields of the same type.

The other two blind spots this item names — same-typed pairs behind
differing generic spellings, and freely inter-convertible distinct
types — are unexamined and stay as stated.

Also, for the count: the full parse over `crates/viewer/src` reports 43
adjacent same-typed pairs, against the "roughly a dozen" above. The
difference is triage rather than disagreement — the extra hits are
mostly pairs whose order is intrinsic to the operation and carried by
their names (`segment_distance_px(a, b)`, `ray_segment_closest(a, b)`,
the `[f64; 2]` and `Point3` geometry pairs), which is the gradient this
item already says the class has. The dozen it lists are the hits where
a transposition would produce a plausible wrong answer.

## Update (2026-09-30, EDIT's PR 3497 fix pass)

`combine::transform_node` is gone: `Session::add_transform` builds the
node itself, naming the rigid step's components
(`Step::Rigid { translation, axis: rotation_axis, angle: rotation_angle }`),
and the kernel's public constructors take them by name
(`Node::transform(input, Step::Rigid { .. })`; Python's
`Placement.rigid` is keyword-only). The worst hit keeps one hop:
`TransformTool::op(translation, rotation_axis, …)` (retired: the Place tool, PR 8219) into
`SessionOp::AddTransform` and `Session::add_transform`'s own four
positional arguments, which are this row's.

## 2026-10-21 — re-banded

P1 → P3. A class of silent transpositions, none known to have happened: tooling and types that prevent silent bugs, P3's band.

## Update (2026-11-02, PLACING, branch `placing/bundle-editor-transform`)

The worst hit is gone: `TransformTool`, `SessionOp::AddTransform` and `Session::add_transform` retired, and the Place tool opens the placement editor, whose values are typed per freedom (`Coord`).

## What is left (2026-12-24, tracker clean-up)

`transform_node`, `add_transform`, `add_revolve(profile, axis)` and `add_boolean(op, a, b)` are gone, and `add_split` takes an operand and a plane of different types. Still two adjacent parameters of one type, where a swap would give a plausible wrong answer: `derives_from(node, source)` (`display.rs`), `self_instance(open, id)` (`session/refuse.rs`), `prefs_path_in(config_home, home)` (`platform.rs`), `clamp_distance(distance, scene_radius)` (`camera.rs`) and `arc_points(radius, theta, chord)` (`sketch.rs`).
