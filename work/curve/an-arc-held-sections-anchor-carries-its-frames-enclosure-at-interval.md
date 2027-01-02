---
id: an-arc-held-sections-anchor-carries-its-frames-enclosure-at-interval
kind: issue
title: At Interval a section held on its arc, a plane's or two equal cylinders', carries its frame's enclosure into its anchor and its anomaly
status: open
opened: 2026-12-13
priority: P2
cost: M
---


Filed by `conic/anchor` (PR 9159), which mints `plane_cylinder_section`'s
tilted ellipse held on its arc (`TiltedSection::level_with`,
`crates/geom-brep/src/intersect/tilted_section.rs`).

At `Interval` the anchor `f + r·(cos θ₀·ŵ + sin θ₀·v̂)` is formed from
the minted principal frame (`ŵ`, `v̂` from `tilted_section_major`, about
`3e-15` wide on a unit fixture), so the anchor is about `1e-14` wide
where the centre-held section's centre, `o + a·t*`, read no frame. The
parameters the join reads off it (`SectionConic::param`, the conic's
azimuth turned by the anchor's anomaly) come out about `4e-13` wide.

Measured on `split_section_rings::plane_section_areas_enclose_the_closed_form_at_interval`
(`crates/sweep/tests/split_section_rings.rs`): the outline's area
enclosure is `1.3e-12` wide against `1.7e-13` on the base. The
enclosure still holds the closed form. That PR moves the row's bar from
`1e-12` to `4e-12`.

Not measured: which step widens the parameters tenfold past the
anchor's own width (the turned azimuth's pair at `Interval`, the join's
period arithmetic, or `Azimuth::near`'s own enclosure), and whether an
anchor formed without the frame (on the ruling through the pivot, its
across-axis offset read from the wall's own frame) narrows it.

## Where the hold engages, the step divides by the tilt

The frame's enclosure is not the only width. `TiltedSection::level_with`
reads `ξ` at the pivot's own scale with no division by the tilt, but
where `ξ` is held to `±(1 − |c|/2)` the anchor steps along its ruling to
the plane by `r·(ŵ·n)·(ξ − cos θ₀)/c`, which divides by `c`. At
`Interval` that step carries `ξ`'s whole width scaled by `1/|c|`, so the
held anchor's box runs `r·w_ξ/|c|` along the axis (both reviews of PR
9159, r1 n2 and r2 MINOR-2; r2's `cyl.rs`, r = 1, `ξ` beside ±1):
`1e-14` wide unheld, held `5e-12` at `c = 1e-3`, `4.7e-10` at
`c = 1e-5`, `4.5e-8` at `c = 1e-7`, and with the pivot past the section
(`ξ = 1.3`, `−2`) at `c = 1e-7`, `1.0e-2` and `3.3e-2` m. The phase is
then `6e-7` wide at a tilt of `1e-5` against `2e-9` unheld (r1). The
enclosures are sound (no midpoint off a surface past its width), and the
base's far centre was comparably wide (`u·r/c²`, by estimate); it is a
cost of the `Interval` lane, which the f64 lane does not pay.

## Two verdicts it moves at 1e-12 (2026-12-14, PR 9159 triage)

Two slow rows certify on the PR's base and escalate on its head. Both are
`sweep::split_section_rings` at ε 1e-12:
- `a_block_through_a_seam_corners_section_face_beside_its_arc_reads_its_crossing`;
- `a_seam_corners_section_faces_are_embedded_beside_their_arcs_in_every_pose`,
  at `Interval`.

Each fails at the same place: `Join(Euler(DescriptionUncertified { Minted,
Escalated { EndpointEnd, sample 8, carrier_endpoint_end } }))`. The minted
section edge's end-pin distance encloses `[0, 1.1102627e-12]`, which is 11%
past ε. The read parameter's width (about `4e-13`, above) times the
section's speed accounts for it. That makes it a loss of the `Interval`
lane, sound and terminal, where the truth is on the pin. The rows stay red
until this item narrows the parameter.

**Witnesses, pinned (PR 9159).** The two rows above pin this refusal at ε
1e-12 at `Interval` (`split_section_rings::the_anchors_interval_loss`),
and red if the split builds there. Un-pin them when this item lands.

## A third witness: the lens sliver's section edge, on the wall, its enclosure wide at 1e-12 (2026-12-22)

Traced by EMBEDCORNER's lane `embedcorner/lens-1e12` for
`work/embedcorner/main-red-the-lens-slivers-interval-row-is-red-at-1e-12-since-it-landed.md`.
`a_sliver_whose_wall_closes_a_lens_at_one_vertex::at_interval`
(`crates/topo/tests/a_sliver_whose_wall_closes_a_lens_at_one_vertex.rs`)
splits the seamless drum (radius 0.53) by a plane leaning 0.2 rad off
its axis. At ε 1e-12, turned 0.7 rad about `(1, 2, 3)` and mirrored, the
minted section ellipse (wall `1v3` ∩ split plane, arc-held, `ξ` held) is
refused at `carrier_on_surface_1`: turned at sample 6, `±1.178e-12`,
its first refused sample; mirrored at sample 0, `±1.274e-12`, its first
sampled, though its samples run to `±2.72e-12` (sample 6), so its
refusal starts near ε 2.7e-12. The residual is honest: every
sample's enclosure is centred within `2e-16` of zero, and the `f64` row
certifies its own carrier in every pose. Only the enclosure is wide. Measured in the
turned pose:

| step | width |
|---|---|
| plane normal, wall axis (the turn's rounding) | `1e-15`–`6e-15` |
| `tilted_section_major`'s frame `u, v, w` (normalised over a tilt sine of 0.2) | `3e-14`–`9.8e-14` |
| `ξ`, then the held anchor | `6.5e-13`, then `1.0e-13`–`1.3e-13` |
| the span's ends `t₀`, `t₁` read off the anchored ellipse | `7.0e-13` |
| sample 6's station `t₀ + (t₁ − t₀)·¾` (`t₀` read twice) | `1.75e-12` |
| the sample point | up to `1.3e-12` |
| its residual on the wall | `2.36e-12` (`±1.18e-12`; band zero `1e-12`) |

As built, where the axis is exact, `t₀` is `2.2e-14` wide and the
residuals reach `±2.3e-14`; a hundred units out, `t₀` is `1.12e-13`
wide and the residuals reach `±1.14e-13`, both far inside the band. At ε ≥ 1e-9 the same two
poses certify the edge, and since PR 12090 they build
(`work/germ/a-turned-seamless-drum-refuses-its-tangent-split-at-interval.md`).

**Two narrowings measured (local, MEASUREMENT ONLY branches, never
merged):**
- The major direction taken from the centred-form frame
  (`Real::square_frame(n, a × n)`, `u = −v`;
  `embedcorner/lens-1e12-measure-frame`): the turned anchor falls to
  `5.8e-14`, `t₀` to `3.7e-13`, the worst residual to `6.4e-13`, and the
  turned pose reaches `split_ring_path_turn`. The mirrored pose still
  refuses (`±1.05e-12`, sample 5): its anchor is `7e-14`, but its `t₀` is
  `5.8e-13`, the read parameter about eight times the anchor's width.
  That step is still the one this item names unmeasured.
- The description's residual samples read at point stations, the `f64`
  station entered as the point it is (as `certify::held_station` does
  for a stated image; `embedcorner/lens-1e12-measure-point`): every
  sampled residual is at most `4.3e-13` in both poses, and the turned pose
  reaches `split_ring_path_turn`. The mirrored pose then refuses its
  midpoint witness (`WitnessSurfaceResidual`, `±1.34e-12`), which reads
  the carrier at `mid_param(t₀, t₁)` of the wide ends.

Each pose's refusal ends when this item narrows the read parameter,
or the ends' width stops reaching the residual checks. The mirrored pose
carries a second width past the band from the same parameter, on the
split plane `4v1`: with the wall's residuals read narrow (a MEASUREMENT
ONLY variant in the review of PR 9811) it refuses there,
`carrier_on_surface_2`, sample 2, `±1.02e-12`; narrowing the wall's
check alone does not close it.

**Witness, pinned (PR 9811).** That row requires this refusal, turned
and mirrored at `Interval` at ε 1e-12 exactly, on an enclosure that
holds zero and is no terminal sliver, and reds when either pose builds
or refuses otherwise there (`pinned`, `requires_the_pinned_refusal` and
`the_sections_interval_width` in the same test file); at every other ε
it reads the shared fixture's `sliver`
(`crates/topo/src/lens_fixture.rs`, `topo::test_support::lens`), which
excuses `split_ring_path_turn` alone. Remove the pin when this item
lands: those items and `enclosure` and `CONIC` go from the test file,
and the fixture is untouched.

**2026-12-24 (ONEROUND, `oneround/least-eps-rows`).** At the least admitted
ε, 1.37e-12, the end pin (`[0, 1.11e-12]`) is decided and the same split
refuses on the edge's witness at mid-span instead, `WitnessMidpoint` over
`[0, 1.6199e-12]`. Both `split_section_rings` rows pin that
(`the_anchors_interval_loss`).

**2026-12-25 (BOXFINISH).** The split no longer refuses at the least ε. A
chord's arc now ends at the conic's own reading of its end
(`geom_core::period::Period::run_end`, PR 10682), and both
`split_section_rings` pins are gone. With the end put back to the start plus
the run, the split refuses on `EndpointEnd` over `[0, 1.4027e-12]`.

One loss was behind the split's and is pinned in its place, in
`a_seam_corners_section_faces_are_embedded_beside_their_arcs_in_every_pose`:
seams at 1, the half below, mirrored, at `Interval` at ε 1.37e-12. The wall
and the section face refuse `Uncertified { shared: Edge(15v1), arm: Departure
}` across an arc of the section's ellipse. At `f64` the pose reads `Embedded`,
and the other three poses pass that arc and refuse across the cap's straight
chord. That the width is the arc-held parameter's is a guess from the pose and
the ε, and is not traced.

## The second mint, and what PR 11604 narrowed (2027-01-02)

Two equal cylinders' ellipses are held on their arcs since PR 11604. Each
is held at a node wherever the axes cross within the consumed region's own
distance, and the short one always. A node's anomaly is exact, so those are
not under this row: over 240 poses of two crossing rods at each of ε 1e-9,
1e-10, 1e-11 and 1.37e-12, none is lost against the centre-held mint. The
long one, where the axes cross farther out, is held level with the reach's
pivot (`TiltedSection::level_with`) and is under this row.

**The tilt's sine was the widest part, and no longer reads the frame.**
`level_with` divides by `ŵ·n`. Formed from the frame it was `2.4e-9` wide
where the normal is `3.6e-10` and the axis `7e-12` (two unit rods at 0.1
rad, input boxes `1e-12`). It is now `|a × n|`, read off the two directions.
This is the plane's section too, whose tables above are from before and were
not taken again.

Widest coordinate of a member of the long ellipse, point inputs, ε 1e-9:

| angle, rad | centre-held, before PR 11604 | level, sine off the frame | as now, each flank |
|---|---|---|---|
| 1 (at a node) | 1.2e-13 | 2.6e-13 | 1.3e-13, 1.3e-13 |
| 1e-1 | 1.4e-12 | 3.5e-12 | 1.3e-12, 7.9e-13 |
| 1e-2 | 7.4e-11 | 2.3e-10 | 6.0e-11, 2.8e-11 |
| 1e-4 | 6.6e-7 | 2.2e-6 | 5.2e-7, 2.3e-7 |
| 1e-6 | 6.6e-3 | 2.2e-2 | 5.2e-3, 2.3e-3 |

What is left in the level one is its anomaly: a box, where a centre's or a
node's is exact. For a plane's section there is no node to hold, and a
vertex near the reach is the candidate (the elliptic wall's section takes
one past thirty degrees, `crates/geom-brep/src/elliptic_wall.rs`).
