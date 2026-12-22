---
id: the-composites-root-pose-and-stretch-are-an-interim-the-9181-ruling-retires
kind: issue
title: The ring composite's root pose and band stretch are an interim the 9181 ruling retires once the readers ask the model
status: open
opened: 2026-12-14
priority: P2
refs: [9181, 9147, a-spline-crossing-on-a-trim-edge-within-its-reach-refuses, a-span-ends-in-band-run-is-read-only-on-the-composites-shallow-path, two-roots-apart-is-read-from-their-stored-places-at-the-doors-other-than-the-composite]
---


Filed by the SCALAR orchestrator from `[ev]` PR 9181's ruling (2026-12-14).

PR 9147 poses each ring-composite crossing on its place lever (`root_lever` × `lever_length`) against the session box. A crossing posed shallow is held in its band stretch (`Closing::Band`, `walk.rs:906`). This is the "yes" answer's means.

9181 ruled "no":
- an `f64` crossing's root says which root, not how near;
- the readers ask the model with none of the crossing's sine in it;
- the pole's reach does not apply to a root ("Float rounding").

So the root pose and the stretch are an interim. All three designers kept them, so that nothing answers on the wrong side until the readers are re-posed.

**What stays.** The slope verdict's own pose (`slope_lever`) stays. "Which root" rests on the monotone verdict.

**Blocked on the three re-posings:**
- `a-spline-crossing-on-a-trim-edge-within-its-reach-refuses` (the trim wiring);
- `a-span-ends-in-band-run-is-read-only-on-the-composites-shallow-path`;
- `two-roots-apart-is-read-from-their-stored-places-at-the-doors-other-than-the-composite`.

**Then owed.**
- Remove the root pose and the stretch. Run the exact-rational oracle on the 56-band body before and after.
- Re-word DL5.2's "today, two adjacent floats where the walk proves each end's sign, longer where the band decides an end" to "two adjacent floats". It is marked as current means, so this needs no second ruling.
- Re-word `crates/geom-brep/README.md`'s `curve_face::Stored` paragraph.
- Retire or re-scope the shallow-tier rows: `a-joined-shallow-bracket-wholly-inside-the-face-refuses`, `a-long-shallow-bracket-inside-the-span-is-refused-by-its-reach`, `the-walks-unclosed-and-stretch-end-arms-have-no-row`.
