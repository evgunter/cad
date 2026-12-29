//! **A chord's ellipse is seamed on one axis of its section, at the end
//! nearer its arc** ([`SectionConic::seamed_across`], [`chord_arc`]): an
//! ellipse of semi-axes `1e4` along `x` and `1` along `y` about `z`,
//! whose arcs near the minor vertex `(0, 1, 0)` sit at `θ ≈ π/2` in its
//! stored frame, where the parameter resolves only to
//! `ulp(π/2)·1e4 ≈ 2e-12`.

use super::*;

const A: f64 = 1e4;

fn conic() -> SectionConic<f64> {
    section_conic(geom::Curve3::Ellipse(geom::Ellipse::new(
        geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        geom_core::Size::fixture(A),
        geom_core::Size::fixture(1.0),
    )))
    .unwrap()
}

/// The ellipse's point at eccentric anomaly `θ` in its stored frame,
/// formed from exact sines and cosines of the offset from the minor
/// vertex, so it carries no `ulp(π/2)` of its own.
fn near_minor(d: f64) -> Point3<f64> {
    Point3::new(-A * d.sin(), d.cos(), 0.0)
}

/// The section's ellipse, held at its centre or on its arc at the
/// major vertex `(A, 0, 0)`.
fn held(on_arc: bool) -> SectionConic<f64> {
    if !on_arc {
        return conic();
    }
    section_conic(geom::Curve3::Ellipse(geom::Ellipse::anchored(
        Point3::new(A, 0.0, 0.0),
        Vec3::unit_z(),
        Vec3::unit_x(),
        geom_core::Size::fixture(A),
        geom_core::Size::fixture(1.0),
    )))
    .unwrap()
}

/// **Each middle picks an end of one axis the ellipse decides**: the
/// minor axis held at its centre, the end the middle's direction has a
/// positive component toward (a tie keeping the stored seam). One held
/// on its arc is returned as it is at every middle: its parameter's zero
/// is its anchor, which no re-seam moves. Every seam states the same
/// locus. That two
/// arcs of one section are restatements on a frame off the grid, where a
/// quarter turn rounds, is
/// [`chords_of_one_section_in_adjacent_quadrants_are_restatements`].
#[test]
fn every_arc_of_a_section_is_seamed_on_one_axis() {
    let pi = core::f64::consts::PI;
    for on_arc in [false, true] {
        let (axis, sa) = if on_arc {
            (Vec3::unit_x(), A)
        } else {
            (Vec3::unit_y(), 1.0)
        };
        for (theta, y_end) in [
            (0.1, 1.0),
            (0.7, 1.0),
            (2.4, 1.0),
            (pi / 2.0 + 0.3, 1.0),
            (-pi / 2.0, -1.0),
            (-0.4, -1.0),
            (pi - 0.1, 1.0),
        ] {
            let s = held(on_arc).seamed_across(theta);
            let end = if on_arc { 1.0 } else { y_end };
            let (s_seam, (s_sa, _)) = {
                let c = s.0.conic().unwrap();
                (c.frame().u_ref(), c.semi_axes())
            };
            assert!(
                s_seam.equals_exactly(axis * end) && s_sa == sa,
                "on arc {on_arc}, θ = {theta}: {s_seam:?} {s_sa}"
            );
            for t in [0.0, 1.0, 2.5, -2.0] {
                let p = s.0.eval(t);
                let back = held(on_arc).carrier.eval(held(on_arc).param(p));
                assert!(
                    p.distance(back) < 1e-10,
                    "on arc {on_arc}, θ = {theta}: the same locus at {t}"
                );
            }
        }
    }
    let circle = section_conic(geom::Curve3::circle(
        Point3::origin(),
        Vec3::unit_z(),
        geom_core::Size::fixture(1.0),
        Vec3::unit_x(),
    ))
    .unwrap()
    .seamed_across(core::f64::consts::FRAC_PI_2);
    assert_eq!(
        (circle.0.conic().unwrap().frame().u_ref() - Vec3::unit_x()).norm(),
        0.0,
        "a circle keeps its seam"
    );
}

/// **An arc near the minor vertex is minted about it**, either way
/// round: its window is a short signed span about `t = 0` (never a turn
/// less the other way's span), and each end lands on its vertex to
/// within the arc's own rounding, far below the `2e-12` the stored frame
/// resolves there.
#[test]
fn an_arc_near_a_minor_vertex_resolves_at_its_own_scale() {
    let (p1, p2) = (near_minor(-1e-3), near_minor(2e-3));
    for ccw in [true, false] {
        let (a, b) = if ccw { (p1, p2) } else { (p2, p1) };
        let (carrier, t0, t1) = chord_arc(
            SectionCurve::Conic(conic()),
            FaceKey::default(),
            a,
            Some(b),
            ccw,
        )
        .unwrap();
        assert!(
            t0.abs() < 3e-3 && t1.abs() < 3e-3 && (t1 - t0 - 3e-3).abs() < 1e-12,
            "ccw {ccw}: the window [{t0}, {t1}]"
        );
        for (t, p) in [(t0, a), (t1, b)] {
            let miss = carrier.eval(t).distance(p);
            assert!(
                miss < 1e-14,
                "ccw {ccw}: an end misses its vertex by {miss:e}"
            );
        }
    }
}

/// **Two chords of one section are one ellipse's restatements**, on a
/// frame off the grid, where a quarter turn rounds, their middles in all
/// four quadrants and either way round, held at the centre and on the
/// arc: red if [`chord_arc`] seams each arc near its own middle, which
/// states arcs in adjacent quadrants a rounded quarter turn apart.
#[test]
fn chords_of_one_section_in_adjacent_quadrants_are_restatements() {
    let (at, n, toward) = (
        Point3::new(0.3, -1.1, 2.0),
        Vec3::new(0.2, 0.9, -0.3),
        Vec3::new(1.0, 0.1, 0.4),
    );
    let (a, b) = (geom_core::Size::fixture(1.7), geom_core::Size::fixture(0.6));
    let on_arc = geom::Ellipse::anchored(at, n, toward, a, b);
    let at_centre = geom::Ellipse::new(on_arc.frame(), a, b);
    for (what, e) in [("at its centre", at_centre), ("on its arc", on_arc)] {
        let conic = section_conic(geom::Curve3::Ellipse(e)).unwrap();
        let cuts = [-0.3, 0.5, 2.3, 3.6, 5.98];
        let arcs: Vec<geom::Ellipse<f64>> = cuts
            .windows(2)
            .flat_map(|w| [(w[0], w[1], true), (w[1], w[0], false)])
            .map(|(from, to, ccw)| {
                let (carrier, _, _) = chord_arc(
                    SectionCurve::Conic(conic.clone()),
                    FaceKey::default(),
                    conic.carrier.eval(from),
                    Some(conic.carrier.eval(to)),
                    ccw,
                )
                .unwrap();
                let geom::Curve3::Ellipse(arc) = *carrier else {
                    panic!("{what}: an ellipse stays one");
                };
                arc
            })
            .collect();
        for x in &arcs {
            for y in &arcs {
                assert!(
                    x.restatements().iter().any(|r| {
                        geom::Curve3::Ellipse(*r).same_content(&geom::Curve3::Ellipse(*y))
                            && r.frame()
                                .motion()
                                .v()
                                .get()
                                .equals_exactly(y.frame().motion().linear().c1)
                    }),
                    "{what}: {y:?} is no restatement of {x:?}"
                );
            }
        }
    }
}

/// **Two chords that meet at a site name it by one parameter**, whichever
/// way each runs, on a slender ellipse held on its arc: one runs into the
/// site and the other out of it, and a chord run clockwise holds its
/// carrier run back, at the negated parameter. The edge join takes the two
/// for one curve by those bits, and on such an ellipse no walk along it
/// could. Red where an arc's end is its start and a rounded span.
#[test]
fn two_chords_meeting_at_a_site_name_it_by_one_parameter() {
    let conic = held(true);
    let at = |t: f64| conic.carrier.eval(t);
    for k in 0..200 {
        let (p, w, q) = (
            at(-0.009 + 1.1e-5 * f64::from(k)),
            at(-0.0031),
            at(0.0013 + 0.7e-5 * f64::from(k)),
        );
        let arc = |from: Point3<f64>, to: Point3<f64>, ccw| {
            let curve = SectionCurve::Conic(conic.clone());
            let (_, t0, t1) = chord_arc(curve, FaceKey::default(), from, Some(to), ccw).unwrap();
            if ccw { (t0, t1) } else { (-t0, -t1) }
        };
        let named = [
            arc(p, w, true).1,
            arc(w, p, false).0,
            arc(w, q, true).0,
            arc(q, w, false).1,
        ];
        assert!(
            named.iter().all(|t| t.to_bits() == named[0].to_bits()),
            "{k}: {named:?}"
        );
    }
}
