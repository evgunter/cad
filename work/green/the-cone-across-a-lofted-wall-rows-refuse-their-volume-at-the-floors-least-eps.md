---
id: the-cone-across-a-lofted-wall-rows-refuse-their-volume-at-the-floors-least-eps
kind: issue
title: Three cone-across-a-lofted-wall rows refuse their volume at the floor's least eps, 1.37e-12
status: closed
opened: 2026-12-23
closed: 2026-12-24
priority: P3
cost: M
---


Three rows of `crates/sweep/tests/a_cone_across_a_lofted_wall_is_joined_on_its_section_value.rs`
pass at ε 1e-12 and fail at 1.37e-12, the least ε the admission floor
(PR 9580) makes the least row (`.config/least-eps`):
`a_cone_standing_on_its_base_across_a_flat_wall_builds_every_operation`,
`a_cone_standing_on_its_base_across_a_ruled_wall_builds_every_operation`
and `a_cone_standing_on_its_tip_across_a_flat_wall_builds_every_operation`.
Each panics at the row's build check (l. 151, "prism ∪ cone: builds")
with `ResultInvalid { NotFinished { VolumeUncomputable { .. source:
QuadratureUnsupported { what: "a General trim image of more knot spans
than the trimmed lane measures a face under (1024) …" } } } }`.

**Measured on main alone** (`7f0c81b154`, `CAD_TOLERANCE_EPS=1.37e-12
cargo nextest run -p sweep --profile ci --ignore-default-filter -E
'test(/^a_cone_across_a_lofted_wall_is_joined_on_its_section_value::/)'`):
the same three fail with the same refusal; at 1e-12 all four rows pass
(417 s). The march merged onto the floor (`oneround/march-state-floor`)
fails the same three the same way, so neither the floor's code nor the
march's causes it: the trim image of the cone's section spans more knots
at 1.37e-12 than the quadrature lane takes. It goes red on main when the
floor lands and the least row moves.

**Closed 2026-12-24.** Main's measure no longer refuses an image by its
count of knot spans, and all four rows of the file pass at 1.37e-12 on
the floor merged with main (`010f168327`). The widest half-width is
`1.1e-7`, where the reading stops at the kernel's work.
