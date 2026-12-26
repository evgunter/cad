//! **A dual build's body, copied out to its base scalar, is the plain
//! build's body** (`topo::copy_out`): a box, a Boolean's result and a
//! filleted box, each built at `Dual64` and at `f64`. The copy stores
//! every number the plain build stores, bit for bit, but for the locus
//! certificate of an edge cut from another: the build holds the proof of
//! the whole curve, and a copy proves each edge for itself. It stores
//! what the plain build's own copy stores, that field included, and
//! finishes at `f64` to the plain build's finished body, its facts and
//! certificate of sign included.
//!
//! The three-body row is red with the copy's arena refill dropped (keys
//! at version 1), its row loop dropped, a point moved one ulp, or a
//! scalar crossed doubled.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Decide, Dual64, Tol};
use topo::FinishedBody as _;
use topo::{Body, query};

pub(crate) fn boxed<T: Decide + topo::AtRestPolicy>() -> Body<T> {
    sweep::test_support::cube(1.0, Tol::witness())
}

pub(crate) fn unioned<T: Decide + geom_core::Bounds + topo::AtRestPolicy>() -> Body<T> {
    let tol = Tol::witness();
    let a = sweep::test_support::at_rest(
        &sweep::test_support::brick::<T>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol),
        tol,
    );
    let b = sweep::test_support::at_rest(
        &sweep::test_support::brick::<T>((0.5, 1.5), (0.25, 0.75), (0.25, 1.5), tol),
        tol,
    );
    match topo::boolean::union(&a, &b, tol).expect("the union") {
        topo::boolean::BooleanResult::Body(b) => b.body.into_body(),
        topo::boolean::BooleanResult::Empty => panic!("the union is not empty"),
    }
}

pub(crate) fn filleted<T: Decide + geom_core::Bounds + topo::AtRestPolicy>() -> Body<T> {
    let tol = Tol::witness();
    let cube = boxed::<T>();
    let edges = query::all_edges(&cube);
    sweep::blend::fillet_edges(
        &sweep::test_support::at_rest(&cube, tol),
        &edges[..1],
        T::from_f64(0.125),
        tol,
    )
    .expect("the filleted cube")
    .body
    .into_body()
}

fn copies_out(name: &str, dual: &Body<Dual64>, plain: &Body<f64>) {
    let tol = Tol::witness();
    let copy = topo::copy_out::copied_out(dual, tol)
        .unwrap_or_else(|e| panic!("{name}: the dual body copies out: {e:?}"));
    let but_locus = |mut differ: Vec<String>| {
        differ.retain(|d| !d.ends_with(": locus"));
        differ
    };
    let differ = but_locus(topo::copy_out::stored_differences(&copy, plain));
    assert!(
        differ.is_empty(),
        "{name}: the copy stores the plain body's numbers: {differ:?}"
    );
    // Beside the typed comparison, which walks numbers through the map
    // under test, one that does not: `Debug`, against the plain body's
    // own copy, whose arenas are rebuilt alike (a vacated slot's version
    // and the free list's order are the copy's own). An edge's `Debug`
    // leaves out its reading and its locus: the typed comparison holds
    // both, the reading by its numbers through `Curve3`'s own door, the
    // locus by its support's carrier, span and pair through the same
    // doors and its band and recorded decisions by equality.
    let own = topo::copy_out::copied_out(plain, tol).expect("the plain body copies out");
    let differ = topo::copy_out::stored_differences(&copy, &own);
    assert!(
        differ.is_empty(),
        "{name}: the copy is the plain body's own copy, every locus included: {differ:?}"
    );
    assert_eq!(
        format!("{copy:?}"),
        format!("{own:?}"),
        "{name}: the copy prints as the plain body's own copy"
    );
    let before = topo::finishes_on_this_thread();
    let copy = topo::finish(topo::Built::of(copy), tol)
        .unwrap_or_else(|e| panic!("{name}: the copy finishes at f64: {e:?}"));
    assert_eq!(
        topo::finishes_on_this_thread() - before,
        1,
        "{name}: one finish"
    );
    let plain = topo::finish(topo::Built::of(plain.clone()), tol).expect("the plain body finishes");
    let differ = but_locus(copy.finished_differences(&plain));
    assert!(
        differ.is_empty(),
        "{name}: the finished copy is the plain finished body: {differ:?}"
    );
}

#[test]
fn three_dual_bodies_copy_out_to_their_plain_builds() {
    copies_out("a box", &boxed::<Dual64>(), &boxed::<f64>());
    copies_out("a union", &unioned::<Dual64>(), &unioned::<f64>());
    copies_out("a filleted box", &filleted::<Dual64>(), &filleted::<f64>());
}

/// **No certificate survives the copy**: a brick turned by a motion
/// carries every certificate its build made, as data
/// (`topo::transform_rigid`), and its copy at its own scalar derives
/// each for the edge as it stands. The two differ in certificate-kind
/// fields and nowhere else. Red with a copy that carries an edge as it
/// is where the scalar is its own value channel (no field differs), and
/// with a point moved one ulp in the copy. A row carried as it is stays
/// green here; `review_copy_out_differential`'s
/// `a_moved_bodys_rows_are_derived_again` holds that.
#[test]
fn a_carried_certificate_does_not_survive_the_copy() {
    use geom_core::{Affine3, Mat3, Vec3};
    let tol = Tol::witness();
    let brick = sweep::test_support::brick::<f64>((0.0, 1.0), (0.0, 2.0), (0.0, 3.0), tol);
    let (s, c) = (0.3f64.sin(), 0.3f64.cos());
    let turn = Affine3::from_parts(
        Mat3::from_cols(
            Vec3::new(c, s, 0.0),
            Vec3::new(-s, c, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
        ),
        Vec3::new(0.25, -0.5, 1.0),
    );
    let motion = geom_core::test_support::rigid(&turn, tol);
    let moved = topo::transform_rigid(&brick, &motion).expect("the brick moves");
    let copy = topo::copy_out::copied_out(&moved, tol).expect("the moved brick copies out");
    let differ = topo::copy_out::stored_differences(&copy, &moved);
    assert!(
        differ.iter().any(|d| d.ends_with(": certificate")),
        "a carried certificate is derived again: {differ:?}"
    );
    assert!(
        differ.iter().all(|d| d.ends_with(": certificate")
            || d.ends_with(": locus")
            || d.ends_with(": support")),
        "nothing but a certificate differs: {differ:?}"
    );
}

/// **A copy hands an `OnPair` rim its stated image**: a lofted prism's
/// cap rims, restated on the pair of the cap's plane and the spline wall
/// (the plane × spline class whose wall-side image certification meters
/// as it stands), copied out at their own scalar. Each rim's copy holds
/// the source's wall image, and its certificate is the one the source's
/// door made with that image. It stays green with the stated image
/// withheld from the copy's edge door: this wall's image derives to the
/// stored one, so the hand-off has no row that can fail yet
/// (`work/dualfinish/the-copy-outs-stated-image-hand-off-has-no-row-that-can-fail.md`).
#[test]
fn a_copied_on_pair_rim_is_certified_through_its_stated_image() {
    use geom_core::Point2;
    let tol = Tol::witness();
    let v = |x: f64, y: f64| (Point2::new(x, y), 0.0);
    let profile = || {
        vec![profile::test_support::bulge_loop(vec![
            v(0.0, 0.0),
            v(2.0, 0.0),
            v(2.0, 2.0),
            v(0.0, 2.0),
        ])]
    };
    let mut body = sweep::test_support::loft_body_on_nets::<f64>(
        &[profile(), profile()],
        &sweep::test_support::stacked_at(&[0.0, 1.0]),
        &sweep::LoftMatch::InOrder,
        1,
        tol,
    )
    .expect("the prism builds")
    .body
    .into_body();
    let plane = |body: &Body<f64>, h: topo::HalfEdgeKey| {
        let face = body.face_of_half_edge(h).unwrap();
        matches!(body.face_surface(face), Ok(geom::Surface::Plane { .. }))
    };
    let rims: Vec<(topo::EdgeKey, topo::HalfEdgeKey)> = body
        .pcurves()
        .map(|(h, _)| (body.get_half_edge(h).unwrap().edge, h))
        .filter(|&(edge, h)| {
            let e = body.get_edge(edge).unwrap();
            let twin = if e.he_plus == h {
                e.he_minus
            } else {
                e.he_plus
            };
            !plane(&body, h) && plane(&body, twin)
        })
        .collect();
    assert!(!rims.is_empty(), "the walls' cap rims");
    for &(edge, _) in &rims {
        let e = body.get_edge(edge).unwrap().clone();
        let [a, b] = [e.he_plus, e.he_minus].map(|x| {
            body.get_face(body.face_of_half_edge(x).unwrap())
                .unwrap()
                .surface
        });
        let mut spec = body
            .get_curve_geom(e.curve)
            .and_then(topo::CurveGeom::certified)
            .unwrap()
            .restated_spec();
        spec.description =
            geom_brep::EdgeDescriptionSpec::on_pair(geom_brep::SurfacePair::new(a, b));
        topo::construction::Construct::set_edge_curve(&mut body, edge, spec, tol)
            .expect("the rim certifies on its pair");
    }
    let copy = topo::copy_out::copied_out(&body, tol).expect("the prism copies out");
    for (edge, wall) in rims {
        let numbers = |b: &Body<f64>| b.pcurve(wall).unwrap().pcurve().stored_numbers();
        assert_eq!(numbers(&copy), numbers(&body), "{edge:?}: the wall image");
        let certificate = |b: &Body<f64>| {
            let curve = b.get_edge(edge).unwrap().curve;
            let edge_curve = b
                .get_curve_geom(curve)
                .and_then(topo::CurveGeom::certified)
                .unwrap();
            assert!(
                edge_curve.description().resting_pair().is_some(),
                "{edge:?} rests on its pair"
            );
            format!("{:?}", edge_curve.certificate())
        };
        assert_eq!(
            certificate(&copy),
            certificate(&body),
            "{edge:?}: the certificate"
        );
    }
}
