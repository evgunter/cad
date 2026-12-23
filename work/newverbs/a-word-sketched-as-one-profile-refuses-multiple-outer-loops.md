---
id: a-word-sketched-as-one-profile-refuses-multiple-outer-loops
kind: issue
title: A word sketched as one profile refuses MultipleOuterLoops, so each glyph is its own profile, extrude and boolean
status: closed
opened: 2026-10-02
closed: 2026-12-23
priority: P0
cost: H
parent: a-word-cannot-be-engraved-or-embossed
branch: newverbs/profile-regions
---


## What

A user engraving a word sketches it once: one profile holding a loop
per glyph, extruded once, subtracted once. `Profile::validate`
refuses that profile `MultipleOuterLoops { outer_loops: [0, 1, 2] }`
(`crates/profile/src/validate.rs`, whose doc on the variant says
"multi-region profiles are deferred past M2"): a profile is one face
region.

Met by the `tiltedcut` scene (`demos/tour/src/curvedcut.rs`), whose
lettering is three disjoint glyphs, C, U and T, on one sketch plane.
The scene validates, extrudes and subtracts each glyph separately
(`build`'s loop over `lettering`), three booleans where the user meant
one. No ratified decision rules multi-region profiles out; the variant
names a deferral.

## The shape of a fix

Either `validate` accepts several outer loops (each with its holes)
and the sweep doors extrude a multi-region profile to a multi-lump
body the boolean takes as one operand, or the authoring surface offers
a door from several loops to several profiles so the per-glyph loop
is the library's rather than every caller's.

## Re-homed at PATHS's close (2026-10-21)

Moved from `work/paths/` to PROFILETAIL (`work/profiletail/`) when PATHS closed. PATHS's live rows went to four programs opened at this close and cut along the priority seam (PROFILE, PROFILEREST, PROFILETAIL, PROFILEPROSE; `docs/doc-ledger/paths-leaves-the-tracker.md`). The item's id, content and history are unchanged.

Moved from PROFILETAIL to PROFILE on 2026-11-20, by `git mv`, when PROFILETAIL merged into PROFILE: PROFILETAIL held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one PROFILE carries.

Claimed by NEWVERBS on 2026-12-23, P0 from P3: a word is the everyday case
of it, and both designers of the text fork found it needed whatever else
the fork decides. A search of `docs/` and the crate READMEs found no
ratified text that limits a profile to one region: the limit is the
`MultipleOuterLoops` refusal's own doc comment.

## What is true when it is done

- A profile is a set of closed loops that may bound several regions, and
  an island may stand in a hole. A loop at even nesting depth bounds
  material and one at odd depth bounds a hole: one rule, in place of the
  `MultipleOuterLoops` and `NestingTooDeep` refusals.
- Extrude, revolve and the path sweep build every region, as one body of
  several solids. A loft, where nothing says which region goes with
  which, refuses typed.
- A word of three letters is sketched once, extruded once and subtracted
  once, in Rust and from a document. The tour's `tiltedcut` is written so.

**Review: dual; letter H.** Every reader of a profile holds the premise
that there is one outer loop, and names and documents hang off it.

## Closed (2026-12-23)

Done as the section above states it, in PR 10225. The rule is in
`crates/profile/README.md` (V3), what each sweep makes of it in
`crates/sweep/README.md`, and what a cap is called in
`crates/editor-core/src/names/README.md` ("The caps of a region").
