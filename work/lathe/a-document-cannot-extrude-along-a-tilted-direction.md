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
