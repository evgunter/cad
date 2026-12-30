//! Bodies opened by the `shell` verb, and what a row checks of one: the
//! opening by its faces, the volume against a hollow added up from the drawing
//! by a road of its own, tier 3 and the mesh.
//!
//! A mesh is asked of every opened body, since an edge through empty space can
//! pass tier 3 and the volume, and cannot be meshed. Metres throughout.

use core::f64::consts::PI;
use geom_core::{Point2, Point3, Tol, Vec3};
use sweep::blend::fillet_edges;
use sweep::test_support::{finished, revolved_about_y};
use topo::{
    AtRestBody, Body, EdgeKey, FaceKey, Opening, OpeningMode, ShellError, Shelled, SquareEndBar,
};

/// `body` opened at `faces`, its walls ending as `mode` says.
pub fn open(
    body: &AtRestBody<f64>,
    faces: &[FaceKey],
    t: f64,
    mode: OpeningMode,
) -> Result<Shelled<f64>, ShellError<f64>> {
    let opening = Opening::of_list(faces.to_vec(), mode).expect("an opened face");
    topo::shell_open(
        body,
        t,
        &opening,
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    )
}

/// The volume of `body`, and the width it is known to.
pub fn volume(body: &AtRestBody<f64>, what: &str) -> (f64, f64) {
    let tol = Tol::witness();
    let got = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap_or_else(|e| panic!("{what}: {e:?}"))
        .enclosure;
    (got.volume, got.volume_pad)
}

/// `body` opens at `faces` with its walls ending square: one valid shell, of
/// its own volume less `hollow`, which meshes.
pub fn opens(
    what: &str,
    body: &AtRestBody<f64>,
    faces: &[FaceKey],
    t: f64,
    hollow: f64,
) -> Shelled<f64> {
    let tol = Tol::witness();
    let cup = open(body, faces, t, OpeningMode::SquareToWall)
        .unwrap_or_else(|e| panic!("{what}: {e} {e:?}"));
    assert_eq!(
        topo::validate_geometric(&cup.body, tol),
        Ok(()),
        "{what}: tier 3"
    );
    assert_eq!(cup.body.shells().count(), 1, "{what}: one shell");
    let (got, pad) = volume(&cup.body, what);
    let (whole, _) = volume(body, what);
    let want = whole - hollow;
    assert!(
        (got - want).abs() <= 1e-9 * want + pad,
        "{what}: got {got} (pad {pad}), want {want}",
    );
    let mesh = mesh::tessellate(&cup.body, 1e-3, tol).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    assert_eq!(
        mesh::validate::check_mesh(&mesh),
        Ok(()),
        "{what}: the mesh"
    );
    cup
}

/// The flat face of `body` whose outward normal is `n`, farthest along it.
pub fn facing(body: &AtRestBody<f64>, n: Vec3<f64>) -> FaceKey {
    let far = |face: FaceKey| match body.face_surface(face) {
        Ok(geom::Surface::Plane { frame }) => {
            let out = body.get_face(face).unwrap().sense.signed(frame.axis());
            (out.dot(n) > 1.0 - 1e-9).then(|| (frame.origin() - Point3::origin()).dot(n))
        }
        _ => None,
    };
    body.faces()
        .filter_map(|(face, _)| Some((face, far(face)?)))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .expect("a flat face that way")
        .0
}

/// `body` with the edges that `takes` picks by their ends rounded at `r`.
pub fn rounded(
    body: &AtRestBody<f64>,
    r: f64,
    takes: impl Fn(Point3<f64>, Point3<f64>) -> bool,
) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let at = |v| body.vertex_points().find(|(k, _)| *k == v).unwrap().1;
    let edges: Vec<EdgeKey> = body
        .edges()
        .map(|(k, _)| k)
        .filter(|&e| {
            let (a, b) = body.edge_vertices(e).unwrap();
            takes(at(a), at(b))
        })
        .collect();
    let round = fillet_edges(body, &edges, r, tol).expect("the edges round");
    finished("the rounded body", Body::clone(&round.body), tol)
}

/// The volume of the block `[w, d, h]` with every edge rounded at `r`.
pub fn all_round([w, d, h]: [f64; 3], r: f64) -> f64 {
    let [a, b, c] = [w, d, h].map(|x| x - 2.0 * r);
    a * b * c
        + 2.0 * r * (a * b + b * c + c * a)
        + PI * r * r * (a + b + c)
        + 4.0 / 3.0 * PI * r.powi(3)
}

/// The volume that an outline of `(r, z)` sweeps round the axis, through
/// `angle`.
pub fn swept(outline: &[(f64, f64)], angle: f64) -> f64 {
    let next = outline.iter().cycle().skip(1);
    let ring = |(a, b): (&(f64, f64), &(f64, f64))| {
        (a.0 * a.0 + a.0 * b.0 + b.0 * b.0) * (b.1 - a.1) / 6.0
    };
    angle * outline.iter().zip(next).map(ring).sum::<f64>()
}

/// `outline` of `(r, y)` and bulges, turned once round `y`.
pub fn turned(outline: &[(f64, f64, f64)]) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let outline = outline.iter().map(|&(x, y, b)| (Point2::new(x, y), b));
    let body = revolved_about_y(outline.collect(), sweep::Revolution::Full, tol);
    finished("the turned body", body, tol)
}

/// The integral of `f` over `[a, b]`, by Simpson's rule.
pub fn integral(f: impl Fn(f64) -> f64, a: f64, b: f64) -> f64 {
    const N: u32 = 2_000;
    let h = (b - a) / f64::from(N);
    let weight = |i| match i {
        0 | N => 1.0,
        i if i % 2 == 1 => 4.0,
        _ => 2.0,
    };
    let sum: f64 = (0..=N).map(|i| weight(i) * f(a + h * f64::from(i))).sum();
    sum * h / 3.0
}

/// `body` refuses to open square at `faces`, for `why`.
pub fn refuses(what: &str, body: &AtRestBody<f64>, faces: &[FaceKey], t: f64, why: SquareEndBar) {
    match open(body, faces, t, OpeningMode::SquareToWall) {
        Err(ShellError::NoSquareEnd { why: said, .. }) => assert_eq!(said, why, "{what}"),
        other => panic!("{what}: {other:?}"),
    }
}
