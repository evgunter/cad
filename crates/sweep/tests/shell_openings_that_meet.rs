//! **Openings of several faces that share an edge**: the edge bounds no wall,
//! and is gone from the opened body.
//!
//! Each hollow is added up from the drawing. Metres throughout.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol, Vec3};
use sweep::test_support::{finished, prism};
use topo::{AtRestBody, FaceKey, Opening, OpeningMode, ShellError, Shelled};

fn open(
    body: &AtRestBody<f64>,
    faces: &[FaceKey],
    t: f64,
    mode: OpeningMode,
) -> Result<Shelled<f64>, ShellError<f64>> {
    let opening = Opening::of_list(faces.to_vec(), mode).expect("an opened face");
    let one = geom_core::WorkAllowance::ONE;
    topo::shell_open(body, t, &opening, Tol::witness(), one)
}

fn volume(body: &AtRestBody<f64>, what: &str) -> (f64, f64) {
    let tol = Tol::witness();
    let got = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap_or_else(|e| panic!("{what}: {e:?}"))
        .enclosure;
    (got.volume, got.volume_pad)
}

/// `body` opens at `faces`: one valid shell of `want`, which meshes.
fn opens(
    what: &str,
    body: &AtRestBody<f64>,
    faces: &[FaceKey],
    t: f64,
    mode: OpeningMode,
    want: f64,
) -> Shelled<f64> {
    let tol = Tol::witness();
    let what = format!("{what}, {mode}");
    let cup = open(body, faces, t, mode).unwrap_or_else(|e| panic!("{what}: {e} {e:?}"));
    assert_eq!(topo::validate_geometric(&cup.body, tol), Ok(()), "{what}");
    assert_eq!(cup.body.shells().count(), 1, "{what}: one shell");
    let (got, pad) = volume(&cup.body, &what);
    assert!(
        (got - want).abs() <= 1e-9 * want + pad,
        "{what}: got {got} (pad {pad}), want {want}",
    );
    let mesh = mesh::tessellate(&cup.body, 1e-3, tol).unwrap_or_else(|e| panic!("{what}: {e:?}"));
    assert_eq!(mesh::validate::check_mesh(&mesh), Ok(()), "{what}");
    cup
}

/// The face that looks along `n`.
fn facing(body: &AtRestBody<f64>, n: Vec3<f64>) -> FaceKey {
    let looks = |face: FaceKey| match body.face_surface(face) {
        Ok(geom::Surface::Plane { frame }) => {
            let out = body.get_face(face).unwrap().sense.signed(frame.axis());
            out.dot(n) > 1.0 - 1e-9
        }
        _ => false,
    };
    let hits: Vec<FaceKey> = (body.faces().map(|(face, _)| face))
        .filter(|&face| looks(face))
        .collect();
    let [face] = hits[..] else {
        panic!("one face looks that way: {hits:?}")
    };
    face
}

/// A box opened at two, three and four of its faces, each beside the next.
#[test]
fn a_box_opens_at_faces_that_share_edges() {
    let tol = Tol::witness();
    let (l, h, w, t) = (6.0, 3.0, 4.0, 0.2);
    let outline = [(0.0, 0.0), (l, 0.0), (l, h), (0.0, h)];
    let outline = outline.map(|(x, y)| (Point2::new(x, y), 0.0)).to_vec();
    let body = finished("the box", prism(outline, w, tol), tol);
    let [x, y, z] = [Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z()];
    let [right, top, front] = [x, y, z].map(|out| facing(&body, out));
    let back = facing(&body, -z);
    let solid = l * h * w;
    for mode in [OpeningMode::Flat, OpeningMode::Square] {
        let two = solid - (l - 2.0 * t) * (h - t) * (w - t);
        opens("top and front", &body, &[top, front], t, mode, two);
        opens("front and top", &body, &[front, top], t, mode, two);
        let three = solid - (l - t) * (h - t) * (w - t);
        opens("a corner", &body, &[top, front, right], t, mode, three);
        let four = solid - (l - t) * (h - t) * w;
        opens("an L", &body, &[top, front, right, back], t, mode, four);
    }
}
