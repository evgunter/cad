//! **A corner stood in the band's gap of a face, its vertex within the
//! band of it**, for the rows of the lanes that refuse such an end.

use crate::test_support_fixtures::mapped_cube;
use crate::{Body, entity::VertexKey};
use geom_brep::curve_pair::SpanEnd;
use geom_core::{Band, Indeterminate, Point3, Tol, Vec3};

/// The edges' ends off the face, in zero bands: in the gap.
pub(crate) const GAP: f64 = 1.8;

/// The vertex off its edges' ends, towards the face, in zero bands: within
/// the band of them, and of the face.
pub(crate) const OFF: f64 = 0.9;

pub(crate) fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// A place on a face of `B`: a point on it, its outward normal and two
/// tangents, right-handed as `(t1, t2, normal)`.
#[derive(Clone, Copy)]
pub(crate) struct Seat {
    pub(crate) at: Point3<f64>,
    pub(crate) tangents: [Vec3<f64>; 2],
    pub(crate) normal: Vec3<f64>,
}

impl Seat {
    /// The point `(x, y)` along the tangents and `h` out.
    pub(crate) fn point(self, x: f64, y: f64, h: f64) -> Point3<f64> {
        let [t1, t2] = self.tangents;
        self.at + t1 * x + t2 * y + self.normal * h
    }
}

/// `body` with the vertex within `1e-6` of `corner` moved [`OFF`] of the
/// zero band along `towards`, its edges as they stand; the vertex.
pub(crate) fn stood_off(
    body: &mut Body<f64>,
    corner: Point3<f64>,
    towards: Vec3<f64>,
) -> VertexKey {
    let (vertex, p) = body
        .vertex_points()
        .find(|(_, p)| (*p - corner).norm() < 1e-6)
        .expect("a vertex at the corner");
    let at = body.vertices[vertex].point;
    body.points[at] = p + towards * (OFF * band().zero());
    vertex
}

/// Which end of its edges `vertex` is, in the order the sweep reads them.
pub(crate) fn ends_at(body: &Body<f64>, vertex: VertexKey) -> Vec<SpanEnd> {
    body.edges()
        .flat_map(|(_, e)| {
            [(e.he_plus, SpanEnd::Start), (e.he_minus, SpanEnd::Stop)]
                .map(|(he, end)| (body.get_half_edge(he).unwrap().start, end))
        })
        .filter_map(|(v, end)| (v == vertex).then_some(end))
        .collect()
}

/// The reading refused on is the end's own distance from the face,
/// [`GAP`].
pub(crate) fn assert_the_ends_own(what: &str, diag: &Indeterminate) {
    let off = diag.margin.diagnostic_f64_for_error_text().value();
    let zero = band().zero();
    assert!(
        off.is_some_and(|m| (m.abs() - GAP * zero).abs() < 0.05 * zero),
        "{what}: the end's distance, got {off:?}"
    );
}

/// A cube flattened along a diagonal, its corner `corner` nearest the face
/// at `seat` and [`GAP`] off it, and that corner's vertex.
pub(crate) fn flattened_cube(corner: u8, seat: Seat) -> (Body<f64>, VertexKey) {
    let c = [0, 1, 2].map(|i| f64::from((corner >> i) & 1));
    // Inward along the diagonal from the corner, and two square to it.
    let n = Vec3::new(1.0 - 2.0 * c[0], 1.0 - 2.0 * c[1], 1.0 - 2.0 * c[2]) / 3f64.sqrt();
    let r1 = n.cross(Vec3::new(0.3, 0.5, -0.8)).normalize();
    let r2 = n.cross(r1);
    let gap = GAP * band().zero();
    let mut a = mapped_cube::<f64>(
        |x, y, z| {
            let d = Vec3::new(x - c[0], y - c[1], z - c[2]);
            seat.point(0.3 * d.dot(r1), 0.3 * d.dot(r2), gap + 0.04 * d.dot(n))
        },
        Tol::witness(),
    );
    let v = stood_off(&mut a, seat.point(0.0, 0.0, gap), -seat.normal);
    (a, v)
}
