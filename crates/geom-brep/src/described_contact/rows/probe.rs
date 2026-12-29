use super::*;
use crate::blend_fit::kinds::any_case;
use crate::contact::parallel_radii_along;
use test_utils::fuzz;

fn read_at(edge: &Edge, senses: [FaceSense; 2], span: (f64, f64), lever: f64) -> WedgeVerdict {
    let reach = ReachBounds::exact(geom_core::test_support::fixture_lever(lever));
    edge_wedge_over(&edge.walk(senses, span), reach, band())
}

/// Distance of `p` from the body's axis and the normal curvature it bends
/// toward a ball on `side` with, from the definition.
fn toward(body: Body, side: NormalSide, p: Point3<f64>) -> f64 {
    match (body, side) {
        (Body::Plane(..), _) => 0.0,
        (Body::Sphere(_, r) | Body::Cylinder(_, _, r), NormalSide::Against) => 1.0 / r,
        (Body::Cone(o, a, half, _), NormalSide::Against) => {
            let q = p - o;
            half.cos() / (q - a * q.dot(a)).norm()
        }
        (Body::Ring(_, _, _, r), NormalSide::Against) => 1.0 / r,
        (Body::Ring(o, a, big, r), NormalSide::Along) => {
            let q = p - o;
            let off = (q - a * q.dot(a)).norm();
            ((big - off) / (off * r)).max(0.0)
        }
        _ => 0.0,
    }
}

/// The signed sine that the chord leaves the support at, at `u`.
fn sine(edge: &Edge, body: Body, u: f64) -> f64 {
    let p = edge.row.eval(u);
    let t = edge.row.deriv(u).normalize();
    let d = edge.across_the_band(u) - p;
    let d = (d - t * d.dot(t)).normalize();
    d.dot(body.foot(p).1)
}

#[test]
fn sweep() {
    let eps = Tol::witness().eps();
    let mut rng = fuzz::start("rev-n-sweep");
    let n = fuzz::scaled(40);
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    let mut slack = Vec::new();
    let mut least_refused = Vec::new();
    for _ in 0..n {
        let wild = rng.unit() < 0.6;
        let case = any_case(&mut rng, wild);
        let Ok((fit, _)) = case.fitted(eps) else {
            *tally.entry("no fit".into()).or_default() += 1;
            continue;
        };
        let spans = fit.knot_values_u().structure().control_count();
        let surface = Surface::Approx(Arc::new(ApproxSurface::new(SurfaceSpec {
            description: SurfaceDescription::Blend(Arc::new(case.described().0)),
            window: ApproxWindow::of(&fit),
            fit,
        })));
        for foot in FEET {
            let k = foot.index();
            let (body, side) = (case.bodies[k], case.sides[k]);
            let edge = Edge::of(surface.clone(), body.surface(), foot);
            let a = rng.range(0.0, 0.8);
            for span in [(0.0, 1.0), (a, rng.range(a + 0.05, 1.0)), (a, a + 0.05)] {
                if let Err(e) = edge.certify(&edge.row, span) {
                    println!("CERT {case:?} {foot:?} {span:?}: {e}");
                    *tally
                        .entry(format!("{:?} cert refused", case.form))
                        .or_default() += 1;
                    continue;
                }
                let at = |j: u32| span.0 + (span.1 - span.0) * f64::from(j) / 2000.0;
                let outward = edge.normal(span.0).dot(body.foot(edge.row.eval(span.0)).1) > 0.0;
                let sense = FaceSense::of_same_sense(outward);
                let read = read_at(&edge, [sense, FaceSense::ALONG], span, case.length);
                match case.form {
                    BlendForm::Ball => {
                        let worst = (0..=2000)
                            .map(|j| toward(body, side, edge.row.eval(at(j))))
                            .fold(0.0, f64::max);
                        let parts = 1.0 / case.length - worst;
                        let word = match read {
                            WedgeVerdict::Seam {
                                bend: Bend::Determinate,
                                ..
                            } => {
                                assert!(parts > 0.0, "UNSOUND {case:?} {foot:?} {span:?} {parts}");
                                "ball determinate"
                            }
                            WedgeVerdict::Seam { .. } => {
                                println!(
                                    "UNDER {foot:?} {span:?} 1/r {} bend {worst} {:?}",
                                    1.0 / case.length,
                                    case
                                );
                                "ball underdetermined"
                            }
                            other => {
                                println!("BALL {case:?} {foot:?} {span:?} {other:?}");
                                "ball other"
                            }
                        };
                        *tally.entry(word.into()).or_default() += 1;
                        let p = edge.row.eval(span.0);
                        let told =
                            Toward::along(&edge.arena[edge.across], side, (&edge.row, span), p);
                        let told = told.expect("a bound").bend;
                        if told < worst * (1.0 - 1e-9) {
                            println!("BOUND {} {k} {span:?} {case:?}", told / worst - 1.0);
                        }
                        if worst > 0.0 && span == (0.0, 1.0) {
                            slack.push((told / worst, spans));
                        }
                        // Opposed.
                        let sense = FaceSense::of_same_sense(!outward);
                        let word =
                            match read_at(&edge, [sense, FaceSense::ALONG], span, case.length) {
                                WedgeVerdict::End { end, .. } => {
                                    assert!(parts > 0.0);
                                    // The sliver is on the ball's side: void where the material is
                                    // not there.
                                    let slit = side == NormalSide::Along;
                                    assert_eq!(end == crate::WedgeEnd::Slit, slit, "{case:?}");
                                    "end"
                                }
                                WedgeVerdict::InBand(_) => "end undecided",
                                _ => "end other",
                            };
                        *tally.entry(word.into()).or_default() += 1;
                    }
                    BlendForm::Chamfer => {
                        let (mut lo, mut hi) = (f64::MAX, f64::MIN);
                        for j in 0..=2000 {
                            let s = sine(&edge, body, at(j));
                            lo = lo.min(s);
                            hi = hi.max(s);
                        }
                        let one = lo > 0.0 || hi < 0.0;
                        let least = if one { lo.abs().min(hi.abs()) } else { 0.0 };
                        let word = match read {
                            WedgeVerdict::Crease { convexity, .. } => {
                                assert!(one, "UNSOUND {case:?} {foot:?} {span:?} [{lo}, {hi}]");
                                // the turn, by the material of the band
                                assert_eq!(
                                    convexity,
                                    turn(lo > 0.0),
                                    "TURN {case:?} {foot:?} {span:?} [{lo},{hi}]"
                                );
                                if wild {
                                    "chamfer crease, wild"
                                } else {
                                    "chamfer crease, ordinary"
                                }
                            }
                            other => {
                                println!(
                                    "CHAMFER wild {wild} {foot:?} {span:?} sine [{lo}, {hi}] {other:?}\n    {case:?}"
                                );
                                if one {
                                    least_refused.push(least);
                                    if wild {
                                        "chamfer one way, undecided, wild"
                                    } else {
                                        "chamfer one way, undecided, ordinary"
                                    }
                                } else {
                                    "chamfer both ways, undecided"
                                }
                            }
                        };
                        *tally.entry(word.into()).or_default() += 1;
                    }
                }
            }
        }
    }
    slack.sort_by(|a, b| b.0.total_cmp(&a.0));
    least_refused.sort_by(|a: &f64, b| b.total_cmp(a));
    println!("{tally:#?}");
    println!("bend told over worst: {:?}", &slack[..slack.len().min(12)]);
    println!(
        "least sine where refused: {:?}",
        &least_refused[..least_refused.len().min(12)]
    );
}

/// The turning chamfer: what each piece reads.
#[test]
fn turning() {
    let ring = Body::Ring(
        Point3::new(0.953, -0.353, -0.072),
        Vec3::new(0.587, 0.222, 0.779).normalize(),
        0.133,
        0.1,
    );
    let case = Case {
        form: BlendForm::Chamfer,
        bodies: [ring, Body::Cylinder(Point3::origin(), Vec3::unit_z(), 1.0)],
        sides: [NormalSide::Against; 2],
        length: 0.0124,
        near: Point3::new(0.8495, -0.52, 0.054),
    };
    let edge = Edge::of(fitted(&case, 1e-9), ring.surface(), BlendFoot::First);
    let zeros: Vec<f64> = (0..8192)
        .map(|k| f64::from(k) / 8192.0)
        .filter(|&u| sine(&edge, ring, u) * sine(&edge, ring, u + 1.0 / 8192.0) <= 0.0)
        .collect();
    println!("turns at {zeros:?}");
    let z = zeros[0];
    let w = zeros[1] - zeros[0];
    for span in [
        (0.0, 1.0),
        (z - 0.5 * w, z + 0.5 * w),
        (z - 0.4 * w, z + 0.01 * w),
        (z - 0.1 * w, z + 0.003 * w),
        (z - 0.001 * w, z + 0.5 * w),
        (z, z + 0.5 * w),
        (z + 1e-4 * w, z + 0.5 * w),
        (z - 0.01 * w, zeros[1] + 0.01 * w),
    ] {
        let walk = edge.walk([FaceSense::ALONG; 2], span);
        let read = edge_wedge_over(&walk, reach(), band());
        println!(
            "{span:?}: {read:?}\n   undecided {} runs_on {} differ {}",
            read.is_undecided(),
            walk.runs_on(reach(), band()),
            walk.stations_differ(reach(), band())
        );
        println!("   certify {:?}", edge.certify(&edge.row, span));
    }
}

/// The distance from the axis is bounded for each carrier, any span.
#[test]
fn radii() {
    let mut rng = fuzz::start("rev-n-radii");
    let mut worst = f64::MAX;
    for _ in 0..fuzz::scaled(4000) {
        let mut v = |s: f64| Vec3::new(rng.range(-s, s), rng.range(-s, s), rng.range(-s, s));
        let (o, a, c, n, x) = (
            v(1.0),
            v(1.0).normalize(),
            v(2.0),
            v(1.0).normalize(),
            v(1.0),
        );
        let x = (x - n * x.dot(n)).normalize();
        let ps: Vec<_> = (0..9).map(|_| Point3::origin() + v(2.0)).collect();
        let origin = Point3::origin() + o;
        let at = Point3::origin() + c;
        let frame = Frame::new(at, n, x);
        let r = rng.range(0.1, 2.0);
        let carriers = [
            Curve3::line(at, geom_core::UnitVec3::along(n)),
            Curve3::Circle(geom::Circle::new(frame, geom_core::Size::fixture(r))),
            Curve3::Nurbs(Arc::new(
                geom::NurbsCurve3::new(
                    KnotVector::clamped(
                        vec![0., 0., 0., 0., 0.2, 0.3, 0.3, 0.5, 0.8, 1., 1., 1., 1.],
                        3,
                    )
                    .unwrap(),
                    ps,
                    (0..9).map(|_| rng.range(0.3, 3.0)).collect(),
                )
                .unwrap(),
            )),
        ];
        for (k, carrier) in carriers.iter().enumerate() {
            let scale = [3.0, 6.0, 1.0][k];
            let (t0, t1) = (rng.unit() * scale, rng.unit() * scale);
            let Some((lo, hi)) = parallel_radii_along((origin, a), carrier, (t0, t1)) else {
                panic!("none for {k}")
            };
            for j in 0..=400 {
                let p = carrier.eval(t0 + (t1 - t0) * f64::from(j) / 400.0);
                let q = p - origin;
                let d = (q - a * q.dot(a)).norm();
                assert!(
                    lo <= d * (1.0 + 1e-9) + 1e-12 && d <= hi * (1.0 + 1e-9),
                    "{k} {lo} {d} {hi}"
                );
                worst = worst.min(d - lo);
            }
        }
    }
    println!("closest {worst}");
}

/// A seam whose carrier's hull reaches the axis: a half turn round a cone.
#[test]
fn a_hull_that_reaches_the_axis() {
    let edge = in_a_cone(2.0, 1.2, 2.0);
    let cone = edge.arena[edge.across].clone();
    let s = DescribedContact::read(
        edge.band_row(),
        [(edge.band, &edge.arena[edge.band]), (edge.across, &cone)],
    )
    .unwrap();
    // Any curve whose one span goes round: only the bound is asked.
    let Surface::Cone(c) = &cone else { panic!() };
    let (o, a) = (c.held_point(), c.axis());
    let x = crate::described_contact::rows::probe::square(a);
    let y = a.cross(x);
    for turn in [90.0_f64, 150.0, 200.0, 260.0] {
        let turn = turn.to_radians();
        // One quintic Hermite-like span: control points by a cubic's rule.
        let h = 4.0 / 3.0 * (turn / 4.0).tan();
        let p = |t: f64, off: f64| {
            o + (x * (t.cos() - off * t.sin()) + y * (t.sin() + off * t.cos())) * 2.0
        };
        let row = geom::NurbsCurve3::new(
            KnotVector::bezier(3, (0.0, 1.0)).unwrap(),
            vec![p(0.0, 0.0), p(0.0, h), p(turn, -h), p(turn, 0.0)],
            vec![1.0; 4],
        )
        .unwrap();
        let carrier = Curve3::Nurbs(Arc::new(row));
        let near = (0..=100)
            .map(|k| {
                let q = carrier.eval(f64::from(k) / 100.0) - o;
                (q - a * q.dot(a)).norm()
            })
            .fold(f64::MAX, f64::min);
        let told = Toward::along(
            &cone,
            NormalSide::Against,
            (&carrier, (0.0, 1.0)),
            carrier.eval(0.0),
        )
        .unwrap();
        // The seam itself, on this bound.
        let face = |k: SurfaceKey| SideFace {
            surface: &edge.arena[k],
            sense: FaceSense::ALONG,
        };
        let walk = WedgeWalk::along_edge(face(edge.across), face(edge.across), &carrier, 0.0, 1.0);
        let stations = [0.1, 0.5].map(|t| {
            (
                0u32,
                crate::dihedral::Station::on(&edge.row, t),
                [crate::dihedral::FaceJet::Implicit(&cone); 2],
            )
        });
        let parts = s.parts(&cone, &walk, &stations, reach(), band());
        let touch = s.touch(&walk, &stations, reach(), band());
        println!(
            "{} deg: near {near}, bend {}, within {:?}\n  parts {parts:?}\n  touch {touch:?}",
            turn.to_degrees(),
            told.bend,
            told.within
        );
    }
}

fn square(v: Vec3<f64>) -> Vec3<f64> {
    let e = if v.x.abs() < 0.6 {
        Vec3::unit_x()
    } else {
        Vec3::unit_y()
    };
    v.cross(e).normalize()
}

/// The ring's lever: a contact with no room, and an edge ε farther out.
#[test]
fn rings_lever() {
    let eps = Tol::witness().eps();
    for (major, minor) in [(1.0, 0.95), (1.0, 0.7), (6.0, 1.0), (1.0, 0.99)] {
        let body = Body::Ring(Point3::origin(), Vec3::unit_z(), major, minor);
        let ring = body.surface();
        let hole: f64 = major - minor;
        let circle = |r: f64| {
            Curve3::Circle(geom::Circle::new(
                Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                geom_core::Size::fixture(r),
            ))
        };
        // The contact off the axis by 1.2 of the hole; the ball that just fills the bend there.
        let off = 1.2 * hole;
        let ball = 1.0 / ((major - off) / (off * minor));
        let c = circle(off + eps);
        let t = Toward::along(&ring, NormalSide::Along, (&c, (0.0, 1.0)), c.eval(0.0)).unwrap();
        let bend = 1.0 / ball - t.bend;
        let read = |l: f64| bend * l * l / 2.0 / eps;
        let within = t.within.unwrap().length();
        println!(
            "R {major} r {minor}: capped {} eps, at the tube's radius {} eps",
            read(within.min(minor)),
            read(minor)
        );
    }
}

/// An edge a little wrong: moved by a few tolerances square to and along
/// itself, run back, slid along itself.
#[test]
fn wrongs() {
    let eps = Tol::witness().eps();
    for (name, case) in parts() {
        if !(name.contains("cone") || name.contains("handle, above")) {
            continue;
        }
        let surface = fitted(&case, eps);
        for foot in FEET {
            let edge = Edge::of(surface.clone(), case.bodies[foot.index()].surface(), foot);
            let Curve3::Nurbs(row) = &edge.row else {
                panic!()
            };
            let n = case.bodies[foot.index()].foot(edge.row.eval(0.0)).1;
            let t = edge.row.deriv(0.0).normalize();
            let mut said = String::new();
            for (way, d) in [("n", n), ("t", t), ("b", n.cross(t))] {
                for by in [0.5, 1.5, 3.0, 5.0, 8.0, 10.5, 12.0, -3.0, -12.0] {
                    let moved = row.map_points(|p| p + d * (by * eps));
                    let read = edge.certify(&Curve3::Nurbs(Arc::new(moved)), (0.0, 1.0));
                    said += &format!(" {way}{by}:{}", if read.is_ok() { "ok" } else { "no" });
                }
            }
            let slid = |by: f64| {
                let knots = row
                    .knot_values()
                    .values()
                    .iter()
                    .map(|k| k + by)
                    .collect::<Vec<_>>();
                Curve3::Nurbs(Arc::new(
                    geom::NurbsCurve3::new(
                        KnotVector::clamped(knots, row.knot_values().degree()).unwrap(),
                        row.control().to_vec(),
                        row.held_weights().to_vec(),
                    )
                    .unwrap(),
                ))
            };
            for by in [1e-3, 1e-2] {
                let read = edge.certify(&slid(by), (0.1, 0.6));
                said += &format!(" slid{by}:{}", if read.is_ok() { "ok" } else { "no" });
            }
            println!("{name} {:?} {foot:?}:{said}", case.form);
        }
    }
}

/// Chamfers of a hole across a shaft, and of a tilted hole in a slab and in a
/// ball: walls whose edge has been read from the description before.
#[test]
fn old_kinds() {
    let (o, x, z) = (Point3::origin(), Vec3::unit_x(), Vec3::unit_z());
    let eps = Tol::witness().eps();
    let mut cases = Vec::new();
    for hole in [0.1, 0.3, 0.5, 0.7, 0.85, 0.95] {
        for set in [0.02, 0.05, 0.1, 0.2] {
            for (what, wall, near) in [
                (
                    "shaft",
                    Body::Cylinder(o, z, 1.0),
                    Point3::new(1.0, 0.0, hole),
                ),
                ("ball", Body::Sphere(o, 1.0), Point3::new(1.0, 0.0, hole)),
            ] {
                cases.push((
                    format!("{what} hole {hole} setback {set}"),
                    Case {
                        form: BlendForm::Chamfer,
                        bodies: [
                            wall,
                            Body::Cylinder(o + Vec3::unit_y() * (0.02 * hole), x, hole),
                        ],
                        sides: [NormalSide::Against, NormalSide::Along],
                        length: set * hole,
                        near,
                    },
                ));
            }
        }
    }
    for tilt in [20.0_f64, 45.0, 60.0, 70.0] {
        for set in [0.05, 0.2] {
            let t = tilt.to_radians();
            cases.push((
                format!("slab tilt {tilt} setback {set}"),
                Case {
                    form: BlendForm::Chamfer,
                    bodies: [
                        Body::Plane(o, z),
                        Body::Cylinder(o, Vec3::new(t.sin(), 0.0, t.cos()), 1.0),
                    ],
                    sides: [NormalSide::Against, NormalSide::Along],
                    length: set,
                    near: Point3::new(0.0, 1.0, 0.0),
                },
            ));
        }
    }
    for (name, case) in cases {
        let Ok((fit, _)) = case.fitted(eps) else {
            println!("{name}: no fit");
            continue;
        };
        let n = fit.knot_values_u().structure().control_count();
        let surface = Surface::Approx(Arc::new(ApproxSurface::new(SurfaceSpec {
            description: SurfaceDescription::Blend(Arc::new(case.described().0)),
            window: ApproxWindow::of(&fit),
            fit,
        })));
        for foot in FEET {
            let body = case.bodies[foot.index()];
            let edge = Edge::of(surface.clone(), body.surface(), foot);
            let mut said = String::new();
            for span in [(0.0, 1.0), (0.0, 0.5), (0.25, 0.5)] {
                if edge.certify(&edge.row, span).is_err() {
                    said += " cert-refused";
                    continue;
                }
                let sines: Vec<f64> = (0..=2000)
                    .map(|j| {
                        sine(
                            &edge,
                            body,
                            span.0 + (span.1 - span.0) * f64::from(j) / 2000.0,
                        )
                    })
                    .collect();
                let one = sines.iter().all(|s| *s > 0.0) || sines.iter().all(|s| *s < 0.0);
                let least = sines.iter().map(|s| s.abs()).fold(f64::MAX, f64::min);
                let outward = edge.normal(span.0).dot(body.foot(edge.row.eval(span.0)).1) > 0.0;
                let sense = FaceSense::of_same_sense(outward);
                let read = [case.length, 1.0].map(|lever| {
                    match read_at(&edge, [sense, FaceSense::ALONG], span, lever) {
                        WedgeVerdict::Crease { .. } => "crease".to_owned(),
                        WedgeVerdict::InBand(e) => format!("{:?} {:?}", e.rung(), e.ran_out()),
                        o => format!("{o:?}"),
                    }
                });
                said += &format!(
                    " | {span:?} one way {one}, least sine {least:.3}: {} / {}",
                    read[0], read[1]
                );
            }
            println!("{name} {foot:?} ({n} sections){said}");
        }
    }
}

/// What the ring's lever is for: a contact with no room at `off`, and an
/// edge within a tolerance of it whose distance from the axis is exact.
#[test]
fn rings_cap() {
    let eps = Tol::witness().eps();
    for (major, minor) in [(1.0_f64, 0.95), (1.0, 0.7), (1.0, 0.5), (6.0, 1.0)] {
        let ring = Body::Ring(Point3::origin(), Vec3::unit_z(), major, minor).surface();
        let off = 1.2 * (major - minor);
        let ball = off * minor / (major - off);
        let line = Curve3::line(
            Point3::new(off + eps, 0.0, 0.0),
            geom_core::UnitVec3::exact_y(),
        );
        let t = Toward::along(
            &ring,
            NormalSide::Along,
            (&line, (0.0, 0.1)),
            line.eval(0.0),
        )
        .unwrap();
        // The faces' own arms, as `parts` folds them: the tube's radius.
        let arm = ReachBounds::exact(geom_core::test_support::fixture_lever(1.0))
            .folded(crate::curvature_lever_arm(&ring, line.eval(0.0)));
        let say = |arm| {
            let read = crate::dihedral::tube_separation(1.0 / ball - t.bend, 0.0, arm, band());
            read.map(|d| d.sign).map_err(|e| e.margin)
        };
        println!(
            "R {major} r {minor}, ball {ball}: capped {:?}, not capped {:?}",
            say(arm.folded(t.within.unwrap())),
            say(arm)
        );
    }
}

/// Whose number is out where the bound reads past the oracle's.
#[test]
fn bound() {
    let case = Case {
        form: BlendForm::Ball,
        bodies: [
            Body::Cone(Point3::origin(), Vec3::unit_z(), 0.44657337283948817, 0.0),
            Body::Ring(
                Point3::new(2.712991645331323, 1.408212559428051, 1.645284844816984),
                Vec3::new(0.19227597297276725, -0.9636492813729987, -0.185499360448169),
                3.6066588198016576,
                0.4783599126476251,
            ),
        ],
        sides: [NormalSide::Against, NormalSide::Along],
        length: 0.03706861927433103,
        near: Point3::new(-1.243086989661447, 0.5222489622809321, 2.147169674977676),
    };
    let edge = Edge::of(
        fitted(&case, Tol::witness().eps()),
        case.bodies[0].surface(),
        BlendFoot::First,
    );
    let Surface::Cone(cone) = &edge.arena[edge.across] else {
        panic!()
    };
    println!(
        "cos {:e} against {:e}; axis {:?} at {:?}",
        cone.slope().cos(),
        0.44657337283948817_f64.cos(),
        cone.axis(),
        cone.held_point()
    );
    let (lo, hi) =
        parallel_radii_along((cone.held_point(), cone.axis()), &edge.row, (0.0, 1.0)).unwrap();
    let near = |u: f64| {
        let p = edge.row.eval(u);
        (p.x.hypot(p.y), u)
    };
    let least = (0..=400_000)
        .map(|j| near(f64::from(j) / 400_000.0))
        .reduce(|a, b| if a.0 < b.0 { a } else { b })
        .unwrap();
    println!("bound {lo:.17} {hi:.17}, least {least:?}");
    let Curve3::Nurbs(row) = &edge.row else {
        panic!()
    };
    println!(
        "ROW {:?} {:?} {:?}",
        row.knot_values().degree(),
        row.knot_values().values(),
        row.control()
    );
}
