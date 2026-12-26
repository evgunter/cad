//! Review rows for the census's questions: two faces of one plane whose sides
//! are lines, arcs of any radius and splines, with holes and slits, one placed
//! so that a feature of it stands about the band's edges of a feature of the
//! other.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::type_complexity
)]

use std::collections::BTreeMap;

use geom_core::test_support::members::{self, Draw, Off, Tally, off, trial};
use geom_core::{Interval, Point3, Tol, Vec3};

use super::*;
use crate::euler::{FaceSurface, MefSite, MevSite};
use crate::props::AtRestPolicy;
use geom_brep::{EdgeCurveSpec, EdgeDescriptionSpec};

type P2 = [f64; 2];

#[derive(Clone, Copy, Debug)]
pub(super) enum Bend {
    Line,
    /// `tan(θ/4)`, positive to the right of the side's run (out of a
    /// counterclockwise face).
    Arc(f64),
    /// A cubic whose two middle points stand off the chord's thirds.
    Spline(f64, f64),
}

#[derive(Clone, Debug)]
pub(super) struct Sheet {
    pts: Vec<P2>,
    bends: Vec<Bend>,
    /// A triangle cut out, or a disc.
    hole: Option<(P2, f64, bool)>,
    /// A strut from the first corner.
    slit: Option<P2>,
    shift: [Off; 2],
}

fn band() -> Band {
    members::band(Tol::witness())
}

fn lift<T: AtRestPolicy>(p: T, s: &Sheet, [x, y]: P2) -> Point3<T> {
    Point3::new(
        off(p, (x, s.shift[0].1, s.shift[0].2)),
        off(p, (y, s.shift[1].1, s.shift[1].2)),
        T::zero(),
    )
}

fn spec<T: AtRestPolicy>(
    p: T,
    s: &Sheet,
    plane: crate::geometry::SurfaceKey,
    (a, b, bend): (P2, P2, Bend),
) -> Option<EdgeCurveSpec<T>> {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    // To the right of the run.
    let (nx, ny) = (dy, -dx);
    match bend {
        Bend::Line => {
            let mut line = EdgeCurveSpec::line_between(lift(p, s, a), lift(p, s, b));
            line.description = EdgeDescriptionSpec::Chart {
                surface: plane,
                image: None,
                wrap: false,
                declared: None,
            };
            Some(line)
        }
        Bend::Arc(t) => {
            let half = 0.5 * dx.hypot(dy);
            let theta = 4.0 * t.abs().atan();
            let r = half / (0.5 * theta).sin();
            // The centre lies left of the run by `h` where the arc bulges right.
            let h = r * (0.5 * theta).cos() * t.signum();
            let mid = [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])];
            let len = 2.0 * half;
            let c = [mid[0] - nx / len * h, mid[1] - ny / len * h];
            let from = (a[1] - c[1]).atan2(a[0] - c[0]);
            // The frame's own `x` through the start, so that the arc starts at 0.
            let x = Vec3::new(T::from_f64(from.cos()), T::from_f64(from.sin()), T::zero());
            let axis = if t > 0.0 {
                Vec3::unit_z()
            } else {
                -Vec3::unit_z()
            };
            let size = geom_core::Size::fixture(T::from_f64(r));
            let circle = geom::Curve3::circle(lift(p, s, c), axis, size, x);
            Some(EdgeCurveSpec {
                description: EdgeDescriptionSpec::Chart {
                    surface: plane,
                    image: None,
                    wrap: false,
                    declared: None,
                },
                carrier: geom_brep::StatedCurve::new(circle),
                param_start: T::zero(),
                param_end: T::from_f64(theta),
            })
        }
        Bend::Spline(u, v) => {
            let kv = geom_core::spline::KnotVector::clamped(
                vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0],
                3,
            )
            .unwrap();
            let at = |f: f64, o: f64| [a[0] + dx * f + nx * o, a[1] + dy * f + ny * o];
            let net = [a, at(1.0 / 3.0, u), at(2.0 / 3.0, v), b];
            let net = net.map(|[x, y]| Point3::new(x, y, 0.0)).to_vec();
            let curve = geom::NurbsCurve3::new(kv, net, vec![1.0; 4]).ok()?;
            let by = lift(p, s, [0.0, 0.0]) - Point3::origin();
            let curve = curve.fixture_at(T::from_f64).map_points(|q| q + by);
            Some(EdgeCurveSpec {
                description: EdgeDescriptionSpec::Chart {
                    surface: plane,
                    image: None,
                    wrap: false,
                    declared: None,
                },
                carrier: geom_brep::StatedCurve::new(geom::Curve3::Nurbs(std::sync::Arc::new(
                    curve,
                ))),
                param_start: T::zero(),
                param_end: T::one(),
            })
        }
    }
}

/// The sheet's face up and its face down (the second without the hole and
/// the slit).
pub(super) fn grow<T: AtRestPolicy>(p: T, s: &Sheet, body: &mut Body<T>) -> Option<[FaceKey; 2]> {
    let tol = Tol::witness();
    let n = s.pts.len();
    let seed = body
        .mvfs(lift(p, s, s.pts[0]), geom_brep::FaceSense::ALONG)
        .ok()?;
    let frame = |up| geom::Frame::new(Point3::origin(), up, Vec3::unit_x());
    let plane = body.add_surface(geom::Surface::Plane {
        frame: frame(Vec3::unit_z()),
    });
    let mut chain = Vec::new();
    for k in 0..n - 1 {
        let site = match chain.last() {
            None => MevSite::Lone {
                r#loop: seed.r#loop,
            },
            Some(&he) => MevSite::Fan { he1: he, he2: he },
        };
        let side = (s.pts[k], s.pts[k + 1], s.bends[k]);
        let made = body
            .mev(
                site,
                lift(p, s, s.pts[k + 1]),
                spec(p, s, plane, side)?,
                tol,
            )
            .map_err(|e| why(&side.2, &e))
            .ok()?;
        chain.push(made.he_minus);
    }
    let first = body.edges[body.half_edges[chain[0]].edge].he_plus;
    let side = (s.pts[n - 1], s.pts[0], s.bends[n - 1]);
    let closed = body
        .mef(
            MefSite::Chords {
                he1: *chain.last().unwrap(),
                he2: first,
            },
            spec(p, s, plane, side)?,
            FaceSurface::Shared {
                key: plane,
                sense: geom_brep::FaceSense::AGAINST,
            },
            tol,
        )
        .map_err(|e| why(&s.bends[n - 1], &e))
        .ok()?;
    let up = FaceSurface::Shared {
        key: plane,
        sense: geom_brep::FaceSense::ALONG,
    };
    body.set_face_surface_unvouched_for_tests(seed.face, up)
        .ok()?;
    // A half edge of the face up that starts at the first corner.
    let start = body.half_edges.iter().map(|(h, _)| h).find(|&h| {
        body.face_of_half_edge(h) == Some(seed.face) && body.half_edges[h].start == seed.vertex
    })?;
    if let Some(to) = s.slit {
        let to = lift(p, s, to);
        body.mev_line(
            MevSite::Fan {
                he1: start,
                he2: start,
            },
            to,
            tol,
        )
        .ok()?;
    }
    if let Some((c, r, disc)) = s.hole {
        if disc {
            let x = Vec3::unit_x() * T::from_f64(r);
            let strut = body
                .mev_line(
                    MevSite::Fan {
                        he1: start,
                        he2: start,
                    },
                    lift(p, s, c) + x,
                    tol,
                )
                .ok()?;
            let kill = body.kemr(strut.he_plus, strut.he_minus).ok()?;
            let circle = geom::Curve3::circle(
                lift(p, s, c),
                Vec3::unit_z(),
                geom_core::Size::fixture(T::from_f64(r)),
                Vec3::unit_x(),
            );
            let round = EdgeCurveSpec::arc_of_circle(
                geom_brep::StatedCurve::new(circle),
                T::zero(),
                T::from_f64(core::f64::consts::TAU),
            )?;
            body.mef(
                MefSite::Lone { r#loop: kill.ring },
                round,
                FaceSurface::Shared {
                    key: plane,
                    sense: geom_brep::FaceSense::ALONG,
                },
                tol,
            )
            .ok()?;
        } else {
            let rim = [[-r, -r], [r, -r], [0.0, r]].map(|[x, y]| [c[0] + x, c[1] + y]);
            let rim = rim.map(|q| lift(p, s, q));
            let strut = body
                .mev_line(
                    MevSite::Fan {
                        he1: start,
                        he2: start,
                    },
                    rim[0],
                    tol,
                )
                .ok()?;
            let kill = body.kemr(strut.he_plus, strut.he_minus).ok()?;
            let one = body
                .mev_line(MevSite::Lone { r#loop: kill.ring }, rim[1], tol)
                .ok()?;
            let two = body
                .mev_line(
                    MevSite::Fan {
                        he1: one.he_minus,
                        he2: one.he_minus,
                    },
                    rim[2],
                    tol,
                )
                .ok()?;
            body.mef_chord(
                MefSite::Chords {
                    he1: one.he_plus,
                    he2: two.he_minus,
                },
                tol,
            )
            .ok()?;
        }
    }
    Some([seed.face, closed.face])
}

pub(super) type Pose = ([Sheet; 2], Facing);

pub(super) fn both<T: AtRestPolicy>(p: T, (s, facing): &Pose) -> Option<(Body<T>, [FaceKey; 2])> {
    let ((body, keys), _) = k_stats::detached(|| {
        let mut body = Body::<T>::new();
        let keys = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            grow(p, &s[0], &mut body).zip(grow(p, &s[1], &mut body))
        }));
        let keys = keys.unwrap_or_else(|_| {
            eprintln!("a builder's panic");
            None
        });
        (body, keys)
    });
    let (a, b) = keys?;
    let b = match facing {
        Facing::Same => b[0],
        Facing::Opposite => b[1],
    };
    Some((body, [a[0], b]))
}

fn why(bend: &Bend, e: &dyn core::fmt::Debug) {
    if std::env::var("REVIEW_WHY").is_ok() {
        eprintln!(
            "WHY {bend:?}: {}",
            format!("{e:?}").chars().take(260).collect::<String>()
        );
    }
}

fn turned([x, y]: P2, angle: f64) -> P2 {
    let (s, c) = angle.sin_cos();
    [c * x - s * y, s * x + c * y]
}

/// The features of a sheet: its corners, points of its sides and of its hole,
/// each with the direction out of the face there (angle), where it has one.
fn features(s: &Sheet) -> Vec<(P2, f64)> {
    let n = s.pts.len();
    let mut out = Vec::new();
    for k in 0..n {
        let (a, b) = (s.pts[k], s.pts[(k + 1) % n]);
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let (nx, ny) = (dy, -dx);
        let o = match s.bends[k] {
            Bend::Line => 0.0,
            Bend::Arc(t) => 0.5 * t,
            Bend::Spline(u, v) => 0.375 * (u + v),
        };
        let slope = match s.bends[k] {
            // The cubic's tangent at the middle, against its chord.
            Bend::Spline(u, v) => (0.75 * (v - u)).atan(),
            _ => 0.0,
        };
        let mid = [0.5 * (a[0] + b[0]) + nx * o, 0.5 * (a[1] + b[1]) + ny * o];
        out.push((mid, ny.atan2(nx) - slope));
        out.push((a, ny.atan2(nx)));
    }
    if let Some((c, r, disc)) = s.hole {
        // Out of the face is into the hole.
        out.push(if disc {
            ([c[0] + r, c[1]], core::f64::consts::PI)
        } else {
            ([c[0], c[1] - r], 0.5 * core::f64::consts::PI)
        });
    }
    out
}

fn sheet(draw: &mut Draw, tol: Tol) -> Sheet {
    let eps = tol.eps();
    let scale = draw.pick(&[1.0, 1.0, 1.0, 0.3, 3.0, 300.0 * eps, 40.0 * eps]);
    let mut pts: Vec<P2> = draw
        .pick(&[
            &[[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]][..],
            &[[0.0, 0.0], [1.0, 0.0], [0.3, 0.8]][..],
            &[[0.0, 0.0], [1.0, 0.0]][..],
            &[[0.0, 0.0], [2.0, 0.0], [2.2, 0.5], [1.0, 1.1], [-0.1, 0.6]][..],
        ])
        .to_vec();
    let two = pts.len() == 2;
    for p in &mut pts {
        *p = p.map(|x| x * scale);
    }
    let shallow = 30.0 * eps / scale;
    let bends = (0..pts.len())
        .map(|k| {
            if two {
                // One side bulges out, the other is straight or bulges too.
                return if k == 0 {
                    draw.pick(&[Bend::Arc(0.4), Bend::Arc(1.0), Bend::Spline(0.5, 0.3)])
                } else {
                    draw.pick(&[Bend::Line, Bend::Arc(0.3), Bend::Spline(0.2, 0.4)])
                };
            }
            draw.pick(&[
                Bend::Line,
                Bend::Line,
                Bend::Arc(0.2),
                Bend::Arc(-0.12),
                Bend::Arc(0.6),
                Bend::Arc(shallow.min(0.2)),
                Bend::Spline(0.1, 0.1),
                Bend::Spline(0.12, -0.12),
                Bend::Spline(-0.1, 0.05),
            ])
        })
        .collect();
    let hole = (!two && draw.pick(&[true, false, false])).then(|| {
        let c = [0.42 * scale, 0.4 * scale];
        (c, 0.12 * scale, draw.pick(&[true, false]))
    });
    let slit = (!two && hole.is_none() && draw.pick(&[true, false, false, false]))
        .then_some([0.35 * scale, 0.3 * scale]);
    Sheet {
        pts,
        bends,
        hole,
        slit,
        shift: [(0.0, 0.0, 0.0); 2],
    }
}

/// Two sheets, a feature of the one stood on a feature of the other.
pub(super) fn pose(draw: &mut Draw, moving: bool) -> Pose {
    use core::f64::consts::PI;
    let tol = Tol::witness();
    let eps = tol.eps();
    let a = sheet(draw, tol);
    let mut b = if draw.pick(&[true, false, false, false]) {
        a.clone()
    } else {
        sheet(draw, tol)
    };
    let (fa, fb) = (features(&a), features(&b));
    let (pa, na) = fa[draw.pick(&(0..fa.len()).collect::<Vec<_>>())];
    let (pb, nb) = fb[draw.pick(&(0..fb.len()).collect::<Vec<_>>())];
    let lean = draw.pick(&[0.0, 0.0, 0.0, 0.0, 1e-6, -1e-6, 1e-3, 0.3, -0.7]);
    // Side against side, the one inside the other, or any way.
    let turn = na - nb + draw.pick(&[PI, PI, 0.0, 0.5 * PI]) + lean;
    let pivot = turned(pb, turn);
    let place = |q: P2| {
        let [x, y] = turned(q, turn);
        [x - pivot[0] + pa[0], y - pivot[1] + pa[1]]
    };
    b.pts.iter_mut().for_each(|q| *q = place(*q));
    if let Some((c, ..)) = &mut b.hole {
        *c = place(*c);
    }
    if let Some(q) = &mut b.slit {
        *q = place(*q);
    }
    let near = [
        0.0, 0.0, 0.3, 0.9, 0.97, 1.03, 1.1, 2.0, 5.0, 9.0, 9.95, 10.05, 11.0, 20.0, 50.0, 1e4,
    ];
    let depth = draw.pick(&[-1.0, 1.0]) * draw.pick(&near) * eps;
    let along = draw.pick(&[0.0, 0.0, 0.0, 1.03, -5.0, 11.0, -40.0, 1e5]) * eps;
    let k = if moving { draw.pick(&[-1.0, 1.0]) } else { 0.0 };
    let (s, c) = na.sin_cos();
    b.shift = [
        (0.0, depth * c - along * s, k * c),
        (0.0, depth * s + along * c, k * s),
    ];
    (
        [a, b],
        draw.pick(&[Facing::Same, Facing::Same, Facing::Opposite]),
    )
}

fn seed() -> u64 {
    std::env::var("REVIEW_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0x1126_8001)
}

fn count(of: usize) -> usize {
    std::env::var("REVIEW_COUNT")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(of)
}

/// **The two attempts never contradict one another at a point.**
#[test]
fn a_place_found_and_the_pieces_agree_on_faces_of_any_side() {
    let mut draw = Draw(seed());
    let mut said: BTreeMap<_, usize> = BTreeMap::new();
    let mut apart = Vec::new();
    for _ in 0..count(4_000) {
        let pose = pose(&mut draw, false);
        let Some((body, [a, b])) = both(0.0, &pose) else {
            *said.entry((false, false, None)).or_default() += 1;
            continue;
        };
        let geo = snapshot(&body);
        for (x, y) in [(a, b), (b, a)] {
            let place = shared_interior_witness(&body, &geo, x, y, pose.1, band()).is_ok();
            let pieces = arc_interiors_meet(&body, &geo, x, y, pose.1, band()).ok();
            *said.entry((true, place, pieces)).or_default() += 1;
            if place && pieces == Some(false) {
                let spline = |s: &Sheet| s.bends.iter().any(|b| matches!(b, Bend::Spline(..)));
                let kind = (spline(&pose.0[0]) || spline(&pose.0[1]), a == x);
                apart.push(format!("{kind:?} {pose:?}"));
            }
        }
    }
    eprintln!("built, place, pieces: {said:?}");
    for one in apart.iter().take(6) {
        eprintln!("APART {one}");
    }
    assert!(apart.is_empty(), "{} contradictions", apart.len());
}

fn half(draw: &mut Draw) -> f64 {
    draw.pick(&[0.02, 0.05, 0.09]) * Tol::witness().eps()
}

/// `pose`'s boxes against their members under `site`'s reading.
macro_rules! against_members {
    ($site:expr, $of:expr, $poses:expr, $read:ident) => {{
        let mut draw = Draw(seed());
        let mut tally = Tally::default();
        let mut yes = [0usize; 3];
        for _ in 0..count($of) {
            let pose = $poses(&mut draw);
            let half = half(&mut draw);
            trial(
                &mut tally,
                (half, Tol::witness()),
                |p: Interval| {
                    let got = $read(p, &pose);
                    yes[got.map_or(0, |yes| 1 + usize::from(yes))] += 1;
                    got
                },
                |p: f64| $read(p, &pose),
                || format!("{pose:?} ±{half:e}"),
            );
        }
        eprintln!("{}: none, no, yes {yes:?} {tally:?}", $site);
        tally
    }};
}

fn faces_read<T: AtRestPolicy>(p: T, pose: &Pose) -> Option<bool> {
    let (body, [a, b]) = both(p, pose)?;
    face_interiors_meet(&body, &snapshot(&body), a, b, pose.1, band()).ok()
}

/// **The faces' question over boxes of faces of any side**, and its pieces'.
#[test]
fn faces_of_any_side_answer_over_a_box_as_every_member() {
    let tally = against_members!("faces", 1_200, |d: &mut Draw| pose(d, true), faces_read);
    assert_eq!((tally.wrong, tally.refused, tally.parted), (0, 0, 0));
}

#[test]
fn pieces_of_any_side_answer_over_a_box_as_every_member() {
    fn read<T: AtRestPolicy>(p: T, pose: &Pose) -> Option<bool> {
        let (body, [a, b]) = both(p, pose)?;
        arc_interiors_meet(&body, &snapshot(&body), a, b, pose.1, band()).ok()
    }
    let tally = against_members!("pieces", 1_200, |d: &mut Draw| pose(d, true), read);
    assert_eq!((tally.wrong, tally.refused, tally.parted), (0, 0, 0));
}

/// Two prisms in one body, the second moved with the parameter.
type Solids = ([Vec<(f64, f64)>; 2], (f64, f64), [Off; 3]);

fn solids(draw: &mut Draw) -> Solids {
    let eps = Tol::witness().eps();
    let shapes: [&[(f64, f64)]; 5] = [
        &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        &[(0.25, 0.25), (0.75, 0.25), (0.75, 0.75), (0.25, 0.75)],
        &[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)],
        &[
            (0.0, 0.0),
            (2.0, 0.0),
            (2.0, 1.0),
            (1.0, 1.0),
            (1.0, 2.0),
            (0.0, 2.0),
        ],
        &[(0.0, 0.0), (0.5, 0.0), (0.5, 1.0), (0.0, 1.0)],
    ];
    let pair = [draw.pick(&shapes).to_vec(), draw.pick(&shapes).to_vec()];
    let at = [0, 1, 2].map(|_| {
        let base = draw.pick(&[-1.0, -0.5, 0.0, 0.0, 0.5, 1.0]);
        let by = draw.pick(&[0.0, 0.0, 0.0, 0.3, 0.97, 1.03, 5.0, 9.95, 10.05, 1e6]);
        (
            base,
            draw.pick(&[-1.0, 1.0]) * by * eps,
            draw.pick(&[0.0, 1.0, -1.0]),
        )
    });
    (pair, draw.pick(&[(0.0, 1.0), (0.0, 0.5), (0.25, 0.75)]), at)
}

fn two_solids<T: AtRestPolicy>(p: T, (shapes, z, at): &Solids) -> Option<Body<T>> {
    use crate::test_support_fixtures::{FaceGeometry, prism_ops};
    let tol = Tol::witness();
    let ((), log) = k_stats::detached(|| ());
    k_stats::splice(log);
    let (body, _) = k_stats::detached(|| {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let mut one = Body::<T>::new();
            let still = |x: f64, y: f64, z: f64| {
                Point3::new(T::from_f64(x), T::from_f64(y), T::from_f64(z))
            };
            prism_ops(
                &mut one,
                &shapes[0],
                (0.0, 1.0),
                still,
                FaceGeometry::Certified,
                tol,
            );
            let mut two = Body::<T>::new();
            let moved = |x: f64, y: f64, z: f64| {
                Point3::new(
                    T::from_f64(x) + off(p, at[0]),
                    T::from_f64(y) + off(p, at[1]),
                    T::from_f64(z) + off(p, at[2]),
                )
            };
            prism_ops(
                &mut two,
                &shapes[1],
                *z,
                moved,
                FaceGeometry::Certified,
                tol,
            );
            crate::instance::graft_disjoint(&mut one, &two).ok()?;
            Some(one)
        }))
        .ok()
        .flatten()
    });
    body
}

macro_rules! findings {
    ($t:ty, $body:expr) => {{
        let bracket = k_stats::Bracket::open();
        let found = census_and_certify(
            $body,
            &Default::default(),
            band(),
            Tol::witness(),
            <$t as AtRestPolicy>::region_lane(),
        );
        let log = bracket.finish();
        let unread = log
            .marks
            .iter()
            .any(|m| matches!(m.item, k_stats::MarkItem::Named(CandidateRead::Unread, _)));
        (found, log.escalations.is_empty() && !unread)
    }};
}

/// **The whole census of two solids**: where it is clean over a box, it is at
/// every member.
#[test]
fn a_census_of_two_solids_clean_over_a_box_is_clean_at_every_member() {
    std::panic::set_hook(Box::new(|_| {}));
    let mut draw = Draw(seed() ^ 0xaa);
    let mut said: BTreeMap<&str, usize> = BTreeMap::new();
    let mut bad = Vec::new();
    for _ in 0..count(250) {
        let pose = solids(&mut draw);
        let half = half(&mut draw);
        let Some(body) = two_solids(Interval::from_bounds(-half, half), &pose) else {
            continue;
        };
        let now = findings!(Interval, &body);
        if !now.0.is_empty() {
            *said.entry("box refused").or_default() += 1;
            continue;
        }
        *said
            .entry(if now.1 {
                "box clean"
            } else {
                "box clean, open"
            })
            .or_default() += 1;
        if now.1 {
            for k in -4..=4 {
                let p = half * f64::from(k) / 4.0;
                let one = findings!(f64, &two_solids(p, &pose).unwrap());
                if !one.0.is_empty() {
                    bad.push(format!(
                        "clean box, member {p:e} {pose:?} ±{half:e}: {:?}",
                        one.0
                    ));
                    break;
                }
            }
        }
    }
    let _ = std::panic::take_hook();
    eprintln!("two solids: {said:?}");
    for one in bad.iter().take(5) {
        eprintln!("BAD {one}");
    }
    assert!(bad.is_empty(), "{} not clean", bad.len());
}

/// **A corner that does not resolve refuses the faces, wherever another
/// probe meets**, as it did before the search was one question. RED at
/// `ace478667e4`, which reads `Ok(true)`: the refusal was an abort and is kept
/// as a limit there.
#[test]
fn a_corner_with_no_point_refuses_two_flat_faces() {
    let square = |at: f64| Sheet {
        pts: vec![
            [at, at],
            [at + 1.0, at],
            [at + 1.0, at + 1.0],
            [at, at + 1.0],
        ],
        bends: vec![Bend::Line; 4],
        hole: None,
        slit: None,
        shift: [(0.0, 0.0, 0.0); 2],
    };
    let pose = ([square(0.0), square(0.5)], Facing::Same);
    let (body, [a, b]) = both(0.0, &pose).unwrap();
    let mut geo = snapshot(&body);
    let read = |geo: &Geo<f64>| {
        let [x, y] = [a, b].map(|f| planar_face(geo, f).unwrap());
        planar_interiors_meet(&body, geo, x, y, Facing::Same, band())
    };
    assert_eq!(read(&geo), Ok(true));
    let first = planar_face(&geo, a)
        .unwrap()
        .boundary
        .first()
        .copied()
        .unwrap();
    geo.vmap.remove(&first);
    assert_eq!(read(&geo), Err(InteriorsUnread::Unbuilt));
}

/// **The search for a place two faces rest at**, over boxes: a box that finds
/// one is every member's; one that finds none may be a member's that does.
#[test]
fn a_place_to_rest_over_a_box_is_every_members() {
    fn read(p: f64, pose: &Pose) -> Option<bool> {
        let (body, [a, b]) = both(p, pose)?;
        let lane = Some(crate::RegionLane::certified());
        rest_place(&body, &snapshot(&body), lane, (a, b), pose.1, band()).ok()
    }
    fn over(p: Interval, pose: &Pose) -> Option<bool> {
        let (body, [a, b]) = both(p, pose)?;
        let lane = Some(crate::RegionLane::certified());
        rest_place(&body, &snapshot(&body), lane, (a, b), pose.1, band()).ok()
    }
    let mut draw = Draw(seed() ^ 0x77);
    let mut said: BTreeMap<_, usize> = BTreeMap::new();
    for _ in 0..count(600) {
        let pose = pose(&mut draw, true);
        let half = half(&mut draw);
        let bracket = k_stats::Bracket::open();
        let got = over(Interval::from_bounds(-half, half), &pose);
        let open = !bracket.finish().escalations.is_empty();
        let Some(got) = got.filter(|_| !open) else {
            continue;
        };
        for k in -4..=4 {
            let one = read(half * f64::from(k) / 4.0, &pose);
            *said.entry((got, one)).or_default() += 1;
            assert!(!got || one == Some(true), "{pose:?} ±{half:e}");
            if !got && one == Some(true) {
                eprintln!("a member rests: {pose:?} ±{half:e}, {k}/4");
            }
        }
    }
    eprintln!("rest, box and member: {said:?}");
}
