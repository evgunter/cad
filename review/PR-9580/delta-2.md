# PR 9580, delta read 2: where a section's rulings are stored

Read: `b1d2d2c9b7..2f8f5a282f` on `oneround/ev-admission-floor-wip` (one
commit, `2f8f5a282f`), per `briefs/admission-floor-delta-2.md`. Builds
under my own target directory; every probe and mutant was reverted and the
tree left clean. Main was **not** rebuilt in this read: where I say "main",
it is the measurement of delta 1 (`d110898afe`).

## Verdict

**APPROVE-WITH-FIXES.** The fix does what it says: the three bodies of
delta 1's MAJOR build and pass the gate, the new rows go red with the fix
undone at both ε, and I found no reader that still takes a ruling's
parameter zero or its origin for the apex.

Counts: **0 MAJOR**, **2 MINOR** (1 DEMONSTRATED at its site, 1
DEMONSTRATED), **4 NOTE**. Style: 2 items.

The one thing to fix or file: a second mint of the same class, the plane ×
cone **ellipse**, which is held at a derived vertex (MINOR 1). I could not
build a body that reaches the door through it, so it is not a MAJOR.

## The claims

| # | Claim | Result |
|---|---|---|
| 1 | no reader takes a ruling's parameter zero, or its origin, for the apex | **holds.** BY-INSPECTION over every consumer (list below), and DEMONSTRATED for the one reader that did: with it put back to zero, two existing rows go red. likely |
| 2 | `l.param(apex)` is good enough where it is read | **holds.** It is read only where the apex is held in the region (`plane_cone.rs:236`), so the apex is in the box; the ray's end then misses the apex by at most 5.1e-13 m at the box's corner (measured, below), 0.37 of the least ε, and 1.3e-13 m at 1 km. Near the stored bound (apex 730 km off) it would be 3.2e-10 m, but the rays are not read there: an apex outside the region takes `cut_line`, which reads no apex. sure of the arithmetic, likely of "only there" |
| 3 | no other mint stores a derived far point | **one does**: the plane × cone ellipse's near vertex (MINOR 1). A second, the bisector ellipses' centre, can stand off only as far as its own semi-axis, which the door charges anyway (NOTE 1). Every other mint I read stores a point of the piece, the reach's foot, or a centre within its own radius of the piece (list below). No body shown for either. likely |
| 4 | the new rows go red with the fix undone, at 1e-9 and at the least ε | **holds.** DEMONSTRATED: 4 rows red at 1e-9 (tank, tube), 2 red at 1.37e-12 (column). sure |

### Claim 1: the consumers

Every match of `ApexLinePair` / `ApexTangentLine` in `crates/` is in
`geom-brep` or `topo`; `sweep`, `step-export`, `mesh` and `editor-core`
name neither.

| Consumer | What it reads of the line | Apex taken from |
|---|---|---|
| `pair_section/plane_cone.rs:236` `apex_node` (apex held) | span from `region_span`, rays parting at `l.param(apex)` | the cone (`pose.apex()`) |
| `pair_section/plane_cone.rs:241, 252` (apex not held) | `cut_line` against the region | not read |
| `topo/boolean/join.rs:2412` → `on_one_line` | distance of a site from the line, `dir × (at − origin)` | not read |
| `topo/boolean/fan.rs:450` | `dir` only; the ray is `apex.onto_nappe_of(dir, …)` | the cone's `ConeApex` |
| `topo/splitting/join.rs:393` `ruling_pairs` | `line.distance(p)`, `dir` | not read |
| `topo/chord_join.rs:2026` | `Straight` → no carrier (the chord is the carrier); `Tangent` → `ruling.param(p)` of the two vertices | not read |
| `topo/offset_axial.rs:3150` → `:2793–2859` | distance of the old middle; the chosen line's `origin` and `dir` become the moved edge's carrier | not read (and the carrier is now held at the reach, which is the point) |
| `topo/offset_derive.rs:989` | the two carriers, whole | not read |
| `topo/boolean/join.rs:2702`, `vtxfac.rs:4367`, `replace_face.rs:5647` | the variant only | not read |
| `topo/replace_face.rs:7142, 7222` (rows) | re-keyed to `line.param(Point3::origin())` | the row's own apex |

Carriers passed on: an edge on a ruling now stores the foot. Its pcurve
reads `origin − apex` against the cone (`pcurve_cache.rs:13716`), never
zero; properties and STEP's writer read a line by any of its points. The
cone pairs' own rulings through a shared apex are not minted as lines at
all (`pair_section/cones.rs`: `Unminted` / `General` / a circle).

Demonstrated for the reader the commit changed (`apex_node`, the line
`let at = l.param(apex);` put back to `T::zero()`), on the fixed storage:

```
cargo nextest run -p geom-brep -p topo --features test-support -P ci \
  --ignore-default-filter --no-fail-fast -E 'test(/apex|plane_cone|pn_|cone_cap|generator/)'
FAIL geom-brep::all a_plane_against_a_cone_is_built_on_the_section_value::every_plane_cone_pose_lists_its_components
FAIL topo::all a_slit_tip_at_a_cone_apex_reads_its_full_turn::a_boolean_through_the_apex_at_the_slits_tip_builds
Summary: 343 tests run: 341 passed (1 slow), 2 failed
```

The other 341 pass on the fixed head with the reader at zero or not, so
none of them leans on the origin being the apex. Run at 1e-9 only (NOTE 3).

### Claim 2: the apex's parameter

`Line::param` is `(p − origin)·dir / |dir|²`, and the stored origin is
`apex + dir·t`. Measured in f64 over 200,000 random poses each (python,
the same two formulas; `|apex|` from the world's origin, the region's
centre `gap` from the apex):

```
|apex|=1 m,     centre 1 m off:      |l.at(l.param(apex)) − apex| <= 3.7e-16 m
|apex|=1000 m,  centre 1 m off:      <= 1.3e-13 m
|apex|=1000 m,  centre 100 m off:    <= 1.6e-13 m
|apex|=1732 m,  centre 1000 m off:   <= 5.1e-13 m
|apex|=1732 m,  centre 3464 m off:   <= 1.4e-12 m     (wider than the box allows)
|apex|=7.3e5 m, centre 7.3e5 m off:  <= 3.2e-10 m     (not read: the apex is not held)
```

So the node's point (the apex, exact) and the rays' ends differ by the
rounding of a point at that place, which is what every edge between two
vertices carries already. Before the fix the difference was exactly zero.

### Claim 3: the mints

"Near" below means within the piece or the reach the section was asked
at. Production code only; I read each of these, and grepped the rest of
`geom-brep/src`, `topo/src`, `sweep/src` and `geom/src` for
`Curve3::line`, `Curve3::Line(Line {`, `Circle::new`, `Curve3::ellipse*`
and `Surface::…{` (353 line sites, most of them rows and readings that
store nothing). The blends (`sweep/src/blend`) I read only at their
`Surface::` and line constructions, not through their callers. unsure of
completeness there.

| Mint | Stored point | Where it can stand from the piece |
|---|---|---|
| plane × cone rulings, `intersect.rs:2943` (this fix) | the reach's foot on the ruling | near |
| plane × cone tangent ruling, same `gen_at` | the same | near |
| **plane × cone ellipse, `intersect.rs:3059–3078`** | **its vertex nearer the apex's foot** | **`r/(θ+α)` for a cone of radius `r` at the piece, half-angle `α`, cut by a plane leaning `θ` from the axis: MINOR 1** |
| plane × cone circle, `intersect.rs:3027` | centre, on the axis in the plane | within its own radius |
| plane × cone parabola, hyperbola | a rational NURBS arc between the corners (`conic_arc.rs`) | not asked by the door (splines list nothing, filed) |
| plane × cylinder rulings, `intersect.rs:1390` | `foot ± w·half`, `foot` the reach's pivot on the axis dropped to the plane (`extent.rs:2227`) | near |
| plane × cylinder ellipse, `intersect.rs:1220` | `tilted_section_anchor`: on the arc at the reach's foot | near |
| plane × cylinder rim, `intersect.rs:1213` | centre | within its radius |
| plane × plane line, `intersect.rs:1627` | the caller's `at` (the region's centre or the edge's point) moved onto the line | near |
| cylinder × cylinder parallel rulings, `intersect.rs:2080` | from the reach's pivot on the first axis (`CcStance::Parallel::foot`) | near |
| **cylinder × cylinder bisector ellipses, `pair_section/cylinders.rs:733`** | **the axes' crossing, held at the centre** | up to its major semi-axis `r/sin(φ/2)`: NOTE 1 |
| plane × sphere, sphere pairs, plane × torus circles and spirics | centres on the surfaces' own axes | within the surface's own radii of the piece |
| extrude and sweep edges, `extrude.rs:785, 1349`, `swept.rs:868` | a profile point | on the piece |
| offset edges, `offset_axial.rs:2856, 3018` | the section's own origin, or the old origin moved by the offset | as the carrier it came from |
| blend contact line, `blend/contact.rs:106` | the contact's first end | on the piece |
| importer's rulings, `step-import/src/build.rs` `generators_through` | the point's foot on the ruling (delta 1) | near |
| `geom/src/pole_form.rs:57` `cone_generator` | the apex | used for rays from an apex that is in the face, and for properties; not passed to a stored edge that I found. likely |
| cone surfaces (sweep, offset, blend) | the apex | not asked (Ev, 2026-12-22) |
| planes, lines and cylinder axes the user draws | as drawn | filed: `work/oneround/a-planes-lines-and-cylinder-axes-are-anchored-at-their-point-nearest-the-box-centre.md` |

A foot from the world's origin is never farther from the origin than the
piece is, so that anchor cannot fail the door for a piece in the box.

### Claim 4: the rows

With `Curve3::line(reach.foot_on(ruling), ruling.dir)` put back to
`Curve3::line(ruling.origin, ruling.dir)`:

```
cargo nextest run -p sweep --no-fail-fast -E 'test(/a_slender_cone_halved_through_its_axis/)'
1e-9:      FAIL a_tank_meets_half_a_space, a_tank_less_half_a_space,
                a_tube_meets_half_a_space, a_tube_less_half_a_space     (column rows pass)
           "the cut builds: … its carrier stores a line's origin reaching 268706.5589191465 m
            past the 7.3129e5 m the kernel …"
1.37e-12:  FAIL a_column_meets_half_a_space, a_column_less_half_a_space (tank, tube rows return unread)
```

On the fixed head all six pass at both ε, and my delta-1 probe reads
`BUILDS+GATE OK` for r=10 m / 0.1 mm over 10 m and r=1 m / 10 µm over 10 m
at 1e-9, and r=0.5 m / 2 mm over 5 m at 1.37e-12, intersect and subtract.
What was refused on main in delta 1 is still refused the same way (the
100 m tank halved; r=1 m / 1 mm over 2 m at the least ε; the two
`ChartResidual` frusta at the least ε).

## MINOR

### 1. The plane × cone ellipse is held at a derived vertex (DEMONSTRATED at the site; no body shown)

`crates/geom-brep/src/intersect.rs:3059–3078`: the tilted ellipse is
anchored at `apex − n·apex_gap + u_major·near_vertex(δσ)`, "its vertex
nearer the apex's foot". The comment argues that the arc there is stored
at its own scale "however far the centre lies", which was the concern
before this PR. Under the rule the fix states, it is the same fault as the
rulings': a derived point of the section, not a point near the piece. The
plane × cylinder ellipse beside it anchors at the reach's foot
(`tilted_section_anchor`, `:1258`).

Where it stands: for a cone of radius `r` at the piece and half-angle `α`,
cut by a plane leaning `θ > α` from the axis, the near vertex is
`r/(θ+α)` up the axis. It passes the bound `B` only when the apex stands
more than `2B` off and `α < θ < r/B − α`.

A probe row appended to `crates/geom-brep/tests/intersect_table.rs`
(reverted): a cone about `z` with radius `r` at the origin, a plane
through the origin leaning `lean` from the axis, asked at a ball of radius
`2r + 10` about the origin; the ellipse's `stored_extent()` given to
`session_box::stored_past_reach`:

```
eps=1e-9      r=10  apex 2000 km off  lean=7e-6   REFUSES: its carrier stores an ellipse's anchor reaching 102039.8922316883 m past the 7.3129e5 m …
eps=1e-9      r=10  apex 1000 km off  lean=1.5e-5 admits
eps=1.37e-12  r=0.5 apex 2500 m off   lean=2.5e-4 REFUSES: … an ellipse's anchor reaching 109.2390839667 m past the 1.0019e3 m …
eps=1.37e-12  r=5   apex 5000 m off   lean=3e-3   REFUSES: … 248.1251732123 m past the 1.0019e3 m …
eps=1.37e-12  r=0.5 apex 1250 m off   lean=5e-4   admits
```

Why not a MAJOR: I could not make a body reach it. Twenty-six leaning
cuts (thirteen poses) of slender frusta through sweep and the Boolean (a prism with one leaning
side, intersect and subtract, both ε, vertices from 227 m to 1,667 km off)
were every one refused **before** this door, on this head: "where the
surfaces of a face of each solid meet is undecided", `ChartResidual`,
`MapResidual`, "a face's boundary could not be mapped onto its surface",
and a hyperbola where the lean fell under the half-angle. That includes
the controls whose vertex is well inside the bound. I did not run them on
main, so I cannot say main builds any of them. The window is also narrow:
at 1e-9 a 10 m tank needs a lean of 50 to 90 µm over its 10 m.

Fix or file: anchor it as the cylinder's is, at the reach's foot on the
arc. sure of the site and the arithmetic; unsure that any body reaches it
today.

### 2. Four of the six new rows pass unread at the least ε and do not say so (DEMONSTRATED)

`a_slender_cone_halved_through_its_axis.rs:73–104`: at the least ε
`reads_the_far_apexes()` is false and the tank and tube rows return in
0.01 s as `PASS`. The file's doc says why, but the run does not. The house
has a door for exactly this, `test_utils::vacuity::stood_down(what, why)`
(as `topo/src/ring_path/cone_islands.rs` uses it). sure.

## NOTE

1. **The bisector ellipses are held at the two axes' crossing**
   (`pair_section/cylinders.rs:720–735`, BY-INSPECTION). The piece lies on
   the ellipse, so the centre is at most a major semi-axis `r/sin(φ/2)`
   from it, and the door charges centre plus semi-axis by design. Two equal
   pipes of radius 1 m would have to meet at under 4 mrad to pass 1,002 m,
   and under 5 µrad to pass 731 km. Not a natural body; listed because the
   brief names a crossing of two carriers. likely.
2. **`ApexTangentLine` is held at the foot too** (the same `gen_at`), and
   its doc does not say so; only `ApexLinePair`'s does. Its one reader of
   parameters (`chord_join.rs:2651`) reads them from the vertices. sure.
3. **The reader half is guarded by two older rows, and I ran them at 1e-9
   only.** The six new rows all have the apex outside the region, so they
   pass with `apex_node` reading zero (run: 7 of 7 pass at both ε). That is
   as it should be, as long as the two rows above stay.
4. **Leaning cuts of a slender cone do not build at either ε on this
   head**, vertex near or far (MINOR 1's probe). I did not compare main,
   and none of the refusals is the stored-extent door, so I make nothing of
   it here beyond the record.

## Style

Questions exercised: Q1, Q4, Q5, Q6. The others gave nothing on a delta
this size.

1. `intersect.rs:3059–3066`, the ellipse's comment ("stored at its own
   scale however far the centre lies") now reads as an argument for the
   thing MINOR 1 objects to. Whichever way MINOR 1 goes, the comment wants
   the new rule's words (Q5).
2. The row file's volume tolerance, `read.volume_pad + 1e-9 * want.max(1.0)`,
   adds a hand tolerance to a certified pad without a word on why the pad
   alone does not hold the closed form (Q6). unsure that it is needed at
   all.

## Probes

`crates/sweep/tests/zz_review_probe.rs` is delta 1's (printed there) with
one test added, `review_probe_lean`: the frustum of `tank(r, taper, h)`
against `prism_at(corners([(lean·(−1 − h/2), −1), (side, −1), (side, h+1),
(lean·(h+1 − h/2), h+1)]), −side, 2·side)`, `side = 2r + 1`, intersect and
subtract, the cases `(r, taper, h, lean)`: at 1e-9 `(10, 1e-5, 10, 5e-6)`,
`(10, 1e-5, 10, 1e-3)`, `(100, 1e-4, 10, 5e-5)`, `(1, 1e-6, 10, 5e-7)`,
`(10, 1e-4, 10, 1e-2)`; at 1.37e-12 `(5, 1e-2, 10, 3e-3)`,
`(5, 1e-2, 10, 1e-2)`, `(0.5, 1e-3, 5, 2.5e-4)`, `(0.5, 1e-3, 5, 2e-3)`,
`(5, 2e-3, 10, 2e-3 | 4e-3 | 2e-2)`, `(1, 1e-3, 2, 2e-4)`.

The site probe of MINOR 1:

```rust
let alpha = (r / big_a).atan();
let cone = Surface::Cone {
    frame: geom::Frame::new(Point3::new(0.0, 0.0, -big_a), Vec3::unit_z(), Vec3::unit_x()),
    half_angle: geom::HalfAngle::fixture(alpha),
};
let plane = tilted_plane(core::f64::consts::FRAC_PI_2 - lean, Point3::new(0.0, 0.0, 0.0));
let reach = Reach::Ball(geom_brep::ExtentBall::fixture(Point3::new(0.0, 0.0, 0.0), 2.0 * r + 10.0));
if let Ok(PlaneConeSection::TiltedEllipse(e)) = plane_cone_section(&plane, &cone, &reach, band()) {
    let past = geom_brep::session_box::stored_past_reach(e.stored_extent(), band());
    // printed: past.map_or("admits", |p| format!("REFUSES: {p}"))
}
```
