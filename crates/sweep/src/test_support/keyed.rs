//! **The fixtures with their records kept**: each function here is the
//! fixture of the same name one module up, returning the record its
//! door wrote ([`RevolvedBody`], [`ExtrudedBody`], [`RealizedBody`],
//! [`BossOfArcs`], [`PocketOfArcs`]) where that one returns the body
//! alone. The name carries no suffix of its own: `keyed::waisted_at`
//! is [`crate::test_support::waisted_at`] with its rims, whatever `_at` means there
//! (`work/fixture/sweep-test-support-two-wrapper-conventions.md`).
//!
//! A record derefs to its body, so a suite that wants both calls this
//! door once.

#[allow(clippy::wildcard_imports)]
use super::*;

/// [`revolved_about_y`](super::revolved_about_y) with the revolve's record kept: the body and
/// its rims, named by the author's loop and vertex
/// ([`RevolvedBody::rim`]).
pub fn revolved_about_y(
    verts: Vec<(Point2<f64>, f64)>,
    rev: crate::Revolution<f64>,
    tol: Tol,
) -> RevolvedBody<f64> {
    revolved_about_y_at(verts, rev, tol)
}

/// [`revolved_about_y`](super::revolved_about_y) at any scalar the revolve door takes.
pub fn revolved_about_y_at<T: Decide + topo::AtRestPolicy>(
    verts: Vec<(Point2<T>, T)>,
    rev: crate::Revolution<T>,
    tol: Tol,
) -> RevolvedBody<T> {
    try_revolved_about_y_at(verts, rev, tol).unwrap()
}

/// [`revolved_about_y_at`](super::revolved_about_y_at) with the revolve door's refusal handed
/// back.
///
/// # Errors
///
/// The revolve door's.
pub fn try_revolved_about_y_at<T: Decide + topo::AtRestPolicy>(
    verts: Vec<(Point2<T>, T)>,
    rev: crate::Revolution<T>,
    tol: Tol,
) -> Result<RevolvedBody<T>, crate::RevolveError> {
    let (profile, structure) = Profile::new(SketchPlane::<T>::xy(), vec![bulge_loop(verts)])
        .validate_recording(tol)
        .unwrap();
    let axis = crate::RevolveAxis {
        origin: Point2::new(T::zero(), T::zero()),
        dir: Vec2::new(T::zero(), T::one()),
    };
    crate::revolve(&profile, axis, rev, tol).map(|r| RevolvedBody::new(r, structure))
}

/// [`dome`](super::dome) with its rims: each is [`dome_rims`]' vertex of loop 0.
pub fn dome(r: f64, tol: Tol) -> RevolvedBody<f64> {
    revolved_about_y(dome_profile(r), crate::Revolution::Full, tol)
}

/// [`waisted`](super::waisted) with its rims: each is [`waisted_rims`]' vertex of
/// loop 0.
pub fn waisted(tol: Tol) -> RevolvedBody<f64> {
    waisted_at(tol)
}

/// [`waisted`](super::waisted) at any scalar.
pub fn waisted_at<T: Decide + topo::AtRestPolicy>(tol: Tol) -> RevolvedBody<T> {
    revolved_about_y_at(
        corners(&[(0.0, 0.0), (1.0, 0.0), (0.5, 0.5), (1.0, 1.0), (0.0, 1.0)]),
        crate::Revolution::Full,
        tol,
    )
}

/// [`domed_cavity`](super::domed_cavity) with its rims: each is [`domed_cavity_rims`]'
/// vertex of loop 0.
pub fn domed_cavity(tol: Tol) -> RevolvedBody<f64> {
    let (big_r, bore, floor) = (0.5_f64, 0.2_f64, 0.3_f64);
    let y_bore = floor + (big_r.powi(2) - bore.powi(2)).sqrt();
    // The ceiling arc from the bore's edge down to the rim subtends
    // `acos(bore / R)` at the centre and bulges AWAY from the centre —
    // to the left of its downward-outward chord.
    let theta = geom_core::Real::acos(bore / big_r);
    revolved_about_y(
        vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(1.0, 0.0), 0.0),
            (Point2::new(1.0, 1.0), 0.0),
            (Point2::new(bore, 1.0), 0.0),
            (
                Point2::new(bore, y_bore),
                -geom_core::Real::tan(theta / 4.0),
            ),
            (Point2::new(big_r, floor), 0.0),
            (Point2::new(0.0, floor), 0.0),
        ],
        crate::Revolution::Full,
        tol,
    )
}

/// [`extruded`](super::extruded) with the extrusion's record kept: the body, its caps
/// and each loop's walls, so a cap rim is named by the author's loop
/// ([`ExtrudedBody::cap_rim`]).
pub fn extruded<T: Decide + topo::AtRestPolicy>(
    plane: SketchPlane<T>,
    loops: Vec<ProfileLoop<T>>,
    h: T,
    tol: Tol,
) -> ExtrudedBody<T> {
    let (pf, structure) = Profile::new(plane, loops)
        .validate_recording(tol)
        .expect("the fixture's profile is a valid loop set");
    let made = extrude(
        &pf,
        Extrusion::Distance {
            depth: h,
            side: crate::ExtrudeSide::Along,
        },
        tol,
    )
    .expect("the fixture's profile extrudes");
    ExtrudedBody::new(made, structure)
}

/// [`prism_on`](super::prism_on) with the extrusion's record kept: its rims
/// are loop 0's on either cap.
pub fn prism_on<T: Decide + topo::AtRestPolicy>(
    plane: SketchPlane<T>,
    verts: Vec<(Point2<T>, T)>,
    h: T,
    tol: Tol,
) -> ExtrudedBody<T> {
    extruded(plane, vec![bulge_loop(verts)], h, tol)
}

/// [`prism`](super::prism) with the extrusion's record kept.
pub fn prism<T: Decide + topo::AtRestPolicy>(
    verts: Vec<(Point2<T>, T)>,
    h: T,
    tol: Tol,
) -> ExtrudedBody<T> {
    prism_at(verts, T::zero(), h, tol)
}

/// [`prism_at`](super::prism_at) with the extrusion's record kept.
pub fn prism_at<T: Decide + topo::AtRestPolicy>(
    verts: Vec<(Point2<T>, T)>,
    z0: T,
    h: T,
    tol: Tol,
) -> ExtrudedBody<T> {
    extruded(sketch_at(z0), vec![bulge_loop(verts)], h, tol)
}

/// [`sphere_zone`](super::sphere_zone) with its rims: each is [`sphere_zone_rims`]' vertex
/// of loop 0.
pub fn sphere_zone(bore: f64, rev: crate::Revolution<f64>, tol: Tol) -> RevolvedBody<f64> {
    let big_r = 2.0f64;
    let (y_lo, y_hi) = (-0.5f64, 1.0f64);
    let x_lo = (big_r.powi(2) - y_lo.powi(2)).sqrt();
    let x_hi = (big_r.powi(2) - y_hi.powi(2)).sqrt();
    let th_lo = geom_core::Real::asin(y_lo / big_r);
    let th_hi = geom_core::Real::asin(y_hi / big_r);
    let bulge = geom_core::Real::tan((th_hi - th_lo) / 4.0);
    revolved_about_y(
        vec![
            (Point2::new(bore, y_lo), 0.0),
            (Point2::new(x_lo, y_lo), bulge),
            (Point2::new(x_hi, y_hi), 0.0),
            (Point2::new(bore, y_hi), 0.0),
        ],
        rev,
        tol,
    )
}

/// [`lantern`](super::lantern) with its rims: each is [`lantern_rims`]' vertex of
/// loop 0.
pub fn lantern(tol: Tol) -> RevolvedBody<f64> {
    let bulge = geom_core::Real::tan(geom_core::Real::asin(0.6f64) / 4.0);
    revolved_about_y(
        vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(1.0, 0.0), bulge),
            (Point2::new(0.8, 0.6), 0.0),
            (Point2::new(0.2, 1.2), 0.0),
            (Point2::new(0.0, 1.2), 0.0),
        ],
        crate::Revolution::Full,
        tol,
    )
}

/// [`lentil`](super::lentil) with its rims: each is [`lentil_rims`]' vertex of
/// loop 0.
pub fn lentil(tol: Tol) -> RevolvedBody<f64> {
    // A profile arc's bulge is the tangent of a quarter of its sweep,
    // here the angle between the exact unit vectors `(0.6, −0.8)` and
    // `(0.8, −0.6)`, whose cosine is exactly `0.96`.
    let bulge = geom_core::Real::tan(geom_core::Real::acos(0.96f64) / 4.0);
    revolved_about_y(
        vec![
            (Point2::new(0.6, -0.2), bulge),
            (Point2::new(0.8, 0.0), bulge),
            (Point2::new(0.6, 0.2), 0.0),
        ],
        crate::Revolution::Full,
        tol,
    )
}

/// [`bowl`](super::bowl) with its rims: each is [`bowl_rims`]' vertex of loop 0.
pub fn bowl(tol: Tol) -> RevolvedBody<f64> {
    bowl_at(tol)
}

/// [`bowl_at`](super::bowl_at) with the revolve's record kept ([`RevolvedBody::rim`]).
pub fn bowl_at<T: Decide + topo::AtRestPolicy>(tol: Tol) -> RevolvedBody<T> {
    revolved_about_y_at(
        corners(&[(0.0, 0.0), (1.5, 0.0), (1.5, 1.5), (1.0, 1.0), (0.0, 1.0)]),
        crate::Revolution::Full,
        tol,
    )
}

/// [`hemisphere_on_flat_base`](super::hemisphere_on_flat_base) with its rim: loop 0's
/// [`hemisphere_on_flat_base_rims::EQUATOR`].
pub fn hemisphere_on_flat_base(r: f64, tol: Tol) -> RevolvedBody<f64> {
    hemisphere_on_flat_base_at(r, tol)
}

/// [`hemisphere_on_flat_base_at`](super::hemisphere_on_flat_base_at) with the revolve's record kept ([`RevolvedBody::rim`]).
pub fn hemisphere_on_flat_base_at<T: Decide + topo::AtRestPolicy>(
    r: T,
    tol: Tol,
) -> RevolvedBody<T> {
    // A quarter turn: `tan(theta/4)` at `theta = pi/2`.
    let bulge = geom_core::test_support::fixture::<T>(geom_core::Real::tan(
        core::f64::consts::FRAC_PI_2 / 4.0,
    ));
    revolved_about_y_at(
        vec![
            (Point2::new(T::zero(), T::zero()), T::zero()),
            (Point2::new(r, T::zero()), bulge),
            (Point2::new(T::zero(), r), T::zero()),
        ],
        crate::Revolution::Full,
        tol,
    )
}

/// [`boss`](super::boss) with its rims: each is [`boss_rims`]' vertex of loop 0.
pub fn boss(up: bool, tol: Tol) -> RevolvedBody<f64> {
    // A quarter turn: `tan(theta/4)` at `theta = pi/2`.
    let q = geom_core::Real::tan(core::f64::consts::FRAC_PI_2 / 4.0);
    revolved_about_y(
        vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(1.0, 0.0), 0.0),
            (Point2::new(1.0, 1.0), 0.0),
            (Point2::new(0.5, 1.0), if up { q } else { -q }),
            (Point2::new(0.0, if up { 1.5 } else { 0.5 }), 0.0),
        ],
        crate::Revolution::Full,
        tol,
    )
}

/// [`narrowed_boss`](super::narrowed_boss) with its rims: each is [`boss_rims`]' vertex of
/// loop 0.
pub fn narrowed_boss(rr: f64, tol: Tol) -> RevolvedBody<f64> {
    let q = geom_core::Real::tan(core::f64::consts::FRAC_PI_2 / 4.0);
    revolved_about_y(
        vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(rr, 0.0), 0.0),
            (Point2::new(rr, 1.0), 0.0),
            (Point2::new(0.5, 1.0), q),
            (Point2::new(0.0, 1.5), 0.0),
        ],
        crate::Revolution::Full,
        tol,
    )
}

/// [`domed_boss`](super::domed_boss) with its rims: each is [`boss_rims`]' vertex of loop
/// 0.
pub fn domed_boss(a: f64, tol: Tol) -> RevolvedBody<f64> {
    let q = geom_core::Real::tan(core::f64::consts::FRAC_PI_2 / 4.0);
    revolved_about_y(
        vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(1.0, 0.0), 0.0),
            (Point2::new(1.0, 1.0), 0.0),
            (Point2::new(a, 1.0), q),
            (Point2::new(0.0, 1.0 + a), 0.0),
        ],
        crate::Revolution::Full,
        tol,
    )
}

/// [`bored_cylinder`](super::bored_cylinder) with the extrusion's record kept: the outer rims
/// are loop 0's, the bore's loop 1's, on either cap.
pub fn bored_cylinder(a: f64, d: f64, outer_phi: f64, tol: Tol) -> ExtrudedBody<f64> {
    let v = |x: f64, y: f64, b: f64| (Point2::new(x, y), b);
    let outer = bulge_loop(vec![
        v(
            geom_core::Real::cos(outer_phi),
            geom_core::Real::sin(outer_phi),
            1.0,
        ),
        v(
            -geom_core::Real::cos(outer_phi),
            -geom_core::Real::sin(outer_phi),
            1.0,
        ),
    ]);
    let inner = bulge_loop(vec![v(d + a, 0.0, -1.0), v(d - a, 0.0, -1.0)]);
    extruded(SketchPlane::xy(), vec![outer, inner], 1.0, tol)
}

/// [`disc_of_arcs`](super::disc_of_arcs) with the extrusion's record kept: its rims are
/// loop 0's on [`Cap::Bottom`] and [`Cap::Top`].
#[must_use]
pub fn disc_of_arcs(n: usize, r: f64, h: f64, tol: Tol) -> ExtrudedBody<f64> {
    cylinder_of_arcs_at(n, r, Point2::new(0.0, 0.0), 0.0, h, tol)
}

/// [`cylinder_of_arcs_at`](super::cylinder_of_arcs_at) with the extrusion's record kept: its two
/// rims are loop 0's on [`Cap::Bottom`] and [`Cap::Top`].
#[must_use]
pub fn cylinder_of_arcs_at(
    n: usize,
    r: f64,
    c: Point2<f64>,
    z0: f64,
    h: f64,
    tol: Tol,
) -> ExtrudedBody<f64> {
    prism_at(arc_polygon(n, r, c), z0, h, tol)
}

/// [`bored_block_of_arcs`](super::bored_block_of_arcs) with the extrusion's record kept: the bore's
/// rims are loop 1's on [`Cap::Bottom`] and [`Cap::Top`].
#[must_use]
pub fn bored_block_of_arcs(n: usize, l: f64, h: f64, r: f64, tol: Tol) -> ExtrudedBody<f64> {
    assert!(2.0 * r < l, "the bore must clear the block's sides");
    let outer = bulge_loop(square(l));
    let hole = bulge_loop(arc_polygon(n, r, Point2::new(l / 2.0, l / 2.0)));
    extruded(SketchPlane::xy(), vec![outer, hole], h, tol)
}

/// [`boss_of_arcs`](super::boss_of_arcs) with its rims ([`BossOfArcs`]).
///
/// # Panics
///
/// As [`boss_of_arcs`](super::boss_of_arcs).
#[must_use]
pub fn boss_of_arcs(n: usize, l: f64, r: f64, z0: f64, h: f64, tol: Tol) -> BossOfArcs {
    assert!(
        z0 < l && z0 + h > l,
        "the boss must start inside the block and protrude"
    );
    let boss = cylinder_of_arcs_at(n, r, Point2::new(l / 2.0, l / 2.0), z0, h, tol);
    BossOfArcs {
        made: realized(BooleanOp::Union, &cube(l, tol), &boss, tol),
        boss_top: boss.cap_edges(0, Cap::Top),
    }
}

/// [`pocket_of_arcs`](super::pocket_of_arcs) with its rims ([`PocketOfArcs`]).
///
/// # Panics
///
/// As [`pocket_of_arcs`](super::pocket_of_arcs).
#[must_use]
pub fn pocket_of_arcs(n: usize, l: f64, r: f64, floor: f64, tol: Tol) -> PocketOfArcs {
    assert!(
        floor < l,
        "the pocket's floor must sit below the block's top"
    );
    let tool = cylinder_of_arcs_at(n, r, Point2::new(l / 2.0, l / 2.0), floor, l, tol);
    PocketOfArcs {
        made: realized(BooleanOp::Subtract, &cube(l, tol), &tool, tol),
        tool_bottom: tool.cap_edges(0, Cap::Bottom),
    }
}

/// [`realized`](super::realized) with the boolean's naming record kept, so a rim of the
/// result is a row of it ([`RealizedBody`]).
///
/// # Panics
///
/// As [`realized`](super::realized).
#[must_use]
pub fn realized(op: BooleanOp, a: &Body<f64>, b: &Body<f64>, tol: Tol) -> RealizedBody {
    let out = boolean_op_with(
        op,
        &finished("the fixture's operand A", a.clone(), tol),
        &finished("the fixture's operand B", b.clone(), tol),
        SweepStrategy::Realized,
        tol,
    )
    .unwrap_or_else(|e| panic!("the fixture's {op:?} builds, got {e}"));
    RealizedBody::of(out).expect("the fixture's boolean is a body")
}
