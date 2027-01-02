---
id: shell-region-ladder-may-have-only-the-sweeps-cuts-left
kind: issue
title: The ladder of regions a moved edge's section is read over was built for a march refusal that is gone; what it still serves is not measured
status: open
opened: 2026-12-26
priority: P3
cost: E
---

Found by `ssi/region-bounds-the-search`.

`replace_face` (the widths of `geom_brep::section_domain::section_widths`) reads a
moved edge's section over up to four balls, going to the next where the
last refused in the band (`read_across`, `SectionVerdict::march_in_band`).
It was built against two refusals: the march's `ssi_branch_open_end`, and
the ruling sweep's own cuts (`ruling_cut`, `ruling_branch_cut_straddle`).

A march now ends where it crosses the region's sphere and decides no
margin there, so the first is gone. The sweep still decides where the
region cuts a loop, so the ladder probably has work left. Nobody has
measured it.

**Measure:** run the thin-walled tees and rods of
`crates/sweep/tests/shell_pipe_tee.rs` and the `replace_face` rows at
ε 1e-6 with only the first width, and see which refusals come back. If
none does, delete the ladder, `march_in_band` and the note in
`moved_region`'s docs. If only the sweep's cuts do, `march_in_band`'s arm
for a march's step may go alone, and what is left is the sweep's to fix.
Beside `a-moved-sections-region-ladder-does-not-climb-on-an-undecided-certificate`,
which asks whether the ladder should climb on more.
