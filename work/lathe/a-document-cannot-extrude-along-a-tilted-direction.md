---
id: a-document-cannot-extrude-along-a-tilted-direction
kind: issue
title: A document's extrude takes a depth along the sketch normal and no direction, so a leaning extrusion cannot be authored in the GUI or in Python
status: open
opened: 2026-12-24
priority: P0
cost: M
design: true
refs: [an-extrusion-along-a-tilted-direction-refuses]
---


`sweep::extrude` takes `Extrusion::Vector`, but no document can ask for
one. `editor-core`'s extrude node (`crates/editor-core/src/node.rs`)
holds a signed depth, `Extrusion::Vector` has no use outside
`crates/sweep` and the tour's lily, and so neither the viewer nor the
Python door offers a lean. What the kernel builds for
`an-extrusion-along-a-tilted-direction-refuses` therefore reaches Rust
callers alone. P0 by `work/README.md`'s definition: the GUI cannot
author it at all.

**The open question** is what the author states: a direction picked off
an edge or an axis with a depth along it or along the normal, a pair of
angles, or a target point. An all-line profile's lean can be offered
before an arc's builds.

**Done when** a document extrudes along a leaning direction, by the
viewer and by Python, and it replays.

**Ratified in part already.** DESIGN `[variables.kinds]` says that a sweep
reads its profile "with a heading and a tilt in its own axes (an
extrude's signed depth and slant)", from `[ev]` PR 5189, and
`docs/INTENT-STAGE3-SPEC.md` adds the tilt's range. It is not built. It
leaves open what the depth measures under a slant, and whether a slant can
follow an edge or a line of the profile.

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
  zero. Every reader takes that translation and never the stored slides, so
  that another form can join.
- Under a negative depth the slides keep the far end at the same sideways
  place, below the plane.
- A tilt toward a drawn side of the profile, and a line read off a body, are
  the slants that no slide can state, since a formula reads neither. A tilt
  whose heading is a number is a formula over the slides.
