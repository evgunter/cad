//! Thin sections beside others, followed to their verdict.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{KERNEL_DEFECT_ENDING, Point2, Point3, Tol, Vec3};
use sweep::test_support::{brick, prism};
use topo::AtRestBody;
use topo::splitting::{SplitPart, split};
use topo::test_support::{finished, split_plane};

const FALL: f64 = 0.01;
const TAPER: f64 = 0.01;
const WIDTHS: [f64; 13] = [
    0.6, 1.1, 1.5, 1.9, 2.1, 2.5, 3.0, 5.0, 9.0, 10.5, 12.0, 20.0, 60.0,
];

fn b(x: (f64, f64), y: (f64, f64), z: (f64, f64), tol: Tol) -> AtRestBody<f64> {
    finished("block", brick::<f64>(x, y, z, tol), tol)
}

/// The sharp side of `body` under the roof falling away from (1, y0, 1).
fn roofed(mut body: AtRestBody<f64>, y0: f64, slopes: &[f64], tol: Tol) -> AtRestBody<f64> {
    for s in slopes {
        let n = Vec3::new(-1.0, *s, -FALL);
        let p = split_plane(Point3::new(1.0, y0, 1.0), n / n.norm(), tol);
        let SplitPart::Body(kept) = split(&body, &p, tol).expect("roof").below else {
            panic!("roof")
        };
        body = kept;
    }
    body
}

/// The volume and its half-width: a sliver's quadrature may stop short of
/// the resolution, and its bracket is what is compared.
fn vol(b: &AtRestBody<f64>, tol: Tol) -> (f64, f64) {
    let asked = topo::test_support::resolution(tol.eps().max(1.0e-9));
    let got = topo::mass_properties(b, tol, asked)
        .expect("a volume")
        .enclosure;
    (got.volume, got.volume_pad)
}

/// Splits both ways round, and asks the section. Answers whether a defect
/// or a wrong body came out.
fn follow(what: &str, body: &AtRestBody<f64>, at: Point3<f64>, n: Vec3<f64>, tol: Tol) -> bool {
    let mut bad = false;
    for n in [n, -n] {
        let plane = split_plane(at, n / n.norm(), tol);
        let sec = match topo::plane_section(body, &plane, tol) {
            Ok(s) => format!(
                "{:?}",
                s.regions
                    .iter()
                    .map(|r| (r.holes.len(), r.area()))
                    .collect::<Vec<_>>()
            ),
            Err(e) => {
                let e = e.to_string();
                bad |= e.contains(KERNEL_DEFECT_ENDING);
                format!("ERR {}", &e[..e.len().min(330)])
            }
        };
        let cut = match split(body, &plane, tol) {
            Ok(got) => {
                let parts: Vec<_> = [&got.above, &got.below]
                    .into_iter()
                    .filter_map(|p| p.body())
                    .collect();
                for p in &parts {
                    if let Err(e) = topo::validate_geometric(*p, tol) {
                        bad = true;
                        eprintln!("INVALID {what}: {e:?}");
                    }
                }
                let (sum, off) = parts
                    .iter()
                    .map(|p| vol(p, tol))
                    .fold((0.0, 0.0), |s, v| (s.0 + v.0, s.1 + v.1));
                let (whole, slack) = vol(body, tol);
                if (sum - whole).abs() > off + slack + 1e-9 * whole {
                    bad = true;
                    eprintln!("VOLUME {what}: {sum:e} of {whole:e}");
                }
                format!("ok {} parts", parts.len())
            }
            Err(e) => {
                let e = e.to_string();
                bad |= e.contains(KERNEL_DEFECT_ENDING);
                format!("ERR {}", &e[..e.len().min(330)])
            }
        };
        eprintln!(
            "{}{what}\n   section {sec}\n   split   {cut}",
            if bad { "BAD " } else { "" }
        );
    }
    bad
}

fn at(w: f64) -> Point3<f64> {
    Point3::new(0.0, 0.0, 1.0 + w / FALL)
}

/// A thin strip beside a square metre, in one cut.
#[test]
fn a_thin_section_beside_a_wide_one() {
    let tol = Tol::witness();
    let u = topo::subtract(
        &b((0.0, 3.0), (0.0, 1.0), (0.0, 2.0), tol),
        &b((1.0, 2.0), (-1.0, 2.0), (-1.0, 1.5), tol),
        tol,
    )
    .expect("the bridge");
    let u = u.body().expect("a body").body.clone();
    let two = roofed(u, 0.5, &[TAPER, -TAPER], tol);
    let mut bad = false;
    for by in WIDTHS {
        bad |= follow(
            &format!("beside, {by}"),
            &two,
            at(by * tol.eps()),
            Vec3::unit_z(),
            tol,
        );
    }
    assert!(!bad);
}

/// A wide section with a thin hole in it, straight and round.
#[test]
fn a_thin_hole_in_a_wide_section() {
    let tol = Tol::witness();
    let mut bad = false;
    let corner = roofed(
        b((0.0, 1.0), (0.0, 1.0), (0.0, 3.0), tol),
        0.5,
        &[TAPER, -TAPER],
        tol,
    );
    let disc = vec![(Point2::new(1.0, 0.0), 1.0), (Point2::new(-1.0, 0.0), 1.0)];
    let edge = roofed(
        finished("rod", prism(disc, 3.0, tol), tol),
        0.0,
        &[0.0],
        tol,
    );
    for (name, tool) in [("corner", corner), ("edge", edge)] {
        let holed = match topo::subtract(&b((-2.0, 3.0), (-2.0, 3.0), (0.0, 2.0), tol), &tool, tol)
        {
            Ok(h) => h.body().expect("a body").body.clone(),
            Err(e) => {
                eprintln!("{name}: the pocket refuses: {e}");
                continue;
            }
        };
        for by in WIDTHS {
            let what = format!("hole {name}, {by}");
            bad |= follow(&what, &holed, at(by * tol.eps()), Vec3::unit_z(), tol);
        }
    }
    assert!(!bad);
}

/// A corner cut off a brick and off a rod, the section a few ε all round.
#[test]
fn a_tiny_section_all_round() {
    let tol = Tol::witness();
    let mut bad = false;
    let block = b((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
    let half = vec![(Point2::new(1.0, 0.0), 1.0), (Point2::new(-1.0, 0.0), 0.0)];
    let rod = finished("half rod", prism(half, 1.0, tol), tol);
    for (name, body, tip) in [
        ("brick", &block, Point3::new(1.0, 1.0, 1.0)),
        ("half rod", &rod, Point3::new(1.0, 0.0, 1.0)),
    ] {
        let s = if name == "brick" { 1.0 } else { -1.0 };
        for n in [
            Vec3::new(1.0, s, 1.0),
            Vec3::new(0.05, s, 1.0),
            Vec3::new(1.0, s * 0.02, 0.3),
        ] {
            for by in WIDTHS {
                let n1 = n / n.norm();
                let at = tip - n1 * (by * tol.eps());
                bad |= follow(&format!("{name} tip {n:?}, {by}"), body, at, n, tol);
            }
        }
    }
    assert!(!bad);
}

/// Two bricks that hold together over a sliver of the plane between them.
#[test]
fn a_neck_that_is_a_sliver_in_the_plane() {
    let tol = Tol::witness();
    let mut bad = false;
    let low = b((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
    for by in [12.0, 15.0, 19.0, 25.0, 60.0] {
        let w = by * tol.eps();
        let quad = [(1.0, 0.0), (3.0, 0.0), (3.0, 1.0), (1.0 - w, 1.0)];
        let high = topo::test_support::prism_z::<f64>(&quad, 1.0, 2.0, tol).body;
        let high = finished("high", high, tol);
        match topo::union(&low, &high, tol) {
            Ok(u) => {
                let u = u.body().expect("a body").body.clone();
                let at = Point3::new(0.0, 0.0, 1.0);
                bad |= follow(&format!("neck, {by}"), &u, at, Vec3::unit_z(), tol);
            }
            Err(e) => eprintln!("neck {by}: the union refuses: {e}"),
        }
    }
    assert!(!bad);
}

/// Planes a few ε to a few hundred past a corner, at every lean.
#[test]
fn planes_just_past_a_corner() {
    let tol = Tol::witness();
    let block = b((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol);
    let half = vec![(Point2::new(1.0, 0.0), 1.0), (Point2::new(-1.0, 0.0), 0.0)];
    let rod = finished("half rod", prism(half, 1.0, tol), tol);
    let mut state = 0x9e37_79b9_7f4a_7c15_u64;
    let mut unit = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 11) as f64 / (1_u64 << 53) as f64
    };
    let mut bad = 0;
    for i in 0..240 {
        let (body, tip, s) = if i % 2 == 0 {
            (&block, Point3::new(1.0, 1.0, 1.0), 1.0)
        } else {
            (&rod, Point3::new(1.0, 0.0, 1.0), -1.0)
        };
        let mut lean = || 10.0_f64.powf(-3.0 * unit());
        let n = Vec3::new(lean(), s * lean(), lean());
        let n = n / n.norm();
        let at = tip - n * (10.0_f64.powf(2.5 * unit()) * tol.eps());
        bad += usize::from(follow(&format!("lean {i} {n:?}"), body, at, n, tol));
    }
    assert_eq!(bad, 0);
}

/// The two edges a thin section's refusal names are the scratch body's:
/// none is an edge of the operand.
#[test]
fn the_edges_a_thin_section_names_are_not_the_operands() {
    let tol = Tol::witness();
    let body = roofed(
        b((0.0, 1.0), (0.0, 1.0), (0.0, 2.0), tol),
        0.5,
        &[TAPER, -TAPER],
        tol,
    );
    let plane = split_plane(at(1.5 * tol.eps()), Vec3::unit_z(), tol);
    let Err(topo::splitting::SplitError::Finish(
        topo::splitting::SplitFinishError::SectionWindingUndecided {
            unread: Some(u), ..
        },
    )) = split(&body, &plane, tol)
    else {
        panic!("the turn is read")
    };
    let topo::LoopTurnWhy::Together(named) = u.why else {
        panic!("{u:?}")
    };
    for e in named {
        let topo::LoopTurnEdge::Edge(e) = e else {
            panic!("{e:?}")
        };
        assert!(body.get_edge(e).is_none(), "{e:?} is the operand's");
    }
}

/// A cut across a spline wall is refused by the carrier gate, before there
/// is a section whose edge the join could refuse.
#[test]
fn a_spline_section_edge_never_reaches_the_join() {
    use topo::test_support::{barrel_solid, straight_barrel};
    let tol = Tol::witness();
    let wall = finished(
        "wall",
        barrel_solid(&straight_barrel(), (0.2, 0.7), tol),
        tol,
    );
    let zs: Vec<f64> = wall.vertex_points().map(|(_, p)| p.z).collect();
    let (lo, hi) = zs
        .iter()
        .fold((f64::MAX, f64::MIN), |(l, h), &z| (l.min(z), h.max(z)));
    for z in [lo, 0.5 * (lo + hi), hi] {
        let plane = split_plane(Point3::new(0.0, 0.0, z), Vec3::unit_z(), tol);
        let got = split(&wall, &plane, tol).map(|_| ());
        assert!(
            matches!(
                got,
                Err(topo::splitting::SplitError::Reduce(
                    topo::splitting::SplitReduceError::CurvedBooleanUnsupported { .. }
                        | topo::splitting::SplitReduceError::CurvedEdgeUnsupported { .. }
                ))
            ),
            "{z}: {got:?}"
        );
    }
}
