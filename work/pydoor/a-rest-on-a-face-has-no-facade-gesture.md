---
id: a-rest-on-a-face-has-no-facade-gesture
kind: issue
title: Resting a part on a face has no façade gesture: Python, the viewer's mate row, the face chart and the snap each spell the flip, orientation and values their own way
status: open
opened: 2026-12-05
priority: P1
cost: M
design: true
---


Split from BIND's `the-python-facade-holds-code-that-is-not-a-call-to-the-rust-facade` (part 1), whose named builder, INTENT, has closed. This is Ev's rule from PR 5742: the Python façade only calls the Rust façade, so a gesture both callers make belongs in `pncad`.

**The four spellings** (the BIND audit lane's reading, PR 8479):
1. **pncad-py `py/mate.rs`, the `Mate` docstring.** It teaches a rest as a plain plane mate with a flip on the TARGET. `orient` defaults to the identity, and the values are written by hand or zero-filled (`Placed.of`).
2. **The viewer, `placement.rs`** (`MateRow::fresh`, `senses`/`opens_turned`, the `proposal` closure). A fresh row opens "opposed" (`flip = true`), with the flip on the TARGET side. `orient` is the loaded mate's, or the identity.
3. **`Recording::draw_on_face`/`chart_on_face`** (`editor-core/src/edit.rs`; `sketch_on_face` is gone). It writes `PoseDef::FaceChart`, whose copy's mated pose is flipped, so the flip is on the COPY. The orientation is `nearest_to_face`, the least turn from the identity onto the outward normal, and the values come from `OnFace::nearest()`.
4. **The viewer's snap, `session/snap.rs` `draft_snap`.** The orientation is the least turn from where the copy stands now, then `Orientation::nearest`. The values are read back where the copy stands (`slides_left_along`, `Charted`).

They disagree on which side holds the flip, on where the orientation comes from, and on who fills the values. Only the viewer opens a rest "opposed".

**Done when** one façade gesture owns "rest this shape on that face", and Python and the viewer call it. The design is weighed by two Opus designers first; an `[ev]` PR follows only if the answer changes ratified placement text or Ev's preference matters.

Signed: (PYDOOR orchestrator)
