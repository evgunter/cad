---
id: the-disc-planting-fixture-leaves-its-host-inside-the-circle
kind: issue
title: The fixture that plants a disc in a face leaves the host face inside the circle and the new face outside it
status: open
opened: 2026-12-23
priority: P3
---


## Finding

`plant_disc_face` (`crates/topo/src/test_support_fixtures.rs`) says it plants a circle as a ring of the host and covers it with a new disc face. On a brick's top (outward `+z`) it does the reverse. Its circle runs counterclockwise about `+z`, so the host's ring does too, and the host's side of it is the disc.

Seen while building a fixture for the at-rest question: the host was presented on the inside of the circle, and read on the negative side of the circle's cylinder. A copy of the operator with the circle about `−z` read the right way round, as `seamless_drum`'s top cap does.

Not checked: which of the rows that call it depend on the side. Fifteen calls are in fourteen files of `crates/topo/src` (`git grep plant_disc_face`), among them rows of the census, the booleans and tier 3.

## Fix

Run the circle clockwise about the host's outward normal, and re-read each calling row's expectation.
