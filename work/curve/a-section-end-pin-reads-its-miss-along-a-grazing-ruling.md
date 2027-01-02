---
id: a-section-end-pin-reads-its-miss-along-a-grazing-ruling
kind: issue
title: A section end pin reads a vertex's miss as a distance along the carrier's crossing, so at a grazing dihedral it owes the mint's rounding over the dihedral's sine; re-posed as a distance to the carrier it would not
status: open
opened: 2026-12-14
priority: P2
cost: M
---


Filed by `conic/anchor` (PR 9159) at the orchestrator's re-ruling.

## What

The split's section end pin (`chord_join::section_pin_refusal`, on the
gate's `carrier_endpoint_start`/`_end`) decides `|P(t̂) − V|`, where `t̂`
is the vertex `V` read back onto the minted carrier. The carrier is
minted off the section plane and off the divided face by its rounding,
so across a dihedral `δ` between the two it lies `ρ/sin δ` from their
true intersection. At a plane grazing a wall, that lever is the miss the
pin reads.

The witnesses are
`sweep::an_aimed_ray_from_far_reads_a_split_side_right::a_seam_split_at_a_grazing_tilt_refuses_its_vertex_as_the_kernels_limit`
at `φ ±0.9434782608695653`, `ψ 1e-7`, `L 0` (ε 1e-9). Read from the
stored doubles at 60 digits:
- the stored seam vertex is the stored plane's origin to the bit;
- it is `6.4576e-18` inside the stored wall (radius 1, axis `ẑ`), so the
  stored plane and wall cross its ruling `6.4576e-11` from it, which is
  the input's miss and lies inside the zero band;
- the gate reads `2.2204458827e-9`, which is `f64::EPSILON/ψ` to
  `7.5e-8`. That is the carrier's rounding read across the `1e-7`
  dihedral.

PR 9159 charges the lever at the end pin, reading `ρ/sin δ` there
(`dihedral_sine`). So these poses refuse `SectionUnresolved`, the kernel's
limit, as the PR's base read them. Before that charge they refused
`OnPlane`, which blamed the input.

## What is owed

Re-pose the pin as the vertex's distance to the carrier
(`[simple.conditioned]`: re-pose, never charge). That distance carries
no `1/sin δ`, and these poses would read the input's `6.5e-11`, which is
on the plane. It changes what every section end pin decides, so it is
not PR 9159's. When it lands, the `ρ/sin δ` charge leaves with it.

## The class

A charge removed by a re-posing can have been covering another lever by
accident. On PR 9159 the read-back charge (`READBACK_ROUNDINGS`, gone with
the foot read) was what made these poses read unresolved on the base.
When a charge is removed, check what else read it.
