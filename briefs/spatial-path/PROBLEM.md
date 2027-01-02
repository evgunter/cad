# The problem: a sweep whose path leaves its plane

Read `docs/prompts/designer.md` in full first. It binds this report.

**What needs deciding.** A document's `Path` is planar (`docs/DESIGN.md`
`[variables.kinds]`), and a path sweep is the exact solid that its section
sweeps. A person who wants to sweep a section along a curve that leaves its
plane cannot say so in a document, in Python or in the viewer. What should the
document say for such a shape, if anything, and what should it mean?

**Why now.** `work/pydoor/the-klein-loop-sweep-has-no-document-spelling.md` (P1)
has been cut down to this. The north-star audit
(`docs/guide/north-star-audit.md`, gap G2) marks four rows NO on it. A screw
sweep landed on 2026-12-26 (PR 10708).

**Where to look.**
- The row itself, whose last sections say what has been built since.
- `docs/DESIGN.md` `[variables.kinds]` (`Path`, and the sweep's motion beside
  it), `[recipe.forms]`, and what the document says of exactness and fits.
- `crates/sweep/README.md` (`[sweep.frame]`, `[sweep.screw]`), `sweep_body`,
  `path_sweep`; `docs/LIBRARY-DESIGN.md` LQ3.
- The scenes: `demos/tour/src/skinned.rs` (`twisted_duct`),
  `demos/tour/src/springs.rs`, `demos/tour/src/lily.rs`.
- Beside it: `work/pydoor/a-path-sweep-refuses-an-ellipse-arc-leg.md` and
  `work/loftmatch/a-square-wire-spring-whose-wire-keeps-a-face-to-its-axis-cannot-be-written.md`.

**What the orchestrator has not checked:** whether the need is real beyond the
demo scenes that raise it, and whether this is one question or several.
