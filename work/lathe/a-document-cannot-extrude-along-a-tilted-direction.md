---
id: a-document-cannot-extrude-along-a-tilted-direction
kind: issue
title: A document's extrude takes a depth along the sketch normal and no direction, so a leaning extrusion cannot be authored in the GUI or in Python
status: closed
opened: 2026-12-24
closed: 2026-12-24
priority: P0
cost: M
refs: [an-extrusion-along-a-tilted-direction-refuses, 10342]
branch: lathe/document-slides
pr: 10389
---


`sweep::extrude` takes `Extrusion::Vector`, but no document can ask for
one. `editor-core`'s extrude node (`crates/editor-core/src/node.rs`)
holds a signed depth, `Extrusion::Vector` has no use outside
`crates/sweep` and the tour's lily, and so neither the viewer nor the
Python door offers a lean. What the kernel builds for
`an-extrusion-along-a-tilted-direction-refuses` therefore reaches Rust
callers alone. P0 by `work/README.md`'s definition: the GUI cannot
author it at all.

**Decided** (Ev, PR 10342): the depth stays the signed distance between
the end planes along the profile's normal, and the slant is the far end's
two slides along the profile's axes, `0` where nobody wrote one. Each may
become a family of forms (`[recipe.forms]`) when somebody wants to write
it another way; Ev named the length along the slant as one that may be
wanted. An all-line profile's lean can be offered before an arc's builds.

**Done when** a document extrudes along a leaning direction, by the
viewer and by Python, and it replays.

By reading and not by a run: a free profile can reach the shape today as a
loft of itself, with a second station slid across. Its walls are then
splines, it reads the outline twice, and a profile drawn on a face cannot.

## For the build (from the designers, by reading)

- `swept_tangent` (`crates/editor-core/src/coincide.rs`) takes an extrude's
  walls to run along its profile's frame z. Under a slant it would call a
  wall tangent to a traced face when it is not, and quiet a finding. It has
  to read the direction the extrude runs in, and lands with the slides.
- A negative depth is built as `|d|` upward and lifted by `d` along z
  (`wire_extrude`). The lift has to be the whole translation.
- The document hands the kernel the depth and the offset in the profile's
  coordinates, and does not pick a kernel door by whether the slides are
  zero. Every reader takes that translation and never the stored depth and
  slides, so that another form of either can join.
- Under a negative depth the slides keep the far end at the same sideways
  place, below the plane.
- A tilt toward a drawn side of the profile, and a line read off a body, are
  the slants that no slide can state, since a formula reads neither. A tilt
  whose heading is a number is a formula over the slides.

## Closed

An extrude holds `slide`, its far end's two slides, beside its depth, and
every reader takes the translation they come to from one function
(`extrude_translation`, `crates/editor-core/src/eval/slots.rs`). The
kernel has a form for it, `sweep::Extrusion::Slid`, and a zero slide there
is the depth's own body, bit for bit. The viewer edits the slides on their
rows and draws the line of a selected leaning extrude, and Python writes
`Node.extrude(profile, depth, slide=(dx, dy))`. An arc profile with a
definite slide refuses, which is
`an-extrusion-along-a-tilted-direction-refuses`'s to change. The line of an
extrude that reads an index is
`work/ux/a-leaning-extrude-of-a-family-draws-no-line.md`.
