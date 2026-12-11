# Delta read of PR 8333 — the fix pass

Frozen head `4f8e88c5a0c53132fa96536c2c54c709848bd775`, fetched by sha
and read detached (two worktrees of it: one with my probes and mutants,
one clean for the gates and the slow walks). First report: `report.md`
beside this file, on `09db691351`. Base for every base-against-head
comparison: `2417cd6b9a`, as before; the unit against main is
`git diff bdc488b88d 4f8e88c5a0`.

## VERDICT: NOT-MERGEABLE-AS-IS

The fix pass is good work and most of the first report is closed: the
short-edge class is gone for a wedge under half a turn, the edgeless
face reads, the roster walk is green, the type hole is shut, the mid is
on its plane, the moves are moves, the point picture is still
byte-identical. What keeps the verdict is one thing, and it is cheap to
cure: **the class "the base decided, the head refuses" that the PR body
sends to Ev is larger than the body says, and one part of it has no
bound.** The body names two bodies and one mechanism (a rim 9% past the
face) and says nothing else the base decided refuses. My battery holds
15 more, and a ball whose lone vertex stands near the touch refuses over
a window that grows as `1/gap` (36 of 150). Each refusal is what the
head's own rule gives; the statement to Ev is what is wrong. The cure is
the statement and a row, not a redesign.

The slow source walks on the clean head: 105 run (the same selection as
the first report), 101 passed, 4 red, **none of them this unit's**. The
roster walk the first report found red is green.

---

## 1. My first report's findings, on the head

| first report | on `4f8e88c5a0` | how checked |
|---|---|---|
| **M1** a corner with one short edge newly refuses | **Fixed for a wedge under half a turn; open for a reflex corner.** Short-edge sweep, 450 bodies: 0 `Rest →` refused (60 on the old head). `corner_fan` still mints a reflex corner's quarter, half and three-quarter rays with `Dir::lesser_of(.., d0, [d1])`, the lesser of the two bounds, so a reflex corner with one short edge reads those rays, and every cut between two of them, at the short edge. Disclosed as open point 2 on the unit's own row. | executed; the reflex half read only |
| **M2** a touch inside a face with no edge refuses | **Fixed in part**: `tangent_sectors` reads (`Ok`, was `Err`). The reach from below is now the lone vertex's distance from the touch, which is a bound from below and can be as short as one likes: finding D1. | executed |
| **M3** the geom-brep roster walk red | **Fixed.** `geom-brep::all recourse_roster::every_decided_name_is_read` passes on the clean head (`settle_at_bounds`, `settle_at_sides` and `WALL_FRAME` declared); topo's roster passes. | executed |
| 3 the differential base | Fixed: the body re-takes every figure against `2417cd6b9a` and says so. | read |
| 4 15 of 18 mutants survive | **Fixed in part**: see section 3. | executed |
| 5 the feed row and `√101` | Fixed: the row states `√(101 + 1/99)` strictly inside the arm; my mutant (a departure fed from below alone) is red on it. | executed |
| 6 `Dir::mid` near half a turn | **Fixed** for the mid: Zero on its own plane at every δ from 1e-3 to 1e-12 at arms 1 and 1e3. The parity references are still normalised and carried to the probe's extent and read off their plane (Positive or Negative at arm 1e3 from δ = 1e-6); that is the base's `ArcReach::reference` exactly, so it is not new. NOTE D7. | executed |
| 7 a link of points takes a horn | Fixed: `TangentPiece` and `of_tangent` exist on `Dir` alone; `Link::tangent()` and the guards are gone. My row R4 no longer compiles, which is the fix. | read, and a compile |
| 8 three deferrals with no file | Fixed: `a-sectors-outward-and-a-sheets-directions-are-held-as-bare-vectors`; the two-cubes body is in the second unit's acceptance; `depth_rows`. | read |
| 9 the door takes free vectors | Fixed in part: a direction's side, turn, lead and chord are `of_dir` / `of_dirs` / `of_chord` over `Dir`; `metric::rise_sign` still takes `(Vec3, Vec3)` for a nappe's rulings and one order down. Filed on the bare-vectors row. | read |
| 10 the nappe centre's arm | Fixed: the centre is drawn between a ruling and its opposite, so it reads at `l·cos α`. No row tells it from the axis at `l` (mutant N10, section 3). | read; mutant |
| 11 the slack rule's Zero | Not changed, by intent; its acting sites are named on the two-doors row. Accepted as filed. | read |
| 12 `on_carrier` narrowed, silent | Fixed: disclosed and pinned both ways. | read |
| 13 `settle_at_bounds`' doc | Fixed. | read |
| 14 a second spelling of a stated arm | Fixed: `Dir::row` goes through `fixture_lever`. | read |
| S1 `fan` / `turned` | Fixed: one `octagon`. | read |
| S2 seven spellings of a rise | Fixed: `metric::rise_sign`, `Dir::against`. | read |
| S3 straddle names | Fixed: six constants, declared once, read by topo's roster. | read |
| S4–S6 the trait's width | Fixed in part: `point_ball` and `zero_over` gone, `REACHES` says a direction has one reach, `offset` is metres in both. `ball_of`, `near` remain no-ops for `Dir`. | read |
| S7 `let _ = rd` | Fixed. | grep |
| S8 `link.rs`'s header | Fixed. | read |
| S9 `link.rs` accumulated | Fixed in part: `Dir`, the apex reader and five row modules moved out. | read |
| S11 the row's stale progress notes | Not checked line by line; the row's frontmatter still reads `status: dispatched`. | read |
| S13 the cover readers' reasons | Fixed: each row now gives its own mechanism. | read |

---

## 2. Findings on the fix pass

### MAJOR

**D1. The class the head refuses and the base decided is larger than the PR body tells Ev, and one part of it is unbounded.**
`crates/topo/src/census.rs` `tangent_sectors` (`reach`),
`crates/topo/src/cover.rs` `face_reach_below`, `link/dir.rs`
`Dir::on_face`; PR body, "For Ev". **DEMONSTRATED. sure** on the
refusals; **likely** on the mechanism; **unsure** that an operator
builds the ball.
A half or whole tangent plane's directions stand at the face's reach
from the point, from below and from above, and a reading decides only
where both agree. The bound from below is the boundary's farthest point
from the touch. Where that falls short of the face (a cover's far
distance), readings between the two refuse. The PR body gives Ev one
mechanism, the rim's 9%, two bodies, and "nothing else the base decided
refuses … nor in the rest of the battery". My battery, base against
head, f64, witness band:

- **Tilt sweep, 15,552 bodies: 15 `Rest → InBand`.** 14 are a post's arc
  or wall seat (a half or a whole plane), each the one tilt step at the
  base's threshold: `Arc r.05 … L.3 d3.162e-7` (three shapes, two
  origins), `Arc r.8h.05 … L3 d1.000e-8` and `Wall r.8h.05 … L3
  d1.000e-8` (`faceon_one`, `faceon_ruling`, two origins each). The
  fifteenth, `Corner r.05 far1000 edge_circ_tilt L3 d1.000e-8`, is a
  reading exactly at the band's edge a kilometre off (the same body near
  the origin does not move): a tie, not a class.
- **A ball with its lone vertex `gap` radians from the touch, 150
  bodies: 36 `Rest → InBand`.** A box edge 0.3 long lifted off the
  ball's tangent plane by a tilt `d`:

  | `gap` | base rests from `d` | head rests from `d` |
  |---|---|---|
  | 1 | 5.6e-8 | 5.6e-8 |
  | 1e-2 | 5.6e-8 | 1.0e-6 |
  | 1e-4 | 5.6e-8 | 1.0e-4 |

  At `gap = 1e-4` an edge standing 17 µm off the ball at its tip is in
  band. The window is `escalate / gap`: the first report's M1 table with
  the lone vertex's distance in place of the short edge.

So the class is "a tangent half or whole plane whose face's boundary
does not reach as far from the touch as the face does", not "a rim 9%
past the face"; the two Arc #157 bodies are its mildest members. The
refusal is what the head's rule gives, in every one I read. Whether it
lands is Ev's; what Ev is asked has to be the whole class. Rows D-R1,
D-R2.

### MINOR

**D2. `meet_to_clear` hands `far_side` a negative weight, and the extent it gets back is infinite, negative, or above below below.**
`crates/topo/src/link/picture.rs` `Dir::meet_to_clear` / `between`;
`crates/geom-brep/src/extent.rs` `LeverBounds::far_side`.
**DEMONSTRATED (measured values). sure.**
`far_side`'s doc states `wᵢ ≥ 0` and its monotonicity rests on it;
nothing checks it, and the one extrapolating caller breaks it. An exact
ray of reach 1 and a ray known in `[1, 2]`, `meet_to_clear` at
`t = ox/(ox − oy)`:

| `t` | extent from below | from above |
|---|---|---|
| 0.6 (between the ends) | 0.70 | 1.00 |
| −1 | 2.29 | 1.53 |
| 2 | 2.29 | `inf` |
| 4 | 5.14 | −5.14 |
| 10 | 13.85 | −3.46 |

A `Lever` holding a negative length is built
(`Lever::of_consumed_extent(norm / s)`, `s < 0`). At `t = 4` and `10`
every reading of the direction straddles and refuses, so the note it was
drawn to clear stays: a missed clearance, not a wrong one, and only
where a reach is known between two bounds (exact reaches give a plain
extent). At `t = 2` and `−1` readings decide, from below, with bounds
that no longer bound. So "monotone in each reach as claimed" holds for
every mint but this one. Row D-R3.

**D3. "At both bounds" is still pinned for a plane side alone.**
`link/dir.rs` `Dir::against`; `link/picture.rs` `between`, `offset`;
`link.rs` `Distance::of_chord`. **DEMONSTRATED (mutants). sure.**
Section 3: a turn or lead read at the bound from below alone (G2), a
chord with one end's far point from below at both sides (D2 there), a
probe's weights taken from the reaches from above (N1) and a direction's
offset from above (N8) all pass topo's whole `ci` set. The body's M3 and
M4 mutate the shared `agreed`, which the side row catches; no row holds
a turn, a lead, a chord, a probe or an offset over an arm known between
two bounds, and `dir_fuzz` states "exact unit reaches".

**D4. I do not accept M14 as equivalent.** `link/second_order.rs`
`parts`; PR body, mutant table. **BY-INSPECTION. likely.**
The argument is that the short bound's own call reads at its arm. That
covers the readings the mutant makes more decided. But `first_order`
also calls `parts` with the long bound as `r` whenever it is not kept,
and under the mutant that call reads at the long arm, where the two
anchors' first-order parting (`parting_sign`, which must read Zero) can
be decided off zero and return `Curved(Unreadable)`; with the arm
lowered both calls read at the short arm and pass. So the mutant can add
a refusal the code does not make: observable, and a row with two bounds
on one ray, long and short, a parting between `zero/long` and
`zero/short` apart, would hold it. I did not write that row.

**D5. A parity reference's second form and its carry are unpinned.**
`link/picture.rs` `Dir::references`, `Dir::carried`. **DEMONSTRATED
(mutants N5, N6). sure.** The bisector reference replaced by a second
copy of the centroid, and a reference left at its own extent in place of
the probe's, both pass the suite. The fix pass restored "the base's
two" and the carry on purpose (the honeone note says the arm moves which
reference answers); nothing would notice their loss.

**D6. `Dir::drawn` can panic in production, and merges parts by float identity.**
`link/dir.rs` `Dir::drawn`. **BY-INSPECTION. unsure** that it can fire.
`assert!(n < 8, "a direction drawn from more than eight rays")` is a
panic on a geometric path in a fail-loud kernel that otherwise refuses
by type. I count at most three parts on today's paths (a probe of one
wedge against a carried reference), so it does not fire now; the fixed
array and the assertion are what keep that true, by hand. Two parts are
one ray where their units' components are identical
(`told_reading()` equality), so the same edge's unit computed twice with
a last-bit difference is two parts.

### NOTE

**D7.** The parity references read off their own plane near half a turn
exactly as the base's do (measured; see the table's row 6). Not this
unit's. **sure.**

**D8. `Picture::meet_to_clear` is reachable by any reader in the crate.**
One caller today, `rest::crosses` (grep). It is a trait method beside
`meet`, and nothing but its doc keeps a second reader from taking the
extrapolated point; no row or gate counts its callers. It clears the
note only on `Place::Outside`, and `decided` is false on that arm, so
it decides nothing else: read, and the lane's `crosses_rows` pins the
base's reading in both pictures. On whether keeping it can give a wrong
decided answer: the piece is a chord, so with both ends in band it lies
in band of the plane throughout; a cleared note there is a missed
refusal at band scale and I found no body where it is more. I accept it
as filed. **likely.**

**D9. `Distance::metres_of` lets a metric distance out as a bare
scalar** in production (`Picture::offset` is its one caller). The doors
row held that `Distance`'s field is private; this is a door through
that, named "a construction, not a decision", with nothing counting its
callers. **likely.**

**D10. The merges of main.** No file main deleted is back (23 deleted
on main between `2417cd6b9a` and `bdc488b88d`, none in the head's tree).
`reads_given_departed` and `reads_tied_departed` are on `Cone<T, R>`.
The gates pass on the clean head against `bdc488b88d` (exit 0;
`lever-doors`: 34 sites, none above the base's), with the two
`// census-origin:` markers in `cover.rs` and `picture.rs`. The three
move-only commits are move-only: line for line, what differs is module
paths one level deeper, three `pub(super)`, `mod` lines and
re-formatting. **sure.**

---

## 3. Mutants re-planted on `4f8e88c5a0`

Each an env-switched one-site change over
`cargo nextest run -p topo --profile ci` (5,024 tests, green with none
selected).

| | mutant (first report's letter) | result |
|---|---|---|
| A2 | `Dir::drawn` drops its first operand's parts (A) | **red**, 39 rows |
| O2 | a departure fed from below alone (O) | **red**: the feed row |
| M2 | a face's reach from above alone (M) | **red**: `a_whole_balls_tangent_plane_is_read_at_both_bounds_of_its_reach` |
| T2 | `off_reach` drops the slack (T) | **red**: `probe_rows::a_probes_off_reach_is_its_offset_and_the_slack` |
| G2 | a turn or lead read from below alone (G) | **survives** |
| D2 | a chord's first end from below at both sides (D) | **survives** |
| N1 | a probe's weights from the reaches from above (new) | **survives** |
| N5 | a reference not carried to the probe's extent (new) | **survives** |
| N6 | the bisector reference a second centroid (new) | **survives** |
| N8 | a direction's offset from above (new) | **survives** |
| N10 | the nappe's centre as its axis at `l`, not drawn among its rulings (new) | **survives** |
| E | `cusp` at `d0`'s arm (E) | **red**: `one_order_down_at_the_least_arm::a_cusp_is_read_at_its_shorter_departure` |
| F | `one_circle` at `qa`'s arm (F) | **red**: `…::two_arcs_on_one_ray_are_one_circle_at_the_shorter_arm` |
| I | `thorns` at its first horn's arm (I) | **red**: `…::a_thorn_is_read_at_its_shortest_horn` |
| J | `parts`: the arm not lowered to the bound's (J; the body's M14) | **survives** (argued equivalent; D4) |
| K | `kind`: its first end's arm (K; the body's M15) | **survives** (filed) |
| L | `second`'s charge from below at both bounds (L; the body's M16) | **survives** (equivalent, accepted) |

17 planted: 7 red, 10 surviving, of which one is equivalent and one is
filed. Of the first report's fifteen survivors, A, E, F, I, M, O and T
are now red; B and C are one function with Q (`Dir::against`), which the
lane's rows hold for the arm; S is gone with `zero_over`; D, G, J, K, L
stand as above.

The body's M16 (the charge read from below at both bounds) I accept:
the reading is `k·l²/2 − c·l` with the charge linear in `l`, which
rises past the length where it first decides, and a Zero is read off the
band alone. M15 (`kind`) is not covered and is filed, which is a
schedule. M14: finding D4. M21 (`meet` extrapolating) survives by the
ruling; D8.

---

## 4. The battery, base against head, both directions

f64, witness band, the same bodies as the first report (22,842) and 150
new ball bodies. Counts are `2417cd6b9a → 4f8e88c5a0`.

| sweep | bodies | toward a refusal | between refusals | toward a decision | decided ↔ decided |
|---|---|---|---|---|---|
| battery | 6,840 | 0 | 4 `Unreadable → InBand`, 4 `InBand → Unreadable` | 3 `InBand → Rest` | 0 |
| tilts | 15,552 | 15 `Rest → InBand` (D1) | 16 `InBand → Unreadable`, 6 `InBand → Unanalysed` | 37 `InBand → Rest` | 0 |
| short edge | 450 | 0 | 0 | 2 `InBand → Rest` | 0 |
| ball near its lone vertex | 150 | 36 `Rest → InBand` (D1) | 0 | 0 | 0 |
| gathered cones (point picture) | 70,938 readings | identical | | | |

No move between two decided answers anywhere. My bodies produce no
`Crossing` on these sweeps' moved rows, so I cannot confirm or deny the
lane's 45 `InBand → Crossing`; its battery is not mine.

---

## 5. Style, on what the fix pass added

Questions exercised: **Q1** (the mint sites of `Dir`, the two rosters),
**Q2**, **Q3** (by mutants), **Q5** (`dir.rs`'s and `far_side`'s docs
against the code), **Q6** (the open points' homes), **Q7**, **Q8**
(`link/dir.rs` and `link/picture.rs` end to end; `rest/apex.rs` and the
new row files not end to end).

- **DS1. A precondition in a doc that the code's own caller breaks.**
  `far_side`: "`wᵢ ≥ 0`", "it rises with every `lᵢ`". `between` takes
  any `t`. The justification is correct for the callers it was written
  for and silent on the one added in the same pass. (Q2; D2.) **sure.**
- **DS2. Three open points filed on the unit's own row**, which closes
  when the unit lands: convexity at the corner, a reflex corner's turned
  rays, two cuts ordered against each other. The reflex one is the rest
  of M1. A row that is done is not a schedule; I would give each a row
  of its own, as the pass did for `crosses` and `kind`. (Q6.) **likely.**
- **DS3. `Dir` is a fixed array of eight optional parts with an
  assertion**, where the paths need three. A knob never varied, guarded
  by a panic. (Q7; D6.) **likely.**
- **DS4. `Dir::spread` and `Dir::spread_at` are one function twice**
  (`spread_at` forwards), as are `sum().norm()` and `sum_norm()`; the
  move commit made `spread` `pub(super)` and left the forwarder.
  (Q1.) **sure.**
- **DS5. `Picture::side` takes the whole sector and reads its normal**:
  "the sector is what a direction lying over it may one day be read
  against; today only its outward normal is read." A parameter for a
  future. (Q7.) **sure.**
- **DS6. `ball_of` and `near` are still methods `Dir` cannot mean.**
  (Q7; first report S4.) **sure.**
- **DS7. `Dir::lesser_of` is three different things by its doc** (a
  reflex corner's turned rays, a horn cycle's ray, an axis carried to a
  ray, and `carried`'s reference): one constructor named for its
  arithmetic, where the other four mints are named for what they are.
  The ruling's "only named constructors mint a direction" is thinner
  for it. (Q7.) **likely.**
- **DS8. The PR body's "Nothing else the base decided refuses" rests on
  one battery.** A claim resting on a measurement, with the measurement's
  reach not stated (which seats, which face shapes). (Q6; D1.) **sure.**
- **DS9. `a_box_edge_lifted_off_an_arcs_tangent_refuses_in_band_at_the_faces_reach`
  pins a refusal Ev has not ruled on** as the head's verdict. If Ev
  rules the other way the row is the thing to change; say so in its doc
  (it does say "the class this refuses is with Ev"). Fine as it stands;
  noted so it is not forgotten. **unsure.**

Rubric, on the fix pass: structure 4 (the far-side reading is one rule
with named mints; the trait is narrower); tests 3 (the first report's
arm mutants now go red, the both-bounds ones outside a plane side do
not); doc honesty 3 (the body is careful item by item, and its one
statement to Ev is short of the class).

---

## Rows

My review branch is cut from `09db691351`, where these do not compile, so
they are here as code and not as test files. Each restates a probe I ran
on `4f8e88c5a0`, with an assertion in place of the probe's print; not
compiled verbatim.

```rust
// D-R1 (D1). In census::self_touch_curved; green on 2417cd6b9a, red on
// 4f8e88c5a0 at gap 1e-2 and 1e-4. Restates the probe I ran.
#[test]
fn a_box_edge_off_a_whole_ball_rests_wherever_its_lone_vertex_stands() {
    let tol = Tol::witness();
    for gap in [1.0f64, 1e-2, 1e-4] {
        let d = 1e-6; // 3e-7 m off the ball at the edge's tip
        let n = Vec3::new(0.6, 0.0, 0.8);
        let t = Vec3::unit_y();
        let w = n.cross(t);
        let (mut body, face) = whole_ball(Point3::origin() + n * gap.cos() + w * gap.sin());
        let p = Point3::origin() + n;
        let edges = [[d * 0.3, 0.3, 0.0], [0.3, -0.1, 0.1], [0.3, 0.05, -0.1]];
        let [mut a, mut b, e] = edges.map(|[x, y, z]| n * x + t * y + w * z);
        if a.cross(b).dot(e) < 0.0 {
            std::mem::swap(&mut a, &mut b);
        }
        let part = mapped_cube::<f64>(move |u, v, q| p + a * u + b * v + e * q, tol);
        let before: BTreeSet<VertexKey> = body.vertices.keys().collect();
        let keep = census_entity_solid(&body, EntityId::Vertex(*before.first().unwrap())).unwrap();
        let gone = crate::instance::graft_disjoint(&mut body, &part).unwrap();
        for sh in body.solids.remove(gone).unwrap().shells {
            body.shells[sh].solid = keep;
            body.solids[keep].shells.push(sh);
        }
        body.solid_provenance.remove(gone);
        let corner = body
            .vertices
            .keys()
            .find(|&v| !before.contains(&v) && (body.points[body.vertices[v].point] - p).norm() < 1e-9)
            .unwrap();
        let ties = Ties { vf: vec![(corner, face)], ..Ties::default() };
        let geo = snapshot(&body);
        let keys = touch_keys(&geo, &ties, &[corner]).unwrap();
        let s = census_entity_solid(&body, EntityId::Vertex(corner)).unwrap();
        let got = self_touch_verdict(&body, &geo, &ties, s, &keys, geo.vmap[&corner], band());
        assert!(matches!(got, TouchVerdict::Rest(_)), "gap {gap:e}: {got:?}");
    }
}

// D-R2 (D1). Green on 2417cd6b9a, red on 4f8e88c5a0: the tilt sweep's
// wall seat, one step past the base's threshold.
#[test]
fn a_box_face_off_a_short_posts_wall_rests_as_the_base_read_it() {
    let (d, len) = (1e-8, 3.0);
    let edges = [[d * len, len, 0.0], [0.0, 0.0, len], [len, 0.05, -0.1]];
    let (body, corner, ties) = seat_r(0.8, 0.05, Point3::new(0.3, 0.2, 0.0), Seat::Wall, edges);
    let (_, verdict) = read(&body, corner, &ties);
    assert!(matches!(verdict, TouchVerdict::Rest(_)), "{verdict:?}");
}

// D-R3 (D2). In link's rows; red on 4f8e88c5a0 (the bound from above
// reads inf, then negative).
#[test]
fn an_extrapolated_meets_extent_is_a_length_bounded_from_both_sides() {
    let between = |lo: f64, hi: f64| LeverBounds::Between { below: fixture_lever(lo), above: fixture_lever(hi) };
    let u0 = UnitVec3::squared(Vec3::new((1.0f64 - 0.09).sqrt(), 0.0, 0.3));
    let u1 = UnitVec3::squared(Vec3::new(0.0, (1.0f64 - 0.04).sqrt(), -0.2));
    let (a, b) = (Dir::at(u0, LeverBounds::Exact(fixture_lever(1.0))), Dir::at(u1, between(1.0, 2.0)));
    for (ox, oy) in [(1.0, 0.5), (1.0, 0.75), (1.0, 0.9), (-0.5, -1.0)] {
        let arm = Picture::meet_to_clear(a, b, ox, oy).arm();
        let (lo, hi) = (arm.below().length(), arm.above().length());
        assert!(lo > 0.0 && hi.is_finite() && lo <= hi, "t = {}: [{lo}, {hi}]", ox / (ox - oy));
    }
}
```

---

## What I executed, and what I only read

Executed: the first report's battery, tilt sweep, short-edge sweep,
edgeless-face probe and gathered-cone dump on `4f8e88c5a0`, against the
base outputs kept from the first review (same seeds, same bodies); the
new ball sweep on both sides; unit probes of the ruling's
counterexample, `meet_to_clear` extrapolated, the mid and the references
near half a turn; 17 mutants and the control, each over topo's `ci` set (5,024 tests); the gates on the clean head against
`bdc488b88d` (exit 0); the slow source
walks of topo and geom-brep on the clean head (105 run, 101 passed).
The four red: `face_normal::tests::no_source_file_folds_the_bit_by_hand`,
`live::tests::production_reads_an_edges_curve_only_through_the_view`,
`pcurves::lift_agreement_rows::no_file_outside_the_mint_pins_a_chart_branch`
(red on `2417cd6b9a`, first report), and
`boolean::refusal_routes::offer_rows::every_withdrawn_tolerance_stays_withdrawn`
(`transverse_frame_reach_past_tangency: at 4.95e-10 the withdrawn offer
meets MarchRefuses … : Pass`), new since the first review and red on
main's `bdc488b88d` with the same message (run there): main's, for the
orchestrator.

Not executed: any body at `Interval` or at ε 1e-6 and 1e-12; a reflex
corner with a short edge (no fixture; read only); a row for M14; the
lane's battery and its instrument; `dir_fuzz` beyond its run in the
suite; hosted CI's record on the head.

Read: `link/dir.rs` and `link/picture.rs` end to end; `LeverBounds::far_side`,
`settle_at_sides`; `Distance::of_dir` / `of_dirs` / `of_chord`;
`rest::crosses`, `first_order`, `reach_below`, the nappe's `centre`;
`crosses_rows`; the PR body; the three move-only commits by a line
multiset; the merge by file lists.

Isolation: I fetched the head by sha and `origin/main` and nothing
else, read no other review, report, scratchpad, CI artifact or PR
comment of this unit, and glimpsed none. The PR body, which I was sent
to, names "the reviewers' battery" and a fix list built from both
reviews; that is the only trace of another review I saw.
