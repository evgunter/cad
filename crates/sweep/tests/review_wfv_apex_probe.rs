//! Review probe for PR 7931 (C6): a cone face whose rulings at the apex
//! differ in length (1 and about 100), split through its apex by a plane
//! tangent along the short ruling (the revolve's seam) turned `c·ε`:
//! `along` turns it about the in-plane line normal to the ruling (the
//! ruling's offset grows along it), `about` turns it about the ruling
//! (the plane holds the ruling). A convex cone and a conical pit
//! (a socket). Diagnostic: prints what the public split door returns.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point2, Point3, Tol, Vec2, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use topo::splitting::{SplitPart, split};

const R2: f64 = std::f64::consts::SQRT_2;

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

fn part(p: &SplitPart<f64>) -> String {
    match p.body() {
        None => "Empty".into(),
        Some(b) => {
            let v = topo::mass_properties(
                b,
                Tol::witness(),
                topo::test_support::pinned_resolution(Tol::witness()),
            )
            .ok()
            .and_then(|m| m.met().ok().map(|m| m.volume));
            let b: &topo::Body<f64> = b;
            format!("Body(faces {}, vol {v:?})", b.faces().count())
        }
    }
}

/// The convex cone (apex at (0, 75, 0), half-angle π/4, seam ruling at +x)
/// cut so its seam ruling is 1 long and the opposite one 100: the apex
/// piece, finished.
fn oblique_cone() -> Result<topo::AtRestBody<f64>, String> {
    let cone = revolved(&[(0.0, 0.0), (75.0, 0.0), (0.0, 75.0)]);
    let apex = Point3::new(0.0, 75.0, 0.0);
    let p1 = apex + Vec3::new(1.0, -1.0, 0.0) * (1.0 / R2);
    let p2 = apex + Vec3::new(-1.0, -1.0, 0.0) * (100.0 / R2);
    let d = p2 - p1;
    let m = Vec3::new(d.y, -d.x, 0.0).normalize();
    let plane = topo::test_support::split_plane(p1, m, Tol::witness());
    let r = split(&cone, &plane, Tol::witness()).map_err(|e| format!("{e:?}"))?;
    match r.above {
        SplitPart::Body(b) => Ok(b),
        SplitPart::Empty => Err("the apex piece is not above".into()),
    }
}

/// A conical pit (apex at (0, 1, 0)) in a cylinder, its top cut so the
/// pit's seam ruling is 1 long and the opposite one about 100.
fn oblique_pit() -> Result<topo::AtRestBody<f64>, String> {
    let block = revolved(&[
        (0.0, -100.0),
        (80.0, -100.0),
        (80.0, 76.0),
        (75.0, 76.0),
        (0.0, 1.0),
    ]);
    let apex = Point3::new(0.0, 1.0, 0.0);
    let p1 = apex + Vec3::new(1.0, 1.0, 0.0) * (1.0 / R2);
    let p2 = apex + Vec3::new(-1.0, 1.0, 0.0) * (99.0 / R2);
    let d = p2 - p1;
    let m = Vec3::new(d.y, -d.x, 0.0).normalize();
    let plane = topo::test_support::split_plane(p1, m, Tol::witness());
    let r = split(&block, &plane, Tol::witness()).map_err(|e| format!("{e:?}"))?;
    match r.below {
        SplitPart::Body(b) => Ok(b),
        SplitPart::Empty => Err("the pit's piece is not below".into()),
    }
}

#[test]
fn probe_apex_unequal_rulings() {
    let tol = Tol::witness();
    let eps = Band::linear(tol).unwrap().zero();
    for (name, body, apex, ruling, outward) in [
        (
            "cone",
            oblique_cone(),
            Point3::new(0.0, 75.0, 0.0),
            Vec3::new(1.0, -1.0, 0.0) * (1.0 / R2),
            Vec3::new(1.0, 1.0, 0.0) * (1.0 / R2),
        ),
        (
            "pit",
            oblique_pit(),
            Point3::new(0.0, 1.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0) * (1.0 / R2),
            Vec3::new(-1.0, 1.0, 0.0) * (1.0 / R2),
        ),
    ] {
        let body = match body {
            Ok(b) => b,
            Err(e) => {
                println!(
                    "PROBE apex {name} eps={eps:e} FIXTURE {}",
                    &e[..e.len().min(300)]
                );
                continue;
            }
        };
        let round = ruling.cross(outward);
        for (how, w) in [("along", ruling), ("about", round)] {
            for c in [0.0, 0.05, -0.05, 0.5, -0.5, 0.2, -0.2] {
                for s in [1.0, -1.0] {
                    let n = (outward + w * (c * eps)) * s;
                    let plane = topo::test_support::split_plane(apex, n.normalize(), tol);
                    let got = match split(&body, &plane, tol) {
                        Ok(r) => format!("Ok(above {}, below {})", part(&r.above), part(&r.below)),
                        Err(e) => {
                            let s = format!("{e:?}");
                            format!("Err({})", &s[..s.len().min(240)])
                        }
                    };
                    println!("PROBE apex {name} {how} eps={eps:e} c={c} s={s} : {got}");
                }
            }
        }
    }
}
