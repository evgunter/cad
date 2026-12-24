---
id: pncad-py-seven-doors-lack-field-projection
kind: issue
title: pncad-py: seven refusal doors still cross as tag-plus-message, with no per-variant field projection
status: closed
opened: 2026-09-01
closed: 2026-12-24
refs: [730]
priority: P3
cost: M
---

## From GitHub issue 1479

Opened 2026-09-01; 0 comments.

`crates/pncad-py/src/tags.rs` carried an unowned deferral in its module header — *"Full per-variant field projection (node ids, slots, operand roles) is deferred to the unit that binds the complete surface"* — naming no unit and no criterion. Re-derived against the tree (2026-09-01): most doors have since grown the projection, so what the sentence describes is now a **seven-door remainder**, and this issue is its owner. The header no longer defers; it names the seven and points here.

## What the surface looks like today

Doors that project every arm's payload as attributes, exhaustively, with every attribute present on every arm and `None` where inapplicable (so `getattr` never raises and a caller need not branch on `variant` first):

`tessellate` (`py/mesh.rs`), `readback` (`py/readback.rs`), `select` (`py/select.rs`), `evaluation` (`py/value.rs`), `literal` (`py/doc.rs`), `mate` (`py/mate.rs`), `assembly`/`product` (`py/assembly.rs`), `split`/`inline`/`update` (`py/refactor.rs`), `workspace` (`py/store.rs`), `checks`/`enforce` (`py/checks.rs`), `edit_err`/`declare_err` (`py/doc.rs`), `persist` (`py/doc.rs`, `py/store.rs`), `frame` (`py/place.rs`), `stl` (`py/mesh.rs`).

Doors that cross with `variant` and the message only:

| door | kernel type | payload a caller cannot reach |
|---|---|---|
| `path_err` (`py/path.rs`) | `PathError<f64>` | the offending radius/leg/angle scalars |
| `step_import` (`py/value.rs`) | `StepImportError` | entity id and line — **has a stated reason at the site** (all 21 arms are reachable and the id/line live in the prose), so it is the one door here that is already argued rather than merely unprojected |

## Why it is worth closing

The rule the crate states is that a typed exception's payload is attributes and its message is prose for humans. At these six-plus-one doors the payload is one string, so a caller that wants the offending slot, version or scalar has to parse the message — which is exactly what the tag exists to make unnecessary. Two of them are the most-raised doors on the surface (`edit`, `persist`).

## Shape of the fix

Per door, the shape the projected doors already use — a positional tuple from one exhaustive `match`, no wildcard arm, so an arm added kernel-side is a compile error rather than a silently unprojected payload. `py/readback.rs::readback_err` and `py/refactor.rs::split_err` are the two worked examples.

Not one unit: `EditError` alone is ~40 arms, and each door's attribute set is a piece of Python surface that has to land in `pncad.pyi`, the binding census and the stub tests with it. Take them a door at a time.

## Progress

- **2026-09-08, LIB-DOORS-2** (`work/lib/LIB-DOORS-2.md`): the
  `persist`, `frame` and `stl` doors project every arm's payload, each
  from one exhaustive match with no wildcard. Three rows left the
  table above. What remains is `edit` with `declare` (LIB-DOORS-1),
  and the two argued rows, `path` and `step_import`.

## Notes

- **The no-corner reason has no Python spelling (evidence added 2026-11-06, ROUND
  `round/turn-gate-names-its-factors`).** `PathError::NoCornerForFillet`
  crosses as `no_corner_for_fillet` only. Its `PathNoCornerReason`
  (`CarriersParallel`, `CarriersDoNotMeet`, and now
  `TurnWithinTolerance { sin_turn, align, lever, lever_of: TurnLever }`)
  is SHAPE in `crates/pncad-py/tests/test_binding_census.py`, and
  `TurnLever` is INTERIOR there. So a Python caller cannot tell tangent carriers from a
  turn that is zero at tolerance over a short lever except by reading the
  message. This is part of the `path_err` row above.

- `path_err`'s row is entangled with the `PathError` discriminant question (SMELL scan `D37`/`D39`): the kernel type carries no fieldless discriminant, so `crates/pncad-py/src/tags.rs::path_error_tag` hand-writes one. Projecting that door is worth doing after the discriminant exists, not before.
- The `variant` tag itself is present and exhaustive at all seven; nothing here is a drift-alarm gap.

## Home

`work/lib/` — the whole issue is the `crates/pncad-py` binding surface (its typed-exception payloads, `pncad.pyi`, the binding census), LIB's territory glob and charter.

## Question for Ev (2026-09-08, LIB orchestrator; `[ev]` PR)

The PAYLOAD half of the projection question (the arm half is asked on
`lib-per-arm-error-tags`). Six doors — `edit`, `declare`, `persist`,
`path`, `frame`, `stl` — cross as `variant` plus prose while every
other door projects each arm's payload as attributes, present on every
arm and `None` where the arm does not carry one (`readback_err` and
`split_err` are the worked examples). `step_import` is the seventh and
is already argued at the site.

- **(A) Ratify the rule and take the six as mechanical units, a door
  at a time.** "Every arm's payload is an attribute, every attribute
  present on every arm" is the crate's own stated rule; making it the
  ratified one means each door's attribute set is a mechanical
  consequence of the kernel enum (a positional tuple from one
  exhaustive match, no wildcard), landed with its stub, census and
  fixture rows — no per-door design conversation. `path` waits for the
  kernel-side `PathError` discriminant (SMELL D37/D39) as the issue
  notes. Recommended.
- **(B) Freeze attribute sets door by door** — each door's Python
  attribute names are surface Ev wants to see before they ship
  (`EditError` alone is ~40 arms). Six small `[ev]` PRs.
- **(C) Leave the six as tag-plus-prose** and say so at each site, as
  `step_import` does.

Recommendation: **(A)**. The attribute NAMES follow the kernel's own
field names, which are already Ev's design; what a unit decides is
only the flattening, and the worked examples fix that.

## Ruled (2026-09-08, Ev on `[ev]` PR 2196)

**(A)** — "A sounds good." The rule "every arm's payload is an
attribute, every attribute present on every arm" is ratified for the
binding; the six doors (`edit`, `declare`, `persist`, `frame`, `stl`,
and `path` once the kernel-side `PathError` discriminant lands) are
mechanical units, a door at a time or batched where the arms are few,
each landing the door's attribute set as one exhaustive match with its
stub, census and fixture rows. No per-door design conversation.

## Progress

- **The `edit` door is DONE** (LIB-DOORS-1). `EditError`'s 58 arms and
  `DeclareError`'s three cross with 21 payload attributes beside
  `variant`/`inner_variant`, present on every arm and on every raise
  site of the class. The row for both left the table above. What the
  door still does not carry is one arm's INNER word —
  `meta_unversioned`'s shape refusal — which is the arm half's
  question and has its own file
  (`meta-unversioned-arm-has-no-inner-word`).
- Four doors remain: `persist`, `frame`, `stl`, and `path` (still
  behind the kernel-side `PathError` discriminant, per Notes above).

- 2026-11-03 — moved from LIB to BIND by `git mv` when LIB closed, id and body unchanged; priced M (was legacy D) in the move (LIB had three P1 rows left behind 124 closed ones; its library-door rows went to PYDOOR, opened for them, and its tag, stub, census and projection rows to BIND; Ev, in chat).

## Closed (2026-12-24, tracker clean-up): merged into `a-python-path-error-carries-no-step-for-a-deferred-refusal`

The finding is carried in `a-python-path-error-carries-no-step-for-a-deferred-refusal` under "Merged from"; one lane would do both.
