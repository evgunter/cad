---
id: a-region-under-sixteen-extents-off-is-read-at-eight-times-the-work
kind: issue
title: A region of spline walls under sixteen extents from its shell's point is read at up to eight times the work a carry would take
status: open
opened: 2026-12-26
priority: P4
cost: E
---

## Seen (QUAD, 2026-12-26, main `1280cbc3904`)

`topo::props`' `References` reads a quadrature region about a point of its
own only where it lies at least `CARRY_REACH` = 16 of its extents from the
shell's point. Two dented lofted posts on one slab, asked the suites'
resolution at ε = 1e-9, each in all 18 rotations of its faces:

| posts apart | reach | second post's walls carried | share of the suites' budget needed | volume pads |
|---|---|---|---|---|
| 4 m | 16, 8 or 4 | no | 1/4 | 7.9e-6 to 1.05e-5 |
| 4 m | 2 | yes | 1/32 to 1/16 | 8.0e-6 to 1.78e-5 |
| 8 m | 16 or 8 | no | 1/4 | 1.50e-5 to 1.75e-5 |
| 8 m | 4 or 2 | yes | 1/32 to 1/16 | 8.0e-6 to 1.78e-5 |
| 14 m | 16 | no | 1/4 | 2.55e-5 to 2.81e-5 |
| 14 m | 8 | yes | 1/32 | 1.51e-5 to 3.30e-5 |

Every reading met its resolution, so what a smaller reach buys is work. The
volumes were not checked against one worked out another way.

What a smaller reach does to bodies the suites hold, at 1e-9:

- step-import's 450 measurements: none moves at 8. At 4 the four of one
  body move, their widths 1.5 times what they were, at 1e-15. At 1 those
  and 13 more move, and all 13 get narrower, eight of them by 8 to 48 %.
- `a_spiric_cut_far_off_and_turned_reads_as_at_home.rs`: at 4 only
  `a_region_near_its_shells_point_is_read_about_it_bit_for_bit` changes. It
  holds a region 13 extents off to being uncarried, so it would have to
  argue for another distance.

## Owed

Whether a smaller reach is right, over the rest of the sweep and topo suites
and at each ε, with a body between 4 and 16 extents held to a volume worked
out apart from the kernel.
