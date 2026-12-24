//! Review probes for PR 10293: plates with arc edges, their top `z = 0`
//! tangent to a rod's wall along `x`, `y = d`; prints what each op answers
//! and whether each closed-form touch of the plate's arcs is recorded.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, missing_docs)]

use core::f64::consts::{FRAC_PI_2, PI};
use geom_core::{Affine3, Band, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use profile::{Profile, ProfileLoop};
use sweep::test_support::sketch_at;
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::{AtRestBody, Body, BooleanResult, Cell};

use crate::common::operands::about_y;

fn tol() -> Tol {
    Tol::witness()
}
fn eps() -> f64 {
    Band::linear(tol()).unwrap().zero()
}

type Chain = Vec<((f64, f64), f64)>;

fn lp(c: &Chain) -> ProfileLoop<f64> {
    bulge_loop(
        c.iter()
            .map(|&((x, y), b)| (Point2::new(x, y), b))
            .collect(),
    )
}

/// `r`-disc sector chain: arc from `a` to `a + sweep`, then the centre.
fn sector(r: f64, a: f64, sweep: f64) -> Chain {
    let p = |t: f64| (r * t.cos(), r * t.sin());
    vec![
        (p(a), (sweep / 4.0).tan()),
        (p(a + sweep), 0.0),
        ((0.0, 0.0), 0.0),
    ]
}
/// A disc cut by a chord: arc from `a` over `sweep`, closed by a line.
fn segment(r: f64, a: f64, sweep: f64) -> Chain {
    let p = |t: f64| (r * t.cos(), r * t.sin());
    vec![(p(a), (sweep / 4.0).tan()), (p(a + sweep), 0.0)]
}

fn plate(loops: &[Chain], g: Affine3<f64>) -> AtRestBody<f64> {
    let profile = Profile::new(sketch_at(-0.3), loops.iter().map(lp).collect())
        .validate(tol())
        .expect("profile");
    let b = extrude(
        &profile,
        Extrusion::Distance {
            depth: 0.3,
            side: ExtrudeSide::Along,
        },
        tol(),
    )
    .expect("extrudes")
    .body
    .into_body();
    rest(b, g)
}

fn rest(b: Body<f64>, g: Affine3<f64>) -> AtRestBody<f64> {
    let b = topo::transform_rigid(&b, &geom_core::test_support::rigid(&g, tol())).unwrap();
    topo::finish(topo::Built::of(b), tol()).unwrap()
}

/// Rod radius `r` along x over `x`, axis at `(y = d, z = r + gap)`.
fn rod(r: f64, x: (f64, f64), d: f64, gap: f64, seam: f64, g: Affine3<f64>) -> AtRestBody<f64> {
    let lay = Affine3::translation(Vec3::new(0.0, d, r + gap))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), -FRAC_PI_2);
    rest(about_y(tol(), (0.0, r), x, None, seam, 0.0), g * lay)
}

/// Touches of the chain's arcs with `y = d`, `x` in the window.
fn touches(loops: &[Chain], d: f64, (x0, x1): (f64, f64)) -> Vec<Point3<f64>> {
    let mut out: Vec<Point3<f64>> = Vec::new();
    for c in loops {
        for i in 0..c.len() {
            let ((ax, ay), b) = c[i];
            let ((bx, by), _) = c[(i + 1) % c.len()];
            if b == 0.0 {
                continue;
            }
            // centre from chord and bulge
            let (mx, my) = ((ax + bx) / 2.0, (ay + by) / 2.0);
            let (dx, dy) = (bx - ax, by - ay);
            let k = (1.0 - b * b) / (4.0 * b);
            let (cx, cy) = (mx - dy * k, my + dx * k);
            let r = (ax - cx).hypot(ay - cy);
            let h = d - cy;
            if h.abs() > r {
                continue;
            }
            let w = (r * r - h * h).sqrt();
            let a0 = (ay - cy).atan2(ax - cx);
            let sweep = 4.0 * b.atan();
            for x in [cx - w, cx + w] {
                let a = (d - cy).atan2(x - cx);
                let mut da = (a - a0) * sweep.signum();
                while da < -1e-9 {
                    da += 2.0 * PI;
                }
                while da > 2.0 * PI - 1e-9 {
                    da -= 2.0 * PI;
                }
                if da <= sweep.abs() + 1e-9
                    && x > x0 - 1e-9
                    && x < x1 + 1e-9
                    && !out.iter().any(|q| (q.x - x).abs() < 1e-12)
                {
                    out.push(Point3::new(x, d, 0.0));
                }
            }
        }
    }
    out
}

fn near(body: &Body<f64>, c: Cell, p: Point3<f64>) -> f64 {
    match c {
        Cell::Vertex(v) => (body.vertex_points().find(|(k, _)| *k == v).unwrap().1 - p).norm(),
        Cell::Edge(e) => {
            let Some(cu) = body.edge(e).unwrap().certified() else {
                return f64::INFINITY;
            };
            let (t0, t1) = cu.params();
            let n = 20000;
            let mut best = (f64::INFINITY, t0);
            for i in 0..=n {
                let t = t0 + (t1 - t0) * f64::from(i) / f64::from(n);
                let l = (cu.carrier().eval(t) - p).norm();
                if l < best.0 {
                    best = (l, t);
                }
            }
            let mut h = (t1 - t0).abs() / f64::from(n);
            while h > 1e-15 {
                for t in [best.1 - h, best.1 + h] {
                    let t = t.clamp(t0.min(t1), t0.max(t1));
                    let l = (cu.carrier().eval(t) - p).norm();
                    if l < best.0 {
                        best = (l, t);
                    }
                }
                h *= 0.5;
            }
            best.0
        }
        Cell::Face(_) => f64::INFINITY,
    }
}

fn say(r: &Result<BooleanResult<f64>, topo::BooleanError>, want: &[Point3<f64>]) -> String {
    match r {
        Ok(BooleanResult::Empty) => "Empty".into(),
        Ok(BooleanResult::Body(b)) => {
            let body: &Body<f64> = &b.body;
            let mut s = format!(
                "Body({:?},V{},E{})",
                b.kind,
                body.vertices().count(),
                body.edges().count()
            );
            for p in want {
                let mut found = Vec::new();
                for (x, y) in b.contacts().cell_pairs() {
                    let d = [near(body, x, *p), near(body, y, *p)];
                    let name = |c| match c {
                        Cell::Vertex(_) => "v",
                        Cell::Edge(_) => "e",
                        Cell::Face(_) => "f",
                    };
                    if d.iter().all(|&d| d < 1e-7 || d == f64::INFINITY)
                        && d.iter().any(|&d| d < 1e-7)
                    {
                        found.push(format!("{}{}", name(x), name(y)));
                    }
                }
                s += &format!(
                    " [{:.5},{:.5}:{}]",
                    p.x,
                    p.y,
                    if found.is_empty() {
                        "MISSING".into()
                    } else {
                        found.join("+")
                    }
                );
            }
            s
        }
        Ok(_) => "other".into(),
        Err(topo::BooleanError::Escalated { decision, diag }) => {
            format!("Err(Escalated {decision:?} {:?})", diag.predicate)
        }
        Err(e) => {
            let s = format!("{e:?}");
            format!("Err({})", s.chars().take(110).collect::<String>())
        }
    }
}

fn ops(what: &str, p: &AtRestBody<f64>, q: &AtRestBody<f64>, want: &[Point3<f64>]) {
    let want_txt: Vec<_> = want.iter().map(|p| format!("{:.6}", p.x)).collect();
    println!("== {what} touches {want_txt:?}");
    println!("  U pq {}", say(&topo::union(p, q, tol()), want));
    println!("  U qp {}", say(&topo::union(q, p, tol()), want));
    if std::env::var_os("R1_ALLOPS").is_some() {
        println!("  S pq {}", say(&topo::subtract(p, q, tol()), &[]));
        println!("  S qp {}", say(&topo::subtract(q, p, tol()), &[]));
        println!("  I pq {}", say(&topo::intersect(p, q, tol()), &[]));
        println!("  I qp {}", say(&topo::intersect(q, p, tol()), &[]));
    }
}

fn id() -> Affine3<f64> {
    Affine3::translation(Vec3::new(0.0, 0.0, 0.0))
}

fn pose(
    what: &str,
    loops: &[Chain],
    r: f64,
    x: (f64, f64),
    d: f64,
    gap: f64,
    seam: f64,
    g: Affine3<f64>,
) {
    let want: Vec<_> = touches(loops, d, x)
        .into_iter()
        .map(|p| g.transform_point(p))
        .collect();
    let (p, q) = (plate(loops, g), rod(r, x, d, gap, seam, g));
    ops(what, &p, &q, &want);
}

const L: (f64, f64) = (-1.5, 1.5);

#[test]
fn r1_basic() {
    for s in [0.0, 0.3, -0.7] {
        pose(
            &format!("sector 1.5pi from {s}"),
            &[sector(1.0, s, 1.5 * PI)],
            0.25,
            L,
            0.0,
            0.0,
            0.7,
            id(),
        );
    }
    pose(
        "segment 0..1.5pi",
        &[segment(1.0, 0.0, 1.5 * PI)],
        0.25,
        L,
        0.0,
        0.0,
        0.7,
        id(),
    );
    pose(
        "segment both ends on (0..pi)",
        &[segment(1.0, 0.0, PI)],
        0.25,
        L,
        0.0,
        0.0,
        0.7,
        id(),
    );
    let g = Affine3::translation(Vec3::new(12.0, -7.0, 31.0))
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::new(1.0, 2.0, 3.0).normalize(), 0.7);
    pose(
        "moved sector",
        &[sector(1.0, 0.0, 1.5 * PI)],
        0.25,
        L,
        0.0,
        0.0,
        0.7,
        g,
    );
    pose(
        "rod seam on ruling",
        &[sector(1.0, 0.0, 1.5 * PI)],
        0.25,
        L,
        0.0,
        0.0,
        -FRAC_PI_2,
        id(),
    );
    pose(
        "rod seam on ruling2",
        &[sector(1.0, 0.0, 1.5 * PI)],
        0.25,
        L,
        0.0,
        0.0,
        0.0,
        id(),
    );
    pose(
        "rod seam on ruling3",
        &[sector(1.0, 0.0, 1.5 * PI)],
        0.25,
        L,
        0.0,
        0.0,
        FRAC_PI_2,
        id(),
    );
    pose(
        "rod seam on ruling4",
        &[sector(1.0, 0.0, 1.5 * PI)],
        0.25,
        L,
        0.0,
        0.0,
        PI,
        id(),
    );
}

#[test]
fn r1_rod_ends() {
    let e = eps();
    for dx in [
        0.0,
        0.5 * e,
        -0.5 * e,
        3.0 * e,
        -3.0 * e,
        50.0 * e,
        -50.0 * e,
        1e3 * e,
        -1e3 * e,
        1e-2,
        -1e-2,
    ] {
        pose(
            &format!("rod ends {dx:e} past the inner touch"),
            &[sector(1.0, 0.0, 1.5 * PI)],
            0.25,
            (-1.0 - dx, 1.5),
            0.0,
            0.0,
            0.7,
            id(),
        );
    }
    pose(
        "rod ends at the arc's end touch",
        &[sector(1.0, 0.0, 1.5 * PI)],
        0.25,
        (-1.5, 1.0),
        0.0,
        0.0,
        0.7,
        id(),
    );
    pose(
        "rod ends at both",
        &[sector(1.0, 0.0, 1.5 * PI)],
        0.25,
        (-1.0, 1.0),
        0.0,
        0.0,
        0.7,
        id(),
    );
    pose(
        "rod inside from start to middle",
        &[sector(1.0, 0.0, 1.5 * PI)],
        0.25,
        (0.2, 1.5),
        0.0,
        0.0,
        0.7,
        id(),
    );
}

#[test]
fn r1_start_off() {
    let e = eps();
    for k in [
        2.0 * e,
        10.0 * e,
        100.0 * e,
        0.1 * e.sqrt(),
        0.3 * e.sqrt(),
        0.6 * e.sqrt(),
        e.sqrt(),
        2.0 * e.sqrt(),
        10.0 * e.sqrt(),
    ] {
        for s in [k, -k] {
            pose(
                &format!("start off {s:e}"),
                &[sector(1.0, s, 1.5 * PI)],
                0.25,
                L,
                0.0,
                0.0,
                0.7,
                id(),
            );
        }
    }
}

/// The rod near the disc's side: the ruling's chord is short, so the two
/// touches come near each other.
#[test]
fn r1_short_chord() {
    let e = eps();
    for h in [
        0.5,
        1e-1,
        1e-2,
        1e-3,
        30.0 * e.sqrt(),
        10.0 * e.sqrt(),
        3.0 * e.sqrt(),
        e.sqrt(),
        0.3 * e.sqrt(),
        0.1 * e.sqrt(),
        30.0 * e,
        3.0 * e,
    ] {
        let d = 1.0 - h;
        let a = d.asin();
        pose(
            &format!("chord, sagitta {h:e}, start on"),
            &[sector(1.0, a, 1.5 * PI)],
            0.25,
            L,
            d,
            0.0,
            0.7,
            id(),
        );
        // start inside the chord's arc by a tenth of it
        let half = FRAC_PI_2 - a;
        pose(
            &format!("chord, sagitta {h:e}, start inward by 0.1 of the arc"),
            &[sector(1.0, a + 0.2 * half, 1.5 * PI)],
            0.25,
            L,
            d,
            0.0,
            0.7,
            id(),
        );
        pose(
            &format!("chord, sagitta {h:e}, start outward by 0.1"),
            &[sector(1.0, a - 0.2 * half, 1.5 * PI)],
            0.25,
            L,
            d,
            0.0,
            0.7,
            id(),
        );
        // an arc from touch to touch, whole
        pose(
            &format!("chord, sagitta {h:e}, whole arc between"),
            &[segment(1.0, a, 2.0 * half)],
            0.25,
            L,
            d,
            0.0,
            0.7,
            id(),
        );
    }
}

/// A short arc edge from the touch: records complete before the change?
#[test]
fn r1_short_arc() {
    let se = eps().sqrt();
    for (r, h) in [
        (0.25, 1.0),
        (3.0, 1.0),
        (30.0, 1.0),
        (3.0, 1e-1),
        (3.0, 1e-2),
        (0.25, 1e-2),
    ] {
        let d: f64 = 1.0 - h;
        let a = d.asin();
        for w in [10.0 * se, 14.0 * se, 20.0 * se, 50.0 * se] {
            for up in [true, false] {
                let p = |t: f64| (t.cos(), t.sin());
                // the arc a..a+w (or a-w..a), then on round, closed by the centre
                let (s0, s1) = if up { (a, a + w) } else { (a - w, a) };
                let c: Chain = if up {
                    vec![(p(s0), (w / 4.0).tan()), (p(s1), 0.0), ((0.0, 0.0), 0.0)]
                } else {
                    vec![(p(s0), (w / 4.0).tan()), (p(s1), 0.0), ((0.0, 0.0), 0.0)]
                };
                pose(
                    &format!("short arc r {r} h {h} w {w:e} up {up}"),
                    &[c],
                    r,
                    L,
                    d,
                    0.0,
                    0.7,
                    id(),
                );
            }
        }
    }
}

/// The records of the pose whose inner touch is dropped.
#[test]
fn r1_dropped_records() {
    let e = eps();
    let h = 0.5 * e.sqrt();
    let d = 1.0 - h;
    let a = d.asin();
    let half = FRAC_PI_2 - a;
    for f in [0.0, 0.05, 0.2, 0.5, 1.0, 1.5, -0.1, -0.5] {
        let s0 = a + f * half;
        let c = sector(1.0, s0, 1.5 * PI);
        let (p, q) = (plate(&[c.clone()], id()), rod(0.25, L, d, 0.0, 0.7, id()));
        let start = Point3::new(s0.cos(), s0.sin(), 0.0);
        let mut want = touches(&[c], d, L);
        want.push(start);
        ops(
            &format!("start at {f} of the half chord arc, eps {e:e}, start {start:?}"),
            &p,
            &q,
            &want,
        );
        if let Ok(BooleanResult::Body(b)) = topo::union(&p, &q, tol()) {
            for (x, y) in b.contacts().cell_pairs() {
                println!(
                    "    {x:?} {y:?} start {:.3e} touch {:.3e}",
                    near(&b.body, x, start).min(near(&b.body, y, start)),
                    near(&b.body, x, want[0]).min(near(&b.body, y, want[0]))
                );
            }
        }
    }
}

/// The plate inside a block, its top tangent to a bore's wall from the
/// block's material.
#[test]
fn r1_bore() {
    let sq: Chain = vec![
        ((-2.0, -2.0), 0.0),
        ((2.0, -2.0), 0.0),
        ((2.0, 2.0), 0.0),
        ((-2.0, 2.0), 0.0),
    ];
    let profile = Profile::new(sketch_at(-2.0), vec![lp(&sq)])
        .validate(tol())
        .unwrap();
    let block = rest(
        extrude(
            &profile,
            Extrusion::Distance {
                depth: 4.0,
                side: ExtrudeSide::Along,
            },
            tol(),
        )
        .unwrap()
        .body
        .into_body(),
        id(),
    );
    let drill = rod(0.25, (-3.0, 3.0), 0.0, 0.0, 0.7, id());
    let Ok(BooleanResult::Body(b)) = topo::subtract(&block, &drill, tol()) else {
        panic!("bore")
    };
    for s in [0.0, 0.3] {
        let c = sector(1.0, s, 1.5 * PI);
        let want = touches(&[c.clone()], 0.0, L);
        ops(
            &format!("bored block, sector from {s}"),
            &plate(&[c], id()),
            &b.body,
            &want,
        );
    }
}

/// The rod's own vertex at one touch, the arc whole across both.
#[test]
fn r1_rod_vertex() {
    for (x, s) in [
        ((-1.0, 1.5), -0.7),
        ((-1.5, 1.0), -0.7),
        ((-1.0, 1.0), -0.7),
        ((-1.0, 1.5), 0.0),
        ((-1.5, 1.0), 0.0),
    ] {
        pose(
            &format!("rod {x:?} seam on ruling, sector from {s}"),
            &[sector(1.0, s, 1.5 * PI)],
            0.25,
            x,
            0.0,
            0.0,
            FRAC_PI_2,
            id(),
        );
    }
}

#[test]
fn r1_shapes() {
    // a ring sector with inner and outer arcs, starts on the ruling
    let p = |r: f64, t: f64| (r * t.cos(), r * t.sin());
    let w: f64 = 1.5 * PI;
    let ring: Chain = vec![
        (p(1.0, 0.0), (w / 4.0).tan()),
        (p(1.0, w), 0.0),
        (p(0.5, w), -(w / 4.0).tan()),
        (p(0.5, 0.0), 0.0),
    ];
    pose("ring sector", &[ring.clone()], 0.25, L, 0.0, 0.0, 0.7, id());
    pose(
        "ring sector, rod end inside",
        &[ring],
        0.25,
        (-0.7, 1.5),
        0.0,
        0.0,
        0.7,
        id(),
    );
    // a square with a two-arc hole, its vertices one on the ruling
    let sq: Chain = vec![
        ((-2.0, -2.0), 0.0),
        ((2.0, -2.0), 0.0),
        ((2.0, 2.0), 0.0),
        ((-2.0, 2.0), 0.0),
    ];
    let hole: Chain = vec![
        (p(1.0, 0.0), (1.5 * PI / 4.0).tan()),
        (p(1.0, 1.5 * PI), (0.5 * PI / 4.0).tan()),
    ];
    pose(
        "holed square",
        &[sq.clone(), hole.clone()],
        0.25,
        L,
        0.0,
        0.0,
        0.7,
        id(),
    );
    pose(
        "holed square, rod past",
        &[sq.clone(), hole.clone()],
        0.25,
        (-3.0, 3.0),
        0.0,
        0.0,
        0.7,
        id(),
    );
    pose(
        "holed square, rod ends at the inner touch",
        &[sq, hole],
        0.25,
        (-1.0, 3.0),
        0.0,
        0.0,
        0.7,
        id(),
    );
    // full disc, two arcs, one vertex on the ruling
    let disc: Chain = vec![
        (p(1.0, 0.0), (1.5 * PI / 4.0).tan()),
        (p(1.0, 1.5 * PI), (0.5 * PI / 4.0).tan()),
    ];
    pose(
        "disc of two arcs",
        &[disc.clone()],
        0.25,
        L,
        0.0,
        0.0,
        0.7,
        id(),
    );
    pose(
        "disc of two arcs, rod r 3",
        &[disc.clone()],
        3.0,
        L,
        0.0,
        0.0,
        0.7,
        id(),
    );
    pose(
        "disc of two arcs, rod r 0.01",
        &[disc],
        0.01,
        L,
        0.0,
        0.0,
        0.7,
        id(),
    );
    // a full disc of one closed arc, its vertex on the ruling
    let c = about_y(tol(), (0.0, 1.0), (-0.3, 0.0), None, 0.0, 0.0);
    let up = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), FRAC_PI_2);
    let c = rest(c, up);
    let want = [Point3::new(-1.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0)];
    ops(
        "closed rim, vertex on the ruling",
        &c,
        &rod(0.25, L, 0.0, 0.0, 0.7, id()),
        &want,
    );
}

/// A cone lying on the plate along a generator.
#[test]
fn r1_cone() {
    use sweep::test_support::revolved_about_y;
    let half: f64 = 0.3;
    let p = |r: f64, t: f64| (r * t.cos(), r * t.sin());
    for (what, h0, h1) in [("frustum", 0.5, 3.5), ("pointed", 0.0, 3.5)] {
        let mut prof = vec![
            (Point2::new(0.0, h0), 0.0),
            (Point2::new(h0 * half.tan(), h0), 0.0),
            (Point2::new(h1 * half.tan(), h1), 0.0),
            (Point2::new(0.0, h1), 0.0),
        ];
        if h0 == 0.0 {
            prof.remove(0);
        }
        let cone = revolved_about_y(prof, sweep::Revolution::Full, tol());
        for spin in [0.7, 2.0] {
            // axis y -> x tilted up by `half`, apex at x = -2
            let lay = Affine3::translation(Vec3::new(-2.0, 0.0, 0.0))
                * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), -half)
                * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), -FRAC_PI_2)
                * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), spin);
            let q = rest(cone.clone(), lay);
            for s in [0.0, 0.4, -0.6] {
                let c = sector(1.0, s, 1.5 * PI);
                let want = touches(&[c.clone()], 0.0, (-1.4, 1.2));
                ops(
                    &format!("cone {what} spin {spin} sector from {s}"),
                    &plate(&[c], id()),
                    &q,
                    &want,
                );
            }
            let disc: Chain = vec![
                (p(1.0, 0.0), (1.5 * PI / 4.0).tan()),
                (p(1.0, 1.5 * PI), (0.5 * PI / 4.0).tan()),
            ];
            let want = touches(&[disc.clone()], 0.0, (-1.4, 1.2));
            ops(
                &format!("cone {what} spin {spin} disc"),
                &plate(&[disc], id()),
                &q,
                &want,
            );
        }
    }
}

/// An elliptic rim: a cylinder of two walls cut on a slant, a rod lying
/// on the slant across it.
#[test]
fn r1_ellipse() {
    let p = |t: f64| (t.cos(), t.sin());
    let sq: Chain = vec![
        ((-4.0, -4.0), 0.0),
        ((4.0, -4.0), 0.0),
        ((4.0, 4.0), 0.0),
        ((-4.0, 4.0), 0.0),
    ];
    let prism = |loops: Vec<Chain>, z0: f64, h: f64, g: Affine3<f64>| {
        let profile = Profile::new(sketch_at(z0), loops.iter().map(lp).collect())
            .validate(tol())
            .unwrap();
        rest(
            extrude(
                &profile,
                Extrusion::Distance {
                    depth: h,
                    side: ExtrudeSide::Along,
                },
                tol(),
            )
            .unwrap()
            .body
            .into_body(),
            g,
        )
    };
    let tilt = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), -0.4);
    for s in [0.0, 0.5] {
        let disc: Chain = vec![
            (p(s), (1.5 * PI / 4.0).tan()),
            (p(s + 1.5 * PI), (0.5 * PI / 4.0).tan()),
        ];
        let post = prism(vec![disc], -2.0, 4.0, id());
        let knife = prism(vec![sq.clone()], 0.0, 5.0, tilt);
        let Ok(BooleanResult::Body(c)) = topo::subtract(&post, &knife, tol()) else {
            panic!("slant")
        };
        let want = [
            Point3::new(1.0, 0.0, 0.4_f64.tan()),
            Point3::new(-1.0, 0.0, -(0.4_f64.tan())),
        ];
        for seam in [0.7, FRAC_PI_2] {
            ops(
                &format!("ellipse from {s}, rod seam {seam}"),
                &c.body,
                &rod(0.25, L, 0.0, 0.0, seam, tilt),
                &want,
            );
        }
    }
    // a ball in a pipe cut on a slant through its equator
    let at: f64 = 0.6;
    let hole: Chain = vec![
        (p(-at), (1.5 * PI / 4.0).tan()),
        (p(1.5 * PI - at), (0.5 * PI / 4.0).tan()),
    ];
    let outer: Chain = vec![
        ((-2.0, -2.0), 0.0),
        ((2.0, -2.0), 0.0),
        ((2.0, 2.0), 0.0),
        ((-2.0, 2.0), 0.0),
    ];
    let pipe = prism(vec![outer, hole], -3.0, 6.0, id());
    let t: f64 = 0.4;
    let knife = prism(
        vec![sq],
        0.0,
        7.0,
        Affine3::translation(Vec3::new(0.0, 0.0, -t.tan() * at.cos())) * tilt,
    );
    let Ok(BooleanResult::Body(c)) = topo::subtract(&pipe, &knife, tol()) else {
        panic!("pipe")
    };
    let ball = rest(
        sweep::test_support::ball_poled_z(1.0, Vec3::new(0.0, 0.0, 0.0), tol()),
        id(),
    );
    let want = [
        Point3::new(at.cos(), at.sin(), 0.0),
        Point3::new(at.cos(), -at.sin(), 0.0),
    ];
    ops("ball in a slant-cut pipe", &c.body, &ball, &want);
}

/// Starts all along a chord, for many rises: every op against the closed
/// form (∪ two solids with every touch on record, ∖ the first operand, ∩
/// empty), one tally a rise.
#[test]
fn r2_sweep() {
    let e = eps();
    let one = |r: &Result<BooleanResult<f64>, topo::BooleanError>,
               want: &[Point3<f64>]|
     -> &'static str {
        match r {
            Ok(_) if say(r, want).contains("MISSING") => "MISSING",
            Ok(BooleanResult::Empty) => "ok",
            Ok(_) => "ok",
            Err(_) => "refuse",
        }
    };
    for r in [0.25, 3.0] {
        for k in [
            0.03, 0.1, 0.3, 0.5, 1.0, 2.0, 4.0, 10.0, 30.0, 100.0, 1000.0,
        ] {
            let h = k * e.sqrt();
            if h > 0.6 {
                continue;
            }
            let d: f64 = 1.0 - h;
            let a = d.asin();
            let half = FRAC_PI_2 - a;
            for (n, sweep) in [
                ("1.5pi", 1.5 * PI),
                ("0.6 half", 0.6 * half),
                ("1.6 half", 1.6 * half),
            ] {
                if (1.0 - (sweep / 2.0).cos()) < 30.0 * e {
                    continue;
                }
                let mut line = String::new();
                for f in [
                    -3.0, -1.0, -0.3, -0.1, -0.03, 0.0, 0.03, 0.1, 0.3, 0.7, 1.0, 1.3, 1.7, 1.9,
                    2.0, 2.1,
                ] {
                    let c = if n == "1.5pi" {
                        sector(1.0, a + f * half, sweep)
                    } else {
                        sector(1.0, a + f * half, sweep)
                    };
                    let want = touches(&[c.clone()], d, L);
                    let (p, q) = (plate(&[c], id()), rod(r, L, d, 0.0, 0.7, id()));
                    let u = one(&topo::union(&p, &q, tol()), &want);
                    let s = one(&topo::subtract(&p, &q, tol()), &[]);
                    let i = one(&topo::intersect(&q, &p, tol()), &[]);
                    line += &format!(" {f}:{}{}{}", &u[..1], &s[..1], &i[..1]);
                }
                println!("r{r} rise {k}sqrt(eps) {n}:{line}");
            }
        }
    }
}

/// Ordinary poses, none near a tangency: chords, radii, starts, sweeps and
/// frames drawn from a fixed table.
#[test]
fn r2_ordinary() {
    let mut z: u64 = 0x9E37_79B9;
    let mut u01 = move || {
        z = z
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (z >> 33) as f64 / (1u64 << 31) as f64
    };
    for k in 0..60 {
        let d = 1.7 * (u01() - 0.5);
        let a = d.asin();
        let on = if k % 2 == 0 { a } else { PI - a };
        let sweep = 0.4 + 5.3 * u01();
        let start = if k % 3 == 0 { on - sweep } else { on };
        let r = 0.05 + 2.0 * u01();
        let seam = if k % 5 == 0 { FRAC_PI_2 } else { 0.7 };
        let x = if k % 4 == 0 {
            (-1.5, 0.9 * u01() - 0.2)
        } else {
            (-1.5, 1.5)
        };
        let g = if k % 2 == 0 {
            id()
        } else {
            Affine3::translation(Vec3::new(4.0, -7.0, 3.0))
                * Affine3::rotation_about_axis(
                    Point3::origin(),
                    Vec3::new(1.0, 2.0, 3.0).normalize(),
                    0.7,
                )
        };
        pose(
            &format!(
                "{k} d {d:.3} start {start:.3} sweep {sweep:.3} r {r:.3} seam {seam:.2} x {:.3}",
                x.1
            ),
            &[segment(1.0, start, sweep)],
            r,
            x,
            d,
            0.0,
            seam,
            g,
        );
    }
}

/// A pointed cone lying on a plate, a straight edge of the plate starting
/// on the generator's line past the apex and leaving it at a small slope.
#[test]
fn r2_cone_line() {
    let half: f64 = 0.3;
    let prof = vec![
        (Point2::new(0.0, 0.0), 0.0),
        (Point2::new(2.0 * half.tan(), 2.0), 0.0),
        (Point2::new(0.0, 2.0), 0.0),
    ];
    let cone = sweep::test_support::revolved_about_y(prof, sweep::Revolution::Full, tol());
    let lay = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), -half)
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), -FRAC_PI_2)
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), 0.7);
    let q = rest(cone, lay);
    for slope in [0.0, 1e-7, 1e-6, 1e-5, 1e-4, 1e-3, 1e-2, 0.3] {
        for sg in [1.0, -1.0] {
            for from in [-1.0, 0.5] {
                let c: Chain = vec![
                    ((from, 0.0), 0.0),
                    ((from, -2.0), 0.0),
                    ((4.0, -2.0), 0.0),
                    ((4.0, sg * slope * (4.0 - from)), 0.0),
                ];
                ops(
                    &format!("cone, plate edge from {from} slope {}", sg * slope),
                    &plate(&[c], id()),
                    &q,
                    &[],
                );
            }
        }
    }
}

/// Starts a few `√ε` across the ruling from a touch, at rises that are not
/// small: ∖ and ∩ as well as ∪.
#[test]
fn r2_beside_a_ruling() {
    let s = eps().sqrt();
    for r in [0.25, 3.0] {
        for d in [0.97_f64, 0.9, 0.7, 0.3, 0.0] {
            for k in [-5.0, -3.0, -2.0, -1.0, -0.3, 0.3, 1.0, 1.5, 2.0, 3.0, 5.0] {
                let start = d.asin() + k * s / d.acos().sin();
                let c = sector(1.0, start, 1.5 * PI);
                let want = touches(&[c.clone()], d, L);
                let (p, q) = (plate(&[c], id()), rod(r, L, d, 0.0, 0.7, id()));
                let t = |x: Result<BooleanResult<f64>, topo::BooleanError>, w: &[Point3<f64>]| {
                    say(&x, w).chars().take(75).collect::<String>()
                };
                println!(
                    "r {r} d {d} k {k}: U {} | S {} | I {}",
                    t(topo::union(&p, &q, tol()), &want),
                    t(topo::subtract(&p, &q, tol()), &[]),
                    t(topo::intersect(&p, &q, tol()), &[])
                );
            }
        }
    }
}
