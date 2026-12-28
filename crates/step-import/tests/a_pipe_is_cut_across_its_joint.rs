//! **A pipe cuts across its joints**: where a bend runs into a straight,
//! the walls' shared circle is a row of both charts, and a cut across it
//! hands each piece a row of its own (`EdgeCurveSpec::placed`). The
//! volumes are closed forms, natively and after a STEP round trip.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use geom_brep::{CurveSelector, EdgeDescription, Structural};
use geom_core::{Band, Point2, Point3, RigidMotion, Tol, UnitVec3, Vec2, WorkAllowance};
use profile::test_support::bulge_loop;
use profile::{Profile, SketchPlane, ValidatedProfile};
use step_import::{StepImport, import_step};
use sweep::{ExtrudeSide, Extrusion, PathLeg, RevolveAxis, extrude, path_sweep};
use topo::construction::Construct;
use topo::{AtRestBody, Body, BooleanResult, EdgeKey, FaceKey};

use crate::common;

type Frame = RigidMotion<f64>;
type Outline = Vec<(Point2<f64>, f64)>;

fn tol() -> Tol {
    Tol::witness()
}

fn drawn(at: Frame, outline: Outline) -> ValidatedProfile<f64> {
    Profile::new(SketchPlane::from_frame(at), vec![bulge_loop(outline)])
        .validate(tol())
        .expect("the section validates")
}

/// A circle about `x` as two arcs, meeting at azimuth `split` and
/// opposite it.
fn circle(x: f64, radius: f64, split: f64) -> Outline {
    let at = |a: f64| Point2::new(x + radius * a.cos(), radius * a.sin());
    vec![(at(split), 1.0), (at(split + PI), 1.0)]
}

fn shift(x: f64, y: f64, z: f64) -> Frame {
    Frame::world_at(Point3::new(x, y, z)).unwrap()
}

fn prism(at: Frame, outline: Outline, depth: f64) -> AtRestBody<f64> {
    extrude(
        &drawn(at, outline),
        Extrusion::Distance {
            depth,
            side: ExtrudeSide::Along,
            slide: None,
        },
        tol(),
    )
    .expect("the tool extrudes")
    .body
}

fn moved(body: AtRestBody<f64>, by: Frame) -> AtRestBody<f64> {
    body.moved_by(&topo::Isometry::Proper(by), tol())
        .expect("a rigid move")
}

/// `body` written and read again.
fn back(name: &str, body: &AtRestBody<f64>) -> AtRestBody<f64> {
    let text = step_export::step_string(body, &step_export::StepOptions::default(), tol())
        .unwrap_or_else(|e| panic!("{name}: export: {e:?}"));
    match import_step(&text, &common::own_import_options(), tol()) {
        Ok(StepImport::Solid { body, .. }) => body,
        Ok(_) => panic!("{name}: one solid comes back"),
        Err(e) => panic!("{name}: {}", e.render()),
    }
}

/// `body` holds `want` (m³), within its measure's own pad and a
/// millionth of `of`, the quadrature's share.
fn holds(name: &str, body: &AtRestBody<f64>, want: f64, of: f64) {
    let e = body
        .measure(topo::test_support::pinned_resolution::<f64>(tol()))
        .unwrap_or_else(|e| panic!("{name}: measure: {e:?}"))
        .enclosure;
    assert!(
        (e.volume - want).abs() <= e.volume_pad + 1e-6 * of,
        "{name}: volume {} against {want}, pad {}",
        e.volume,
        e.volume_pad
    );
}

/// A pipe of tube radius `r`: a straight as long as `ring`, and a bend of
/// one radian about an axis `ring` from the pipe's centre.
#[derive(Clone, Copy, Debug)]
struct Elbow {
    r: f64,
    ring: f64,
    /// The bend leads and the straight follows.
    bend_first: bool,
    /// Where the section's two arcs meet.
    split: f64,
    /// The whole pipe turned about `x`.
    turned: f64,
}

/// A tool in the joint's frame, in tube radii: the joint is at `z = 0`,
/// the straight below it and the bend above (the other way round where the
/// bend leads), and the bend's axis lies toward `+x`.
#[derive(Clone, Copy, Debug)]
enum Tool {
    Box {
        x: [f64; 2],
        y: [f64; 2],
        z: [f64; 2],
    },
    /// Along `y` through `(x, 0)`.
    Drill { x: f64, radius: f64 },
}

/// Past every pipe here, in tube radii.
const FAR: f64 = 30.0;

/// The cuts over one half of the joint: from a vertex of it to the other,
/// inside it, and along the whole pipe.
const HALVES: [(&str, Tool); 5] = [
    (
        "half y > 0",
        Tool::Box {
            x: [-FAR, FAR],
            y: [0.0, FAR],
            z: [-0.9, 0.75],
        },
    ),
    (
        "half y < 0",
        Tool::Box {
            x: [-FAR, FAR],
            y: [-FAR, 0.0],
            z: [-0.75, 0.9],
        },
    ),
    (
        "over one half",
        Tool::Box {
            x: [-FAR, FAR],
            y: [0.3, FAR],
            z: [-0.9, 0.75],
        },
    ),
    (
        "over the other",
        Tool::Box {
            x: [-FAR, FAR],
            y: [-FAR, -0.35],
            z: [-0.9, 0.75],
        },
    ),
    (
        "along the pipe",
        Tool::Box {
            x: [-FAR, FAR],
            y: [0.7, FAR],
            z: [-FAR, FAR],
        },
    ),
];

/// The cuts over both halves.
const BOTH: [(&str, Tool); 3] = [
    (
        "inside",
        Tool::Box {
            x: [0.55, FAR],
            y: [-FAR, FAR],
            z: [-0.9, 0.75],
        },
    ),
    (
        "outside",
        Tool::Box {
            x: [-FAR, -0.3],
            y: [-FAR, FAR],
            z: [-0.9, 0.75],
        },
    ),
    (
        "drill",
        Tool::Drill {
            x: 0.15,
            radius: 0.6,
        },
    ),
];

impl Elbow {
    fn body(self) -> AtRestBody<f64> {
        let line = PathLeg::Line { length: self.ring };
        let turn = PathLeg::Turn {
            axis: RevolveAxis {
                origin: Point2::new(self.ring, 0.0),
                dir: Vec2::new(0.0, 1.0),
            },
            angle: 1.0,
        };
        let legs = if self.bend_first {
            [turn, line]
        } else {
            [line, turn]
        };
        let section = drawn(Frame::world(), circle(0.0, self.r, self.split));
        let body = path_sweep(&section, &legs, tol())
            .expect("the pipe sweeps")
            .body;
        moved(body, self.pose())
    }

    fn pose(self) -> Frame {
        Frame::rotation(UnitVec3::exact_x(), self.turned).unwrap()
    }

    /// The joint's frame.
    fn joint(self) -> Frame {
        let ring = self.ring;
        let at = if self.bend_first {
            let (s, c) = 1.0_f64.sin_cos();
            shift(ring - ring * c, 0.0, ring * s)
                .compose(Frame::rotation(UnitVec3::exact_y(), 1.0).unwrap())
                .unwrap()
        } else {
            shift(0.0, 0.0, ring)
        };
        self.pose().compose(at).unwrap()
    }

    fn tool(self, tool: Tool) -> AtRestBody<f64> {
        let r = self.r;
        let body = match tool {
            Tool::Box { x, y, z } => {
                let corner = |x: f64, y: f64| (Point2::new(r * x, r * y), 0.0);
                let outline = vec![
                    corner(x[0], y[0]),
                    corner(x[1], y[0]),
                    corner(x[1], y[1]),
                    corner(x[0], y[1]),
                ];
                prism(shift(0.0, 0.0, r * z[0]), outline, r * (z[1] - z[0]))
            }
            Tool::Drill { x, radius } => {
                let along = Frame::rotation(UnitVec3::exact_x(), FRAC_PI_2)
                    .unwrap()
                    .compose(shift(0.0, 0.0, -4.0 * r))
                    .unwrap();
                prism(along, circle(r * x, r * radius, 0.3), 8.0 * r)
            }
        };
        moved(body, self.joint())
    }

    fn volume(self) -> f64 {
        PI * self.r * self.r * 2.0 * self.ring
    }

    /// What of the pipe `tool` holds, by integrals over the section: the
    /// chord across `y` at each distance `ρ` from the bend's axis, times
    /// the length along the pipe that the tool covers there.
    fn held(self, tool: Tool) -> f64 {
        let (r, ring) = (self.r, self.ring);
        // The lengths of the tool on the straight's side and the bend's.
        let sides = |z: [f64; 2]| {
            let (below, above) = (r * -z[0], r * z[1]);
            if self.bend_first {
                (above, below)
            } else {
                (below, above)
            }
        };
        match tool {
            Tool::Box { x, y, z } => {
                let (straight, bent) = sides(z);
                let n = 20_000;
                // The tool's own edges across the section, where the
                // integrand jumps or starts as a root, end the stretches it
                // is summed over, each clustered toward its ends.
                let edge = |x: f64| (-x).clamp(-1.0, 1.0).asin();
                let ends = [-FRAC_PI_2, edge(x[1]), edge(x[0]), FRAC_PI_2];
                ends.windows(2)
                    .flat_map(|w| {
                        let half = 0.5 * (w[1] - w[0]);
                        (0..n).map(move |i| {
                            let (sin, cos) = (PI * (f64::from(i) + 0.5) / f64::from(n)).sin_cos();
                            (w[0] + half * (1.0 - cos), half * sin * PI / f64::from(n))
                        })
                    })
                    .map(|(s, step)| {
                        // `x = -r·sin s` is the station across the section.
                        let (off, reach) = (r * s.sin(), r * s.cos());
                        let across = (reach.min(r * y[1]) - (-reach).max(r * y[0])).max(0.0);
                        let on_straight = if -off > r * x[0] && -off < r * x[1] {
                            straight.min(ring)
                        } else {
                            0.0
                        };
                        // Along the bend `x = ring − ρ·cos φ`, `z = ρ·sin φ`.
                        let rho = ring + off;
                        let at_x = |x: f64| ((ring - x) / rho).clamp(-1.0, 1.0).acos();
                        let to = (bent / rho).min(1.0).asin();
                        let to = if bent >= rho { 1.0 } else { to.min(1.0) };
                        let on_bend = rho * (to.min(at_x(r * x[1])) - at_x(r * x[0])).max(0.0);
                        across * (on_straight + on_bend) * reach * step
                    })
                    .sum()
            }
            Tool::Drill { x, radius } => {
                let (n, m) = (400, 400);
                let (r2, q) = (r * r, r * radius);
                (0..n * m)
                    .map(|k| {
                        let d = q * (f64::from(k / m) + 0.5) / f64::from(n);
                        let (s, c) = (2.0 * PI * (f64::from(k % m) + 0.5) / f64::from(m)).sin_cos();
                        let (x, z) = (r * x + d * c, d * s);
                        let off = if z > 0.0 {
                            ring - (ring - x).hypot(z)
                        } else {
                            x
                        };
                        2.0 * (r2 - off * off).sqrt() * d
                    })
                    .sum::<f64>()
                    * (q / f64::from(n))
                    * (2.0 * PI / f64::from(m))
            }
        }
    }
}

/// Each elbow, native and read back from STEP, cut by and met with each
/// tool, holds what the closed forms give.
fn cuts(elbows: impl IntoIterator<Item = Elbow>, tools: &[(&str, Tool)]) {
    for elbow in elbows {
        let body = elbow.body();
        let whole = elbow.volume();
        let read = back(&format!("{elbow:?}"), &body);
        for &(name, tool) in tools {
            let by = elbow.tool(tool);
            let held = elbow.held(tool);
            for (whose, body) in [("native", &body), ("read back", &read)] {
                for (what, op, want) in [
                    ("cut", topo::subtract as Op, whole - held),
                    ("met", topo::intersect, held),
                ] {
                    let name = format!("{elbow:?}, {whose}, {what} by {name}");
                    match op(body, &by, tol()) {
                        Ok(BooleanResult::Body(made)) => holds(&name, &made.body, want, held),
                        Ok(BooleanResult::Empty) => panic!("{name}: empty"),
                        Err(e) => panic!("{name}: {e}"),
                    }
                }
            }
        }
    }
}

type Op =
    fn(&AtRestBody<f64>, &AtRestBody<f64>, Tol) -> Result<BooleanResult<f64>, topo::BooleanError>;

const SIZES: [(f64, f64); 8] = [
    (0.25, 1.0),
    (0.25, 0.7),
    (0.1, 1.0),
    (0.25, 2.0),
    (0.01, 0.03),
    (0.0123, 0.0371),
    (0.25, 0.5),
    (0.25, 1.3),
];

fn elbow((r, ring): (f64, f64), bend_first: bool, turned: f64) -> Elbow {
    Elbow {
        r,
        ring,
        bend_first,
        split: if turned > 0.0 { 0.4 } else { 0.0 },
        turned,
    }
}

/// **An elbow is cut across both halves of its joint**, and drilled.
#[test]
fn an_elbow_is_cut_across_both_halves_of_its_joint() {
    cuts([elbow(SIZES[4], true, 0.7)], &BOTH);
}

/// **Elbows of every size are cut across either half of their joints**,
/// the bend first or last, at rest and turned, the section's arcs meeting
/// on the cut's plane and off it.
#[test]
fn elbows_of_every_size_are_cut_across_either_half_of_their_joints() {
    cuts(
        SIZES.into_iter().flat_map(|size| {
            [(false, 0.0), (false, 0.7), (true, 0.0), (true, 0.7)]
                .map(|(bend_first, turned)| elbow(size, bend_first, turned))
        }),
        &HALVES,
    );
}

/// The edges of `body` that a shared row describes.
fn shared_rows(body: &Body<f64>) -> Vec<EdgeKey> {
    let row = |edge: EdgeKey| {
        matches!(
            body.stored_curve(edge).unwrap().description(),
            EdgeDescription::Intersection {
                selector: CurveSelector::Structural(Structural::SharedRow(_)),
                ..
            }
        )
    };
    body.edges().map(|(k, _)| k).filter(|&k| row(k)).collect()
}

/// **A joint splits anywhere along it**, and again where a piece of it
/// was split, each piece a row of both walls, **and its pieces join back
/// into it**, though two bends touch along a tangency that has no
/// certificate: two bends opposed and two bends one way, and a straight
/// between, round and with a flat, whose arc runs well past half a turn.
#[test]
fn a_joint_splits_anywhere_along_it() {
    let bend = |c: f64| PathLeg::Turn {
        axis: RevolveAxis {
            origin: Point2::new(c, 0.0),
            dir: Vec2::new(0.0, c.signum()),
        },
        angle: 1.0,
    };
    let line = PathLeg::Line { length: 0.5 };
    for legs in [
        vec![bend(1.0), bend(-1.0)],
        vec![bend(1.0), bend(2.0)],
        vec![bend(-1.0), line, bend(1.0)],
    ] {
        let arc = |from: f64| {
            let at = |a: f64| Point2::new(0.25 * a.cos(), 0.25 * a.sin());
            vec![(at(from), (5.0_f64 / 4.0).tan()), (at(from + 5.0), 0.0)]
        };
        let rounds = [0.0, 0.4, 2.0, 4.0].map(|split| (split, circle(0.0, 0.25, split)));
        let flats = [0.6, 2.2, 3.7].map(|from| (from, arc(from)));
        for (split, outline) in rounds.into_iter().chain(flats) {
            let section = drawn(Frame::world(), outline);
            let body = path_sweep(&section, &legs, tol()).unwrap().body.into_body();
            let whole = body.edges().count();
            for edge in shared_rows(&body) {
                let (t0, t1) = body.stored_curve(edge).unwrap().params();
                for part in [0.02, 0.3, 0.5, 0.71, 0.98] {
                    let name = format!("{legs:?}, arcs from {split}, {edge:?} at {part}");
                    let mut body = body.clone();
                    let made = body
                        .split_edge(edge, t0 + (t1 - t0) * part, tol())
                        .unwrap_or_else(|e| panic!("{name}: {e}"));
                    let (t0, t1) = body.stored_curve(made.new_edge).unwrap().params();
                    body.split_edge(made.new_edge, 0.5 * (t0 + t1), tol())
                        .unwrap_or_else(|e| panic!("{name}, again: {e}"));
                    let cut = topo::validate_geometric(&body, tol()).unwrap_err();
                    let two = |e: &topo::ValidationError| {
                        matches!(e, topo::ValidationError::JoinableVertexAtRest { .. })
                    };
                    assert!(cut.len() == 2 && cut.iter().all(two), "{name}: {cut:?}");
                    let joins = body
                        .join_edges(Band::linear(tol()).unwrap(), tol())
                        .unwrap_or_else(|e| panic!("{name}: joins: {e}"));
                    assert_eq!((joins.len(), body.edges().count()), (2, whole), "{name}");
                    assert_eq!(topo::validate_geometric(&body, tol()), Ok(()), "{name}");
                }
            }
        }
    }
}

/// **A square bar swept straight and round a bend is itself again** when it
/// is cut lengthwise and united with what was cut out: the joints across its
/// flats, smooth rows of a plane and a cylinder, are cut by the first and
/// whole after the second. The end it leaves the bend by crosses the two
/// cylinders in rows as well, which are corners. Each reads as a tangent joint of its loop.
#[test]
fn a_square_bar_cut_and_united_is_the_bar_again() {
    let square = [(-0.2, -0.2), (0.2, -0.2), (0.2, 0.2), (-0.2, 0.2)];
    let outline = square.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
    let turn = PathLeg::Turn {
        axis: RevolveAxis {
            origin: Point2::new(0.9, 0.0),
            dir: Vec2::new(0.0, 1.0),
        },
        angle: 1.2,
    };
    let legs = [PathLeg::Line { length: 0.8 }, turn];
    let bar = path_sweep(&drawn(Frame::world(), outline), &legs, tol())
        .unwrap()
        .body;
    let side = [(-3.0, 0.03), (3.0, 0.03), (3.0, 3.0), (-3.0, 3.0)];
    let side = side.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
    let tool = prism(shift(0.0, 0.0, -3.0), side, 6.0);
    let built = |r: Result<BooleanResult<f64>, topo::BooleanError>| match r.unwrap() {
        BooleanResult::Body(b) => b.body,
        BooleanResult::Empty => panic!("the bar is on both sides of the cut"),
    };
    let cut = built(topo::subtract(&bar, &tool, tol()));
    let met = built(topo::intersect(&bar, &tool, tol()));
    let census = |b: &AtRestBody<f64>| (b.faces().count(), b.edges().count(), b.vertices().count());
    for (order, whole) in [
        ("as swept", bar.clone()),
        ("cut first", built(topo::union(&cut, &met, tol()))),
        ("cut last", built(topo::union(&met, &cut, tol()))),
    ] {
        assert_eq!(census(&whole), census(&bar), "{order}");
        let rows = shared_rows(&whole);
        let joints: Vec<_> = whole
            .faces()
            .flat_map(|(f, _)| {
                topo::face_loop_joints(&whole, f, Band::linear(tol()).unwrap()).unwrap()
            })
            .flat_map(|of_loop| of_loop.joints)
            .filter(|joint| rows.contains(&joint.between))
            .map(|joint| joint.kind)
            .collect();
        let of = |kind| joints.iter().filter(|&&k| k == kind).count();
        let kinds = [topo::LoopJointKind::Tangent, topo::LoopJointKind::Corner].map(of);
        assert_eq!(kinds, [4, 4], "{order}: {joints:?}");
    }
}

/// The section of radius 0.25 about the origin that a wall and a flat cut:
/// its arc from azimuth `from` to the flat `y = top`, the wall under the
/// arc's start and the flat meeting at a corner; mirrored in `x`, the arc
/// lies toward `-x`.
fn flatted(from: f64, top: f64) -> Outline {
    let r = 0.25_f64;
    let to = (top / r).asin();
    let at = |a: f64| Point2::new(-r * a.cos(), r * a.sin());
    vec![
        (at(to), ((to - from) / 4.0).tan()),
        (at(from), 0.0),
        (Point2::new(-r * from.cos(), top), 0.0),
    ]
}

/// **A joint's arc is re-anchored where a flat beside it moves**, though
/// the move carries the arc's middle past the end of a wall's chart, a
/// turn from where the arc's row was placed.
#[test]
fn a_joint_beside_a_moved_flat_is_re_anchored() {
    let legs = [
        PathLeg::Line { length: 1.0 },
        PathLeg::Turn {
            axis: RevolveAxis {
                origin: Point2::new(1.0, 0.0),
                dir: Vec2::new(0.0, 1.0),
            },
            angle: 1.0,
        },
    ];
    for (from, top, down) in [
        (-2.0, 0.03, 0.08),
        (-2.1, 0.03, 0.08),
        (-2.0, -0.03, -0.08),
        (-2.2, -0.03, -0.08),
    ] {
        let name = format!("arc from {from}, flat {top} down {down}");
        let pipe = |top: f64| {
            let section = drawn(Frame::world(), flatted(from, top));
            path_sweep(&section, &legs, tol()).unwrap().body
        };
        let mut body = pipe(top).into_body();
        let flat: Vec<FaceKey> = body
            .faces()
            .map(|(k, _)| k)
            .filter(|&k| {
                matches!(
                    body.face_surface(k).unwrap(),
                    geom::Surface::Plane { frame } if frame.axis().y.abs() > 0.5
                )
            })
            .collect();
        assert_eq!(flat.len(), 1, "{name}: one flat runs along both legs");
        topo::replace_faces_offset(&mut body, &flat, -down, tol(), WorkAllowance::ONE)
            .unwrap_or_else(|e| panic!("{name}: the flat moves: {e}"));
        topo::mint_pcurves(&mut body, tol()).expect("every face's rows are minted again");
        assert_eq!(topo::validate_geometric(&body, tol()), Ok(()), "{name}");
        let volume = |body: &AtRestBody<f64>| {
            body.measure(topo::test_support::pinned_resolution::<f64>(tol()))
                .unwrap()
                .enclosure
                .volume
        };
        let (moved, drawn) = (volume(&common::at_rest(&body)), volume(&pipe(top - down)));
        assert!(
            (moved - drawn).abs() < 1e-9,
            "{name}: {moved} against {drawn}"
        );
    }
}

#[test]
fn zz_revolved_leans() {
    use geom_core::Arc2;
    use profile::{ProfileLoop, RawLoop, Segment};
    let tol = tol();
    let eps = tol.eps();
    for k in [0.0, 1.0, 30.0, 1e2, 3e2, 1e3, 3e3, 1e4, 1e5, 1e6, 1e7, 1e8] {
        let lean = k * eps;
        let (l, r, s, x) = (0.05_f64, 1.0_f64, 0.05_f64, 4.0);
        let joint = Point2::new(x, l);
        let centre = Point2::new(x - r, l);
        let far = Point2::new(centre.x + r * s.cos(), centre.y + r * s.sin());
        let sk = Profile::new(
            SketchPlane::xy(),
            vec![ProfileLoop::new(vec![
                (Point2::new(x + l * lean, 0.0), Segment::Line),
                (
                    joint,
                    Segment::Arc(Arc2 {
                        centre,
                        radius: r,
                        sweep: s,
                    }),
                ),
                (far, Segment::Line),
                (Point2::new(far.x - 0.3, 0.0), Segment::Line),
            ])],
        )
        .validate(tol);
        let sk = match sk {
            Ok(sk) => sk,
            Err(e) => {
                println!(
                    "ZZ {k:e}: sketch {}",
                    format!("{e}").chars().take(120).collect::<String>()
                );
                continue;
            }
        };
        for rev in [sweep::Revolution::Full, sweep::Revolution::Partial(1.0)] {
            let axis = RevolveAxis {
                origin: Point2::new(0.0, 0.0),
                dir: Vec2::new(0.0, 1.0),
            };
            match sweep::revolve(&sk, axis, rev, tol) {
                Ok(_) => println!("ZZ {rev:?} {k:e}: ok"),
                Err(e) => println!(
                    "ZZ {rev:?} {k:e}: {}",
                    format!("{e}").chars().take(260).collect::<String>()
                ),
            }
        }
    }
    panic!("ZZ done");
}
