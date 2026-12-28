//! **A plane grazing a cone along a short ruling at its apex is read at
//! that ruling's reach, whatever the face's.**
//!
//! A cone face whose rulings at the apex differ in length: the revolve's
//! seam ruling is cut to 1 long and the opposite one to about 100 (an
//! oblique first split). A convex cone, and a conical pit in a cylinder.
//! The second split passes through the apex, tangent along the short
//! ruling and turned `c·ε` off tangent, either way and under either
//! normal: `along`, about the in-plane line normal to the ruling (the
//! ruling's offset grows along it), or `about`, about the ruling itself
//! (the plane holds the ruling).
//!
//! The split's graze at an apex is used along the ruling (the section
//! does not run along it; a wall bending away from its material there is
//! a knife edge), so it is levered at the ruling's reach, 1, and not at
//! the face's, 100. On the pit every pose but the four in the band at
//! that reach refuses as a knife edge.
//!
//! The table is what the split returns for each pose at ε = 1e-9 and
//! 1e-12, by the refusal's arm. It pins the door's outcomes, not their
//! merit: the convex cone's refusals off `c = 0` are of bodies with an
//! answer.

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

/// The piece of `body` holding the apex after the plane through `p1` and
/// `p2` (in the xy plane, along z) cuts it: the side `above` names.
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

/// The convex cone (apex at `(0, 75, 0)`, half-angle π/4, seam ruling at
/// `+x`), its seam ruling 1 long and the opposite one 100.
fn oblique_cone() -> Result<topo::AtRestBody<f64>, String> {
    let cone = revolved(&[(0.0, 0.0), (75.0, 0.0), (0.0, 75.0)]);
    let apex = Point3::new(0.0, 75.0, 0.0);
    let p1 = apex + Vec3::new(1.0, -1.0, 0.0) * (1.0 / R2);
    let p2 = apex + Vec3::new(-1.0, -1.0, 0.0) * (100.0 / R2);
    cut_obliquely(&cone, (p1, p2), true)
}

/// A conical pit (apex at `(0, 1, 0)`) in a cylinder, its seam ruling 1
/// long and the opposite one about 100.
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
    cut_obliquely(&block, (p1, p2), false)
}

/// What the split returned, by its arm.
fn arm(got: &Result<topo::splitting::SplitResult<f64>, topo::splitting::SplitError>) -> String {
    match got {
        Ok(r) => match (&r.above, &r.below) {
            (SplitPart::Empty, SplitPart::Body(_)) => "whole below".into(),
            (SplitPart::Body(_), SplitPart::Empty) => "whole above".into(),
            _ => "two pieces".into(),
        },
        Err(e) => {
            let s = format!("{e:?}");
            let end = s.find([' ', '{']).unwrap_or(s.len());
            s[..end].trim_end_matches('(').to_string()
        }
    }
}

/// The arm the table holds for `body` in pose `how` at turn `c` under
/// normal sign `s`.
fn tabled(body: &str, how: &str, c: f64, s: f64) -> &'static str {
    let in_band = c.abs() == 0.05;
    match (body, how) {
        ("cone", _) if c == 0.0 => {
            if s > 0.0 {
                "whole below"
            } else {
                "whole above"
            }
        }
        ("cone", "along") => "Reduce(SliverSector",
        ("cone", _) if in_band => "Reduce(SliverSector",
        ("cone", _) => "Join(UnpairedCrossings",
        ("pit", "about") if in_band => "Reduce(SliverSector",
        _ => "Reduce(KnifeEdge(KnifeEdge",
    }
}

/// Reads every pose of `name`'s table: `body` split through `apex`,
/// tangent along `ruling` (the cone's outward normal there `outward`).
fn reads_its_table(
    name: &str,
    body: Result<topo::AtRestBody<f64>, String>,
    (apex, ruling, outward): (Point3<f64>, Vec3<f64>, Vec3<f64>),
) {
    let tol = Tol::witness();
    let eps = Band::linear(tol).unwrap().zero();
    if eps != 1e-9 && eps != test_utils::least_eps() {
        println!("SKIPPED at ε {eps:e}: the table holds the poses' arms at 1e-9 and 1e-12");
        return;
    }
    let body = match body {
        Ok(body) => body,
        // The pit's own oblique cut does not finish at 1e-12.
        Err(why) if name == "pit" && eps == test_utils::least_eps() => {
            println!("SKIPPED at ε {eps:e}: the pit's oblique cut refuses: {why:.200}");
            return;
        }
        Err(why) => panic!("{name}: the oblique cut builds at ε {eps:e}: {why}"),
    };
    let round = ruling.cross(outward);
    let mut read = 0;
    for (how, w) in [("along", ruling), ("about", round)] {
        for c in [0.0, 0.05, -0.05, 0.2, -0.2, 0.5, -0.5] {
            for s in [1.0, -1.0] {
                let n = (outward + w * (c * eps)) * s;
                let plane = topo::test_support::split_plane(apex, n.normalize(), tol);
                let got = split(&body, &plane, tol);
                assert_eq!(
                    arm(&got),
                    tabled(name, how, c, s),
                    "{name}, turned {c}·ε {how} the ruling, normal {s}, at ε {eps:e}: {:.300}",
                    format!("{got:?}")
                );
                read += 1;
            }
        }
    }
    assert_eq!(read, 28, "every pose of the table is read");
}

#[test]
fn a_plane_grazing_a_convex_cones_short_ruling_reads_the_ruling() {
    reads_its_table(
        "cone",
        oblique_cone(),
        (
            Point3::new(0.0, 75.0, 0.0),
            Vec3::new(1.0, -1.0, 0.0) * (1.0 / R2),
            Vec3::new(1.0, 1.0, 0.0) * (1.0 / R2),
        ),
    );
}

#[test]
fn a_plane_grazing_a_conical_pits_short_ruling_is_a_knife_edge() {
    reads_its_table(
        "pit",
        oblique_pit(),
        (
            Point3::new(0.0, 1.0, 0.0),
            Vec3::new(1.0, 1.0, 0.0) * (1.0 / R2),
            Vec3::new(-1.0, 1.0, 0.0) * (1.0 / R2),
        ),
    );
}

/// **A plane that grazes the pit along a ruling with no edge is a knife edge at the
/// apex.** The ruling is the one opposite the seam, 99 long where the seam, the
/// corner's arm, is 1. Turned `0.5·ε` along it the plane stands `50ε` off the wall at
/// the rim, where nothing reads it as touching. Red where the plane's extremal
/// ruling inside the corner is not read with its edges.
#[test]
fn a_plane_grazing_a_pit_between_its_seams_is_a_knife_edge_at_the_apex() {
    use topo::splitting::{KnifeEdgeSite, SplitError, SplitReduceError};
    let tol = Tol::witness();
    let eps = Band::linear(tol).unwrap().zero();
    if eps == test_utils::least_eps() {
        println!("SKIPPED at ε {eps:e}: the pit's oblique cut refuses");
        return;
    }
    let body = oblique_pit().unwrap_or_else(|why| panic!("the oblique cut: {why}"));
    let apex = Point3::new(0.0, 1.0, 0.0);
    let ruling = Vec3::new(-1.0, 1.0, 0.0) * (1.0 / R2);
    let outward = Vec3::new(1.0, 1.0, 0.0) * (1.0 / R2);
    for c in [0.0, 0.5, -0.5] {
        for sign in [1.0, -1.0] {
            let n = (outward + ruling * (c * eps)) * sign;
            let plane = topo::test_support::split_plane(apex, n.normalize(), tol);
            let got = split(&body, &plane, tol);
            let Err(SplitError::Reduce(SplitReduceError::KnifeEdge(knife))) = &got else {
                panic!("turned {c}·ε, normal {sign}: {got:?}")
            };
            let KnifeEdgeSite::Vertex(at) = knife.at else {
                panic!("turned {c}·ε, normal {sign}: {knife:?}")
            };
            let point = body.vertex_points().find(|&(v, _)| v == at);
            let off = (point.expect("a vertex of the pit").1 - apex).norm();
            assert!(
                off < 1e-6,
                "turned {c}·ε, normal {sign}: {off} off the apex"
            );
        }
    }
}
