# EMBEDCHART — review: sphere-corner

Read `briefs/review-common.md` (same branch) first; it binds.

- **PR**: evgunter/cad 8049, branch `embedchart/sphere-corner`.
- **Frozen head**: `01258e6d802d50768ce968e2d2424f012f43c10e`.
- **Implementer brief**: `briefs/sphere-corner.md` and
  `briefs/trace-then-fix-common.md`.
- **Row**: `work/embedchart/a-spheres-seam-circle-meeting-an-off-axis-circle-has-no-chart-that-reads-both.md`.
- **Probe branch**: `embedchart/sphere-corner-review-<your letter>`.

## Settled: do not review

The orchestrator has decided where the image lives. `OnSphere`
encloses the 3-D carrier through the chart's inverse inside
`injective.rs`. The 2026-12-02 decision on
`curved-presentation-reads-plane-and-cylinder-images-only` rejects that
form. This PR lands as an interim step, and whichever of this PR and
`embedchart/chart-image` (PR 8050) lands second replaces `OnSphere`
with the lifted stored row. **Review `OnSphere` for soundness only**,
not for its home.

## Claims to falsify

1. **`OnSphere` encloses the image and its rate.** It encloses
   `u = α(x,y)` and `v = atan2(z,ρ)`, and their rates, over each
   parameter range.
   - Check that `geom::Azimuth::about_middle` holds one copy of each
     point's angle, and that it refuses a box that reaches the axis or
     is wider than a half-plane.
   - Check that the shift by whole turns near the vertex is outward.
   - Check that `leaves_line` scanning every copy makes the reading
     independent of which copy is taken.
   - Try a circle passing near a pole, and a circle crossing the
     chart's seam `u = 0`.
   - Run `Interval` poses far off and turned.
2. **`chart_regular`'s sphere arm is load-bearing and sufficient.** It
   requires a rectangle strictly off both poles and under a turn wide,
   so the chart is one-to-one there. Check that `FRAC_PI_2` rounding
   below `π/2` is the sound direction. Build a face holding its pole
   and a corner next to the pole.
3. **The sphere arm of `reading` is sound.** It reads a shared parallel
   or meridian against a circle with no stored image as
   `Reading::Line`. Its checks: the vertex within the band, the
   held-axis rate strictly positive on every piece meeting `R`, no
   piece returning to `R`, and `only`.
   - Find a reflex sphere corner that the reading certifies. M1 is one
     such case; try others.
   - Try a meridian shared against an off-axis circle tangent to it
     at the vertex.
4. **`poses_of`'s `unread_corner` is a cost guard, not a soundness
   gate.** Confirm that a pose's reading is checked by the same
   guards as the stored chart's.
5. **Mutants M1–M4 go red.** Write the mutant the PR did not run: for
   example, the azimuth shift by a turn in the wrong direction, or the
   latitude's principal branch replaced by the other.
6. **No `Crosses`/`Violated` became `Embedded`; the re-pins are
   honest.**
   - Check that the lune's ball-crossing rows still read `Violated`.
   - The two pinned refusals that now hold
     (`a_lunes_hollow_…`, `a_two_arc_lunes_hollow_…`) must be truly
     embedded.
   - Run the census door on sphere, ball, lune and lens bodies the PR
     did not ask. Its sweep run was partial: 66 tests.
7. **The §5 sweep is complete**, in particular the second pass for
   readers that decide "no image" without naming the image.

## Coupling

EMBED's PR 7974 re-pins the same lune test under another name. Note
any conflict, but do not resolve it.

## Out of scope

- The red rustdoc gate on main.
- The `ruled_region_rows` count, which is GREEN's.
- The `region.rs` conic-centre census pin.
