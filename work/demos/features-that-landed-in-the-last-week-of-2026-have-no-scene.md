---
id: features-that-landed-in-the-last-week-of-2026-have-no-scene
kind: unit
title: Text, thread sizes, mould claims and several regions in one sketch have no scene
status: open
opened: 2027-01-02
priority: P1
cost: M
---

Read from the titles of what merged between 2026-12-26 and 2027-01-02, and not yet against the tour's code, so the lane that takes this checks each first:

- **A document's texts and fonts**, and **a profile that bounds several regions**, so that a word is sketched, extruded and cut once.
- **A document's table of thread sizes**, whose lengths a formula can read, and a cylinder about a screw's axis that turns a thread down or bores it.
- **The claims that a body releases along a pull, and that faces have a least draft** (PR 12418). `heatsink` has drafted fins, so it is the likely place.
- **A loft that ends at a point.**
- **A leaning extrusion of a round outline** (PR 10812), which frees `no-scene-extrudes-at-a-lean` to have round legs.

An existing scene comes before a new one (`work/demos/plan.md`).
