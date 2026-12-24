//! **A depth with its far end slid sideways** (`Extrusion::Slid`): the
//! prism between the profile and its copy at the slid place, by closed
//! form, and at a zero slide the depth's own body at every scalar.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Bounds as _, Interval, ParamSymbol, Point2, Real, Sym, SymBudget, Tol, Vec2};
use profile::{Profile, ProfileLoop, RawLoop, SketchPlane, ValidatedProfile};
use sweep::{ExtrudeError, ExtrudeSide, Extrusion, extrude};

/// An L of area 3.
const L: [(f64, f64); 6] = [
    (0.0, 0.0),
    (2.0, 0.0),
    (2.0, 1.0),
    (1.0, 1.0),
    (1.0, 2.0),
    (0.0, 2.0),
];

fn the_l<T: geom_core::Decide>() -> ValidatedProfile<T> {
    let k = T::from_f64;
    Profile::new(
        SketchPlane::<T>::xy(),
        vec![ProfileLoop::polygon(
            L.map(|(x, y)| Point2::new(k(x), k(y))),
        )],
    )
    .validate(Tol::witness())
    .unwrap()
}

/// The disc of radius ½ about the origin.
fn a_disc<T: geom_core::Decide + geom_core::Bounds>() -> ValidatedProfile<T> {
    let disc = profile::replay(
        &[profile::Step::Circle {
            centre: Point2::new(T::zero(), T::zero()),
            radius: T::from_f64(0.5),
        }],
        Tol::witness(),
    )
    .unwrap();
    profile::ConstructedProfile::new(SketchPlane::xy(), vec![disc])
        .validate(Tol::witness())
        .unwrap()
}

fn near(what: &str, got: f64, want: f64) {
    assert!((got - want).abs() < 1e-12, "{what}: {got} for {want}");
}

/// **Any slide leaves the volume the area times the depth, the near end
/// where the profile is, and the far end its copy at the slid place**,
/// on either side of the plane.
#[test]
fn a_slid_prism_stands_where_its_slide_says() {
    let vp = the_l::<f64>();
    for (depth, slide) in [
        (1.5, (0.0, 0.0)),
        (1.5, (0.7, 0.0)),
        (0.25, (-0.4, 1.1)),
        (0.5, (3.0, -4.0)),
    ] {
        for side in ExtrudeSide::ALL {
            let what = format!("{depth} by {slide:?} {side:?}");
            let built = extrude(
                &vp,
                Extrusion::Slid {
                    depth,
                    side,
                    slide: Vec2::new(slide.0, slide.1),
                },
                Tol::witness(),
            )
            .unwrap_or_else(|e| panic!("{what}: {e}"));
            let volume = crate::common::differential::body_volume(&built.body);
            near(&what, volume, 3.0 * depth);
            let z = match side {
                ExtrudeSide::Along => depth,
                ExtrudeSide::Against => -depth,
            };
            let mut want: Vec<[f64; 3]> = L
                .iter()
                .flat_map(|&(x, y)| [[x, y, 0.0], [x + slide.0, y + slide.1, z]])
                .collect();
            for (_, v) in built.body.vertices() {
                let p = built.body.get_point(v.point).unwrap();
                let at = want
                    .iter()
                    .position(|w| {
                        (w[0] - p.x).abs() + (w[1] - p.y).abs() + (w[2] - p.z).abs() < 1e-12
                    })
                    .unwrap_or_else(|| panic!("{what}: no corner is due at {p:?}"));
                want.swap_remove(at);
            }
            assert!(want.is_empty(), "{what}: no vertex at {want:?}");
        }
    }
}

/// **The depth is read as a size whatever the slide**: a sideways
/// vector has none, and a negative depth is told so.
#[test]
fn a_slide_is_no_depth() {
    let vp = the_l::<f64>();
    let at = |depth| {
        extrude(
            &vp,
            Extrusion::Slid {
                depth,
                side: ExtrudeSide::Along,
                slide: Vec2::new(1.0, 0.0),
            },
            Tol::witness(),
        )
        .map(|_| ())
    };
    assert_eq!(at(0.0), Err(ExtrudeError::DegenerateExtrusion));
    assert!(matches!(at(-1.0), Err(ExtrudeError::NegativeDepth { .. })));
}

fn param(name: &str, lo: f64, hi: f64) -> Sym<Interval> {
    Sym::param_over(
        ParamSymbol::new(test_utils::symbol_id(name)),
        Interval::from_bounds(lo, hi),
        lo,
        hi,
    )
}

/// A depth, and the same depth with a zero slide.
fn straight_two_ways<T: Real>(depth: T) -> [Extrusion<T>; 2] {
    let side = ExtrudeSide::Along;
    [
        Extrusion::Distance { depth, side },
        Extrusion::Slid {
            depth,
            side,
            slide: Vec2::new(T::zero(), T::zero()),
        },
    ]
}

/// The depth's body is the zero slide's, by every bit either stores.
fn one_body<T: geom_core::Decide + topo::AtRestPolicy>(
    what: &str,
    vp: &ValidatedProfile<T>,
    depth: T,
) {
    let [by_depth, by_slide] = straight_two_ways(depth)
        .map(|by| format!("{:?}", extrude(vp, by, Tol::witness()).unwrap()));
    assert!(by_depth == by_slide, "{what}: a zero slide moves the body");
}

/// Every vertex's enclosure, and how the session decided what it was
/// asked, of `profile` extruded `by` at the symbolic box.
fn over_a_box(
    profile: fn() -> ValidatedProfile<Sym<Interval>>,
    by: usize,
) -> (Vec<[u64; 6]>, geom_core::SymCounts) {
    let budget = SymBudget {
        max_terms: 512,
        max_degree: 64,
    };
    geom_core::sym::with_session(budget, || {
        let depth = param("depth", 0.3, 0.41);
        let built = extrude(&profile(), straight_two_ways(depth)[by], Tol::witness()).unwrap();
        let bits = |x: Sym<Interval>| {
            let ends = x.ends().unwrap();
            [ends.lo().to_bits(), ends.hi().to_bits()]
        };
        let points = built.body.vertices().map(|(_, v)| {
            let p = *built.body.get_point(v.point).unwrap();
            let ([a, b], [c, d], [e, f]) = (bits(p.x), bits(p.y), bits(p.z));
            [a, b, c, d, e, f]
        });
        points.collect()
    })
}

/// **A zero slide is the depth's own body**: on the plane a document
/// draws its profiles on, bit for bit at the nominal and over an
/// enclosure, and with the depth over a box it stands in the same
/// enclosures and leaves no more to the numbers than the depth does, so
/// a caller that always says a slide loses no proof by it. A disc is
/// asked once more, whether it leans, which the symbols answer.
#[test]
fn a_zero_slide_is_the_depth() {
    one_body("an L", &the_l::<f64>(), 1.5);
    one_body("a disc", &a_disc::<f64>(), 0.3);
    let near = Interval::from_bounds(0.3, 0.3 + 1e-12);
    one_body("an L over an enclosure", &the_l(), near);
    one_body("a disc over an enclosure", &a_disc(), near);
    for (what, profile, more) in [
        ("an L", the_l as fn() -> ValidatedProfile<Sym<Interval>>, 0),
        ("a disc", a_disc, 1),
    ] {
        let (at, depth) = over_a_box(profile, 0);
        let (slid_at, slid) = over_a_box(profile, 1);
        assert_eq!(at, slid_at, "{what}: the vertices' enclosures");
        assert_eq!(
            (slid.symbolic, slid.numeric, slid.frozen, slid.retried),
            (
                depth.symbolic + more,
                depth.numeric,
                depth.frozen,
                depth.retried
            ),
            "{what}: what the symbols decided"
        );
    }
}

/// **An arc's wall stands upright alone**: a definite slide refuses, a
/// zero one builds.
#[test]
fn a_slid_disc_refuses() {
    let at = |x| {
        extrude(
            &a_disc::<f64>(),
            Extrusion::Slid {
                depth: 1.0,
                side: ExtrudeSide::Along,
                slide: Vec2::new(x, 0.0),
            },
            Tol::witness(),
        )
        .map(|_| ())
    };
    assert_eq!(at(0.5), Err(ExtrudeError::ObliqueExtrusion));
    assert_eq!(at(0.0), Ok(()));
}
