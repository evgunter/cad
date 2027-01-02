//! **A face whose chart turns over along one of its edges is refused**: a wall
//! that leaves an edge on the far side of its neighbour, and near the edge's end
//! back over it.

use geom::{NurbsSurface, Surface};
use geom_brep::FaceSense;
use geom_core::spline::KnotVector;
use geom_core::{Point3, Tol};

use crate::construction::FaceSurface;
use crate::euler::MefSite;
use crate::test_support_fixtures::{FaceGeometry, describe_as_intersections, prism_ops};
use crate::{Body, ValidationError, validate_geometric};

/// How far short of 1 `side` is, by its powers of `x` ([`square`]), where it is 1
/// at both ends and least, `−dip`, at `x = 0.44`: `side(x) = 1 − x(1 − x)(p + q x)`,
/// by its value and slope there.
fn dipping(dip: f64) -> [f64; 4] {
    let least = 0.44_f64;
    let half = least * (1.0 - least);
    let q = -(1.0 + dip) / half / (half / (1.0 - 2.0 * least));
    let p = (1.0 + dip) / half - q * least;
    [0.0, p, q - p, -q]
}

/// The unit square on a chart straight along all four sides, that leaves its
/// side along the `x` axis at `x` along `(x(1 − x)/2, side(x))`, where `side`
/// is 1 less `fall`, by its powers of `x`: in the chart, `y` is
/// `s·side(x) + s²(1 − side(x))`. Where `side` is negative the chart runs back
/// over the axis first, by at most `side²/4`. Its rows weigh `weights`: where they are
/// 1, `w` and `w²`, or one number, they move no point of it. It is written at the
/// degree `degree` along the axis: 3 or more, the same surface at each.
fn square(degree: usize, fall: [f64; 4], weights: [f64; 3]) -> NurbsSurface<f64> {
    // Powers `x^i s^j` to the Bernstein form of degree (`degree`, 2).
    let choose =
        |n: usize, k: usize| (0..k).fold(1.0, |c, i| c * (n as f64 - i as f64) / (i + 1) as f64);
    let along = |i: usize, a: usize| choose(i, a) / choose(degree, a);
    let across = |j: usize, b: usize| choose(j, b) / choose(2, b);
    let mut control = Vec::new();
    for i in 0..=degree {
        for j in 0..3 {
            let fallen: f64 = (0..4).map(|a| fall[a] * along(i, a)).sum();
            let bulge = 0.5 * (along(i, 1) - along(i, 2));
            let shed = across(j, 1) - across(j, 2);
            control.push(Point3::new(
                along(i, 1) + bulge * shed,
                across(j, 1) - fallen * shed,
                1.0,
            ));
        }
    }
    let clamped = |n: usize| {
        let knots = [0.0, 1.0]
            .into_iter()
            .flat_map(|end| core::iter::repeat_n(end, n + 1));
        KnotVector::clamped(knots.collect(), n).unwrap()
    };
    NurbsSurface::new(
        clamped(degree),
        clamped(2),
        control,
        weights.repeat(degree + 1),
    )
    .unwrap()
}

/// A slab of height 1 whose top is two unit squares either side of the `x` axis,
/// the one below it on a plane and the one above on a cubic [`square`].
fn slab(fall: [f64; 4], weights: [f64; 3]) -> Body<f64> {
    slab_at(3, fall, weights)
}

/// [`slab`] with its [`square`] at the degree `degree` along the axis.
fn slab_at(degree: usize, fall: [f64; 4], weights: [f64; 3]) -> Body<f64> {
    let tol = Tol::witness();
    let mut body = Body::<f64>::new();
    let outline = [
        (0.1, -1.0),
        (0.9, -1.0),
        (1.0, 0.0),
        (1.0, 1.0),
        (0.0, 1.0),
        (0.0, 0.0),
    ];
    let certified = FaceGeometry::Certified;
    let ops = prism_ops(&mut body, &outline, (0.0, 1.0), Point3::new, certified, tol);
    let top = ops.seed.face;
    let corner = |k: usize| ops.struts[k].vertex;
    let he1 = body.find_half_edge(top, corner(2), corner(3)).unwrap();
    let he2 = body.find_half_edge(top, corner(5), corner(0)).unwrap();
    let p = |x: f64, y: f64| Point3::new(x, y, 1.0);
    let straight = geom_brep::EdgeCurveSpec::line_between(p(1.0, 0.0), p(0.0, 0.0));
    let cut = body
        .mef(
            MefSite::Chords { he1, he2 },
            straight.clone(),
            FaceSurface::Inherit,
            tol,
        )
        .unwrap();
    describe_as_intersections(&mut body, tol);
    let upper = [top, cut.face]
        .into_iter()
        .find(|&f| body.find_half_edge(f, corner(3), corner(4)).is_some())
        .unwrap();
    let surface = body
        .set_face_surface_unvouched_for_tests(
            upper,
            FaceSurface::New {
                surface: Surface::Nurbs(std::sync::Arc::new(square(degree, fall, weights))),
                sense: FaceSense::ALONG,
            },
        )
        .unwrap();
    let rim = [p(1.0, 0.0), p(1.0, 1.0), p(0.0, 1.0), p(0.0, 0.0)];
    for (k, ends) in rim.windows(2).enumerate() {
        let he = body
            .find_half_edge(upper, corner(2 + k), corner(3 + k))
            .unwrap();
        let edge = body.get_half_edge(he).unwrap().edge;
        let (s1, s2) = crate::readback::edge_sides(&body, edge).unwrap().surfaces();
        let mut spec = geom_brep::EdgeCurveSpec::line_between(ends[0], ends[1]);
        spec.description = geom_brep::EdgeDescriptionSpec::Intersection {
            pair: geom_brep::SurfacePair::new(s1, s2),
            selector: geom_brep::CurveSelector::Witness(ends[0].lerp(ends[1], 0.5)),
        };
        body.set_edge_curve(edge, spec, tol).unwrap();
    }
    let mut on_axis = straight;
    on_axis.description = geom_brep::EdgeDescriptionSpec::Chart {
        surface,
        image: Some(Box::new(geom_brep::Pcurve::iso_row(
            0.0,
            (0.0, 1.0),
            (1.0, 0.0),
        ))),
        wrap: false,
        declared: None,
    };
    body.set_edge_curve(cut.edge, on_axis, tol).unwrap();
    crate::pcurves::mint_pcurves(&mut body, tol).unwrap();
    body
}

/// **A slab with one face on a spline chart flush with its neighbour passes**,
/// where the chart leaves their shared edge one way all along.
#[test]
fn a_spline_face_flush_with_its_neighbour_passes() {
    let got = validate_geometric(&slab(dipping(-0.1), [1.0; 3]), Tol::witness());
    assert_eq!(got, Ok(()));
}

/// Whether the slab is refused as folded back along an edge, and for nothing else.
fn is_folded(got: &Result<(), Vec<ValidationError>>) -> bool {
    matches!(
        got.as_ref().map_err(Vec::as_slice),
        Err([ValidationError::MixedDihedral {
            stations: geom_brep::MixedStations::Fold { .. },
            ..
        }])
    )
}

/// **A face that folds back over its neighbour from their shared edge is
/// refused**, where none of the edge's stations finds the turn and the fold
/// meets no other edge.
#[test]
fn a_face_folded_back_over_its_neighbour_between_two_stations_is_refused() {
    let got = validate_geometric(&slab(dipping(0.02), [1.0; 3]), Tol::witness());
    assert!(is_folded(&got), "{got:?}");
}

/// **The degree that a face's chart is written at is no part of its body's
/// verdict**: the slab whose face folds back is refused, and the one whose face
/// runs on from its neighbour passes, past the degree whose products are of exact
/// binomials (14 here) as below it.
#[test]
fn a_fold_is_refused_at_every_degree_its_chart_is_written_at() {
    for degree in [14, 15, 20, 30] {
        for dip in [0.02, 0.3] {
            let got = validate_geometric(&slab_at(degree, dipping(dip), [1.0; 3]), Tol::witness());
            assert!(is_folded(&got), "degree {degree}, dip {dip}: {got:?}");
        }
        let got = validate_geometric(&slab_at(degree, dipping(-0.5), [1.0; 3]), Tol::witness());
        assert_eq!(got, Ok(()), "degree {degree}");
    }
}

/// **What a face's rows weigh is no part of its body's verdict where it moves no
/// point of the face**: the slab whose face runs on from its neighbour passes, and
/// the one whose face folds back is refused, with the rows past their edge light,
/// and with every row heavy or light.
#[test]
fn a_slab_reads_alike_whatever_its_rows_weigh() {
    // Much lighter rows have no certified edges at an ε near rounding.
    let w = if Tol::witness().eps() < 1e-10 {
        0.03
    } else {
        3e-4
    };
    for weights in [[1.0, w, w * w], [1e4; 3], [1e-4; 3]] {
        let got = [-0.1, 0.02]
            .map(|dip| validate_geometric(&slab(dipping(dip), weights), Tol::witness()));
        assert_eq!(got[0], Ok(()), "weights {weights:?}");
        assert!(is_folded(&got[1]), "weights {weights:?}: {got:?}");
    }
}

/// **A face that starts within the band of its neighbour's edge, on the right
/// side of it, and comes closer before it leaves is no fold**: it leaves the edge
/// at `x` along `side(x) = c − k·x + (1 − c + k)·x³`, which is positive all
/// along.
#[test]
fn a_face_that_comes_closer_to_its_edge_beside_a_corner_passes() {
    let eps = Tol::witness().eps();
    // The falls whose `side` stays positive, for a band of `at` or wider.
    for (at, c, k) in [
        (1e-6, 0.9, 40.0),
        (1e-6, 0.5, 40.0),
        (1e-9, 0.9, 1200.0),
        (1e-9, 0.9, 1400.0),
    ] {
        if eps != at {
            continue;
        }
        let (c, k) = (c * eps, k * eps);
        let side = |x: f64| c - k * x + (1.0 - c + k) * x.powi(3);
        let least = side((k / (3.0 * (1.0 - c + k))).sqrt());
        assert!(0.0 < least && least < eps, "least {least}");
        let fall = [1.0 - c, k, 0.0, -(1.0 - c + k)];
        let got = validate_geometric(&slab(fall, [1.0; 3]), Tol::witness());
        assert_eq!(got, Ok(()), "c {c}, k {k}");
    }
}
