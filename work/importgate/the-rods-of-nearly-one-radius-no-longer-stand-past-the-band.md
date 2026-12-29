---
id: the-rods-of-nearly-one-radius-no-longer-stand-past-the-band
kind: issue
title: Main red at 1e-9: the rods of nearly one radius read back closer than their row asks
status: open
opened: 2026-12-29
priority: P2
---

`rods_of_nearly_one_radius_read_back`
(`crates/step-import/tests/rods_of_nearly_one_radius_read_back.rs`) is red on
main at ε 1e-9, on its last assertion but one:

    0.4999: past the band, at 2.0354202767205845e-11 m

It passes at 0395ab8a0e8 and fails at 2db5e2c2fe7, the merge of PR 11224,
which fits a section's spans anew (one run each on 2026-12-29).

The solid is not worse for it. The rod imports with its edges, its vertices
and its volume, which the row checks first. The row then asks that a printed
curve stand more than 2 ε from the one the kernel marches, since it is about
curves that do, and the two now stand 2e-11 m apart. So the row no longer
tests what it is for.

## Done when

The row holds a printed curve that stands past the band by its own
construction and not by the fit's error, and is green at every ε it runs at.
