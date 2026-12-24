---
id: the-walk-carries-only-what-is-known-and-fillet-takes-from-and-to
kind: unit
title: The walk carries only what is known; fillet(from, r, to) and arc_onto(target, dir) replace the fillet family and every owed state
status: parked
opened: 2026-12-08
priority: P1
cost: X
points: 40
blocked_on: [arc-to-gains-the-end-mode, continue-to-and-the-bare-leg-end-rows-retire, tangent-arc-to-retires-into-arc-to-end]
refs: [a-plain-fillet-might-give-way-to-fused-fillet-verbs, collinear-pieces-at-a-smooth-joint-may-merge-at-lowering, a-close-to-start-lists-a-leg-it-never-draws]
---


Parked until `[ev]` PR 8631 is signed off and SMOOTH's three units below land. Builds the rulings recorded in `docs/PATHS-DESIGN.md` §2 by `[ev]` PR 8631 (Ev, 2026-12-08). Read §2's "The state is what is known so far about …" paragraph, the Fillet section, §2a item 6, §4 item 1 and §5 Representation first: they are the spec.

## What changes

- **The state.** A tip is one of five shapes plus `Closed`: plain point, the start's absolute bearing, leg end, an absolute bearing at a leg end, a relative bearing. The outgoing bearing is unbound, absolute (`.angle`, `.toward`) or relative (`.tangent()`, `.cusp()`, `.turn(δ)`), bounded by the incoming slot (`Outgoing<Absent>` = {Unbound, Absolute}); the joint (smooth, reversed, corner) is a value of the bearing. The entry is one value, `start(p)`, replacing `Open`, `.at` and `.to`. The two shapes with no incoming bearing are the start's by type: only `start(p)` and a director on it construct them. The outgoing mode lives in the type, and `DynTip` has exactly these arms.
- **The walk carries that state and nothing else.** These are deleted from the types, not left empty:
  - `Walk::pending` and `Pending`;
  - `Walk::resolve` and `Walk::land`;
  - `Walk::bound_arrival`, `Scheduled::trails` and `Core::bound_run_out`;
  - `Core::pending`;
  - `Walk::onto_start_drawn`;
  - `Settles::Retrim`, `Due::Retrim` and `Core::first_seg`;
  - `FilletConstruction::arrival`;
  - `Incoming::arm`;
  - `Core::junction` (`PendingJunction`);
  - `first_leg_arm`;
  - the walk-time `continues` (`Walk::last`, `Schedule::continue_the_one_joint`).

  The step table is keyed on the state alone.
- **Verbs.** `fillet(from, r, to)`, with `Ahead`, replaces `fillet`, `fillet_arc`, `arc_fillet`, `arc_fillet_arc`, `FarEndTo`, `CloseTo` and the arrival binders. Its arrival is `Line::along(dp)`, `Line::ends_at(p, dir)` or `Arc::Center | Radius | Via`. `arc_onto(target, dir)` takes the direction inside the target.
  - **Removed states:** the arrival and onto states (`RadiusArrival*`, `ViaArrival*`, `ArcOnto*`).
  - **Removed refusals:** `ArcLegOnOpenFillet`, `ArcLegOnBoundArrival`, `FarEndAnchorWithoutFillet` and `SeamRetrimsArcFirstSide`.
  - **The seam fillet** `along(Start)` draws its own straight to the entry vertex.
- **Checked rows.**
  - `line_to(q)` is allowed from any tip whose outgoing bearing is bound.
  - `Bulge`, `Via` and `Center` arcs, `arc_onto` and a fused incoming arc are allowed at a bound bearing and refuse with `DepartureOffDirection`.
  - The junction check runs at the piece leaving the corner, using that piece's own arm. The seam check uses the arriving leg only. Validation reads the lesser of the two legs' arms, so the two would disagree beside a short leg: `the-pages-walk-reads-a-joint-over-one-arm-and-validation-over-the-lesser-of-two` is Ev's choice, and comes first.
- **Pieces.**
  - `along` draws RunIn and Arc. `ends_at`, the arc arrivals and `along(Start)` draw RunIn, Arc and RunOut.
  - Every piece is filled at its own step. `RoleList` is keyed on the step's written form.
  - `continues` is read off after the close by the whole-loop lowering; its one reader is `ProfilePartition::add_loop`.
- **Editor.** `AlongTrace` names its own face and crossing (`trace.rs` stops carrying `reached`). `Start`'s direction after a plain-point entry is the §1b read `Heading { first piece }`.
- **Surfaces.**
  - Python: `fillet(from_, r, to, /)`, the `Ahead` token, and `Line.along` / `Line.ends_at` / `Arc.center` / `Arc.radius` / `Arc.via`. The `PathRadiusArrival*`, `PathViaArrival*` and onto classes are deleted.
  - GUI: one `Verb::Fillet`, with `from` and `to` pickers. `fresh_step` seeds a complete `to` from the prefix replay's tip.
- **Saved documents** are not migrated (LQ7a). The goldens and `tests/corpus` are re-blessed, and the PR lists what moved. The far-end side's name moves from `{to-step, Leg}` to `{fillet, RunOut}`.
- **Docs that describe the code** change with it:
  - `crates/editor-core/src/names/README.md` (the N1 role bullets and the wall example);
  - `crates/profile/README.md`;
  - `docs/GUIDE.md`, `docs/guide/north-star-audit.md` and `docs/guide/examples.md`;
  - `pncad.pyi`;
  - the `schedule.rs` and `order.rs` module docs.

## Done when

- The types above no longer exist. A grep for each name finds none outside the PR's own list of retirements.
- No public function other than `start(p)` and the directors on its result returns a plain-point or written-over-plain tip type (a compile-fail test, or a reviewed list of constructors in the PR).
- A property test checks, for every pair of a state and a step form, that the step's admissibility and role list are a function of those two alone. It is keyed on `Verb::ALL` and the state enum.
- The rounded square has 9 pieces (two per interior fillet, three for the seam fillet, whose RunOut meets the first RunIn at the entry vertex), every `along` fillet ends at a leg end (`.tangent()` carries on), the stadium closes by `.tangent().arc_onto(StartArrivesTangent)`, and the rounded ring closes by `along(Next)`.
- **Independent audit (Ev asked for this, 2026-12-08).** After the build, a reviewer who was not on the build reads the walk, the replay and the editor's chain resolution. They are given the §2 principle and not the build's own account. They list every field, flag or remembered value carried beside the state, and every place a step reads earlier drawing or writes an earlier piece. The findings go in the PR. The unit does not close while any finding stands that the principle forbids.
- Every existing suite passes, with the re-blessed goldens listed.

## Sequencing and ground

- It waits on SMOOTH's `arc-to-gains-the-end-mode`, `continue-to-and-the-bare-leg-end-rows-retire` and `tangent-arc-to-retires-into-arc-to-end`.
- SMOOTH's `the-fused-verbs-take-end-and-radius-at-every-directed-tip` and `a-tangent-tip-is-its-own-state-and-line-to-is-checked-from-it` are reshaped by this ruling: there are no separate fused verbs, and `line_to` is checked from any bound bearing. Announced on smooth's log.
- It crosses PROFILE's `crates/profile/src/path*`, BORDERS' and TALLY's `eval/`, DOCTAIL's and SELFREF's `program.rs`, TRACE's `trace.rs`, PYDOOR's `crates/pncad-py`, and CHROME's and VSEAM's `viewer/src/sketch.rs`. It is persist ground: announce on the away channel before landing.
- Priced at 40 points by hand: three cuts across eight programs' ground, a persisted step-set change with re-blessed goldens, and two surfaces. Cut it into units before dispatch. The verb collapse and the state types are one cut, the levers and checked rows another, and the surfaces a third.
- Review: dual FULL on Opus 5.5 (Fable unavailable).
- `a-close-to-start-lists-a-leg-it-never-draws` closes with it, since `CloseTo` is deleted.
