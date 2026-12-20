//! Reviewer probe (share-nothing, second review): cylinder walls with
//! straight and elliptical rims, on the bounded side and on the
//! complement, their side read from one ruling's direction in space and
//! the face's sense (no chart image, no area), against `window_of`.

use super::{Which, window_of};
use crate::live::BoundaryMember;
use crate::test_support_fixtures::{CylFrame, CylKey, cyl_wall_sheet_tilted, set_sheet_sense};
use geom_core::{Point3, Tol, Vec3};

const TURN: f64 = core::f64::consts::TAU;

type V3 = [f64; 3];
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn arr(v: Vec3<f64>) -> V3 {
    [v.x, v.y, v.z]
}
fn wrap(x: f64) -> f64 {
    let y = x.rem_euclid(TURN);
    y.min(TURN - y)
}

fn bottom(frame: &CylFrame, (u0, u1): (f64, f64), v0: f64, tilt: f64, u: f64) -> f64 {
    let (half, mid) = (0.5 * (u1 - u0), 0.5 * (u0 + u1));
    v0 + tilt * frame.radius * ((u - mid).cos() - half.cos())
}

#[derive(Debug, Clone)]
struct Obs {
    what: String,
    /// The face is the patch's side of its loop, by one ruling's
    /// direction, the chart normal and the sense.
    patch_side: bool,
    rulings: usize,
    agree: bool,
    u: (f64, f64),
    v: (f64, f64),
    /// Face points outside the window, of those sampled (only meaningful
    /// for a face on the patch's side).
    outside: usize,
    worst: f64,
}

macro_rules! observe {
    ($t:ty, $lane:expr, $frame:expr, $us:expr, $vs:expr, $tilt:expr, $complement:expr) => {{
        type T = $t;
        let (frame, us, vs, tilt): (CylFrame, (f64, f64), (f64, f64), f64) =
            ($frame, $us, $vs, $tilt);
        let complement: bool = $complement;
        let tol = Tol::witness();
        let mid = |x: T| {
            let (lo, hi) = geom_core::CertifiedEnclosure::certified_bracket(x)
                .expect("a certified coordinate");
            0.5 * (lo + hi)
        };
        let what = format!(
            "{} r {} o {:?} k {:?} u {us:?} v {vs:?} tilt {tilt} complement {complement}",
            $lane, frame.radius, frame.origin, frame.axis
        );
        let mut body = crate::Body::<T>::new();
        let (face, _) = cyl_wall_sheet_tilted(&mut body, frame, CylKey::OnSeed, us, vs, tilt, tol);
        crate::pcurves::mint_pcurves(&mut body, tol).expect("the sheet's rows mint");
        set_sheet_sense(
            &mut body,
            face,
            geom_brep::FaceSense::of_same_sense(false),
            tol,
        );
        let mut body = if std::env::var("REVIEW2_NOREVERT").is_ok() {
            body
        } else {
            body.revert().expect("the sheet reverts")
        };
        if complement {
            let sense = body.proven_face(face).sense();
            body.set_face_sense(face, !sense)
                .expect("the face's sense flips");
        }
        let Ok(geom::Surface::Cylinder { frame: c, .. }) = body.proven_face(face).surface() else {
            panic!("{what}: a cylinder face");
        };
        let three = |p: Vec3<T>| [mid(p.x), mid(p.y), mid(p.z)];
        let o = c.origin();
        let (o, x, y, k) = (
            [mid(o.x), mid(o.y), mid(o.z)],
            three(c.u_ref()),
            three(c.v_ref()),
            three(c.axis()),
        );
        let same = body.proven_face(face).sense().same_sense();
        if std::env::var("REVIEW2_SHOWSENSE").is_ok() {
            eprintln!("review2 SENSE same_sense {same} complement {complement}");
        }
        // The side, from each ruling of the loop.
        let fk = arr(frame.axis);
        let fx = arr(frame.u_ref);
        let fy = cross(fk, fx);
        let fo = [frame.origin.x, frame.origin.y, frame.origin.z];
        let point = |v: crate::VertexKey| {
            let p = body
                .get_point(body.get_vertex(v).expect("a vertex").point)
                .expect("a point");
            [mid(p.x), mid(p.y), mid(p.z)]
        };
        let mut sides: Vec<bool> = Vec::new();
        for (_, members, _) in body.proven_face(face).boundary_by_loop() {
            for member in members {
                let BoundaryMember::Edge { half, .. } = member else {
                    continue;
                };
                let a = point(half.start);
                let b = point(body.get_half_edge(half.next).expect("the next").start);
                let az = |p: V3| dot(sub(p, fo), fy).atan2(dot(sub(p, fo), fx));
                if wrap(az(a) - az(b)) > 1e-3 * wrap(us.1 - us.0) {
                    continue;
                }
                // The chart normal at `a`, from the face's own chart.
                let ca = dot(sub(a, o), y).atan2(dot(sub(a, o), x));
                let du = [
                    -ca.sin() * x[0] + ca.cos() * y[0],
                    -ca.sin() * x[1] + ca.cos() * y[1],
                    -ca.sin() * x[2] + ca.cos() * y[2],
                ];
                let n_chart = cross(du, k);
                let n = if same {
                    n_chart
                } else {
                    [-n_chart[0], -n_chart[1], -n_chart[2]]
                };
                let left = cross(n, sub(b, a));
                // Into the patch at this ruling, in the fixture's frame.
                let fa = az(a);
                let radial = [
                    fa.cos() * fx[0] + fa.sin() * fy[0],
                    fa.cos() * fx[1] + fa.sin() * fy[1],
                    fa.cos() * fx[2] + fa.sin() * fy[2],
                ];
                let rising = cross(fk, radial);
                let at_low = wrap(fa - us.0) < wrap(fa - us.1);
                let inward = if at_low { 1.0 } else { -1.0 };
                sides.push(dot(left, rising) * inward > 0.0);
            }
        }
        let patch_side = sides.first().copied().unwrap_or_else(|| panic!("{what}: no ruling"));
        let agree = sides.iter().all(|&s| s == patch_side);
        let w = window_of(&body, face, Which::First, None)
            .unwrap_or_else(|e| panic!("{what}: a window: {e:?}"));
        let (mut outside, mut worst) = (0usize, 0.0f64);
        let (nu, nv) = (240, 10);
        for i in 0..=nu {
            let u = us.0 + (us.1 - us.0) * f64::from(i) / f64::from(nu);
            let vb = bottom(&frame, us, vs.0, tilt, u);
            for j in 0..=nv {
                let v = vb + (vs.1 - vb) * f64::from(j) / f64::from(nv);
                let p: Point3<f64> = frame.at(u, v);
                let d = sub([p.x, p.y, p.z], o);
                let az = dot(d, y).atan2(dot(d, x));
                let lifted = az + ((w.u.0 - az) / TURN).ceil() * TURN;
                let h = dot(d, k) / dot(k, k);
                let miss_u = if lifted <= w.u.1 {
                    0.0
                } else {
                    (lifted - w.u.1).min(w.u.0 - (lifted - TURN))
                };
                let miss_v = (w.v.0 - h).max(h - w.v.1).max(0.0);
                let miss = miss_u.max(miss_v);
                if miss > 1e-13 {
                    outside += 1;
                    worst = worst.max(miss);
                }
            }
        }
        Obs {
            what,
            patch_side,
            rulings: sides.len(),
            agree,
            u: w.u,
            v: w.v,
            outside,
            worst,
        }
    }};
}

fn frames() -> Vec<CylFrame> {
    vec![
        CylFrame::canonical(0.7),
        CylFrame {
            origin: Point3::new(0.3, -1.2, 0.5),
            ..CylFrame::tilted(0.7, 0.9)
        },
        CylFrame {
            origin: Point3::new(-2.0, 0.1, 0.0),
            ..CylFrame::tilted(0.05, core::f64::consts::FRAC_PI_2)
        },
        // The axis along y, the seam along z.
        CylFrame {
            origin: Point3::new(1.0, 2.0, -3.0),
            axis: Vec3::unit_y(),
            radius: 2.5,
            u_ref: Vec3::unit_z(),
        },
        // Large and far.
        CylFrame {
            origin: Point3::new(100.0, -40.0, 7.0),
            ..CylFrame::tilted(50.0, 2.3)
        },
        CylFrame::canonical(1e-3),
    ]
}

fn spans() -> Vec<(f64, f64)> {
    vec![
        (0.3, 1.9),
        (5.8, 6.9),
        (-3.0, 3.0),
        (6.0, 6.00001),
        (0.1, 0.1 + TURN - 1e-4),
        (-0.4, 0.5),
        (3.0, 3.0 + 1e-3),
        (2.0, 2.0 + 3.2),
    ]
}

const TILTS: [f64; 7] = [0.0, 0.3, -2.0, 30.0, -30.0, 1e-4, -1e-6];

fn height(frame: &CylFrame, tilt: f64) -> (f64, f64) {
    (-0.3, -0.3 + 2.0 * tilt.abs() * frame.radius + 0.8)
}

fn report(lane: &str, all: &[Obs], complement: bool) -> Vec<String> {
    let mut bad = Vec::new();
    let (mut spanned, mut turned) = (0, 0);
    for o in all {
        if o.u.1 - o.u.0 < TURN {
            spanned += 1;
        } else {
            turned += 1;
        }
        if !o.agree {
            bad.push(format!("RULINGS DISAGREE {}", o.what));
        }
        if o.patch_side == complement {
            bad.push(format!(
                "SIDE: {} reads patch_side {} (rulings {})",
                o.what, o.patch_side, o.rulings
            ));
        }
        if complement {
            if o.u.1 - o.u.0 < TURN {
                bad.push(format!("COMPLEMENT WINDOWED {} u {:?}", o.what, o.u));
            }
        } else if o.outside > 0 {
            bad.push(format!(
                "FACE OUTSIDE {} window {:?} x {:?}: {} points, worst {}",
                o.what, o.u, o.v, o.outside, o.worst
            ));
        }
    }
    for line in &bad {
        eprintln!("review2 BAD {line}");
    }
    eprintln!(
        "review2 {lane} complement {complement}: {} cases, {spanned} windowed under a turn, {turned} whole turn, {} bad",
        all.len(),
        bad.len()
    );
    bad
}

macro_rules! grid {
    ($t:ty, $lane:expr, $complement:expr) => {{
        let mut all = Vec::new();
        for frame in frames() {
            for us in spans() {
                for tilt in TILTS {
                    let vs = height(&frame, tilt);
                    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        observe!($t, $lane, frame, us, vs, tilt, $complement)
                    })) {
                        Ok(o) => all.push(o),
                        Err(e) => {
                            let why = e
                                .downcast_ref::<String>()
                                .cloned()
                                .unwrap_or_else(|| "a panic".into());
                            eprintln!(
                                "review2 REFUSED r {} u {us:?} tilt {tilt}: {}",
                                frame.radius,
                                &why[..why.len().min(160)]
                            );
                        }
                    }
                }
            }
        }
        all
    }};
}

#[test]
fn review2_a_bounded_wall_lies_in_its_window_f64() {
    std::panic::set_hook(Box::new(|_| {}));
    let bad = report("f64", &grid!(f64, "f64", false), false);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn review2_a_bounded_wall_lies_in_its_window_interval() {
    std::panic::set_hook(Box::new(|_| {}));
    let bad = report(
        "Interval",
        &grid!(geom_core::Interval, "Interval", false),
        false,
    );
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn review2_a_complement_wall_takes_the_turn_f64() {
    std::panic::set_hook(Box::new(|_| {}));
    let bad = report("f64", &grid!(f64, "f64", true), true);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn review2_a_complement_wall_takes_the_turn_interval() {
    std::panic::set_hook(Box::new(|_| {}));
    let bad = report(
        "Interval",
        &grid!(geom_core::Interval, "Interval", true),
        true,
    );
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// Thin margins at `f64`: walls a few bands across, far up the axis, so
/// the shoelace's products are large beside the loop's area. Each built
/// on both sides. A complement that is windowed under a turn is a wrong
/// side; a bounded wall that keeps the turn only costs cells.
macro_rules! thin {
    ($t:ty, $lane:expr) => {{
        let mut wrong = Vec::new();
        let (mut built, mut refused, mut bounded_windowed, mut comp_turn) = (0, 0, 0, 0);
        let mut least = f64::MAX;
        let (mut undecided, mut decided) = (f64::MAX, f64::MAX);
        let windowed_of = |o: &Obs| o.u.1 - o.u.0 < TURN;
        let mut seen = std::collections::BTreeSet::new();
        for radius in [0.7f64, 50.0] {
            for far in [0.0f64, 1.0, 10.0, 100.0, 990.0] {
                for du in [1e-5f64, 1e-6, 1e-7, 3e-8, 1e-9, 1e-10] {
                    for h in [1e-3f64, 1e-5, 1e-6, 1e-7, 3e-8, 1e-8, 1e-9] {
                        for tilt in [0.0f64, 1e-3, 0.3, -0.3, 2.0, -2.0] {
                            for u0 in [0.3f64, 3.0, 6.0, 6.2831] {
                                let frame = CylFrame::canonical(radius);
                                let us = (u0, u0 + du);
                                let vs = (far, far + h);
                                // The rim must stay under the top.
                                let rise = tilt.abs() * radius * (1.0 - (0.5 * du).cos());
                                if rise >= 0.25 * h {
                                    continue;
                                }
                                for complement in [false, true] {
                                    let got = std::panic::catch_unwind(
                                        std::panic::AssertUnwindSafe(|| {
                                            observe!($t, $lane, frame, us, vs, tilt, complement)
                                        }),
                                    );
                                    let o = match got {
                                        Ok(o) => o,
                                        Err(e) => {
                                            refused += 1;
                                            if seen.insert((far.to_bits(), radius.to_bits())) {
                                                let why = e
                                                    .downcast_ref::<String>()
                                                    .cloned()
                                                    .unwrap_or_else(|| "a panic".into());
                                                eprintln!(
                                                    "review2 thin REFUSED far {far} r {radius} du {du} h {h}: {}",
                                                    &why[..why.len().min(230)]
                                                );
                                            }
                                            continue;
                                        }
                                    };
                                    built += 1;
                                    if far > 0.0 && !complement {
                                        least = least.min(du * h);
                                        if !windowed_of(&o) {
                                            undecided = undecided.min(du * h);
                                        } else {
                                            decided = decided.min(du * h);
                                        }
                                    }
                                    let windowed = o.u.1 - o.u.0 < TURN;
                                    if o.patch_side == complement || !o.agree {
                                        wrong.push(format!("SIDE READING {}", o.what));
                                    } else if complement && windowed {
                                        wrong.push(format!(
                                            "COMPLEMENT WINDOWED {} u {:?}",
                                            o.what, o.u
                                        ));
                                    } else if !complement && o.outside > 0 {
                                        wrong.push(format!(
                                            "FACE OUTSIDE {} u {:?} v {:?} worst {}",
                                            o.what, o.u, o.v, o.worst
                                        ));
                                    }
                                    if complement && !windowed {
                                        comp_turn += 1;
                                    }
                                    if !complement && windowed {
                                        bounded_windowed += 1;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        eprintln!(
            "review2 thin {}: built {built}, fixture refused {refused}, bounded windowed {bounded_windowed}, complement whole turn {comp_turn}, least chart area built far up the axis {least:e} (least decided {decided:e}, least kept whole {undecided:e}), wrong {}",
            $lane,
            wrong.len()
        );
        wrong
    }};
}

#[test]
fn review2_thin_margins_f64() {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let wrong = thin!(f64, "f64");
    std::panic::set_hook(prev);
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn review2_thin_margins_interval() {
    let prev = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let wrong = thin!(geom_core::Interval, "Interval");
    std::panic::set_hook(prev);
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
}
