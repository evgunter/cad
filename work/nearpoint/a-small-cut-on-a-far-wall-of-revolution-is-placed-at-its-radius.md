---
id: a-small-cut-on-a-far-wall-of-revolution-is-placed-at-its-radius
kind: issue
title: A cut face of revolution is placed by its axis's distance times its image's slack, so a small corner cut on a far wall never reads its volume's sign
status: open
opened: 2026-12-25
priority: P2
cost: M
---

## What

The rotational quadrature lane reads a cut face's flux about its chart's
origin and moves it to the shell's point `c` by `(o − c)·A⃗`
(`topo`'s `quad_lane::rotational_face`, `ChartArea::about`). The term is
padded by `|o − c|` times the ribbon between the carriers and their
images (`quad::rotational`'s `chart_term_pad`), so its width is the wall's
radius times the envelope times the edges' lengths, and no round removes
it. `[geom-brep.face-anchored.shape]` asks a curved face to be read at its
own anchor, as the closed forms are.

`crates/sweep/tests/a_corner_cut_on_a_far_wall_reads_its_sections_width.rs`
cuts a corner 12 ε deep off a plate whose wall is 10 km in radius. At ε
1e-9 the corner's volume is about 1.6e-23 m³. The wall's flux about the
corner is enclosed in `[−1.23e-12, 1.21e-12]`: 5.6e-13 a side is the pad,
and the rest the vector area's own width at that lever. So the split
refuses with `VolumeSignUnresolved`.

Before this row's PR the lane summed `A⃗` at `f64` about the axis and left
that sum's rounding out. The same face read `[6.7e-13, 2.98e-12]`, which
does not hold its flux, and the corner passed as positive by the luck of
that rounding's sign.

`work/spiricarm/a-seam-split-slivers-measure-stops-at-its-floor-2600-volumes-wide-since-the-rotational-cylinder-lane.md`
is a volume bracket of the same shape at radius 1, whose cause was not
read there.

## Done when

The lane reads a cut face's flux about its own corner, as an anchor's
offset times the projected area and a curvature term, with the slack's pad
at the face's size. The corner above then reads its sign at ε 1e-9.
