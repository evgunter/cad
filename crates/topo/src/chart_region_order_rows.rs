//! **Which way round a face's outline runs is its sense's to say**, in the
//! chart its pair is read in, and the outline's area only checks it
//! ([`super::ScaledFace::build`]). So a face a few ε wide is ordered as any
//! other, and one whose sense its boundary contradicts is refused by name.

use geom::Surface;
use geom_brep::FaceSense;
use geom_core::{Band, InfSpeed, Interval, Point2, Point3, Real as _, Tol, Vec3};

use super::{
    ChartOverlap, ChartRegionError, ChartRegionRead, LoopSides, ScaledFace, overlap_of_regions,
};
use crate::test_support_fixtures::{FaceGeometry, prism_ops};
use crate::{Body, CarrierPremise, FaceKey, Facing, glued_pair_overlap};

type Read = Result<ChartOverlap, ChartRegionError>;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The prism over `profile`, counterclockwise, between heights `z`.
fn prism(profile: &[(f64, f64)], z: (f64, f64)) -> Body<f64> {
    let mut body = Body::<f64>::new();
    let _ = prism_ops(
        &mut body,
        profile,
        z,
        Point3::new,
        FaceGeometry::Certified,
        Tol::witness(),
    );
    body
}

/// The face of `body` whose outward normal is `up` or down.
fn cap(body: &Body<f64>, up: bool) -> FaceKey {
    let caps: Vec<_> = body
        .faces()
        .filter(|&(face, stored)| match body.proven_face(face).surface() {
            Ok(Surface::Plane { frame }) => {
                let out = stored.sense.signed(frame.axis().z);
                if up { out > 0.5 } else { out < -0.5 }
            }
            _ => false,
        })
        .map(|(face, _)| face)
        .collect();
    let [cap] = caps[..] else {
        panic!("one cap facing up {up}")
    };
    cap
}

fn rect((x0, x1): (f64, f64), (y0, y1): (f64, f64)) -> Vec<(f64, f64)> {
    vec![(x0, y0), (x1, y0), (x1, y1), (x0, y1)]
}

/// The pair asked in both orders, which answer alike.
fn both(a: (&Body<f64>, FaceKey), b: (&Body<f64>, FaceKey), facing: Facing) -> Read {
    let premise = CarrierPremise::Decided(facing);
    let ask = |a: (&Body<f64>, FaceKey), b: (&Body<f64>, FaceKey)| {
        glued_pair_overlap(a.0, a.1, b.0, b.1, premise, band())
    };
    let (ab, ba) = (ask(a, b), ask(b, a));
    assert_eq!(ab.is_ok(), ba.is_ok(), "{ab:?} and {ba:?}");
    if ab.is_ok() {
        assert_eq!(ab, ba);
    }
    ab
}

fn inverted(read: &Read) -> bool {
    matches!(read, Err(ChartRegionError::SenseInverted { .. }))
}

/// **Two planes on two records are ordered by how the faces face each
/// other**: a rest, whose planes run opposite ways, and a flush pair, whose
/// planes run one way, each read an area where they share one and none
/// where they do not. Red where the second face is ordered by its own sense
/// alone: the rest then refuses as inside-out. A facing stated the wrong way
/// round is caught by the area.
#[test]
fn two_planes_are_ordered_by_how_their_faces_face_each_other() {
    let below = prism(&rect((0.0, 1.0), (0.0, 1.0)), (0.0, 1.0));
    let profiles = [
        ((0.5, 1.5), ChartOverlap::PositiveArea),
        ((1.5, 2.5), ChartOverlap::Empty),
    ];
    for (x, want) in profiles {
        let profile = rect(x, (0.25, 0.75));
        let resting = prism(&profile, (1.0, 2.0));
        let flush = prism(&profile, (0.5, 1.0));
        for (what, body, up, facing) in [
            ("resting", &resting, false, Facing::Opposite),
            ("flush", &flush, true, Facing::Same),
        ] {
            let (a, b) = ((&below, cap(&below, true)), (body, cap(body, up)));
            assert_eq!(both(a, b, facing), Ok(want), "{what}, x {x:?}");
            let wrong = match facing {
                Facing::Same => Facing::Opposite,
                Facing::Opposite => Facing::Same,
            };
            let read = both(a, b, wrong);
            assert!(inverted(&read), "{what}, x {x:?}, misstated: {read:?}");
        }
    }
}

/// **A face inside-out is refused, and never clipped.** Two blocks' faces
/// share a strip a hair wide. Walked against its order, the one's outline
/// cuts out what it does not share with the other, most of a block, which
/// is no area of the pair's. Red where the area does not check the order:
/// the pair then reads `PositiveArea`.
#[test]
fn a_face_inside_out_is_refused_where_the_walk_would_clip_the_rest_of_it() {
    let hair = 3.0 * band().zero();
    let below = prism(&rect((0.0, 1.0), (0.0, 1.0)), (0.0, 1.0));
    let above = prism(&rect((1.0 - hair, 2.0), (0.25, 0.75)), (1.0, 2.0));
    let (top, foot) = (cap(&below, true), cap(&above, false));
    let sound = both((&below, top), (&above, foot), Facing::Opposite);
    assert!(
        matches!(sound, Err(ChartRegionError::Escalated(_))),
        "a strip in band: {sound:?}"
    );
    let turned = below
        .flipped_face_sense_for_tests(top, Tol::witness())
        .unwrap();
    let read = both((&turned, top), (&above, foot), Facing::Same);
    assert!(inverted(&read), "the lower face turned: {read:?}");
}

/// The triangle on a base one long from `(x, y)`, `height` high.
fn sliver(height: f64, (x, y): (f64, f64)) -> Vec<(f64, f64)> {
    vec![(x, y), (x + 1.0, y), (x + 0.5, y + height)]
}

/// **A face a few ε wide is read**: a cap whose mean width is in band,
/// against one apart from it, reads that they share nothing, where its
/// width alone refused it. Over the partner it is refused on the area the
/// two share. Turned inside-out it is refused by name in both places.
#[test]
fn a_cap_a_few_eps_wide_is_ordered_by_its_sense() {
    let below = prism(&rect((-0.5, 1.5), (-0.5, 0.5)), (0.0, 1.0));
    let top = cap(&below, true);
    for (x, apart) in [(3.0, true), (0.0, false)] {
        // Its mean width is half its height: four ε.
        let thin = prism(&sliver(8.0 * band().zero(), (x, 0.0)), (1.0, 2.0));
        let foot = cap(&thin, false);
        let read = both((&below, top), (&thin, foot), Facing::Opposite);
        if apart {
            assert_eq!(read, Ok(ChartOverlap::Empty));
        } else {
            assert!(
                matches!(&read, Err(ChartRegionError::Escalated(diag))
                    if diag.predicate == ChartRegionRead::Area.erased()),
                "over its partner: {read:?}"
            );
        }
        let turned = thin
            .flipped_face_sense_for_tests(foot, Tol::witness())
            .unwrap();
        let read = both((&below, top), (&turned, foot), Facing::Same);
        assert!(inverted(&read), "turned, apart {apart}: {read:?}");
    }
}

/// A dumbbell of a cap from `x`, one long: its neck is half an ε wide, and its
/// ends are 120 ε high and 400 ε long.
fn dumbbell(x: f64) -> Vec<(f64, f64)> {
    let eps = band().zero();
    let (neck, high, wide) = (0.5 * eps, 60.0 * eps, 400.0 * eps);
    let (a, b, c, d) = (x, x + wide, x + 1.0 - wide, x + 1.0);
    vec![
        (a, -high),
        (b, -high),
        (b, 0.0),
        (c, 0.0),
        (c, -high),
        (d, -high),
        (d, high),
        (c, high),
        (c, neck),
        (b, neck),
        (b, high),
        (a, high),
    ]
}

/// **A point well inside two faces proves that they share an area, whatever
/// order either is given**: a cap whose neck is so thin that its area shows
/// no order, and whose ends are wide, reads an area over its partner and none
/// apart from it, and the same with its sense turned, which its area cannot
/// show to be wrong. Red where an outline that shows no order is refused
/// before the interior witness is asked.
#[test]
fn a_witness_reads_an_outline_whose_area_shows_no_order() {
    let below = prism(&rect((-0.5, 1.5), (-0.5, 0.5)), (0.0, 1.0));
    let top = cap(&below, true);
    for (x, want) in [
        (3.0, ChartOverlap::Empty),
        (0.0, ChartOverlap::PositiveArea),
    ] {
        let thin = prism(&dumbbell(x), (1.0, 2.0));
        let foot = cap(&thin, false);
        let read = both((&below, top), (&thin, foot), Facing::Opposite);
        assert_eq!(read, Ok(want), "x {x}");
        let turned = thin
            .flipped_face_sense_for_tests(foot, Tol::witness())
            .unwrap();
        let read = both((&below, top), (&turned, foot), Facing::Same);
        assert_eq!(read, Ok(want), "turned, x {x}");
    }
}

/// **No walk certifies anything by an order that an outline's area does not
/// show**: with no interior witness to read, one too thin is refused on its
/// own width over its partner, and apart from it shares no area, under either
/// sense. Red where the walk takes the order it is given: under the wrong one
/// the partner's whole area is clipped out and certified.
#[test]
fn no_walk_certifies_an_outline_whose_area_shows_no_order() {
    let zero = band().zero();
    let metre = || (InfSpeed::new(1.0), InfSpeed::new(1.0));
    let face = |corners: Vec<(f64, f64)>, sense| {
        let outer = corners
            .into_iter()
            .map(|(x, y)| Point2::new(x, y))
            .collect();
        let uv = super::FaceUv {
            sense,
            ..super::tests::uv(outer, Vec::new())
        };
        ScaledFace::build(FaceKey::default(), &uv, metre(), LoopSides::Inside, band()).unwrap()
    };
    let block = face(rect((0.0, 1.0), (0.0, 1.0)), FaceSense::ALONG);
    assert!(block.ccw);
    for height in [1.0, 3.0] {
        for sense in [FaceSense::ALONG, FaceSense::AGAINST] {
            for (y, apart) in [(-1.0, true), (0.5, false)] {
                let strip = face(sliver(height * zero, (-0.5, y)), sense);
                assert!(!strip.ccw, "{height} ε shows no order");
                for (a, b) in [(&strip, &block), (&block, &strip)] {
                    let read = overlap_of_regions(a, b, false, band());
                    let at = format!("{height} ε high, {sense:?}, apart {apart}: {read:?}");
                    if apart {
                        assert_eq!(read, Ok(ChartOverlap::Empty), "{at}");
                    } else {
                        assert!(
                            matches!(&read, Err(ChartRegionError::Escalated(diag))
                                if diag.predicate == ChartRegionRead::Area.erased()),
                            "{at}"
                        );
                    }
                }
            }
        }
    }
}

/// **On a closed surface an outline is told from the rest round it, or
/// refused**: both sides of it are regions, so a strip whose area shows no
/// order may be the sliver or all but the sliver, under either sense. Red
/// where it goes on, as it does on an open surface, or is called the rest.
#[test]
fn on_a_closed_surface_an_outline_that_shows_no_order_is_refused() {
    let face = FaceKey::default();
    let build = |corners: Vec<(f64, f64)>, sense, sides| {
        let outer = corners
            .into_iter()
            .map(|(x, y)| Point2::new(x, y))
            .collect();
        let uv = super::FaceUv {
            sense,
            ..super::tests::uv(outer, Vec::new())
        };
        let metre = || InfSpeed::new(1.0);
        ScaledFace::build(face, &uv, (metre(), metre()), sides, band()).map(|built| built.ccw)
    };
    for sense in [FaceSense::ALONG, FaceSense::AGAINST] {
        for height in [1.0, 3.0] {
            let strip = |sides| build(sliver(height * band().zero(), (0.0, 0.0)), sense, sides);
            assert_eq!(strip(LoopSides::Inside), Ok(false), "{height} ε, {sense:?}");
            assert_eq!(
                strip(LoopSides::InsideAndRest),
                Err(ChartRegionError::DegenerateLoop { face }),
                "{height} ε, {sense:?}"
            );
        }
    }
    let block = |sense, sides| build(rect((0.0, 1.0), (0.0, 1.0)), sense, sides);
    for (sides, against) in [
        (
            LoopSides::InsideAndRest,
            ChartRegionError::RestOfSurface { face },
        ),
        (LoopSides::Inside, ChartRegionError::SenseInverted { face }),
    ] {
        assert_eq!(block(FaceSense::ALONG, sides), Ok(true));
        assert_eq!(block(FaceSense::AGAINST, sides), Err(against));
    }
}

/// **On a closed surface an outline whose order is undecided over a box is
/// refused**: a triangle two to eight ε high shows its order at one end of the
/// box and none at the other, so it may be the sliver or all but the sliver. A
/// face that lies elsewhere is not called apart from it, under either sense,
/// since all but the sliver holds that face. On an open surface, where the
/// triangle is the sliver, the same pair is apart. Red where the undecided
/// reading is dropped on both.
#[test]
fn on_a_closed_surface_an_order_undecided_over_a_box_is_refused() {
    let zero = band().zero();
    let one = || InfSpeed::new(Interval::from_f64(1.0));
    let build = |corners: &[(f64, Interval)], sense, sides| {
        let corner = |&(u, v): &(f64, Interval)| Point2::new(Interval::from_f64(u), v);
        let uv = super::FaceUv {
            outer: geom_brep::outline::Outline::straight(corners.iter().map(corner).collect()),
            rings: Vec::new(),
            first_row: None,
            sense,
        };
        ScaledFace::build(FaceKey::default(), &uv, (one(), one()), sides, band())
    };
    let at = |u: f64, v: f64| (u, Interval::from_f64(v));
    let peak = (0.5, Interval::from_bounds(2.0 * zero, 8.0 * zero));
    let thin = [at(0.0, 0.0), at(1.0, 0.0), peak];
    let elsewhere = [at(0.0, 1.0), at(1.0, 1.0), at(1.0, 2.0), at(0.0, 2.0)];
    for sense in [FaceSense::ALONG, FaceSense::AGAINST] {
        for sides in [LoopSides::Inside, LoopSides::InsideAndRest] {
            let block = build(&elsewhere, FaceSense::ALONG, sides).unwrap();
            let read = build(&thin, sense, sides)
                .and_then(|thin| overlap_of_regions(&thin, &block, false, band()));
            let what = format!("{sense:?}, {sides:?}: {read:?}");
            match sides {
                LoopSides::Inside => assert_eq!(read, Ok(ChartOverlap::Empty), "{what}"),
                LoopSides::InsideAndRest => assert!(
                    matches!(&read, Err(ChartRegionError::Escalated(diag))
                        if diag.predicate == crate::LoopTurnRead::Area.erased()),
                    "{what}"
                ),
            }
        }
    }
}

/// **A sense is stated against `S_u × S_v` on every closed-form kind**, the
/// normal a chart is right-handed about: so a face whose sense runs along
/// lies to the left of its outer loop in the chart, on either nappe of a
/// cone and either sheet of a spindle.
#[test]
fn a_sense_is_stated_against_the_charts_own_normal_on_every_kind() {
    let frame = || {
        geom::Frame::new(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        )
    };
    let tol = Tol::witness();
    let radius = |r| geom::Radius::fixture(r, tol);
    let sheet = |major| Surface::Spindle {
        frame: frame(),
        sheet: geom::SpindleSheet::fixture(major, 1.0, tol),
    };
    let cone = || {
        Surface::Cone(geom::Cone::at_apex(
            frame(),
            geom::ConeSlope::fixture_half_angle(0.6),
        ))
    };
    let kinds = [
        (Surface::Plane { frame: frame() }, 0.3),
        (
            Surface::Torus {
                frame: frame(),
                ring: geom::RingTorus::fixture(2.0, 0.5, tol),
            },
            0.3,
        ),
        (
            Surface::Cylinder {
                frame: frame(),
                radius: radius(1.5),
            },
            0.3,
        ),
        (
            Surface::Sphere {
                frame: frame(),
                radius: radius(1.5),
            },
            0.3,
        ),
        (cone(), 0.7),
        (cone(), -0.7),
        (sheet(0.5), 0.4),
        (sheet(-0.5), 0.4),
    ];
    for (surface, v) in kinds {
        let (u, sense) = (0.4, FaceSense::ALONG);
        let out = geom_brep::implicit_outward_normal(&surface, sense, surface.eval(u, v)).vec();
        let agree = out.dot(surface.normal(u, v));
        assert!(agree > 0.99, "{:?} at v = {v}: {agree}", surface.kind());
    }
}
