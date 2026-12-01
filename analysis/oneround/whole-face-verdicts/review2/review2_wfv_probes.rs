//! Second review's probes of PR 7931 through the public split door. Each
//! prints a table and asserts nothing, so the same file runs on the base.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point2, Point3, Tol, Vec2, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use topo::splitting::{SplitPart, split};

fn revolved(pts: &[(f64, f64)]) -> topo::AtRestBody<f64> {
    let lp = bulge_loop(pts.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect());
    let vp = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(Tol::witness())
        .unwrap();
    let body = sweep::revolve(
        &vp,
        sweep::RevolveAxis {
            origin: Point2::new(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
        },
        sweep::Revolution::Full,
        Tol::witness(),
    )
    .unwrap()
    .body;
    sweep::test_support::finished("the revolve", body, Tol::witness())
}

fn arm(got: &Result<topo::splitting::SplitResult<f64>, topo::splitting::SplitError>) -> String {
    match got {
        Ok(r) => match (&r.above, &r.below) {
            (SplitPart::Empty, SplitPart::Body(_)) => "whole below".into(),
            (SplitPart::Body(_), SplitPart::Empty) => "whole above".into(),
            (SplitPart::Body(_), SplitPart::Body(_)) => "TWO PIECES".into(),
            _ => "empty both".into(),
        },
        Err(e) => {
            let s = format!("{e:?}");
            let s: String = s.chars().take(100).collect();
            s.replace('\n', " ")
        }
    }
}

fn table(name: &str, body: &topo::AtRestBody<f64>, v: Point3<f64>, n0: Vec3<f64>, ws: &[(&str, Vec3<f64>)], cs: &[f64]) {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let eps = band.zero();
    println!("PROBE {name} eps={eps:e} K={}", band.escalate() / eps);
    for (how, w) in ws {
        for &c in cs {
            for sc in [1.0, -1.0] {
                if c == 0.0 && sc < 0.0 {
                    continue;
                }
                let mut row = String::new();
                for s in [1.0, -1.0] {
                    let n = (n0 + *w * (sc * c * eps)).normalize() * s;
                    let plane = topo::test_support::split_plane(v, n, tol);
                    row += &format!(" | n{s:+}: {}", arm(&split(body, &plane, tol)));
                }
                println!("PROBE {name} {how} c={:+}{row}", sc * c);
            }
        }
    }
}

/// A ball of radius 1 cut at y = -0.5, the larger piece: from a vertex of
/// the rim the sphere face's far point is the antipode (2 away), inside the
/// face; its boundary reaches about 1.73. Split through the rim vertex on
/// the seam by a plane turned c·eps off the sphere's tangent plane there.
#[test]
fn review2_a_sphere_cap_near_tangent_at_a_rim_vertex() {
    let tol = Tol::witness();
    let ball = sweep::test_support::finished(
        "the ball",
        sweep::test_support::ball_poled_y(1.0, Vec3::new(0.0, 0.0, 0.0), tol),
        tol,
    );
    let cut = topo::test_support::split_plane(Point3::new(0.0, -0.5, 0.0), Vec3::new(0.0, 1.0, 0.0), tol);
    let r = match split(&ball, &cut, tol) {
        Ok(r) => r,
        Err(e) => {
            println!("PROBE cap: the split takes no sphere face: {}", format!("{e:?}").chars().take(90).collect::<String>());
            return;
        }
    };
    let SplitPart::Body(cap) = r.above else { panic!("no upper piece") };
    let h = 0.75f64.sqrt();
    for (label, v) in [("seam+x", Point3::new(h, -0.5, 0.0)), ("seam-x", Point3::new(-h, -0.5, 0.0))] {
        let n0 = Vec3::new(v.x, v.y, v.z);
        let merid = Vec3::new(-v.y * v.x.signum(), v.x.abs(), 0.0).normalize() * 1.0;
        let rim = Vec3::new(0.0, 0.0, 1.0);
        table(
            &format!("cap@{label}"),
            &cap,
            v,
            n0,
            &[("meridian", merid), ("rim", rim)],
            &[0.0, 1.0, 3.0, 4.5, 4.9, 5.1, 5.3, 5.5, 5.7, 5.9, 6.5, 8.0, 12.0, 50.0],
        );
    }
}

/// A cylinder of radius 1, 100 long, split through an end of its seam
/// ruling by a plane turned c·eps off the tangent plane along the seam:
/// `about` the ruling (the plane holds the ruling; no point of the wall
/// stands more than about 2·c·eps off it), or `along` (the far end of the
/// ruling stands 100·c·eps off).
#[test]
fn review2_a_long_cylinder_grazed_along_its_seam() {
    let cyl = revolved(&[(0.0, 0.0), (1.0, 0.0), (1.0, 100.0), (0.0, 100.0)]);
    for (label, v) in [("y=0", Point3::new(1.0, 0.0, 0.0)), ("y=100", Point3::new(1.0, 100.0, 0.0))] {
        table(
            &format!("cyl@{label}"),
            &cyl,
            v,
            Vec3::new(1.0, 0.0, 0.0),
            &[("about", Vec3::new(0.0, 0.0, 1.0)), ("along", Vec3::new(0.0, 1.0, 0.0))],
            &[0.0, 0.004, 0.05, 0.2, 0.5, 2.0, 12.0],
        );
    }
}

/// **Two walls 100 long hinged on a shared edge 1 long**, through the real
/// doors: a profile with a vertex mid-side, bent in by `k·ε·100/2` (the
/// walls' planes turn `k·ε` about the shared vertical edge and stand
/// `100·k·ε` apart at their far ends), extruded 1 high. What the finish
/// says, what the face-pair door says of each pair of faces it does not
/// read plainly apart, and what a union with a brick far away says (the
/// operand gates alone run).
#[test]
fn review2_two_walls_hinged_on_a_short_edge_through_the_doors() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let eps = band.zero();
    let far = sweep::test_support::finished(
        "the far brick",
        sweep::test_support::brick::<f64>((300.0, 301.0), (0.0, 1.0), (0.0, 1.0), tol),
        tol,
    );
    for height in [1.0, 100.0] {
        for k in [0.0, 0.05, 0.5, -0.5, 0.9, 2.0, 5.0, 50.0] {
            let delta = k * eps * 100.0 / 2.0;
            let pts = [(0.0, 0.0), (100.0, delta), (200.0, 0.0), (200.0, 50.0), (0.0, 50.0)];
            let lp = bulge_loop(pts.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect());
            let label = format!("PROBE walls h={height} k={k} (far ends {}·eps apart)", 100.0 * k);
            let vp = match Profile::new(SketchPlane::xy(), vec![lp]).validate(tol) {
                Ok(vp) => vp,
                Err(e) => {
                    println!("{label}: profile refuses: {}", format!("{e:?}").chars().take(120).collect::<String>());
                    continue;
                }
            };
            let ext = sweep::extrude(
                &vp,
                sweep::Extrusion::Distance { depth: height, side: sweep::ExtrudeSide::Along },
                tol,
            );
            let built = match ext {
                Ok(b) => b.body,
                Err(e) => {
                    println!("{label}: extrude refuses: {}", format!("{e:?}").chars().take(160).collect::<String>());
                    continue;
                }
            };
            let nfaces = built.faces().count();
            let fin = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                sweep::test_support::finished("the slab", built, tol)
            }));
            let Ok(slab) = fin else {
                println!("{label}: {nfaces} faces, NOT FINISHED");
                continue;
            };
            let faces: Vec<_> = slab.faces().map(|(k, _)| k).collect();
            let mut odd = Vec::new();
            for (i, &f) in faces.iter().enumerate() {
                for &g in &faces[i + 1..] {
                    match topo::boolean::carrier_pair_decided(&slab, f, &slab, g, band) {
                        Ok(Ok(topo::boolean::PairVerdict::Apart(_) | topo::boolean::PairVerdict::TwoKinds)) => {}
                        other => odd.push(format!("{other:?}").chars().take(70).collect::<String>()),
                    }
                }
            }
            let u = match topo::union(&slab, &far, tol) {
                Ok(_) => "union answers".to_string(),
                Err(e) => format!("UNION REFUSES {e:?}").chars().take(120).collect(),
            };
            println!("{label}: {nfaces} faces, finished | door, pairs not apart: {odd:?} | {u}");
        }
    }
}

const R2: f64 = std::f64::consts::SQRT_2;

fn cut_obliquely(
    body: &topo::AtRestBody<f64>,
    (p1, p2): (Point3<f64>, Point3<f64>),
    above: bool,
) -> Result<topo::AtRestBody<f64>, String> {
    let d = p2 - p1;
    let m = Vec3::new(d.y, -d.x, 0.0).normalize();
    let plane = topo::test_support::split_plane(p1, m, Tol::witness());
    let r = split(body, &plane, Tol::witness()).map_err(|e| format!("{e:?}"))?;
    match if above { r.above } else { r.below } {
        SplitPart::Body(b) => Ok(b),
        SplitPart::Empty => Err("the apex piece is empty".into()),
    }
}

/// The unit's own sweep fixtures (a cone and a conical pit whose seam
/// ruling is 1 long and whose opposite ruling is about 100), split through
/// the apex by a plane tangent along the LONG ruling: no edge, a divider of
/// the apex's star, whose reach is the corner's arm (1) and whose length in
/// the face is 100. Turned c·eps `along` it, the ruling's far end stands
/// 100·c·eps off the plane.
#[test]
fn review2_a_plane_grazing_the_long_ruling_at_an_apex() {
    let cone = revolved(&[(0.0, 0.0), (75.0, 0.0), (0.0, 75.0)]);
    let apex = Point3::new(0.0, 75.0, 0.0);
    let p1 = apex + Vec3::new(1.0, -1.0, 0.0) * (1.0 / R2);
    let p2 = apex + Vec3::new(-1.0, -1.0, 0.0) * (100.0 / R2);
    match cut_obliquely(&cone, (p1, p2), true) {
        Ok(cone) => table(
            "longruling-cone",
            &cone,
            apex,
            Vec3::new(-1.0, 1.0, 0.0) * (1.0 / R2),
            &[
                ("along", Vec3::new(-1.0, -1.0, 0.0) * (1.0 / R2)),
                ("about", Vec3::new(0.0, 0.0, 1.0)),
            ],
            &[0.0, 0.05, 0.2, 0.5, 0.9, 2.0, 12.0],
        ),
        Err(e) => println!("PROBE longruling-cone: fixture refuses {e:.150}"),
    }
    let block = revolved(&[(0.0, -100.0), (80.0, -100.0), (80.0, 76.0), (75.0, 76.0), (0.0, 1.0)]);
    let apex = Point3::new(0.0, 1.0, 0.0);
    let p1 = apex + Vec3::new(1.0, 1.0, 0.0) * (1.0 / R2);
    let p2 = apex + Vec3::new(-1.0, 1.0, 0.0) * (99.0 / R2);
    match cut_obliquely(&block, (p1, p2), false) {
        Ok(pit) => table(
            "longruling-pit",
            &pit,
            apex,
            Vec3::new(1.0, 1.0, 0.0) * (1.0 / R2),
            &[
                ("along", Vec3::new(-1.0, 1.0, 0.0) * (1.0 / R2)),
                ("about", Vec3::new(0.0, 0.0, 1.0)),
            ],
            &[0.0, 0.05, 0.2, 0.5, 0.9, 2.0, 12.0],
        ),
        Err(e) => println!("PROBE longruling-pit: fixture refuses {e:.150}"),
    }
}

/// The unit's oblique cone, split through the vertex where its seam ruling
/// meets the elliptic rim, by a plane turned c·eps off the cone's tangent
/// plane there. The cone face's boundary holds an ellipse, whose reach from
/// below is sampled, so the face's two reaches differ: `R2_WINDOW` (a list
/// of c, comma-separated) reads the turns between them.
#[test]
fn review2_the_gap_between_the_two_reaches_on_a_finished_face() {
    let cone = revolved(&[(0.0, 0.0), (75.0, 0.0), (0.0, 75.0)]);
    let apex = Point3::new(0.0, 75.0, 0.0);
    let p1 = apex + Vec3::new(1.0, -1.0, 0.0) * (1.0 / R2);
    let p2 = apex + Vec3::new(-1.0, -1.0, 0.0) * (100.0 / R2);
    let cone = match cut_obliquely(&cone, (p1, p2), true) {
        Ok(cone) => cone,
        Err(e) => {
            println!("PROBE gap: fixture refuses {e:.150}");
            return;
        }
    };
    let cs: Vec<f64> = std::env::var("R2_WINDOW")
        .ok()
        .map(|s| s.split(',').map(|x| x.parse().unwrap()).collect())
        .unwrap_or_else(|| vec![0.0, 0.05, 0.099, 0.1, 0.101, 0.105, 0.11, 0.2]);
    table(
        "gap@seam-rim",
        &cone,
        p1,
        Vec3::new(1.0, 1.0, 0.0) * (1.0 / R2),
        &[
            ("along", Vec3::new(1.0, -1.0, 0.0) * (1.0 / R2)),
            ("about", Vec3::new(0.0, 0.0, 1.0)),
        ],
        &cs,
    );
    // The elliptic cap the oblique cut left: a plane face bounded by one
    // ellipse, whose reach from the seam-rim vertex is 100.005 from below
    // (sampled) and 110.37 from above (its cover), by the meter. A plane
    // through that vertex turned c·eps off the cap's own plane about the
    // ellipse's minor direction: between c = 0.0906 and 0.1 the tilt is
    // past the band at the reach from above and in it at the reach from
    // below.
    let d = p2 - p1;
    let m = Vec3::new(d.y, -d.x, 0.0).normalize() * -1.0;
    table(
        "gap@cap",
        &cone,
        p1,
        m,
        &[("along-major", d.normalize())],
        &[0.0, 0.05, 0.085, 0.092, 0.095, 0.098, 0.1005, 0.105, 0.12, 0.5],
    );
    table(
        "gap@far-rim",
        &cone,
        p2,
        Vec3::new(-1.0, 1.0, 0.0) * (1.0 / R2),
        &[
            ("along", Vec3::new(-1.0, -1.0, 0.0) * (1.0 / R2)),
            ("about", Vec3::new(0.0, 0.0, 1.0)),
        ],
        &cs,
    );
}
