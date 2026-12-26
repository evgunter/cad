---
id: main-red-the-turned-cuts-pads-pass-their-pins-since-a-plane-reads-its-strip
kind: issue
title: Main red: three turned-cut rows read a shell's volume pad about 7% past its pin, since a plane reads its strip
status: open
opened: 2026-12-26
priority: P1
---


Three slow rows of `crates/sweep/tests/a_spiric_cut_far_off_and_turned_reads_as_at_home.rs` are red on main:

- `one_solid_in_two_face_orders_carries_nearly_one_pad`
- `a_shells_pad_reads_alike_whichever_quadrature_face_it_stores_first`
- `a_shell_whose_regions_all_lie_near_its_point_reads_as_about_one_point_bit_for_bit`

**Measured** by the lane of PR 11213 on main's own copy at `fb0b155c24`, at ε 1e-9: the widest pad is 3.43e-5 m³ where the row allows 3.2e-5. At 1e-6 the two that are not pinned reds are red too, and at the least ε all three.

**Likely cause, not bisected:** PR 11180 (merged 2026-12-26 00:47 UTC), which levers a plane's flux from another point. The rows passed with main merged in shortly before it landed.

What to decide: whether the wider pad is a loss to cure, or the honest price of the new reading. The pins are to be moved only in the second case, with the reason. PR 11213 edits this file, so its slow set runs the rows; it lands over them.
