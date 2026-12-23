---
id: a-rest-on-a-face-has-no-facade-gesture
kind: unit
title: Resting a part on a face has no façade gesture: Python, the viewer's mate row, the face chart and the snap each spell the flip, orientation and values their own way
status: closed
closed: 2026-12-06
opened: 2026-12-05
priority: P1
cost: M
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

## Decided (2026-12-05): a seat step, not a rest gesture

Two Opus designers, over two rounds, agreed on the following (one point split; see below).

**Premise corrections.**
- Python holds no rest code: `Doc.constrain`, `Placed.of` and `Doc.draw_on_face` are marshalling.
- Since 5742(b), which side holds the flip moves nothing.
- All four sites already spell a rest as opposed.
- Sites 2 and 4 are one pipeline: `proposal` overwrites the row's orientation with the snap's.
- The real split is between the viewer's snap and `Recording::constrain`. `constrain` writes the identity orientation and zero values, against `[placement.values]` ("the gesture writes the one nearest where the copy stands").

**The unit.**
1. `editor_core::mate::seat(doc, ev, placement, mates) -> Seat`, moved from `viewer/src/session/snap.rs` `draft_snap`, which is already built from editor-core pieces. It gives:
   - the snapped motion;
   - the orientation for the direction-fixing mate;
   - the slide axes left;
   - `read(orient, coords)`, each freedom's number there.
2. **One nearest rule:** `Orientation::nearest(least · r0)`, where `r0` is where the copy stands and `least` the least turn carrying `r0 · copy_dir` onto `d` (the snap's old rule). Only where that turn is undetermined (`r0 · copy_dir` within the band of `−d`, where the snap wrote nothing) is it `Orientation::nearest(r0).toward(copy_dir, d)`, the rule the pole refusal names. Either way the copy's direction stands within about 63° of `d`, clear of the pole. At `r0` = identity it is `nearest_to_face`, which becomes the seat at the identity instead of a second function. Pin, with rows, that the two rules differ on a copy tilted past 45° (the residual spin stays within 45°) and that at the pole the gesture writes the refusal's suggestion.
3. **`Recording::constrain`:**
   - For a mate whose orientation is unwritten, it writes the seat's orientation. The input says "unwritten" as `OnFace.orient: Option` does; Python's `Mate(on, to)` without `orient=` is unwritten at this gesture. Raw edits (`AddConstraint`, `Placed.of`) still write the identity.
   - For constants on a freedom that is new or whose chart changed, it writes the read-back number. Named variables and expressions are kept.
   - Reconcile with `rebundle_by_geometry`, so the keep-or-re-measure rule exists once.
4. `Recording::place_mated(source, target, mates)` places a fresh copy with the seat's orientation and zero values (the zero-fill rule), as `draw_on_face` does. Python gets `Doc.place_mated`.
5. **The viewer:** `proposal` calls the seat and keeps only draft state. `snap.rs` goes. `senses` stays as display words.
6. **The `Mate` docstring** stops teaching a rest idiom: a plane mate with one side flipped, either side, is the same contact.
7. `[placement.values]`'s "a flip written on either side of a rest" may be re-worded to "whatever the contact's sense" if the code change makes it stale; this is a re-wording, not a decision.

Python baselines move where a rest was written unflipped-orientation onto a non-+z face, or a copy stands off the chart's zero. Re-baseline, and say what moved.

**Split, to Ev separately (does not block this unit):** whether a mate holds its sense as a field (`Same | Opposed`) instead of a `Flip` on a side. It changes `[placement.mates]` and the file format.

**Tier.** Single FULL review on Opus 5.5 (it moves gesture logic between crates, changes behaviour for Python callers, and carries a geometry rule).

- 2026-12-06 — closed by PR 8503: one `editor_core::mate::seat` step decides where a mated copy stands. `constrain`, `place_mated`, `chart_on_face` and the viewer preview all call it. Full Opus review; in the fix pass the nearest rule reverted to `nearest(least·r0)`, with `toward` only where the least turn is undetermined. Unseated gestures refuse (`SeatUnread`), and re-measured constants are reported (`ValueRemeasured`). (PYDOOR orchestrator)
