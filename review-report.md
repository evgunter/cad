# Review of PR 10812: an arc extrudes along any vector out of its sketch plane

Head read: `1bf580fabc`. **Verdict: APPROVE-WITH-FIXES.**

## The diff

`git diff d6d181b1b 1bf580fabc`. The head's second parent, `d6d181b1b`, is
PR 10460's head and already holds main (`9a58c2931`, the merge base with
main), so what is left is this lane's: 41 files. The merge was read by
setting this against the lane's delta before it (`b1bf3aaac` over the merge
of `4dfd31b64` and `366f4524a`). Nothing of the lane's own was lost: what
went is what PR 10460 now holds (`turned_to`, `touching_ruling`, the
spheroid's extents, the divider's section).

**The gate has not run on this head.** Its only check, `merge ref`, is red:
main has moved and conflicts in `geom-brep/src/lib.rs`, `within_band.rs`
and `topo/src/merge_faces.rs`, none of them this lane's.

## MAJOR

None.

## MINOR

1. **A round post whose slide is boxed about zero refuses at any width, and
   the base builds it** (`Surface::swept_from_circle`,
   `crates/geom/src/surfaces/elliptic.rs`; sure). `lean.dot(lean)` over a box
   about zero reads below zero, its root is poison, and neither form is read.
   A 1 cm post, 6 cm high, slide `0 ± 1e-15`: `DescriptionUncertified` with
   an invalid margin, at `Interval` and `Sym<Interval>`. The base builds it
   to `± 1e-10`. With `lean.x.powi(2) + lean.y.powi(2)` planted it builds
   again. The boxed-lean row on BOXFINISH does not cover it: there the cause
   is width. Row pushed, ignored as red.
2. **PR 10460's round twins now read elliptic walls**
   (`crates/step-import/tests/an_elliptic_wall_is_read_where_a_round_one_is.rs`,
   its fixtures `bore_round`, `slot_round`, `leaned_cap_round`,
   `void_tangent_round`; sure). They state `ELLIPSE(1.0, 1.0)`, which this
   lane keeps elliptic. The rows pass, but the suite's settled half ("one
   body on a circular wall") no longer exists, and
   `a_nearly_round_post_imports_under_a_leaned_cap` never reaches "the whole
   range where the wall is stored as its mean circle". It came in with the
   merge. Stating the twins as `CIRCLE` restores them.
3. **TESSLANE's new row is wrong on its main point**
   (`a-thin-elliptic-wall-refuses-to-mesh-with-a-folded-triangle`; sure).
   "At any target" and "a finer target does not help, so the target being
   wider than the section is not the cause": the row's own obround along
   `(10, 4, 0.1)` meshes closed at 1e-4, 3e-5, 1e-5 and 3e-6. The section's
   sharpest radius `b²/a` is 4.3e-5. The refusal starts at 4.6° above the
   plane at a target of 1e-2 and at 1.4° at 1e-3; a plate whose corners have
   a radius of 0.05 refuses from 10° at 1e-2. Whoever takes the row is sent
   away from the cause. Row pushed.
4. **The refusal that a shallow vector meets first does not say to extrude
   more steeply** (`ExtrudeError::SliverRim` and `SliverJoin`, `extrude.rs`;
   sure). They refuse from `r·sin²θ < K·ε`, the section's sharpest radius,
   and `WallFlattened` from `r·sin θ < K·ε`, four orders lower at 1e-9. So
   the new sentence is the rare one. The common one reads "meet the same way
   along all of it, between the points it is read at ... Recourse: move the
   geometry". At 1e-6 a corner of radius 0.15 mm refuses so at 8.5° above
   the plane.

## NOTE

1. **A STEP file's round ellipse** (sure). Main reads no
   `SURFACE_OF_LINEAR_EXTRUSION`, so no file is lost against main. Against
   PR 10460 a wall stated by `ELLIPSE(r, r)` imports and is then cut by no
   Boolean: `slot_round.stp` less a slab refuses, and builds under the
   kernel's reading. A `CIRCLE` imports circular. No row in the four files
   that I ran held that; one is pushed.
2. **A fourth gap, small** (sure): between about 0.15° and 0.01° above the
   plane an oval and the bored rectangle build and finish, and
   `validate_pseudomanifold` answers `CensusEscalated` or
   `CensusUnsupported`. Typed.
3. **`fillet_h6_cap_rim.rs`'s header** says that an arc rim is a corner "from
   twice the least height", and `rim_refused` that the sine is "in the band
   at the least". That holds of the class at a station, and not of the rim:
   `Span` refuses it up to `r·sin²θ = K·ε` (sure).
4. At 1.37e-12 some arcs of radius past 110 m build upright and refuse
   leaned (`NoOffsetBound`, `VolumeUncomputable`). Outside the size asked
   about (sure).
5. **The BOXFINISH row's P2 is right** by `work/README.md`: interval
   propagation is the band's own example. What a user meets: a leaning round
   post builds and shows, and a study over its depth or slide refuses from a
   half-width of 1e-9 and 1e-10 m, where a square post builds at 1e-4. The
   row should also name a slide whose nominal is zero.
6. **Two sentences of the PR's body** ("Three readers", and "Import also
   builds the ruling") still claim what is PR 10460's now.

## The claims

1. **The body: holds.** 15 000 random bodies (12 shapes, radii 2 mm to
   100 m times the shape's, leans 1e-14 to 150, both signs, tilted planes,
   three ε), against volume by the shoelace and circular segments, wall
   area by midpoint quadrature, and wall points run back along the vector
   onto the arc. No wrong body: an elliptic wall's volume is within 6e-11 of
   the closed form, relative, and a circular stand-in's within 2e-6 of ε
   over the wall at 1e-6. At 1e-9, 4 948 of 5 000 are clean; 48 refuse as
   past the session's box, and the other 4 are thin walls at leans past 75
   (rounding of the volume, and NOTE 2).
2. **The choice of form: right, and the whole of Ev's rule.** 8 640 leans
   at each ε, two fifths of them within a millionth of a switch, tangent arcs of two radii with no
   line between them and reversed turns included: circular, elliptic and
   mixed all build smooth at 1e-9 and 1.37e-12 up to a radius of 100 m. For
   a circle the rise is never less than the difference of the semi-axes, so
   the `max` decides nothing on this door. `Interval` took `f64`'s form in
   every body that built, 2 100 asked. `Dual` volumes and areas agree with
   closed forms across the switch, to 5e-7 at worst.
3. **No rim lost its certificate.** 1 500 upright bodies split by planes
   tilted from 0.05 ε to 40 ε, with volume, census, mesh and STEP of each
   half, at the three ε, and 700 split and reunited at 1e-9: the outcomes
   tally exactly as the base's do.
4. **Straight extrusions are the base's to the bit**: 720 depths, with
   their volume, STEP text, re-import and shell. Splits through the band
   differ in the image's form and in no outcome. An upright vector on a
   turned plane moves by rounding, since its in-plane part is not exactly
   zero.
5. **No largest lean, and `WallFlattened` stands where it says**, and names
   the small arc when only that one flattens. See MINOR 4 for the words.
6. See NOTE 1. `on_built.rs` was withdrawn from this review.
7. The three gaps are real. See MINOR 3, NOTE 2 and NOTE 5.
8. **Nothing hands on a wrong body.** Booleans, splits, sections, shells,
   offsets, fillets and chamfers of a leaning obround refuse typed wherever
   an elliptic wall is involved, and what builds matches a grid count. Moves
   and mirrors keep volume, census and mesh. Not asked: patterns, distance.

## Planted faults

21, against `an_arc_extrudes_along_any_lean`, `fillet_h6_cap_rim`, the two
wire suites and `geom`'s elliptic unit rows. **19 are caught**: the ruling
flipped, the depth's sign ignored, the turn's sense ignored, the frame's
`v` flipped, the frame unturned, the semi-axes swapped, `cos²` for `cos`,
the section fattened by 10 ε, the round wall left upright, the round
wall's second lean dropped, no rise (both doors), the switch at ε, the
switch at a quarter of ε, the rim's gate at ε, the band dropped, the band
refused, the refusal's segment index, and the importer's reading of an
ellipse.

**Two survive**: the switch without the difference of the semi-axes, which
is equivalent for a circle; and the importer storing every extruded conic
elliptic, caught by the row pushed here.

## Style

Questions exercised: Q1 to Q8. Those that matter most are first.

- **S1** (Q3, Q5; sure). `a_leaned_arc_builds_at_the_enclosure_scalars`
  (`an_arc_extrudes_along_any_lean.rs`) says "The box and symbol lanes
  build". It builds at `Interval` from point values alone: no box and no
  `Sym`. A test that did what the sentence says would have met MINOR 1.
- **S2** (Q2, Q4; sure). `extrude.rs`, module docs, step 7: "Both strut
  halves bound the one wall, on / so the strut is the wall's seam". The edit
  cut a clause in half.
- **S3** (Q1; likely). `axes` in `elliptic.rs` is `permuted` in `extrude.rs`
  word for word, `unreachable!` text included, and `leaned` is what the line
  arm's cycle, spin and cycle back does by hand. The turn of a frame by a
  lean now lives twice.
- **S4** (Q1; likely). `reads_round` and `cylinder_rim_axial` hold one rule,
  twice the rise read at the band, in two crates, and the switch is right
  only while they agree. Each states its half of ε, and neither names the
  other.
- **S5** (Q7; unsure). `swept_as` takes the choice of form as a closure so
  that one caller can pass `|_, _| false`. The importer picks its door by
  matching on `Curve3::Ellipse` in a tuple that carries the curve and its
  conic. A stated circle that leans is read by the rise of the circle, and
  the file's rims are not read there either.
- **S6** (Q2; likely). `SliverRim`'s doc and `rim_refused`'s comment run
  longer than the code and argue about the lever. What an arc's rim meets is
  the whole-edge `Span` reading, which neither names.
- **S7** (Q7; unsure). The round arm's two spins, with the `lean.x` over
  `√(1 + lean.y²)` between them, are exact at any lean in an arm that only
  runs below ε/2 over the radius.
- **S8** (Q8; sure). Lines left unwrapped by edits: `extrude.rs` (the
  `SmoothJoinRefuted` doc, "Reaching this means the"), `fillet_h6_cap_rim.rs`
  ("A tilt of 1/K at the least height"),
  `a_sweep_keeps_the_frame_it_is_handed.rs`, and the BOXFINISH row on frames.

## Not checked

- The slow set, the tour, the viewer, the wasm and Python builds. The whole
  tree on this head: only the kernel crates, `editor-core` and `pncad-py`
  were compiled, the last two by `cargo check --tests`.
- Whether a row outside the four files that I ran catches the importer's
  surviving fault.
- Patterns, distance, and the fused forms of a document (PR 10389).
- `Sym` beyond a post over boxes.

**Known reds, checked on main (`9a58c2931`) at 1e-6**:
`a_section_edge_imports_in_either_sense` fails there, and so do
`an_ellipses_projected_envelope_covers_its_residual` and
`a_circles_projected_envelope_covers_its_residual` at the seeds on PCERT's
row.

## Pushed with this report

- `sweep/tests/a_leaning_arcs_wall_across_the_choice_of_form.rs`: an oval of
  tangent arcs across the switch (green at the three ε, in the slow set), and
  MINOR 1 (ignored, red).
- `step-import/tests/a_round_section_is_read_by_how_the_file_writes_it.rs`:
  a circle against a round ellipse, and MINOR 3's mesh. Green at the three ε.
