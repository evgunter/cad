---
id: main-red-rods-of-nearly-one-radius-print-within-the-band
kind: issue
title: Main red: the printed curves of rods of nearly one radius stand within the band their row expects them past
status: open
opened: 2026-12-29
priority: P4
cost: E
---


Filed by SHELL, from a run of `step-import`'s read-back rows for PR 11443
(29443901209, main merged in on 2026-12-29), at ε = 1e-9, optimised at
level 1:

```
rods_of_nearly_one_radius_read_back::rods_of_nearly_one_radius_read_back
0.4999: past the band, at 2.0354202767205845e-11 m
```

The row's rod (radius 0.4999, seam turned 45°) is there because its
printed curve once stood 2 to 10 ε from the built one. It now stands
0.02 ε from it, so the row's own premise fails (`stands > 2.0 * eps()`).
The import itself is sound: the counts and the volume before it held.

**Not run on main itself.** The PR changes nothing that the row reaches: no
Boolean, no STEP reader or writer, and in `topo` only the offset doors. The
row is in the slow set, so only the nightly runs it.

**What closes it.** The commit that brought the two curves together, named,
and then a rod that still stands past the band, or the row without that
premise if none does.

**2026-12-29: the commit, and main itself.** The row passes on main at 1e-9 at
0395ab8a0e8 and fails at 2db5e2c2fe7, the merge of PR 11224, which fits a
section's spans anew (one run each). What is left is a rod whose printed curve
stands past the band by its own construction and not by the fit's error.
