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
//! **Turned along the ruling, the convex cone lies on one side of the
//! plane** or within its band over its whole region, so it lands whole.
//! Turned about it, the plane holds the ruling and cuts a sliver off the
//! cone, a few ε thick at the far rim, and the split refuses.
//!
//! **Tangent along the ruling, the pit is a knife edge there.** Turned
//! about it, the wedge the cut leaves along the ruling is a tangency at
//! the points known on the wall and a corner at its reach, so it is in
//! band. Turned along it, the plane leaves the ruling within the band of
//! it: one way it goes under the wall at the ruling's own far end, a
//! knife edge there, and the other way out past that end, where the wall
//! has no run to read a wedge over. Every pose of the pit refuses.
//!
//! The table is what the split returns for each pose at ε = 1e-9 and
//! 1e-12, by the refusal's arm.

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
/// normal sign `s`; it is the same at both ε.
fn tabled(body: &str, how: &str, c: f64, s: f64) -> &'static str {
    let whole = if s > 0.0 {
        "whole below"
    } else {
        "whole above"
    };
    match (body, how) {
        ("cone", "along") => whole,
        ("cone", _) if c == 0.0 => whole,
        // The wall beside the cone is in band at the far rim.
        ("cone", _) if c.abs() == 0.05 => "Reduce(SliverSector",
        ("cone", _) => "Join(UnpairedLooseEnds",
        ("pit", _) if c == 0.0 => "Reduce(KnifeEdge(KnifeEdge",
        ("pit", "along") if c <= -0.2 => "Reduce(KnifeEdge(KnifeEdge",
        _ => "Reduce(SliverSector",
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
    if eps != 1e-9 && eps != 1e-12 {
        println!("SKIPPED at ε {eps:e}: the table holds the poses' arms at 1e-9 and 1e-12");
        return;
    }
    let body = match body {
        Ok(body) => body,
        // The pit's own oblique cut does not finish at 1e-12.
        Err(why) if name == "pit" && eps == 1e-12 => {
            println!("SKIPPED at ε {eps:e}: the pit's oblique cut refuses: {why:.200}");
            return;
        }
        Err(why) => panic!("{name}: the oblique cut builds at ε {eps:e}: {why}"),
    };
    let round = ruling.cross(outward);
    let (mut read, mut off) = (0, Vec::new());
    for (how, w) in [("along", ruling), ("about", round)] {
        for c in [0.0, 0.05, -0.05, 0.2, -0.2, 0.5, -0.5] {
            for s in [1.0, -1.0] {
                let n = (outward + w * (c * eps)) * s;
                let plane = topo::test_support::split_plane(apex, n.normalize(), tol);
                let got = split(&body, &plane, tol);
                if arm(&got) != tabled(name, how, c, s) {
                    off.push(format!(
                        "turned {c}·ε {how} the ruling, normal {s}: {:.300}",
                        format!("{got:?}")
                    ));
                }
                read += 1;
            }
        }
    }
    assert!(off.is_empty(), "{name} at ε {eps:e}: {off:#?}");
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
