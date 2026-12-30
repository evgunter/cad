//! **A local instrument, not for merge**: bodies whose shell crosses itself,
//! each beside a sound twin. `CAVITY_GATE` and `CAVITY_LOG` say what the
//! shell asks and where the answer goes (`topo::cavity_measure`).
#![allow(
    clippy::all,
    clippy::pedantic,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic
)]

use geom_core::{Affine3, Point2, Point3, RigidMotion, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{
    ball_poled_z, brick, cylinder_of_arcs_at, finished, prism, revolved_about_y_at,
};
use topo::{AtRestBody, Body, FaceKey};

const MM: f64 = 1e-3;

fn tol() -> Tol {
    Tol::witness()
}

fn done(b: Body<f64>) -> AtRestBody<f64> {
    finished("the part", b, tol())
}

fn cut(a: &AtRestBody<f64>, b: Body<f64>) -> AtRestBody<f64> {
    let out = topo::subtract(a, &done(b), tol()).unwrap();
    done(Body::clone(&out.body().expect("a body").body))
}

fn moved(b: &Body<f64>, by: Vec3<f64>) -> Body<f64> {
    topo::transform_rigid(b, &RigidMotion::translation(by).unwrap()).unwrap()
}

fn turned(b: &Body<f64>, axis: Vec3<f64>, by: f64) -> Body<f64> {
    let m = Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 0.0), axis, by);
    topo::transform_rigid(b, &geom_core::test_support::rigid(&m, tol())).unwrap()
}

/// Shells `body` and says what came; `truth` is what a right kernel does.
fn ask(what: &str, truth: &str, body: &AtRestBody<f64>, t: f64, open: &[FaceKey]) {
    let from = std::time::Instant::now();
    let got = crate::common::shell_flat(body, t, open, tol(), geom_core::WorkAllowance::ONE);
    let s = from.elapsed().as_secs_f64();
    let said = match &got {
        Ok(out) => {
            let v = topo::mass_properties(
                &out.body,
                tol(),
                topo::test_support::pinned_resolution(tol()),
            );
            format!("SHELLS, volume {:?}", v.map(|v| v.enclosure.volume).ok())
        }
        Err(e) => format!(
            "{} ## {}",
            format!("{e:?}").chars().take(240).collect::<String>(),
            e.render(geom_brep::recourse::Reading::Build)
        ),
    };
    println!("WRONG {what} | t {t} | truth {truth} | {s:.2} s | {said}");
}

fn meridian(at: &[(f64, f64)], scale: f64) -> AtRestBody<f64> {
    let at = at
        .iter()
        .map(|&(x, y)| (Point2::new(x * scale, y * scale), 0.0));
    done(revolved_about_y_at(at.collect(), Revolution::Full, tol()))
}

/// The planar face square to `axis` at `at`.
fn mouth(body: &Body<f64>, axis: usize, at: f64) -> FaceKey {
    body.faces()
        .map(|(f, _)| f)
        .find(|&f| {
            let Ok(geom::Surface::Plane { frame, .. }) = body.face_surface(f) else {
                return false;
            };
            let (o, n) = (frame.origin(), frame.axis());
            ([o.x, o.y, o.z][axis] - at).abs() < 1e-7 && [n.x, n.y, n.z][axis].abs() > 0.9999
        })
        .expect("a mouth")
}

#[test]
fn ring_opened() {
    let body = meridian(&[(10.0, 0.0), (30.0, 0.0), (23.0, 6.0), (17.0, 6.0)], MM);
    let open = [mouth(&body, 1, 6.0 * MM)];
    for (t, truth) in [
        (1.0, "sound"),
        (1.9, "sound"),
        (1.96, "crosses"),
        (2.5, "crosses"),
    ] {
        ask("ring opened at its top", truth, &body, t * MM, &open);
    }
}

#[test]
fn ball_void_under_a_mouth() {
    let block = done(brick(
        (-15.0 * MM, 15.0 * MM),
        (-15.0 * MM, 15.0 * MM),
        (0.0, 25.0 * MM),
        tol(),
    ));
    let body = cut(
        &block,
        ball_poled_z(5.0 * MM, Vec3::new(0.0, 0.0, 17.0 * MM), tol()),
    );
    let open = [mouth(&body, 2, 25.0 * MM)];
    for (t, truth) in [
        (1.0, "sound"),
        (2.5, "sound"),
        (3.1, "crosses"),
        (4.0, "crosses"),
    ] {
        ask("ball void under an opened top", truth, &body, t * MM, &open);
    }
}

#[test]
fn cone_under_a_mouth() {
    let body = meridian(&[(0.0, 8.0), (30.0, 0.0), (30.0, 11.0), (0.0, 11.0)], MM);
    let open = [mouth(&body, 1, 11.0 * MM)];
    for (t, truth) in [
        (1.0, "sound"),
        (2.8, "sound"),
        (2.95, "crosses"),
        (4.0, "crosses"),
    ] {
        ask("cone under an opened top", truth, &body, t * MM, &open);
    }
}

/// The turned outline of the row, its arcs as bulges.
#[test]
fn turned_outline_sealed() {
    let arc = |turn: f64| (turn / 4.0).tan();
    let at = vec![
        (Point2::new(0.0, 0.0), 0.0),
        (
            Point2::new(0.7622670637585798, 0.0),
            arc(-1.219687424613743),
        ),
        (
            Point2::new(1.4229693504648984, 0.669022734849853),
            arc(-1.2505823512838248),
        ),
        (
            Point2::new(2.3036672674723584, 1.2186630116721813),
            arc(0.4553714042984096),
        ),
        (
            Point2::new(2.367880582587864, 1.6057561900143773),
            arc(-0.5903626073294127),
        ),
        (Point2::new(0.0, 0.8857682972985685), 0.0),
    ];
    let body = done(revolved_about_y_at(at, Revolution::Full, tol()));
    for (t, truth) in [(0.02, "sound?"), (0.12, "crosses")] {
        ask("turned outline of arcs", truth, &body, t, &[]);
    }
}

fn rod() -> AtRestBody<f64> {
    done(cylinder_of_arcs_at(
        2,
        1.0,
        Point2::new(0.0, 0.0),
        -1.0,
        2.0,
        tol(),
    ))
}

fn coin(r: f64, high: f64, tilt: f64, off: f64) -> AtRestBody<f64> {
    let coin = cylinder_of_arcs_at(2, r, Point2::new(0.0, 0.0), -high / 2.0, high, tol());
    let coin = moved(
        &turned(&coin, Vec3::unit_y(), tilt),
        Vec3::new(off, 0.0, 0.0),
    );
    cut(&rod(), coin)
}

#[test]
fn coin_in_a_rod() {
    ask(
        "coin r 0.6 h 0.35",
        "sound",
        &coin(0.6, 0.35, 0.0, 0.0),
        0.15,
        &[],
    );
    ask(
        "coin r 0.9 h 0.35",
        "crosses",
        &coin(0.9, 0.35, 0.0, 0.0),
        0.15,
        &[],
    );
}

#[test]
fn coin_leaning_ends() {
    for (r, lean, truth) in [
        (0.9, 0.06, "crosses"),
        (0.9, 0.1, "crosses"),
        (0.6, 0.1, "sound"),
    ] {
        let blank = done(cylinder_of_arcs_at(
            2,
            r,
            Point2::new(0.0, 0.0),
            -0.1,
            1.0,
            tol(),
        ));
        let lid = brick::<f64>((-3.0, 3.0), (-3.0, 3.0), (0.0, 3.0), tol());
        let lid = moved(
            &turned(&lid, Vec3::unit_y(), -lean),
            Vec3::new(0.0, 0.0, 0.05),
        );
        let body = cut(&rod(), Body::clone(&cut(&blank, lid)));
        ask(
            &format!("coin r {r}, ends leaning {lean}"),
            truth,
            &body,
            0.15,
            &[],
        );
    }
}

#[test]
fn coin_off_axis_sound() {
    ask(
        "coin r 0.4 h 0.45 off 0.1",
        "sound",
        &coin(0.4, 0.45, 0.0, 0.1),
        0.2,
        &[],
    );
}

#[test]
fn coin_off_axis_crosses() {
    ask(
        "coin r 0.7 h 0.45 off 0.2",
        "crosses",
        &coin(0.7, 0.45, 0.0, 0.2),
        0.2,
        &[],
    );
}

#[test]
fn coin_off_axis_tilted_crosses() {
    let body = coin(0.71258, 0.45, 0.00056, 0.18477);
    ask(
        "coin r 0.713 h 0.45 off 0.185 tilt 0.00056",
        "crosses",
        &body,
        0.22267,
        &[],
    );
}

#[test]
fn dumbbell_with_arc_neck() {
    let v = |x: f64, y: f64, b: f64| (Point2::new(x, y), b);
    let b = -0.2;
    let at = vec![
        v(0.0, 0.0, 0.0),
        v(2.0, 0.0, 0.0),
        v(2.0, 0.8, b),
        v(3.0, 0.8, 0.0),
        v(3.0, 0.0, 0.0),
        v(5.0, 0.0, 0.0),
        v(5.0, 2.0, 0.0),
        v(3.0, 2.0, 0.0),
        v(3.0, 1.2, b),
        v(2.0, 1.2, 0.0),
        v(2.0, 2.0, 0.0),
        v(0.0, 2.0, 0.0),
    ];
    let body = done(prism(at, 2.0, tol()));
    for (t, truth) in [(0.05, "sound"), (0.15, "crosses")] {
        ask("dumbbell with an arc neck", truth, &body, t, &[]);
    }
}

#[test]
fn coaxial_void() {
    let can = |r: f64, a: f64, b: f64| {
        let at = [(0.0, a), (r, a), (r, b), (0.0, b)].map(|(x, y)| (Point2::new(x, y), 0.0));
        revolved_about_y_at::<f64>(at.to_vec(), Revolution::Full, tol())
    };
    for (r, truth) in [(0.6, "sound"), (0.95, "crosses")] {
        let body = cut(&done(can(1.0, 0.0, 2.0)), can(r, 0.5, 1.5));
        ask(
            &format!("vessel with a coaxial void of radius {r}"),
            truth,
            &body,
            0.1,
            &[],
        );
    }
}

#[test]
fn blind_hole_in_a_rod() {
    for (floor, truth) in [(-0.2, "sound"), (-0.6, "crosses")] {
        let hole = cylinder_of_arcs_at(2, 0.3, Point2::new(0.0, 0.0), floor, 3.0, tol());
        let hole = turned(&hole, Vec3::unit_y(), std::f64::consts::FRAC_PI_2);
        ask(
            &format!("blind hole in a rod, floor {floor}"),
            truth,
            &cut(&rod(), hole),
            0.25,
            &[],
        );
    }
}

#[test]
fn blind_hole_down_a_ball() {
    for (floor, truth) in [(-0.2, "sound"), (-0.6, "crosses")] {
        let ball = done(ball_poled_z(1.0, Vec3::new(0.0, 0.0, 0.0), tol()));
        let hole = cylinder_of_arcs_at(2, 0.3, Point2::new(0.0, 0.0), floor, 3.0, tol());
        ask(
            &format!("blind hole down a ball, floor {floor}"),
            truth,
            &cut(&ball, hole),
            0.25,
            &[],
        );
    }
}

/// A plate `n` by `n` holes, so of `6 + n²` faces and more.
fn plate(n: usize) -> AtRestBody<f64> {
    let side = 4.0 * n as f64;
    let mut body = done(brick((0.0, side), (0.0, side), (0.0, 3.0), tol()));
    for i in 0..n * n {
        let at = Point2::new(2.0 + 4.0 * (i % n) as f64, 2.0 + 4.0 * (i / n) as f64);
        body = cut(&body, cylinder_of_arcs_at(1, 0.8, at, -1.0, 5.0, tol()));
    }
    body
}

#[test]
fn plate_of_holes() {
    let sizes = std::env::var("PLATE").unwrap_or("1 2 4".into());
    for n in sizes.split(' ').map(|n| n.parse().unwrap()) {
        ask(
            &format!("plate of {n} by {n} holes"),
            "sound",
            &plate(n),
            0.2,
            &[],
        );
    }
}

/// A round run whose seams the inset moves into its drilled hole, at the box
/// lane, where main asks already.
#[test]
fn a_recut_seam_at_the_box_lane() {
    use geom_core::{Interval, Real};
    for seam in [53.0_f64, 40.1] {
        let v = |a: f64| {
            let a = a.to_radians();
            (
                Point2::new(0.01 * a.cos(), 0.01 * a.sin()).map(Interval::from_f64),
                Interval::from_f64(1.0),
            )
        };
        let run: Body<Interval> = sweep::test_support::prism_at(
            vec![v(90.0 + seam), v(270.0 + seam)],
            Interval::from_f64(-0.022),
            Interval::from_f64(0.044),
            tol(),
        );
        let hole: Body<Interval> = revolved_about_y_at(
            [(0.0, -0.02), (0.006, -0.02), (0.006, 0.02), (0.0, 0.02)]
                .map(|(x, y)| {
                    (
                        Point2::new(x, y).map(Interval::from_f64),
                        Interval::from_f64(0.0),
                    )
                })
                .to_vec(),
            Revolution::Full,
            tol(),
        );
        let cut = topo::subtract(
            &finished("the run", run, tol()),
            &finished("the hole", hole, tol()),
            tol(),
        );
        let said = match cut {
            Err(e) => format!("the cut refuses: {e:?}"),
            Ok(out) => {
                let body = out.body().expect("a body").body.clone();
                match topo::shell(
                    &finished("the part", Body::clone(&body), tol()),
                    Interval::from_f64(0.001),
                    tol(),
                    geom_core::WorkAllowance::ONE,
                ) {
                    Ok(_) => "SHELLS".to_owned(),
                    Err(e) => format!("{e:?}").chars().take(300).collect(),
                }
            }
        };
        println!("BOX LANE seam {seam}: {said}");
    }
}

/// A rod about `z` of radius `r`, cut at `ends` degrees.
fn rod_cut_at(r: f64, (z0, z1): (f64, f64), ends: &[f64]) -> Body<f64> {
    let n = ends.len();
    let at = (0..n).map(|i| {
        let next = ends[(i + 1) % n] + if i + 1 == n { 360.0 } else { 0.0 };
        let (a, turn) = (ends[i].to_radians(), (next - ends[i]).to_radians());
        (Point2::new(r * a.cos(), r * a.sin()), (turn / 4.0).tan())
    });
    sweep::test_support::prism_at(at.collect(), z0, z1 - z0, tol())
}

/// Rods with cross holes that the wall grows into each other: the drawings of
/// `review-r2/c10.txt`, `c11.txt`, `c7b.txt` and `c17.txt` on
/// `shell/review-12183-r2`. A hole is its radius, height, turn, offset, start
/// and cuts.
#[test]
fn cross_holes_that_grow_together() {
    type Hole = (f64, f64, f64, f64, f64, [f64; 2]);
    let seven = [93.028, 203.873, 220.437, 251.419, 278.623, 344.418, 346.029];
    let a: Hole = (0.00395, -0.013, 195.10, 0.0, -0.06, [144.4, 324.4]);
    let b: Hole = (0.00388, -0.00362, 174.72, 0.0, -0.06, [152.8, 332.8]);
    let c: Hole = (0.00497, 0.00823, 180.37, 0.0, 0.0, [22.1, 202.1]);
    let z8: [Hole; 3] = [
        (0.00647, -0.013, -11.49, -0.00053, -0.06, [20.9, 200.9]),
        (0.00616, 0.0005, 40.94, 0.0, 0.0, [38.4, 218.4]),
        (0.00313, 0.012, 40.94, 0.0, 0.0, [30.4, 210.4]),
    ];
    let four = [7.197, 97.197, 187.197, 277.197];
    let of = |ends: &[f64], holes: &[Hole]| {
        let mut body = done(rod_cut_at(0.01, (-0.03, 0.03), ends));
        for &(r, z, turn, off, from, cuts) in holes {
            let hole = rod_cut_at(r, (from, 0.06), &cuts);
            let hole = turned(&hole, Vec3::new(0.0, 1.0, 0.0), std::f64::consts::FRAC_PI_2);
            let hole = moved(&hole, Vec3::new(0.0, off, z));
            body = cut(
                &body,
                turned(&hole, Vec3::new(0.0, 0.0, 1.0), turn.to_radians()),
            );
        }
        body
    };
    let crosses = "CROSSES";
    ask("h12", crosses, &of(&seven, &[a, b]), 0.001, &[]);
    ask("z22_2", crosses, &of(&seven, &[a, b, c]), 0.001, &[]);
    ask("clear", crosses, &of(&[95.0, 275.0], &[a, b]), 0.001, &[]);
    ask(
        "clear, a thinner wall",
        "sound",
        &of(&[95.0, 275.0], &[a, b]),
        0.0005,
        &[],
    );
    ask("z8_1", crosses, &of(&four, &z8), 0.001, &[]);
}

/// How little of a round the wall may leave before the question gives out: a
/// flat of radius 1.4 that runs into a side by a round, `rest` of it left.
#[test]
fn what_is_left_of_a_round() {
    use sweep::test_support::turned_outline::{Outline, WALL, shells};
    for rest in [5e-3, 3e-3, 2e-3, 1e-3, 5e-4] {
        for lean in [70.0_f64, 90.0] {
            println!("REST {rest} of 1.4, lean {lean}");
            let rim = Outline::floor(1.4).arc(WALL + rest, lean.to_radians());
            shells(&rim.line(0.4).top(), None, (1e-10, 1e-11), tol());
        }
    }
}

/// A rod of 20 mm with holes of 8.3 and 6.3, one leaning 14°, which a wall of
/// 1.2288 grows into each other (`r1_probe show lean 52` on
/// `shell/review-12183-r1`).
#[test]
fn a_leaning_hole_that_grows_into_another() {
    let ends = [
        14.226432325054986,
        38.61986847220631,
        52.768010367804386,
        350.6205117228548,
    ];
    let mut body = done(rod_cut_at(0.01, (-0.03, 0.03), &ends));
    type Hole = [f64; 7];
    let holes: [Hole; 2] = [
        [
            0.004153707558584229,
            -0.0044139266461041635,
            247.46031340175568,
            -0.0014323742297060655,
            206.57614611237628,
            0.0,
            -3.4472827044665024,
        ],
        [
            0.003133409433939507,
            0.0044139266461041635,
            305.3223277630841,
            -0.0014218311424328512,
            358.22953568014134,
            -0.06,
            -14.059122176870636,
        ],
    ];
    for [r, z, turn, off, spin, from, tilt] in holes {
        let cuts = [spin, spin + 120.0, spin + 240.0];
        let hole = rod_cut_at(r, (from, 0.06), &cuts);
        let lean = std::f64::consts::FRAC_PI_2 - tilt.to_radians();
        let hole = moved(
            &turned(&hole, Vec3::new(0.0, 1.0, 0.0), lean),
            Vec3::new(0.0, off, z),
        );
        body = cut(
            &body,
            turned(&hole, Vec3::new(0.0, 0.0, 1.0), turn.to_radians()),
        );
    }
    ask(
        "a leaning hole that grows into another",
        "CROSSES",
        &body,
        0.001228785293891066,
        &[],
    );
    ask("the same, a thinner wall", "sound", &body, 0.0006, &[]);
}

/// Turned outlines of arcs, opened at a flat that a cavity's wall crosses:
/// `FloF` at its top, whose cone runs out past it and whose torus comes back,
/// and the outline of [`turned_outline_sealed`] at its floor.
#[test]
fn turned_outlines_opened() {
    let arc = |turn: f64| (turn / 4.0).tan();
    let flof = vec![
        (Point2::new(0.0, 0.0), 0.0),
        (Point2::new(1.1803806658405378, 0.0), 0.0),
        (
            Point2::new(1.7394963778126398, 0.44291810582076296),
            arc(0.9649552674077061),
        ),
        (Point2::new(2.28389392109046, 0.5724507703102374), 0.0),
        (Point2::new(0.0, 0.5724507703102374), 0.0),
    ];
    let fiios = vec![
        (Point2::new(0.0, 0.0), 0.0),
        (
            Point2::new(0.7622670637585798, 0.0),
            arc(-1.219687424613743),
        ),
        (
            Point2::new(1.4229693504648984, 0.669022734849853),
            arc(-1.2505823512838248),
        ),
        (
            Point2::new(2.3036672674723584, 1.2186630116721813),
            arc(0.4553714042984096),
        ),
        (
            Point2::new(2.367880582587864, 1.6057561900143773),
            arc(-0.5903626073294127),
        ),
        (Point2::new(0.0, 0.8857682972985685), 0.0),
    ];
    for (what, at, height) in [
        ("FloF opened at its top", flof, 0.5724507703102374),
        ("FiioS opened at its floor", fiios, 0.0),
    ] {
        let body = done(revolved_about_y_at(at, Revolution::Full, tol()));
        let open = [mouth(&body, 1, height)];
        for (t, truth) in [(0.02, "sound?"), (0.12, "CROSSES")] {
            ask(what, truth, &body, t, &open);
        }
    }
}
