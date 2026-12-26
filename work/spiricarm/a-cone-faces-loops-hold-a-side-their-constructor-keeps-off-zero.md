---
id: a-cone-faces-loops-hold-a-side-their-constructor-keeps-off-zero
kind: issue
title: ConeLoops.side is a Sign its one constructor keeps off Zero
status: open
opened: 2026-12-05
priority: P4
cost: E
---


Found by BOXFINISH's arc-turn lane (branch `boxfinish/arc-turn`), in
its sweep for a `Sign` field or parameter whose `Zero` its one
constructor excludes.

`ConeLoops.side` (`crates/geom-brep/src/props/curved.rs`, struct
`ConeLoops`, line 2563) is a three-valued `Sign` documented "the side
the loops encode, definite". Its one constructor, `cone_face_read`
(near line 2640), returns `PropsError::DegenerateFace` on a `Zero`
from `mean_width_side` before it builds one. Its readers
(`read.side == outer` near line 3197, and the `.side` read near line
3153) compare against a value that can never be `Zero`.

Row 0: hold the decided side as a two-valued type
(`geom_core::NonzeroSign`), converted once at the `DegenerateFace`
refusal, so a `Zero` side cannot be written and no reader has to
answer one. Local to `curved.rs`.

**A second site in the same file** (PR 8365's review, a `Sign` as a
tuple-variant payload, which the field sweep above did not match):
`MaterialSign::Encoded(Sign)` (`curved.rs`, enum `MaterialSign`,
line 84) is documented "Definite (`Positive`/`Negative`) by
construction: every factor is a definite `classify` outcome — the
`Zero` arms refuse typed before a sign is minted". The same row-0
answer holds: a two-valued payload (`geom_core::NonzeroSign`) minted at
those refusals.

(2026-12-24) Banded P4: a narrower type for a value that its constructor already keeps definite.
