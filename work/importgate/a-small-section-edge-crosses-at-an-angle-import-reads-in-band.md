---
id: a-small-section-edge-crosses-at-an-angle-import-reads-in-band
kind: issue
title: A small wall-against-torus edge that the kernel cut and exported reads its crossing angle in band at import
status: open
opened: 2026-12-27
priority: P2
cost: M
---

Found by the draw of PR 11743 (2026-12-27): one body of 18 at ε 1e-6. A
torus of radii 0.024 and 0.0072 m is cut from or united with a loft's wall, and
the body is valid and exported, and its file refuses:

> edge #1257: where an edge's surfaces meet, read while building its carrier or
> its ends is undecided: margin 9.75637850239304e-6 lies inside the ambiguity
> band (1e-6, 9.999999999999999e-6)

(`StepImportError::BuildEscalated`, `BuildQuestion::Meeting`.) The edge is
22 mm long, between the wall and the torus. The margin is a sine levered at a
length, and 2.4 % short of the band's end.

**Inferred, and not traced**: that import levers the angle at a lower bound on
how far the edge's two faces run (`crate::reach::faces_run`, in `choose_by`,
`crates/step-import/src/build.rs`), where the Boolean that cut the edge levered
it at a longer one, so that the same crossing reads transverse to one and
undecided to the other.

## Done when

The lever each side reads the angle at is known, and a file of ours whose edge
the kernel certified transverse at ε is not refused for that angle at the same
ε.
