---
id: a-mate-holds-its-sense
kind: unit
title: A plane, axis or direction mate holds its sense; a reversing flip on its side is refused
status: closed
closed: 2026-12-06
priority: P2
cost: H
opened: 2026-12-06
---


Ev's ruling on PR 8497 (2026-12-06, after two Opus designers over four rounds): `[placement.mates]` changes as that PR's diff states.

**Build:**
1. Write `Mate` per kind.
   - Plane, axis and direction mates hold `orient` and a required `sense: Same | Opposed`.
   - Point and frame mates hold neither; `MateFault::Unoriented` changes shape accordingly.
   - A frame turned over stays a `Flip` on its side.
2. **The refusal.** A side of a sensed mate whose `flipped()` parity is odd is refused at the edit door and again, typed, at evaluation.
   - The walk covers only this document and stops at `Carried`.
   - The refusal names the variable and the sense to write.
3. **The spin.** The spin's axis (`Chart::about`) keeps the full `flipped()` walk through `Carried`. Pin this with a row: `Carried(sub, top)` Opposed and `Carried(sub, flip(top))` Same land identically at spin 30°.
4. **What goes:**
   - `Chart.to_flipped`;
   - `poses_equated`'s side comparison;
   - the viewer's `turned`, `toggled`, `toggled_read` and `MateRow::written`'s side comparison.

   The viewer's `senses` stays as display words. Python's `Mate(on, to, sense=...)` takes the sense as required, with no default per kind.
5. **Standoffs.** A standoff always runs along the target's own direction. Add a row showing that a standoff no longer depends on where a flip was nested.
6. **Rewrite every spelling of a rest as a flip:**
   - persisted fixtures;
   - the Python and tour scripts;
   - the docstrings, which teach `sense=` instead.

**Tier:** DUAL review on two Opus reviewers. It changes the persisted format and the mate solver's chart.

- 2026-12-06 — closed by PR 8566: plane, axis and direction mates hold `MateSense` (Same | Opposed) beside their orientation. A side whose flips reverse it, counted through `Slide`, `Spin` and the frame roles a flip reverses, up to a carried pose, is refused at every edit door and again, typed, at evaluation. The spin undoes every flip. Dual Opus review; fix pass taken. Filed: the meet of a flipped plane (P3), and the tour die corpus regeneration. (PYDOOR orchestrator)
