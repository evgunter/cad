# Review of PR 11968 at `7414baf583`

**Verdict: approve with fixes.** The first hunk (the section's first axis) is
right in every pose I tried. The second (the volume over the edge alone) mends the four poses, but it also opens a silent wrong answer at the public
measuring door, where main refuses by name: finding 1. No body can reach it
today, as far as I could read.

Probes: `crates/{geom-brep,sweep}/examples/review_11968_*.rs`, `review/*_11968.py`.

## Correctness

**1. MAJOR (sure of the defect; likely that no body reaches it).** The volume
does use the conic past `[t0, t1]`.
`crates/geom-brep/src/props/elliptic.rs`, `boundary`: `chart_pcurve_of_edge`
now shows the conic within ε of the wall over the edge alone, but the lines after
it build the edge's height `rise + cos·cos u + sin·sin u` from the whole
conic's `semi_diameters()`, and its `turn` from the image's rate. That
form is the edge's height only if the whole conic is the wall's own section, which
the whole-turn read used to show and nothing shows now.

- Input: a wall of semi-axes (2, 1.25), and a patch on it whose top edge is an
  arc of a circle of radius `R` that touches the wall at `u = 0`, rising at 0.7
  rad, over so short a span that it stands 0.5 ε off the wall at most.
  `curved_face_loops` answers `Ok`, with no refusal:

| ε | R | span | area measured | true area |
|---|---|---|---|---|
| 1e-6 | 0.5 m | 0.89 mm | 1.707e-3 | 6.84e-4 |
| 1e-6 | 1000 m | 1.16 mm | 2.01e-1 | 8.85e-4 |
| 1e-9 | 3 m | 49 µm | 2.63e-5 | 3.75e-5 |
| 1.37e-12 | 0.5 m | 1.05 µm | 2.00e-6 | 8.00e-7 |

- With the second hunk alone taken out, all 18 of these are `OffSurface`.
  To repeat: `review_11968_volume osculating`.
- Bodies: the mint of a stored chart row (`topo/src/pcurves/mint.rs`,
  `analytic_derive`) still reads the conic over its whole turn, so it refuses such an
  edge first. I read this and did not build a body. But
  `work/pcert/a-conics-incidence-is-read-over-its-full-turn-not-the-edges-span.md`
  is an open row about that very read, and if the mint goes over to the edge's
  span, this becomes a wrong volume of a body.
- The doc of `chart_pcurve_of_edge` is for "a caller that takes the image over
  `[t0, t1]` and no farther", and its one caller does not keep to that.

**2. NOTE (sure).** The sweep row can go red only at ε 1.37e-12: with either hunk
out it passes at 1e-9 and 1e-6. The PR's slow-set job ran it at the default ε, so
its green there says nothing about either hunk; the nightly is its real gate.

**3. NOTE (sure): two reds that are not this PR's.**
- CI's slow set failed at this head on
  `pcurve_cache::circle_lane_rows::a_cone_sections_form_stays_within_its_bound`,
  a fuzz of a cone's form, seed `0x32ea505ea7c84c8f`, which I replayed. It is the open
  row `work/green/main-red-a-cone-sections-form-leaves-its-bound-…`, and the
  seed is a second witness for it. I did not replay it on main.
- `a_plane_splits_a_leaned_wall::a_leaned_post_is_cut_at_the_enclosure_scalar` is
  red at 1.37e-12 at the head, with either hunk out, and with both out (the merge
  base's sources). It asserts that the leaning cut refuses, and the cut now builds.
  `work/lathe/a-leaning-cut-of-an-elliptic-wall-refuses-at-interval-…` does not know this.

## The claims

1. **Axis, direction and sign: holds.** 4,000 random poses and 240 about round,
   at 1e-9 and at 1.37e-12: three frames, ten walls (ratio 1 + 1e-10 to 400), `|c|` from
   2e-4 to 1, both signs, headings on the axes, between, and where the two
   semi-diameters are equally long. Beside the body the ellipse is at most 1.9e-15 m off the
   wall and the plane (40 digits). Its first axis is the pair's own, sign included, to
   1 − cos ≤ 1.8e-10 (the worst within 2 bands of round), and no travel is reversed.
   With the hunk out the same poses reach 9.9e-13 m.
2. **Near round and over a box: holds.** 1,500 `Interval` boxes, most across the
   choice: no member's point left the hull. 154 refuse, by name, and the same number do with
   the hunk out, so it costs no pose. The hull is about half as wide as before.
3. **`Dual`: holds.** 2,999 poses, 40% within 1e-3 rad of the choice: the axis's derivative
   agrees with central differences to 2.4e-8 at worst.
4. **Volume over the edge: fails as worded (finding 1).** The rest holds: closed
   edges, over either seam, past half a turn, 6.1 rad, exactly half, both ways of
   the normal, against a quadrature: flux to 1e-13 relative (1e-11 on 200 m sections), and
   `Interval` encloses it wherever it answers. An edge 12 ε or more off inside its span is
   `OffSurface`, and 3 ε off escalates. One off only past its end is measured.
5. **Volumes: hold.** The shared volumes from my own slices at 25 digits agree with
   the row's four constants to 4e-15. 480 further operations at 1.37e-12
   on leaned discs, against a closed form, miss by 1e-13 at most where they build.
6. **Round walls and cones: holds, by test.** 1,500 sections of a round wall
   (`|c|` to 2e-4): 1.2e-15 m. 4,000 of a cone (semi-axis to 4 km): 1.7e-15 m.
   `Surface::swept_as` does form only the longer direction; read, not probed.
7. **Rows red without their hunk: holds.** The geom-brep row is red at all three
   ε with the direction always from the pair (9.1e-14) and always square to the other (1.8e-14). The
   sweep row is red at 1.37e-12 with either hunk out, each with the refusal that the
   row names (`Pcurve`, `VolumeUncomputable`).
8. **What still refuses: holds.** The fifth pose is `CarrierRead::Gap`, 0 to 5.97e-7, in
   all three operations and both spellings. The turned oval refuses at 3e-3 (0 to 1.93e-12) and 4e-3
   (1.45e-12), as its row says. Seeds 11 and 12 gave no `ResultInvalid`, though 100 s
   reached 1,071 of the 1,600 poses. No wrong volume and no panic.

**The same shape elsewhere.** I searched for `semi_diameters`, conjugate pairs and
`cross(n)`. `RoundWall::curve` (same file) takes a normal from the cross product of two
long vectors; its image stands within 7e-15 m of the round wall and the image plane, so
it is not a sibling. These still read a whole conic for one edge:
`topo/src/shell.rs` `edge_turn`, `topo/src/injective.rs`, `geom-brep/src/row_contact.rs`,
`certify.rs` and the mint. All of them can refuse a long section, and none gives a wrong answer by it.

## Style (Q1 to Q5 exercised)

- **The one that matters: Q4/Q5, sure.** The header of `props/elliptic.rs` changed one
  link and kept the sentence that rested on the old read (finding 1).
- Q1, likely. `pcurve_cache.rs` has a fourth door for one image: `chart_pcurve`,
  `_over`, `_over_ends`, `_of_edge`. `_over` and `_of_edge` differ by one flag, both take
  a span, and neither name says which one reads the turn.
- Q2, sure. The new comment in `elliptic_wall.rs` says that either reading may be asked for
  "near a round section". The choice is on `|A| = |B|`, which also happens far from round, where the two are nearly
  parallel (normal between the axes). It is right there too, since `θ` jumps with it. The PR's body says the same.
- Q3, likely. The geom-brep row's bound is 1e-14 and its second mutant shows 1.8e-14, so a
  small change of fixture would leave that mutant alive.
- Q1, sure. `first` is picked by coordinate in three lines, which is `Vec3::select`
  (`crates/geom-core/src/linalg/vec.rs`) written out.
- Q4, unsure. The sweep row's *Not yet* cites a row that has another body at 1e-6, not these four.

## Not checked

The whole suite, and the leaned slow rows past those named; a body for finding 1; the slope table and the `ClassificationInvariant` poses; the sweep poses at
`Interval`; `Dual` through a Boolean; 2 of the 3 ε for the seeds; whether main alone shows the cone fuzz's seed.
