# The problem: what a rounded file states about its corners and edges

A STEP file prints its numbers to a limited number of digits and declares an
uncertainty, ε_in. A kernel builds at its own, usually finer, tolerance ε.
`docs/DESIGN.md`, `[import]`, says what import makes of that. Read the clause
whole, with `[edges]` and `[tolerance.*]`. Three things happen today to files
that are sound within their own ε_in, when ε is finer:

1. **A corner of more than three faces.** Ten bodies of two wedges stacked on one
   corner line, turned off the axes, printed to 8 digits (declaring 1e-6) and to
   7 (1e-5). At full print all read. At 8 digits none of ten read at ε 1.37e-12
   and 1e-9, two at 1e-8, all at 1e-6; at 7 digits none below 1e-6. Each plane
   is printed within ε_in, but four planes no longer share a point at ε: an edge
   there "does not certify", off by the print's rounding. The same is the cause
   of 102 of 144 refusals of holes in cones printed to 8 digits (the review
   counts, `review/PR-11932/sound-cones.md` on `origin/importgate/review-two-bands`,
   cause C). Three planes always share a point, so a corner of three is not hit.
2. **A vertex where the surfaces meet at small angles.** A printed vertex lies
   within ε_in of each surface around it. The corner that the kernel builds from
   the surfaces stands farther from the print than ε_in (1.1 to 5.2 times it in
   what was drawn), and the import refuses: "the file's statements miss each
   other by 1.628e-7 m (VertexBuilt)". Of 48 files of a loft's flat wall drilled
   at 0.12 to 0.3 rad, cut to 7 to 10 digits, 26 refuse for this.
3. **An edge printed near both its surfaces, which cross at a small angle.** The
   printed curve lies within ε_in of each surface, and up to several ε_in from
   their intersection. `[import]` step 2 asks that "the file's curve lies within
   ε_in" of the description. Since PR 12479 the code reads that as within ε_in of
   both surfaces, and allows up to ten ε_in from their intersection where it can
   prove which piece of it the curve runs beside (`own_piece` in
   `crates/step-import/src/build.rs`). Two round walls and spline walls were read
   so before it. The clause's words can be read more strictly.

**What needs deciding:** what a file's printed vertex, edge and surfaces are
evidence of when the run is finer than the file, what import may therefore build
or move, and where it must refuse; and what `[import]` should say so that all
three follow from it. If these are not one question, say so.

**Why:** a sound file refused is the loss users meet most with files of other
systems, which print few digits. A file wrongly accepted gives a body that the
file does not state, with nothing said. Neither is acceptable, and no change may
loosen what a body is certified to.

**Where to look:** `crates/step-import/src/` (the module docs of `lib.rs` and
`build.rs`, `interpret.rs`'s readings, the healing catalogue and its solver in
the `heal`/`snap`/`touch` modules, whatever they are called now; search
`NormalizationKind`), `docs/DESIGN.md` `[import]`, `[tolerance.boundary]`,
`[topo.one-record.kept]` in `crates/topo/README.md`, and `work/importgate/log.md`.

Two tracker rows hold this evidence in more detail, and one of them a proposal:
`work/importgate/a-corner-of-four-faces-printed-coarser-than-eps-has-no-point.md`
and `work/importgate/a-vertex-near-every-surface-refuses-past-the-files-band-from-their-corner.md`.
Form your own answer first, and open the rows after that.
