//! **One solid whose walls cross off every edge they share.** Each body
//! here is wrong by construction (a hole that runs out through the plate's
//! side, or through another hole) and has an honest twin beside it.
//!
//! Where a crossing reaches a planar cap, two of the cap's loops meet and
//! tier 3's check 9 refuses it. Elsewhere
//! only the embedding question ([`topo::clearance::embedded`]) names it; a
//! door that refuses such a body first answers as well.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;

use geom::{Curve3, Surface};
use geom_brep::{CurveSelector, EdgeDescriptionSpec};
use geom_core::spline::KnotVector;
use geom_core::{Band, Point2, Point3, Size, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{Profile, ProfileLoop, SketchPlane};
use sweep::{Extrusion, LoftError, extrude, loft_body};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding};
use topo::construction::{Construct, Rechart, Redescription};
use topo::{AtRestBody, Body, Built, NotFinished, ValidationError};

fn tol() -> Tol {
    Tol::witness()
}

/// Whether the embedding question names a crossing on `body`; else it
/// certifies there is none.
fn crosses(name: &str, body: &AtRestBody<f64>) -> bool {
    let report = topo::clearance::embedded(
        &body.geometric(),
        body.faces().map(|(k, _)| k).collect(),
        Band::linear(tol()).unwrap(),
        Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 65_536,
        },
    );
    match &report.verdict {
        Embedding::Embedded => false,
        Embedding::Crosses(_) => true,
        Embedding::Refused(why) => panic!("{name}: the embedding question refuses: {why:?}"),
    }
}

/// What the finish answers of a body, one word per finding.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Finish {
    /// It finishes, and the embedding question certifies it.
    Embedded,
    /// Each cap's ring meets its outer loop.
    RingMeetsOuter,
    /// Each cap's two rings meet.
    RingMeetsRing,
    /// Whether each cap's ring meets its outer loop is in band.
    RingInBand,
}

/// Asserts `want` of the finish, a refusal on each of the two caps and on
/// nothing else.
fn check(name: &str, got: &Result<AtRestBody<f64>, NotFinished>, want: Finish) {
    let is = |f: &ValidationError| match want {
        Finish::Embedded => false,
        Finish::RingMeetsOuter => matches!(f, ValidationError::RingMeetsOuter { .. }),
        Finish::RingMeetsRing => matches!(f, ValidationError::RingMeetsRing { .. }),
        Finish::RingInBand => matches!(f, ValidationError::RingContactEscalated { .. }),
    };
    match got {
        Ok(body) => {
            assert_eq!(want, Finish::Embedded, "{name} finishes");
            assert!(!crosses(name, body), "{name}: walls that stand apart");
        }
        Err(e) => assert!(
            e.as_slice().len() == 2 && e.as_slice().iter().all(is),
            "{name}: expected {want:?}, refused {:?}",
            e.as_slice()
        ),
    }
}

fn poly(corners: &[(f64, f64)]) -> ProfileLoop<f64> {
    bulge_loop(
        corners
            .iter()
            .map(|&(x, y)| (Point2::new(x, y), 0.0))
            .collect(),
    )
}

fn rect((x0, x1): (f64, f64), (y0, y1): (f64, f64)) -> ProfileLoop<f64> {
    poly(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)])
}

/// The square on its corner at `(x, 0)`, its corners `r` from there.
fn diamond(x: f64, r: f64) -> ProfileLoop<f64> {
    poly(&[(x, -r), (x + r, 0.0), (x, r), (x - r, 0.0)])
}

fn at(z: f64) -> SketchPlane<f64> {
    SketchPlane::xy_at(Point3::new(0.0, 0.0, z))
}

/// The ruled loft of two holed sections, at `z = 0` and `z = 2`.
fn lofted(
    bottom: Vec<ProfileLoop<f64>>,
    top: Vec<ProfileLoop<f64>>,
) -> Result<AtRestBody<f64>, LoftError> {
    loft_body::<f64>(
        &[bottom, top],
        &[at(0.0), at(2.0)],
        &sweep::LoftMatch::InOrder,
        1,
        tol(),
    )
    .map(|lofted| lofted.body)
}

/// The plate both loft sections stand in.
fn plate() -> ProfileLoop<f64> {
    rect((-4.0, 4.0), (-2.0, 2.0))
}

/// Two square holes at the bottom, the left one the larger.
fn holes() -> Vec<ProfileLoop<f64>> {
    vec![
        plate(),
        rect((-3.0, -1.0), (-1.0, 1.0)),
        rect((1.0, 3.0), (-0.8, 0.8)),
    ]
}

/// **Two holes that change sides cross half way up, on verbs alone.**
/// On both caps every ring is nested in the plate and clear of the other,
/// so no face's own check has a crossing to find; at `z = 1` both holes
/// stand on the axis. The walls are planar where the holes only shift,
/// and doubly ruled where the square turns into a diamond. The loft hands
/// out no crossed body the embedding question passes; one it refuses
/// itself is answered.
#[test]
fn the_embedding_question_names_lofted_holes_that_swap_sides() {
    let shifted = |left: (f64, f64), right: (f64, f64)| {
        vec![plate(), rect(left, (-1.0, 1.0)), rect(right, (-0.8, 0.8))]
    };
    let turned = |left: f64, right: f64| vec![plate(), diamond(left, 1.2), diamond(right, 1.1)];
    for (name, top) in [
        ("shifted apart", shifted((-2.8, -0.8), (0.8, 2.8))),
        ("turned apart", turned(-2.0, 2.0)),
    ] {
        let body = lofted(holes(), top).expect("holes that stand apart loft");
        assert!(!crosses(name, &body), "{name}: walls that stand apart");
    }
    for (name, top) in [
        ("shifted across", shifted((1.0, 3.0), (-3.0, -1.0))),
        ("turned across", turned(2.0, -2.0)),
    ] {
        // The honest twins loft, so a refusal here is of the crossing.
        if let Ok(body) = lofted(holes(), top) {
            assert!(crosses(name, &body), "{name}: walls that cross");
        }
    }
}

/// The hole's one curved wall, moved onto another sheet through the same
/// four corners `(±1, 0)`: the unit cylinder about `z`, or the quadratic
/// sheet over the parabola `y = 1 − x²`, its rims with one more knot at `knot`. Both
/// reach `y = 1` at `x = 0`.
#[derive(Clone, Copy, Debug)]
enum Sheet {
    Cylinder,
    Spline { knot: Option<f64> },
}

/// The D-shaped hole: `(−1, 0) → (1, 0)` straight, back by a shallow arc
/// that tops out at `y = 0.3`.
fn d_hole() -> ProfileLoop<f64> {
    bulge_loop(vec![
        (Point2::new(-1.0, 0.0), 0.0),
        (Point2::new(1.0, 0.0), 0.3),
    ])
}

fn extruded(loops: Vec<ProfileLoop<f64>>, half: f64) -> AtRestBody<f64> {
    let profile = Profile::new(at(-half), loops)
        .validate(tol())
        .expect("the profile validates");
    extrude(
        &profile,
        Extrusion::Vector(Vec3::new(0.0, 0.0, 2.0 * half)),
        tol(),
    )
    .expect("the profile extrudes")
    .body
}

/// `body` with its one cylinder wall on `sheet`, the wall's rims on the
/// caps `z = slope·x ± 0.5` moved with it, handed to the finish.
fn bowed(body: &AtRestBody<f64>, sheet: Sheet, slope: f64) -> Result<AtRestBody<f64>, NotFinished> {
    let body = Body::clone(body);
    let (wall, sense) = body
        .faces()
        .find(|(k, _)| matches!(body.face_surface(*k), Ok(Surface::Cylinder { .. })))
        .map(|(k, f)| (k, f.sense))
        .expect("one curved wall");
    let knots = |degree| KnotVector::bezier(degree, (0.0, 1.0)).unwrap();
    let parabola =
        |z: f64| [(1.0, 0.0), (0.0, 2.0), (-1.0, 0.0)].map(|(x, y)| Point3::new(x, y, z));
    let surface = match sheet {
        Sheet::Cylinder => Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, tol()),
        },
        Sheet::Spline { .. } => {
            let (low, high) = (parabola(-0.5), parabola(0.5));
            let net = (0..3).flat_map(|i| [low[i], high[i]]).collect();
            let sheet = geom::NurbsSurface::new(knots(2), knots(1), net, vec![1.0; 6]).unwrap();
            Surface::Nurbs(std::sync::Arc::new(sheet))
        }
    };
    let rim = |stored: &Curve3<f64>, [start, _]: [Point3<f64>; 2]| {
        if !matches!(stored, Curve3::Circle(_) | Curve3::Ellipse(_)) {
            return None;
        }
        let along = start.x > 0.0;
        let cap = if start.z - slope * start.x > 0.0 {
            0.5
        } else {
            -0.5
        };
        let (carrier, params) = match sheet {
            Sheet::Spline { knot } => {
                let mut poles = parabola(cap).to_vec();
                if !along {
                    poles.reverse();
                }
                let rim = geom::NurbsCurve3::new(knots(2), poles, vec![1.0; 3]).unwrap();
                let rim = knot.map_or(rim.clone(), |u| rim.insert_knot(u, 1).unwrap());
                (Curve3::Nurbs(std::sync::Arc::new(rim)), (0.0, 1.0))
            }
            Sheet::Cylinder => {
                // The parameter runs from `(1, 0)` over `y = 1` to
                // `(−1, 0)`, or back on the reversed conic.
                let turn = if along { 1.0 } else { -1.0 };
                let from = if along { 0.0 } else { PI };
                let centre = Point3::new(0.0, 0.0, cap);
                let long = (1.0 + slope * slope).sqrt();
                let axis = Vec3::new(-slope, 0.0, 1.0) / long * turn;
                let carrier = if slope == 0.0 {
                    Curve3::circle(centre, axis, Size::fixture(1.0), Vec3::unit_x())
                } else {
                    let major = Vec3::new(1.0, 0.0, slope) / long;
                    Curve3::Ellipse(geom::Ellipse::new(
                        geom::Frame::new(centre, axis, major),
                        Size::fixture(long),
                        Size::fixture(1.0),
                    ))
                };
                (carrier, (from, from + PI))
            }
        };
        Some(Rim {
            carrier,
            params,
            witness: Point3::new(0.0, 1.0, cap),
        })
    };
    rewalled(body, vec![Rechart::new(surface, wall, sense)], rim)
}

/// A moved wall's rim: its curve, the stretch of it between the edge's two
/// ends, and a point of it between them.
struct Rim {
    carrier: Curve3<f64>,
    params: (f64, f64),
    witness: Point3<f64>,
}

/// `body` with its walls on `charts`, handed to the finish. Each edge of
/// theirs is asked of `rim`, by its curve and its two ends, and takes the
/// answer's curve or keeps its own.
fn rewalled(
    mut body: Body<f64>,
    charts: Vec<Rechart<f64>>,
    rim: impl Fn(&Curve3<f64>, [Point3<f64>; 2]) -> Option<Rim>,
) -> Result<AtRestBody<f64>, NotFinished> {
    let carried = body
        .carried_redescriptions(&charts)
        .expect("the walls' edges carry");
    let mut specs = Vec::new();
    for (edge, description) in carried {
        let key = body.get_edge(edge).unwrap().curve;
        let stored = body.get_curve_geom(key).and_then(|c| c.certified());
        let mut spec = stored.unwrap().restated_as(description);
        let (a, b) = body.edge_vertices(edge).unwrap();
        let ends = [a, b].map(|v| body.vertex_points().find(|(k, _)| *k == v).unwrap().1);
        let Some(rim) = rim(&spec.carrier, ends) else {
            specs.push((edge, Redescription::KeepsCurve(spec.description)));
            continue;
        };
        spec.carrier = geom_brep::StatedCurve::new(rim.carrier);
        (spec.param_start, spec.param_end) = rim.params;
        let EdgeDescriptionSpec::Intersection { selector, .. } = &mut spec.description else {
            panic!("a rim is its wall's crossing with a cap");
        };
        *selector = CurveSelector::Witness(rim.witness);
        specs.push((edge, Redescription::TakesCurve(spec)));
    }
    body.set_face_surfaces_describing(charts, &specs, tol())
        .expect("the walls move");
    topo::finish(Built::of(body), tol())
}

/// The plate of the profile `loops`, the D-shaped hole among them, between
/// the planes `z = 0.4·x ± 0.5`, so the hole's rims are ellipses once its wall
/// is the unit cylinder.
fn tilted(loops: Vec<ProfileLoop<f64>>) -> AtRestBody<f64> {
    let slab = extruded(loops, 3.0);
    let cut = |body: &AtRestBody<f64>, z: f64| {
        let plane = topo::test_support::split_plane(
            Point3::new(0.0, 0.0, z),
            Vec3::new(-0.4, 0.0, 1.0),
            tol(),
        );
        topo::split(body, &plane, tol()).expect("the slab splits")
    };
    let upper = cut(&slab, -0.5).above.body().unwrap().clone();
    cut(&upper, 0.5).below.body().unwrap().clone()
}

/// **A hole that runs out through the plate's side is refused where its
/// rims are ellipses**, however deep it runs out and however shallowly,
/// whatever the plate's size, and one that stands inside it finishes. The
/// rim tops out at `y = 1`, so the plate's side at `1 + g` leaves it `g`
/// of room: a touch is a meeting, and a gap in band is undecided.
#[test]
fn a_hole_through_the_side_is_refused_where_its_rims_are_ellipses() {
    let band = Band::linear(tol()).unwrap();
    let in_band = (band.zero() * band.escalate()).sqrt();
    let clear = 4.0 * band.escalate();
    let plate = |x: f64, ys: (f64, f64)| tilted(vec![rect((-x, x), ys), d_hole()]);
    for (name, x, ys, want) in [
        ("0.4 out", 5.0, (-5.0, 0.6), Finish::RingMeetsOuter),
        ("0.001 out", 1.5, (-0.5, 0.999), Finish::RingMeetsOuter),
        ("a small plate", 1.2, (-0.2, 0.5), Finish::RingMeetsOuter),
        ("touching", 5.0, (-5.0, 1.0), Finish::RingMeetsOuter),
        ("in band", 5.0, (-5.0, 1.0 + in_band), Finish::RingInBand),
        ("0.4 in", 5.0, (-5.0, 1.4), Finish::Embedded),
        ("0.0001 in", 5.0, (-5.0, 1.0001), Finish::Embedded),
    ] {
        check(name, &bowed(&plate(x, ys), Sheet::Cylinder, 0.4), want);
    }
    // Past the band the face's check has nothing to say; how near its
    // walls may stand is the embedding question's.
    let got = bowed(&plate(5.0, (-5.0, 1.0 + clear)), Sheet::Cylinder, 0.4);
    let ring = |f: &ValidationError| {
        matches!(
            f,
            ValidationError::RingMeetsOuter { .. }
                | ValidationError::RingContactEscalated { .. }
                | ValidationError::RingContactUnread { .. }
        )
    };
    assert!(
        got.as_ref()
            .map_or_else(|e| !e.as_slice().iter().any(ring), |_| true),
        "past the band: {got:?}"
    );
}

/// **A hole that runs into another hole is refused where its rims are
/// ellipses**, with no corner of either inside the other, and one that
/// stands clear of it finishes.
#[test]
fn a_hole_through_another_hole_is_refused_where_its_rims_are_ellipses() {
    for (name, y, want) in [
        ("0.4 into it", 0.6, Finish::RingMeetsRing),
        ("touching", 1.0, Finish::RingMeetsRing),
        ("0.4 clear", 1.4, Finish::Embedded),
    ] {
        let plate = tilted(vec![
            rect((-5.0, 5.0), (-5.0, 5.0)),
            d_hole(),
            rect((-3.0, 3.0), (y, 2.0)),
        ]);
        check(name, &bowed(&plate, Sheet::Cylinder, 0.4), want);
    }
}

/// **On flat caps the same hole is refused on a circle and on a spline**,
/// through the plate's side and through another hole, and the honest twins
/// finish on both.
#[test]
fn a_wall_bowed_through_the_outline_on_a_flat_cap_is_found() {
    let holed = |top: f64| vec![rect((-5.0, 5.0), (-5.0, top)), d_hole()];
    // The second hole's near side stands at `y`, its corners off the rim.
    let two = |y: f64| {
        vec![
            rect((-5.0, 5.0), (-5.0, 5.0)),
            d_hole(),
            rect((-3.0, 3.0), (y, 2.0)),
        ]
    };
    for (name, loops, want) in [
        ("hole in", holed(1.4), Finish::Embedded),
        ("hole out", holed(0.6), Finish::RingMeetsOuter),
        ("two holes apart", two(1.4), Finish::Embedded),
        ("two holes crossed", two(0.6), Finish::RingMeetsRing),
    ] {
        let plate = extruded(loops, 0.5);
        for sheet in [Sheet::Cylinder, Sheet::Spline { knot: None }] {
            check(name, &bowed(&plate, sheet, 0.0), want);
        }
    }
}

/// **A side bowed through its own outline's far side is refused**, on a
/// circle and on a spline: each cap's one loop crosses itself, and tier 3
/// says so of the two caps and of nothing else. Bowed short of it the plate
/// finishes, down to a skin a tenth of a millimetre thick on a plate ten
/// metres long. Red where the arm that reads a loop against itself leaves
/// out a spline.
#[test]
fn a_side_bowed_through_its_own_outline_is_refused() {
    let plate = |top: f64| {
        let corners = [
            (-5.0, 0.0),
            (-1.0, 0.0),
            (1.0, 0.0),
            (5.0, 0.0),
            (5.0, top),
            (-5.0, top),
        ];
        let sides = corners.map(|(x, y)| {
            let bulge = if (x, y) == (-1.0, 0.0) { -0.3 } else { 0.0 };
            (Point2::new(x, y), bulge)
        });
        extruded(vec![bulge_loop(sides.to_vec())], 0.5)
    };
    for sheet in [Sheet::Cylinder, Sheet::Spline { knot: None }] {
        for top in [1.4, 1.0001] {
            let got = bowed(&plate(top), sheet, 0.0);
            assert!(got.is_ok(), "far side at {top}: {got:?}");
        }
        let refused = bowed(&plate(0.6), sheet, 0.0).unwrap_err();
        let crosses = |e: &ValidationError| matches!(e, ValidationError::LoopCrossesItself { .. });
        assert!(
            refused.as_slice().len() == 2 && refused.as_slice().iter().all(crosses),
            "{refused:?}"
        );
    }
}

/// **A tenth of a millimetre of plate between two long splines finishes.**
/// The plate's side is a wave six metres long, and its hole's near side is
/// the same wave a tenth of a millimetre further in, so on each cap a ring
/// runs beside the outer loop nearly the whole way.
///
/// Two readings answer the rims: the search for where they meet, and
/// `geom_brep::curve_pair::apart_past_ends`, which check 9 asks first. What is
/// red where check 9 leaves the second out is topo's
/// `a_pair_the_reader_gives_out_on_is_disjoint_where_it_is_shown_apart`.
#[test]
fn a_thin_skin_between_two_splines_finishes() {
    let spans = 8;
    let long = 6.0;
    let knots = |spans: usize| {
        let ends = |x: f64| [x; 3];
        let inner = (0..=spans).map(|k| k as f64);
        let all = ends(0.0).into_iter().chain(inner).chain(ends(spans as f64));
        KnotVector::clamped(all.collect(), 3).unwrap()
    };
    let count = spans + 3;
    let wave = (0..count).map(|k| {
        let s = k as f64 / (count - 1) as f64;
        let end = k == 0 || k == count - 1;
        let y = if end {
            0.0
        } else {
            -0.01 * long * (15.0 * s).sin().powi(2)
        };
        Point3::new(long * s, y, 0.0)
    });
    let side = geom::NurbsCurve3::new(knots(spans), wave.collect(), vec![1.0; count]).unwrap();
    // The wave between its first knot and its last, a tenth of a millimetre in.
    let last = (spans - 1) as f64;
    let cut = side.refine_knots(&[1.0, 1.0, last, last]).unwrap();
    let near: Vec<_> = cut.control()[3..cut.control().len() - 3]
        .iter()
        .map(|p| Point3::new(p.x, p.y - 1e-4, 0.0))
        .collect();
    let walls = [
        (knots(spans), side.control().to_vec()),
        (knots(spans - 2), near.clone()),
    ];

    let (from, to) = (near[0], near[near.len() - 1]);
    let outline = rect((0.0, long), (-2.0, 0.0));
    let hole = poly(&[(from.x, -1.0), (to.x, -1.0), (to.x, to.y), (from.x, from.y)]);
    let body = Body::clone(&extruded(vec![outline, hole], 0.5));
    let stands_at = |p: Point3<f64>, q: Point3<f64>| (p.x - q.x).hypot(p.y - q.y) < 1e-9;
    let mut charts = Vec::new();
    for (knots, poles) in &walls {
        let ends = [poles[0], poles[poles.len() - 1]];
        let (wall, sense) = body
            .faces()
            .find(|(_, f)| {
                let at = body.loop_vertices(f.outer).unwrap();
                at.iter().all(|v| {
                    let (_, p) = body.vertex_points().find(|(k, _)| k == v).unwrap();
                    ends.iter().any(|&end| stands_at(p, end))
                })
            })
            .map(|(k, f)| (k, f.sense))
            .expect("the wall between the wave's ends");
        let Ok(Surface::Plane { frame }) = body.face_surface(wall) else {
            panic!("an extruded wall is a plane")
        };
        // The sheet's normal, along × up, or the other way round.
        let up = frame.axis().y < 0.0;
        let net = poles
            .iter()
            .flat_map(|p| {
                let z = if up { [-0.5, 0.5] } else { [0.5, -0.5] };
                z.map(|z| Point3::new(p.x, p.y, z))
            })
            .collect();
        let rule = KnotVector::bezier(1, (0.0, 1.0)).unwrap();
        let weights = vec![1.0; 2 * poles.len()];
        let sheet = geom::NurbsSurface::new(knots.clone(), rule, net, weights).unwrap();
        let sheet = Surface::Nurbs(std::sync::Arc::new(sheet));
        charts.push(Rechart::new(sheet, wall, sense));
    }
    let rim = |_: &Curve3<f64>, [start, end]: [Point3<f64>; 2]| {
        if stands_at(start, end) {
            return None;
        }
        let (knots, poles) = walls
            .iter()
            .find(|(_, poles)| poles.iter().any(|&p| stands_at(p, start)))
            .unwrap();
        let mut rim: Vec<_> = poles
            .iter()
            .map(|p| Point3::new(p.x, p.y, start.z))
            .collect();
        if !stands_at(rim[0], start) {
            rim.reverse();
        }
        let rim = geom::NurbsCurve3::new(knots.clone(), rim, vec![1.0; poles.len()]).unwrap();
        let params = rim.domain();
        let carrier = Curve3::Nurbs(std::sync::Arc::new(rim));
        Some(Rim {
            witness: carrier.eval(geom_core::mid_param(params.0, params.1)),
            carrier,
            params,
        })
    };
    let body = rewalled(body, charts, rim).expect("a thin skin finishes");
    assert_eq!(body.faces().count(), 10);
    // The area under each wave, by trapezia, and above it the straight sides'.
    let under = |(knots, poles): &(KnotVector, Vec<Point3<f64>>)| {
        let wave = geom::NurbsCurve3::new(knots.clone(), poles.clone(), vec![1.0; poles.len()]);
        let wave = Curve3::Nurbs(std::sync::Arc::new(wave.unwrap()));
        let last = knots.domain().1;
        let at = |k: u32| wave.eval(last * f64::from(k) / 20_000.0);
        (0..20_000)
            .map(|k| (at(k), at(k + 1)))
            .map(|(p, q)| (q.x - p.x) * (p.y + q.y) / 2.0)
            .sum::<f64>()
    };
    let plate = long * 2.0 + under(&walls[0]);
    let hole = (to.x - from.x) + under(&walls[1]);
    let got = topo::test_support::pinned_volume("the thin skin", &body, tol()).volume;
    let want = plate - hole;
    // A hole a tenth of the skin off its place would move it by 5e-5.
    assert!((got - want).abs() < 1e-6, "{got} where {want} is asked");
}

/// **Where a rim's knots fall does not refuse the plate**: the spline of the
/// row above, clear of the far side, with one more knot in its rims a tenth
/// of the zero band to a hundred bands past their start, or before their
/// end. The rim bends by 127 degrees, so the piece past the knot turns too
/// far for the one before it.
///
/// Red against: a first piece of a rim kept as a part of its own however
/// short it is.
#[test]
fn a_rim_with_a_knot_beside_its_end_finishes() {
    let corners = [
        (-5.0, 0.0),
        (-1.0, 0.0),
        (1.0, 0.0),
        (5.0, 0.0),
        (5.0, 3.0),
        (-5.0, 3.0),
    ];
    let sides = corners.map(|(x, y)| {
        let bulge = if (x, y) == (-1.0, 0.0) { -0.3 } else { 0.0 };
        (Point2::new(x, y), bulge)
    });
    let plate = extruded(vec![bulge_loop(sides.to_vec())], 0.5);
    let zero = tol().eps();
    for bands in [0.1, 0.3, 1.0, 2.0, 5.0, 100.0] {
        for knot in [bands * zero, 1.0 - bands * zero] {
            let got = bowed(&plate, Sheet::Spline { knot: Some(knot) }, 0.0);
            assert!(got.is_ok(), "knot at {knot:e}: {got:?}");
        }
    }
}
