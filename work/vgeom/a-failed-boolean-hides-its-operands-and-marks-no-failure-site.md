---
id: a-failed-boolean-hides-its-operands-and-marks-no-failure-site
kind: issue
title: viewer: a failed boolean draws nothing, so its operands disappear, and the failure site it names is not marked
status: closed
opened: 2026-11-22
priority: P1
cost: H
closed: 2026-12-01
---

**Ev reported this** (in chat, 2026-11-22): "when a boolean fails, it'd be cool if the parts did not disappear but instead highlighted where the problem was".

`Picture::of` / `pieces` (`crates/viewer/src/world.rs:451-478`) draws a boolean as itself, and only `Assemble` expands into operands. A failed boolean therefore draws nothing, and its operands, which it consumes, are not drawn either (`crates/viewer/src/display.rs:304`: "did not evaluate, so there is nothing of it").

Many `topo::BooleanError` variants already carry a site in operand-local keys, for example `CurvedBooleanUnsupported { operand, face: FaceKey, kind }` (`crates/topo/src/boolean/mod.rs:2973-2980`), `DegenerateTorus { operand, face, .. }`, and `PoisonedCarrierDatum { pair: [(Operand, FaceKey); 2], .. }` (`:3479-3485`). But nothing returns the cited entities uniformly (`impl BooleanError` at `:4802`, `kind()` at `:5043`, `:5142`, `:5171`). The evaluator wraps the error bare (`EvalError::Boolean(BooleanError)`, `crates/editor-core/src/eval/mod.rs:1575`), where `Blend` translates its edge to a `StableName` (`eval/mod.rs:1564-1573`). The viewer marks no refusal site for any op.

Three pieces:

1. The viewer draws a failed boolean's evaluated operands, styled as the failed node's inputs, in place of nothing. This needs a ruling on how that reads beside the D-rules on what a node's picture is, hence `design: true`.
2. The kernel adds a `BooleanError` accessor for the faces, edges or points it cites. This is TOPO's ground.
3. The evaluator translates those to stable names as `Blend` does, and the viewer marks them with the held-pick mark lanes (`crates/viewer/src/marks.rs`).

Pieces 2 and 3 need kernel rows filed by whoever specs this one. The words half is `a-failed-boolean-says-so-only-in-its-tree-row`.

## Weighed (2026-11-25)

Two designers agreed on the shape: the hiding rule reads the landed
run (a body is intermediate only while every reader has a value), the
bodies a no-value node reads are drawn as stand-ins with a mark of
their own, and one uniform site (stable names, each with an optional
point) is translated by the evaluator from a kernel accessor and lit in
a site lane of its own. Scope is every body-consuming node, not only
booleans. They split on whether the stand-in rule is stated in GQ2 or
only in the viewer README. Put to Ev on the `vgeom/ev-failed-picture`
PR. Kernel and evaluator rows are filed once Ev rules.

## Ruled (2026-11-30)

Ev approved PR 7761 as diffed ("looks good!"): the stand-in rule is
stated both in GQ2 and in the viewer README. The row is now a build in
three pieces: the picture (intermediacy reads the landed run; stand-ins
drawn with their own mark; hover names the node), and the site, which
needs `boolean-error-names-the-entities-it-cites` (kernel) and
`a-node-failure-carries-its-site-as-stable-names` (evaluator) before the
viewer's site lane can mark it.

## Picture half landed (2026-11-30)

PR 7925: intermediacy reads the landed run (`world::RunStanding`), and
the bodies a reader with no value reads are drawn as stand-ins, with
the `Theme::stand_in` mark and a hover that names the reader. What
remains is the site mark, after
`boolean-error-names-the-entities-it-cites` and
`a-node-failure-carries-its-site-as-stable-names`.

## The evaluator's site (2026-12-01)

`a-node-failure-carries-its-site-as-stable-names` landed the site the
viewer's site lane marks (PR 7944: `NodeErrorKind::site()`, `SiteEntry`,
`SiteOn`). Each entry is an entity of a drawn stand-in, by its stable
name, or is said unnamed with a reason, so the lane says it rather than
lighting nothing.

A cited solid or shell arrives as its faces, a loop as its edges and a
half-edge as its edge. The mark lights those faces and edges, not "the
solid". An entry on the accumulation before a fold step
(`SiteOn::Accumulated`) or on a body the node was building
(`SiteOn::Built`) lies on no stand-in, and the lane says it.

## Closed

The site lane landed in PR 7997 (`vgeom/site-mark`), so all three pieces
are now in:
- the picture half (stand-ins), PR 7925;
- the evaluator's site, PR 7944;
- the viewer's mark, PR 7997.

What the viewer's mark does:
- `marks::site` walks every failed node and lights each named
  `SiteOn::Operand` entry on every drawn, unhidden part carrying that
  operand's read (`Evaluation::body_read_of`), whichever reader the
  part answers as a stand-in:
  - faces through `FLAG_SITE`;
  - edges, and vertices as crosses, in `EdgeLane::Site`;
  - each in the theme's `site` tint, which holds apart in all three
    palettes, under the probe and the focus too.
- The mark is taken once a frame (`ViewerApp::sync_scene`); its legs
  are drawn under the frame's display, so a free-move preview moves
  them.
- Hover names every failure a lit entity is the site of
  (`marks::site_said`).
- The failed row says every entry (`tree::site_lines`), and why a named
  one lights nothing: hidden, not drawn, the whole body, or not on the
  drawn body (`marks::Unlit`, `marks::say_unlit`).

Two rows carry what is left:
- `a-blend-refusal-citing-a-face-has-an-empty-site`;
- `a-site-point-is-said-and-not-drawn`.
