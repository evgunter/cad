---
id: the-python-facade-holds-code-that-is-not-a-call-to-the-rust-facade
kind: issue
title: The Python façade holds code that is not a call to the Rust façade: a rest is hand-assembled from a raw mate in Python and the viewer, with no façade gesture
status: closed
closed: 2026-12-06
opened: 2026-10-26
priority: P1
cost: M
refs: [5742]
---


## The rule

Ev, on PR 5742 (2026-10-26): "the python facade should never have code that's not just calling the rust facade, so it should be filed as a thing to fix." `pncad-py` is a projection of `pncad`. Any gesture, convention or decision it makes on its own is a second home: the viewer and a Rust caller cannot reach it, and it drifts.

## The instance that surfaced it

Resting an existing part on a face has no façade gesture, so each caller builds the raw `Mate { on, to }` and decides where the `Flip` goes:
- **Python:** `pncad-py/src/py/mate.rs:60-75` (the `Mate` docstring) teaches the rest as a flip on the target (`PoseDef.flip(PoseDef.plane(...))`), and Python authors write it that way by hand.
- **Viewer:** `viewer/src/placement.rs:718` builds the same mate itself and flips the target.
- **Sketch-on-face**, the one rest editor-core owns (`Recording::sketch_on_face` in `editor-core/src/edit.rs`), flips the copy. Only the viewer calls it now. pncad no longer re-exports it, and pncad-py's `Doc.draw_on_face` (`py/doc.rs`) draws a profile on the face's chart and places nothing.

- **The viewer's snap** (`viewer/src/session/snap.rs`, `snapped`) restates the value chart to write a fresh mate's values: the least turn onto the mated direction, the nearest orientation, the residual spin about the target's own direction, and which slides the mate leaves. That is gesture logic in the viewer. The façade rest gesture should own it, so the viewer and Python call one door. PR 5742 moved sketch-on-face's own orientation pick into the façade (`Recording::sketch_on_face`, `orient: None`) for the same reason; the snap is the rest of that class.

Before PR 5742's ruling (b), the spin read the flip, so the same contact turned opposite ways depending on which caller spelled it. (b) removes that symptom; the duplication that caused it remains.

## What fixing it is

1. **A façade rest gesture.** "Rest this placement's shape on that face" goes in `pncad` (an editor-core edit beside `sketch_on_face`, re-exported), owning the flip. Python's door calls it, and the viewer's placement editor calls it for a face–face rest. This is placement API, so INTENT builds the gesture, and BIND moves the Python side onto it.
2. **The audit the rule asks for.** Read `crates/pncad-py/src/py/*` for anything beyond marshalling (argument conversion, error projection, tag mapping) and a call into `pncad`: a default chosen, a pose assembled, a convention applied. List each with its `file:line`, and move it into `pncad` or delete it. Conversions that only change representation stay.
3. **A guard, if one is cheap** (Ev, 2026-10-26: the architecture should lead additions to the right place; a gate is the fallback). Either a test that fails when `pncad-py` builds a `Mate`, `PoseDef` or `Node` itself outside a passthrough, or a note in the bindings' README saying where such code belongs. Prefer whichever the audit shows the code actually needs.

- 2026-12-06 — closed by PR 8479: 11 sites moved into the kernel, `Doc::first_output` owns `port=0`, a census (`signature_defaults.rs`) fails on any non-`None` pyo3 default with a shrink-only allowlist, and the README cites Ev's PR 5742 rule verbatim. Part 1 (the rest gesture) went to `pydoor/a-rest-on-a-face-has-no-facade-gesture`; the rest of the class is filed (PYDOOR gestures and evaluation-side logic, DOCTAIL, CERTREAD, COINCIDE, BORDERS rows). Full review on Opus; fix pass taken. (BIND orchestrator)
