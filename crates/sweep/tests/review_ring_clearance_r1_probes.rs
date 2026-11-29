//! **BLEND-6 review probes (lane r1).** What the unit's own rows do not
//! reach: the material side of the boss's dome rim read off the BODY
//! (a stored sense bit and the dome's own station, not an argument); a
//! convex corner ARC of a mixed outer cycle, which the support-boundary
//! walk clears over the arc's own window although its full circle
//! would not contain the trim; and an
//! off-axis ring — a BORE the extrude door mints, no boolean — that
//! puts the exact containment backstop at the front door with a
//! NEGATIVE `fillet3_ring_clearance` reading for each of the two new
//! relations, because the bore's sample lattice and the rim's do not
//! align and predicate 2's sampled gap is strictly larger than the true
//! one.
//!
//! `r1_diag_cylinder_pierces` records why the boolean door is NOT the
//! way to that ring today: an off-axis pierce of a cylinder cap refuses
//! at the split-join's role resolution unless the ball's seam plane is
//! the operand's — and then the ring's closest approach sits at a
//! sample azimuth and the screen reads the exact gap.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_core::{Point2, Sign, Tol, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::ExtrudeSide;
use sweep::blend::BlendError;
use sweep::blend::build::fillet_edges;
use sweep::test_support::{
    Cap, RevolvedBody, ball_poled_y, ball_poled_z, bored_cylinder_keyed, boss_keyed, finished,
    prism, realized_keyed, revolved_about_y, revolved_about_y_keyed,
};
use sweep::{Extrusion, Revolution, extrude};
use topo::boolean::{BooleanOp, SweepStrategy, boolean_op_with};
use topo::{Body, EdgeKey, FaceKey, validate_geometric};

fn tol() -> Tol {
    Tol::witness()
}

fn repaired(up: bool) -> Body<f64> {
    repaired_keyed(up).body
}

/// [`repaired`] with the boss's rims, which the repair keeps.
fn repaired_keyed(up: bool) -> RevolvedBody<f64> {
    let mut b = boss_keyed(up, tol());
    b.body
        .merge_coplanar_faces(tol())
        .expect("the pole-split caps repair");
    b
}

/// The boss's (and dimple's) dome rim: its profile vertex `(0.5, 1)`.
const BOSS_DOME: usize = 3;

/// The two faces of an edge.
fn faces_of(body: &Body<f64>, e: EdgeKey) -> [FaceKey; 2] {
    let ed = body.get_edge(e).unwrap();
    [ed.he_plus, ed.he_minus].map(|he| {
        body.get_loop(body.get_half_edge(he).unwrap().parent_loop)
            .unwrap()
            .face
    })
}

/// A face's OUTWARD normal on a plane, from its stored surface and its
/// stored sense bit (`same_sense`), not from any sampled geometry.
fn plane_outward(body: &Body<f64>, f: FaceKey) -> Vec3<f64> {
    let fd = body.get_face(f).unwrap();
    let Surface::Plane { frame, .. } = body.face_surface(f).unwrap() else {
        panic!("not a plane")
    };
    let normal = frame.axis();
    geom_brep::OutwardNormal::from_chart(normal, fd.sense).vec()
}

/// The reading of whichever clearance predicate refused, by name.
fn refusal(err: BlendError) -> (&'static str, Sign, f64) {
    let margin = match err {
        BlendError::RingClearance { margin, .. }
        | BlendError::FaceClearanceUncertified { margin, .. } => margin,
        other => panic!("expected a clearance refusal, got {other:?}"),
    };
    let v = margin
        .reading
        .diagnostic_f64_for_error_text()
        .value()
        .expect("a definite reading");
    (margin.predicate, margin.sign, v)
}

// ------------------------------------------------------------------
// C2: the material side, read off the body.
// ------------------------------------------------------------------

/// **The dome rim's material side is a fact of the body, and it is
/// CONCAVE on the boss.** The flat top's outward normal is read from
/// its stored sense bit; the dome leaves the rim toward its pole
/// vertex's station. The 90° wedge between the flat top (running out
/// along `+x`) and the dome's tangent (running toward the pole) is
/// material exactly when the pole lies on the flat top's MATERIAL
/// side (`−n`), i.e. the rim is convex iff `sign(pole.y − 1)·n.y < 0`.
/// The carved band's own sense bit (`battery::blend_sense`, true on
/// a convex chain) and the sign of the volume delta must agree with
/// that reading.
#[test]
fn r1_the_dome_rims_material_side_is_read_off_the_body() {
    for up in [true, false] {
        let name = if up { "boss" } else { "dimple" };
        let boss = repaired_keyed(up);
        let arcs = boss.rim(0, BOSS_DOME);
        let body = topo::test_support::finished("body", boss.body, tol());
        assert_eq!(arcs.len(), 1);
        let [fa, fb] = faces_of(&body, arcs[0]);
        let is_plane = |f: FaceKey| matches!(body.face_surface(f).unwrap(), Surface::Plane { .. });
        let (top, dome) = if is_plane(fa) { (fa, fb) } else { (fb, fa) };
        assert!(
            is_plane(top) && !is_plane(dome),
            "{name}: a plane–sphere rim"
        );
        let n = plane_outward(&body, top);
        assert!(
            (n.y.abs() - 1.0).abs() < 1e-12,
            "{name}: the flat top's normal is ±y"
        );
        // The dome's pole: the one vertex on the axis away from the rim's plane.
        let pole_y = body
            .vertex_points()
            .map(|(_, p)| p)
            .find(|p| p.x.abs() < 1e-12 && p.z.abs() < 1e-12 && (p.y - 1.0).abs() > 0.1)
            .expect("the pole vertex")
            .y;
        let convex = (pole_y - 1.0).signum() * n.y < 0.0;
        assert_eq!(
            convex, !up,
            "{name}: the boss's dome rim is concave, the dimple's convex"
        );
        let before = topo::test_support::pinned_volume("the measured body", &body, tol()).volume;
        let out = fillet_edges(
            &sweep::test_support::at_rest(&body, tol()),
            &arcs,
            0.1,
            tol(),
        )
        .expect("carves");
        validate_geometric(&out.body, tol()).expect("tier-3 valid");
        let band = out.band_faces[0];
        assert_eq!(
            out.body.get_face(band).unwrap().sense,
            convex,
            "{name}: the band's stored sense bit is the chain's convexity"
        );
        let delta = topo::test_support::pinned_volume(
            "the measured body",
            &topo::test_support::finished("the measured body", topo::Body::clone(&out.body), tol()),
            tol(),
        )
        .volume
            - before;
        assert_eq!(
            delta > 0.0,
            !convex,
            "{name}: a concave band ADDS material ({delta})"
        );
    }
}

// ------------------------------------------------------------------
// C3: a convex corner arc of a mixed outer cycle.
// ------------------------------------------------------------------

/// A rounded-rectangle plate `[−1,1]² × [0, 0.4]` with corner radius
/// `rho`, and a hemispherical dimple of radius `a` cut into its top at
/// `(cx, cy)`.
fn dimpled_plate(rho: f64, a: f64, cx: f64, cy: f64) -> (Body<f64>, Vec<EdgeKey>) {
    let q = (core::f64::consts::FRAC_PI_2 / 4.0).tan();
    let s = 1.0 - rho;
    let v = |x: f64, y: f64, b: f64| (Point2::new(x, y), b);
    // Every joint is a line meeting a corner arc tangentially: declared.
    let lp = bulge_loop(vec![
        v(-s, -1.0, 0.0),
        v(s, -1.0, q),
        v(1.0, -s, 0.0),
        v(1.0, s, q),
        v(s, 1.0, 0.0),
        v(-s, 1.0, q),
        v(-1.0, s, 0.0),
        v(-1.0, -s, q),
    ]);
    let pf = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(tol())
        .expect("the rounded rectangle validates with its joints declared");
    let plate = extrude(
        &pf,
        Extrusion::Distance {
            depth: 0.4,
            side: ExtrudeSide::Along,
        },
        tol(),
    )
    .expect("the plate extrudes")
    .body;
    let made = realized_keyed(
        BooleanOp::Subtract,
        &plate,
        &ball_poled_z(a, Vec3::new(cx, cy, 0.4), tol()),
        tol(),
    );
    let ring = made.seam_rim();
    (made.body, ring)
}

/// **A LADDER rim inside a MIXED outer cycle clears its convex corner
/// arcs over their own windows.** The plate's top face has an outer cycle
/// of four lines and four quarter-circle arcs of radius `rho = 0.3`
/// centred at `(±0.7, ±0.7)`; the dimple ring at `(0.3, 0)` is a ladder
/// rim whose widened trim circle (`si = √(a² + 2ar) ≈ 0.178`) is `0.806`
/// from the nearest corner centre. That corner arc's FULL circle
/// encloses nothing of the trim circle, so the containment term
/// `rho − (d + si)` is negative on it and only the external term
/// `d − si − rho ≈ +0.33` clears — the head carves. Metering the arc's
/// full circle on the containment term refuses this body.
#[test]
fn r1_a_convex_corner_arc_of_a_mixed_outer_cycle_takes_the_external_term() {
    let (plate, arcs) = dimpled_plate(0.3, 0.15, 0.3, 0.0);
    let body = topo::test_support::finished("body", plate, tol());
    validate_geometric(&body, tol()).expect("the dimpled plate is tier-3 valid");
    let before = topo::test_support::pinned_volume("the measured body", &body, tol()).volume;
    let out = fillet_edges(
        &sweep::test_support::at_rest(&body, tol()),
        &arcs,
        0.03,
        tol(),
    )
    .unwrap_or_else(|e| panic!("the ladder rim beside a convex corner arc carves, got {e:?}"));
    validate_geometric(&out.body, tol()).expect("tier-3 valid");
    assert_eq!(out.band_faces.len(), 1);
    let after = topo::mass_properties(
        &topo::test_support::finished("the measured body", topo::Body::clone(&out.body), tol()),
        tol(),
        topo::test_support::pinned_resolution(tol()),
    )
    .unwrap();
    assert_eq!(after.enclosure.volume_pad, 0.0);
    assert!(
        after.enclosure.volume < before,
        "a convex dimple rim removes material"
    );
}

// ------------------------------------------------------------------
// C4: the non-coaxial ring that reaches the exact backstop.
// ------------------------------------------------------------------

/// **The hostless ANNULUS rim's containment backstop, reached at the
/// front door by an off-axis ring.** Top rim at `r = 0.1` → trim `0.9`;
/// bore of radius `0.16` at `d = 0.75` reaches `0.91`: exact containment
/// `−0.01`. The outer rim's samples sit at `11.25° + k·22.5°` and the
/// bore's outermost point at azimuth 0, so the sampled gap is ≈ `0.14`
/// against a setback of `0.1` and the screen passes. The carving side
/// (bore `0.14`, `+0.01`) carves tier-3 valid. Reds under the ring
/// walk's form swap (the external form reads `−0.31` here).
#[test]
fn r1_a_bored_cylinders_off_axis_ring_reaches_the_annulus_backstop_at_the_front_door() {
    let phi = 11.25f64.to_radians();
    let made = bored_cylinder_keyed(0.16, 0.75, phi, tol());
    let arcs = made.cap_rim(0, Cap::Top);
    let body = made.body;
    validate_geometric(&body, tol()).expect("the bored cylinder is tier-3 valid");
    assert_eq!(arcs.len(), 2, "the top rim is two arcs");
    let err = fillet_edges(
        &sweep::test_support::at_rest(&body, tol()),
        &arcs,
        0.1,
        tol(),
    )
    .expect_err("a ring reaching into the excised strip refuses")
    .error;
    let (predicate, sign, read) = refusal(err);
    assert_eq!(
        predicate, "fillet3_ring_clearance",
        "the exact backstop answers, not the screen"
    );
    assert_eq!(sign, Sign::Negative);
    assert!(
        (read - (0.9 - (0.75 + 0.16))).abs() < 1e-12,
        "the containment reading `si − (d + a)` (read {read})"
    );
    let wide = bored_cylinder_keyed(0.14, 0.75, phi, tol());
    let arcs = wide.cap_rim(0, Cap::Top);
    let wide = wide.body;
    let out = fillet_edges(
        &sweep::test_support::at_rest(&wide, tol()),
        &arcs,
        0.1,
        tol(),
    )
    .expect("a contained off-axis ring carves");
    validate_geometric(&out.body, tol()).expect("tier-3 valid");
    assert_eq!(
        topo::test_support::pinned_volume(
            "the measured body",
            &topo::test_support::finished("the measured body", topo::Body::clone(&out.body), tol()),
            tol()
        )
        .volume_pad,
        0.0
    );
}

/// **The LADDER rim's outer-boundary containment backstop, reached at
/// the front door by the same off-axis ring.** The bore's top rim is a
/// plane–cylinder ladder rim; at `r = 0.03` its plane trim circle has
/// radius `si = a + r = 0.19` (the ball rests in the material at depth
/// `r`, touching the bore wall), so the containment margin against the
/// outer boundary at radius 1 is `1 − (d + 0.19)`: `−0.01` at
/// `d = 0.82`; the support-boundary walk reads it as the boundary
/// arcs' nearest approach to the trim centre, `1 − d`, less the trim
/// radius (the external term on the same pair is `≈ −0.37`). Sampled gap ≈ `0.095` against a setback of `0.03`: the
/// screen passes. The carving side at `d = 0.80` carves.
#[test]
fn r1_a_bored_cylinders_off_axis_ring_reaches_the_ladder_backstop_at_the_front_door() {
    let phi = 11.25f64.to_radians();
    let (a, r) = (0.16, 0.03);
    let d = 0.82;
    let made = bored_cylinder_keyed(a, d, phi, tol());
    let arcs = made.cap_rim(1, Cap::Top);
    let body = made.body;
    validate_geometric(&body, tol()).expect("the bored cylinder is tier-3 valid");
    assert_eq!(arcs.len(), 2, "the bore's top rim is two arcs");
    let err = fillet_edges(&sweep::test_support::at_rest(&body, tol()), &arcs, r, tol())
        .expect_err("a trim circle crossing its host's circular boundary refuses")
        .error;
    let (predicate, sign, read) = refusal(err);
    assert_eq!(
        predicate, "fillet3_ring_clearance",
        "the exact backstop answers, not the screen"
    );
    assert_eq!(sign, Sign::Negative);
    assert!(
        (read - (1.0 - (d + a + r))).abs() < 1e-12,
        "the containment reading `R − (d + si)` (read {read}, want {})",
        1.0 - (d + a + r)
    );
    let wide = bored_cylinder_keyed(a, 0.80, phi, tol());
    let arcs = wide.cap_rim(1, Cap::Top);
    let wide = wide.body;
    let out = fillet_edges(&sweep::test_support::at_rest(&wide, tol()), &arcs, r, tol())
        .expect("a contained trim circle carves");
    validate_geometric(&out.body, tol()).expect("tier-3 valid");
    assert_eq!(
        topo::test_support::pinned_volume(
            "the measured body",
            &topo::test_support::finished("the measured body", topo::Body::clone(&out.body), tol()),
            tol()
        )
        .volume_pad,
        0.0
    );
}

/// **Why the boolean door is not the way to that ring.** A cylinder
/// cap — extruded or revolved-and-repaired, ring-free and maximal —
/// takes an on-axis pierce and a pierce whose ball is centred ON the
/// wall's seam plane, and refuses every other position at the
/// split-join's role resolution (`SectionLoopMixed` on a wall half);
/// the repaired boss refuses the same way, and a ball poled along `y`
/// against a `z` cap refuses at the fallback extent. A ball centred on
/// the seam plane puts the ring's closest approach at a sample azimuth
/// of the rim, where the screen reads the exact gap — so the pip the
/// filed item proposes cannot reach the backstop through this door.
/// Recorded, not asserted: a boolean that widens is not this unit's
/// business.
#[test]
fn r1_diag_cylinder_pierces() {
    let cyl = prism(
        vec![(Point2::new(1.0, 0.0), 1.0), (Point2::new(-1.0, 0.0), 1.0)],
        1.0,
        tol(),
    );
    let try_cut = |name: &str, a: &Body<f64>, ball: Body<f64>| {
        let r = boolean_op_with(
            BooleanOp::Subtract,
            &finished(name, a.clone(), tol()),
            &finished(name, ball, tol()),
            &topo::BooleanInputs::default(),
            SweepStrategy::Realized,
            tol(),
        );
        match r {
            Ok(_) => println!("[r1] {name}: OK"),
            Err(e) => println!("[r1] {name}: {e:?}"),
        }
    };
    let phi = 33.75f64.to_radians();
    try_cut(
        "cyl, z-poled ball on axis",
        &cyl,
        ball_poled_z(0.16, Vec3::new(0.0, 0.0, 1.0), tol()),
    );
    try_cut(
        "cyl, z-poled ball off axis 0.75 @33.75",
        &cyl,
        ball_poled_z(
            0.16,
            Vec3::new(0.75 * phi.cos(), 0.75 * phi.sin(), 1.0),
            tol(),
        ),
    );
    try_cut(
        "cyl, z-poled ball off axis 0.5 @0",
        &cyl,
        ball_poled_z(0.16, Vec3::new(0.5, 0.0, 1.0), tol()),
    );
    try_cut(
        "cyl, z-poled ball off axis 0.5 @90",
        &cyl,
        ball_poled_z(0.16, Vec3::new(0.0, 0.5, 1.0), tol()),
    );
    try_cut(
        "cyl, y-poled ball off axis 0.75 @33.75",
        &cyl,
        ball_poled_y(
            0.16,
            Vec3::new(0.75 * phi.cos(), 0.75 * phi.sin(), 1.0),
            tol(),
        ),
    );
    let boss_b = repaired(true);
    try_cut(
        "repaired boss, y-poled ball off axis 0.75 @33.75",
        &boss_b,
        ball_poled_y(
            0.16,
            Vec3::new(0.75 * phi.cos(), 1.0, 0.75 * phi.sin()),
            tol(),
        ),
    );
    let mut cylr = revolved_about_y(
        vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(1.0, 0.0), 0.0),
            (Point2::new(1.0, 1.0), 0.0),
            (Point2::new(0.0, 1.0), 0.0),
        ],
        Revolution::Full,
        tol(),
    );
    cylr.merge_coplanar_faces(tol()).unwrap();
    try_cut(
        "repaired revolve cylinder, y-poled ball on axis",
        &cylr,
        ball_poled_y(0.16, Vec3::new(0.0, 1.0, 0.0), tol()),
    );
    try_cut(
        "repaired revolve cylinder, y-poled ball off axis 0.75 @33.75",
        &cylr,
        ball_poled_y(
            0.16,
            Vec3::new(0.75 * phi.cos(), 1.0, 0.75 * phi.sin()),
            tol(),
        ),
    );
}

// ------------------------------------------------------------------
// C4: the screen's reading against the exact form, bit by bit.
// ------------------------------------------------------------------

/// Prints the refusing predicate and the reading's bits on the two
/// coaxial refusing fixtures, so a run with the screen disabled (a
/// local mutant) shows whether the exact form's reading is the SAME
/// double as the screen's. Measured at the frozen head: the annulus
/// pair IS bit-identical (`0.9 − 0.92` both ways); the ladder pair is
/// NOT — the screen's `(rr − 0.5) − (√0.35 − 0.5)` and the pass's
/// `rr − si` differ by 16 ulps (`…1bd0` vs `…1be0`).
#[test]
fn r1_print_the_coaxial_refusal_readings() {
    let q = (core::f64::consts::FRAC_PI_2 / 4.0).tan();
    let v = |x: f64, y: f64, b: f64| (Point2::new(x, y), b);
    let mut narrowed = revolved_about_y_keyed(
        vec![
            v(0.0, 0.0, 0.0),
            v(0.55, 0.0, 0.0),
            v(0.55, 1.0, 0.0),
            v(0.5, 1.0, q),
            v(0.0, 1.5, 0.0),
        ],
        Revolution::Full,
        tol(),
    );
    narrowed.body.merge_coplanar_faces(tol()).unwrap();
    let mut domed = revolved_about_y_keyed(
        vec![
            v(0.0, 0.0, 0.0),
            v(1.0, 0.0, 0.0),
            v(1.0, 1.0, 0.0),
            v(0.92, 1.0, q),
            v(0.0, 1.92, 0.0),
        ],
        Revolution::Full,
        tol(),
    );
    domed.body.merge_coplanar_faces(tol()).unwrap();
    // Each profile's vertex 3 is its dome rim, vertex 2 its top rim.
    for (name, made, rim) in [
        ("narrowed 0.55, dome rim", &narrowed, 3),
        ("domed 0.92, top rim", &domed, 2),
    ] {
        let arcs = made.rim(0, rim);
        let body = &made.body;
        let (p, s, v) = refusal(
            fillet_edges(
                &sweep::test_support::at_rest(body, tol()),
                &arcs,
                0.1,
                tol(),
            )
            .expect_err("refuses")
            .error,
        );
        println!("[r1] {name}: {p} {s:?} {v:?} bits={:#018x}", v.to_bits());
    }
    println!(
        "[r1] derived: 0.55-sqrt(0.35) = {:?} bits={:#018x}; 0.9-0.92 = {:?} bits={:#018x}",
        0.55 - 0.35f64.sqrt(),
        (0.55 - 0.35f64.sqrt()).to_bits(),
        0.9 - 0.92,
        (0.9f64 - 0.92).to_bits()
    );
}

// ------------------------------------------------------------------
// C6: the K-stream cost, counted.
// ------------------------------------------------------------------

#[cfg(feature = "probe")]
mod recorded {
    use geom_core::k_stats::{self, Probe};
    use geom_core::{Point2, Tol};
    use sweep::blend::build::fillet_edges;
    use sweep::test_support::{RevolvedBody, revolved_about_y_keyed_at};

    fn boss() -> RevolvedBody<Probe> {
        let q = (core::f64::consts::FRAC_PI_2 / 4.0).tan();
        let p = |x: f64, y: f64, b: f64| (Point2::new(Probe(x), Probe(y)), Probe(b));
        let mut b = revolved_about_y_keyed_at(
            vec![
                p(0.0, 0.0, 0.0),
                p(1.0, 0.0, 0.0),
                p(1.0, 1.0, 0.0),
                p(0.5, 1.0, q),
                p(0.0, 1.5, 0.0),
            ],
            sweep::Revolution::Full,
            Tol::witness(),
        );
        b.body.merge_coplanar_faces(Tol::witness()).unwrap();
        b
    }

    /// **`fillet3_ring_clearance` decisions per carve on the boss's
    /// three rims**: one per cycle the carve does not replace whole —
    /// its outer cycle and each ring — of each distinct host AND mate
    /// support (`support_boundary_clearance`), at that cycle's least
    /// margin. The boss's
    /// wall is two half-cylinder faces and each of its circles two
    /// half arcs, so:
    ///
    /// - base rim: no ring; the base disc's outer cycle is the rim
    ///   itself; each wall half carries its top arc, `1 − 0.1` above
    ///   the trim — two readings of `0.9`;
    /// - top outer rim (a hostless annulus): the dome rim is the host's
    ///   ring, `0.4` inside the trim circle of radius `0.9`; each wall
    ///   half carries its bottom arc at `0.9` — three readings;
    /// - dome rim (a ladder): the host's outer cycle is the two halves
    ///   of the outer rim, one reading; the dome's own edges all meet
    ///   the rim. The dome is a sphere of radius `0.5` centred on the
    ///   top plane, so the concave rim's ball sits `0.1` above the plane
    ///   and `0.6` from that centre: the trim radius is `√(0.6² − 0.1²)
    ///   = √0.35`, the reading `1 − √0.35`.
    ///
    /// All three rims are
    /// read before the assertion, so a red names every rim that moved.
    #[test]
    fn r1_ring_clearance_decisions_per_carve() {
        // The base, top-outer and dome rims: profile vertices 1, 2, 3.
        let readings: Vec<Vec<f64>> = [1, 2, 3]
            .into_iter()
            .map(|rim| {
                let boss = boss();
                let arcs = boss.rim(0, rim);
                let body = boss.body;
                k_stats::start_recording();
                fillet_edges(
                    &sweep::test_support::at_rest(&body, Tol::witness()),
                    &arcs,
                    Probe(0.1),
                    Tol::witness(),
                )
                .expect("carves");
                let mut margins: Vec<f64> = k_stats::take_samples()
                    .iter()
                    .filter(|s| s.predicate == "fillet3_ring_clearance")
                    .map(|s| s.margin)
                    .collect();
                margins.sort_by(f64::total_cmp);
                println!("[r1] rim {rim:?}: fillet3_ring_clearance margins {margins:?}");
                margins
            })
            .collect();
        let counts: Vec<usize> = readings.iter().map(Vec::len).collect();
        assert_eq!(
            counts,
            [2, 3, 1],
            "decisions per carve: base, top outer, dome rim"
        );
        let near =
            |got: &[f64], want: &[f64]| got.iter().zip(want).all(|(g, w)| (g - w).abs() < 1e-12);
        assert!(
            near(&readings[0], &[0.9, 0.9]),
            "base rim: each wall half's top arc, 0.9 above the trim: {:?}",
            readings[0]
        );
        assert!(
            near(&readings[1], &[0.4, 0.9, 0.9]),
            "top outer rim: the dome-rim ring inside the trim, then each wall half's bottom arc: {:?}",
            readings[1]
        );
        let dome = 1.0 - 0.35f64.sqrt();
        assert!(
            near(&readings[2], &[dome]),
            "dome rim: the outer cycle's two halves, 1 − √0.35 off the trim: {:?}",
            readings[2]
        );
    }
}
