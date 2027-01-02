---
id: features-that-landed-in-the-last-week-of-2026-have-no-scene
kind: unit
title: Text, thread sizes, mould claims and several regions in one sketch have no scene
status: closed
opened: 2027-01-02
priority: P1
cost: M
closed: 2027-01-02
---

Read from the titles of what merged between 2026-12-26 and 2027-01-02, and not yet against the tour's code, so the lane that takes this checks each first:

- **A document's texts and fonts**, and **a profile that bounds several regions**, so that a word is sketched, extruded and cut once.
- **A document's table of thread sizes**, whose lengths a formula can read, and a cylinder about a screw's axis that turns a thread down or bores it.
- **The claims that a body releases along a pull, and that faces have a least draft** (PR 12418). `heatsink` has drafted fins, so it is the likely place.
- **A loft that ends at a point.**
- **A leaning extrusion of a round outline** (PR 10812), which frees `no-scene-extrudes-at-a-lean` to have round legs.

An existing scene comes before a new one (`work/demos/plan.md`).

## Read 2027-01-02, against the code

- **A document's texts and fonts draw nothing yet.** `VarDecl::Text` and `VarDecl::Font` hold and save them (PR 12429), and no sketch takes one: that, with its own demo, is the rest of `work/newverbs/a-sketch-holds-text-in-a-font-that-the-document-carries.md`. So no scene can use them.
- **A profile of several regions** had `curvedcut.rs`, through the kernel's doors, and no document.
- **A table of threads and a size**, the two **mould claims**, and the **leaning extrusion** had nothing.
- **A loft that ends at a point is a design and no door** (PR 12194 changed `crates/sweep/README.md` alone). The feature is `work/loftmatch/a-loft-cannot-end-at-a-point.md`.
- **A screw thread itself**, as a rod swept around its axis, has no scene either, and the row above did not name it: `no-scene-has-a-screw-thread`.

## Closed 2027-01-02

The mould claims are made by `heatsink`. The table of threads, a profile of
several regions and the leaning extrusion went into `stool`, a stop of its
own, since no scene had a leaning leg, a screw hole written in a document,
or a mark. Its letters are drawn by hand, and cite the row above: a sketch
that holds text comes with its own demo.
