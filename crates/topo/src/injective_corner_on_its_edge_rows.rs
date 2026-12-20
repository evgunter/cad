//! Rows of [`super::corner_on_its_edge`]: a plane face's corner presented
//! off the line edge its separator was built through, read in two parts
//! at order zero, and the corners that are read by their value instead.
//!
//! Each fixture is a family over a parameter box, as the engine holds a
//! body at `Sym<Interval>`: edge 1 runs from the origin at an angle
//! `θ ∈ θ₀ ± δ` to vertex 1 at its end. At `δ = 0` it is one member, as a
//! point scalar's body is. The face is the plane `z = 0`; its corner
//! piece at vertex 1 is the cone off edge 1 into the face, its origin
//! edge 1's end placed in the plane's chart, as `present_plane` reads it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::*;
use geom_core::Tol;

const THETA: f64 = 0.4;

fn iv0(x: f64) -> Interval {
    Interval::from_bounds(x, x)
}

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn eps() -> f64 {
    Tol::witness().eps()
}

fn vertex(n: u64) -> VertexKey {
    slotmap::KeyData::from_ffi((1u64 << 32) | n).into()
}

fn edge(n: u64) -> EdgeKey {
    slotmap::KeyData::from_ffi((1u64 << 32) | n).into()
}

/// The plane `z = 0`, its frame's origin at `origin`, off edge 1's
/// line, its first leg held as the enclosure `x·[1 − w, 1 + w]` before
/// the frame squares it.
fn plane_at(origin: (f64, f64), w: f64) -> Surface<Interval> {
    Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(iv0(origin.0), iv0(origin.1), iv0(0.0)),
            Vec3::new(iv0(0.0), iv0(0.0), iv0(1.0)),
            Vec3::new(Interval::from_bounds(1.0 - w, 1.0 + w), iv0(0.0), iv0(0.0)),
        ),
    }
}

/// [`plane_at`] `(−0.5, −1)`, its legs exact.
fn plane() -> Surface<Interval> {
    plane_at((-0.5, -1.0), 0.0)
}

/// Edge 1: the line from `(0, 0, lift)` at the angle `θ₀ ± δ` in the
/// `z = lift` plane, over `t ∈ [0, 1]`, from vertex 2 to vertex 1.
fn edge_one(delta: f64, lift: f64) -> Rim {
    let theta = Interval::from_bounds(THETA - delta, THETA + delta);
    let (s, c) = theta.sin_cos();
    Rim {
        key: edge(1),
        arc: Some((
            Curve3::line(
                Point3::new(iv0(0.0), iv0(0.0), iv0(lift)),
                geom_core::UnitVec3::checked(Vec3::new(c, s, iv0(0.0))),
            ),
            (iv0(0.0), iv0(1.0)),
        )),
        stated: None,
        ends: [vertex(2), vertex(1)],
        uses: Vec::new(),
    }
}

/// The unit in-plane normal of edge 1 at `θ₀`, into the face.
fn across() -> Vec3<f64> {
    Vec3::new(-THETA.sin(), THETA.cos(), 0.0)
}

/// The plane through `rim`, leaned `π/4` out of the face across it
/// ([`through_one_line::plane`]), listing it and its ends.
fn built_through(rim: &Rim) -> (Psi, On) {
    let a = across();
    let m = Vec3::new(a.x, a.y, 1.0).map(iv0);
    let (psi, built) = through_one_line::plane(rim, m).expect("a line edge");
    let on = On {
        edges: vec![rim.key],
        vertices: rim.ends.to_vec(),
        whole: true,
        built: Some(built),
        ..On::default()
    };
    (psi, on)
}

/// The corner piece at vertex 1 on `surface`, its origin `point` placed
/// in the plane's chart, read off `from`; its axes leave into the face,
/// across edge 1 and back along it.
fn corner_piece<'a>(
    surface: &'a Surface<Interval>,
    point: Point3<Interval>,
    from: Option<CornerEdge>,
) -> Presented<'a> {
    let Surface::Plane { frame } = surface else {
        unreachable!("the face is a plane")
    };
    let d = point - frame.origin();
    let o = [d.dot(frame.u_ref()), d.dot(frame.v_ref())];
    let (a, back) = (across(), Vec3::new(-THETA.cos(), -THETA.sin(), 0.0));
    Presented {
        surface,
        map: Map::Affine {
            o,
            a: [iv0(0.1 * a.x), iv0(0.1 * a.y)],
            b: [iv0(0.1 * (a.x + back.x)), iv0(0.1 * (a.y + back.y))],
        },
        x: (0.0, 1.0),
        y: (0.0, 1.0),
        zero: Zero::Point(Side::XLo, Side::YLo, vertex(1)),
        corner: false,
        cache: Cache::default(),
        corner_edge: from,
    }
}

/// Edge 1's end, its corner's point.
fn end_of(rim: &Rim) -> Point3<Interval> {
    let (line, _) = rim.arc.as_ref().unwrap();
    line.eval(iv0(1.0))
}

fn read_on_plane(edge: EdgeKey) -> Option<CornerEdge> {
    Some(CornerEdge {
        edge,
        on_plane: true,
    })
}

/// **A corner presented off the edge its plane was built through reads
/// zero where its value does not**: over a family whose edge turns by
/// `2·10⁻³`, the corner's value under the plane reads about `7·10⁻⁴` wide
/// (the plane's point and normal and the corner each carry the turn),
/// where it is zero at every member. With the corner read off edge 1, which
/// check 5 read on the face's plane, the face is signed; the same plane
/// carrying no provenance reads the value and signs nothing. At one
/// member (`δ = 0`) both sign. Red if the corner off its own edge is read
/// by its value alone.
#[test]
fn a_corner_off_the_edge_its_plane_was_built_through_reads_zero_where_its_value_does_not() {
    let surface = plane();
    for (delta, value_signs) in [(1e-3, false), (0.0, true)] {
        let rim = edge_one(delta, 0.0);
        let (psi, on) = built_through(&rim);
        let p = corner_piece(&surface, end_of(&rim), read_on_plane(edge(1)));
        let value = psi.corner_value(p.corner(Side::XLo, Side::YLo)).unwrap();
        assert_eq!(
            is_zero(value / psi.gradient_norm(), band()),
            value_signs,
            "δ {delta}: the corner's value {value:?} decides zero"
        );
        assert!(
            sign_on(&psi, Some(&on), &p, None, band()).is_some(),
            "δ {delta}: the corner off the plane's own edge is signed"
        );
        let unbuilt = On {
            built: None,
            ..on.clone()
        };
        assert_eq!(
            sign_on(&psi, Some(&unbuilt), &p, None, band()).is_some(),
            value_signs,
            "δ {delta}: with no provenance the corner is read by its value"
        );
    }
}

/// **A plane listing the edge, not built through it, is read by its
/// value** (the must-refuse (b)): the plane built through edge 1, its
/// point moved off the line along the normal by `[0, 10ε]`, so off it
/// by up to `10ε` at some members, listing edge 1 and its ends as a plane
/// built through it does, but carrying no provenance. Its corner is read
/// by its value and refused, at `δ = 10⁻³` and at one member. Red if a
/// plane's along-part is dropped by the keys it lists rather than by how
/// it was built.
#[test]
fn a_plane_listing_the_edge_but_not_built_through_it_is_read_by_its_value() {
    let surface = plane();
    for delta in [1e-3, 0.0] {
        let rim = edge_one(delta, 0.0);
        let (psi, on) = built_through(&rim);
        let Psi::Linear { n, q } = psi else {
            unreachable!("a plane")
        };
        let unit = n * (iv0(1.0) / n.norm());
        let off = Psi::Linear {
            n,
            q: q + unit * Interval::from_bounds(0.0, 10.0 * eps()),
        };
        let listing = On { built: None, ..on };
        let p = corner_piece(&surface, end_of(&rim), read_on_plane(edge(1)));
        assert!(
            sign_on(&off, Some(&listing), &p, None, band()).is_none(),
            "δ {delta}: a plane up to 10ε off the edge's line, listing its keys, is not signed"
        );
    }
}

/// **A corner off its face by more than the band is read by its value**
/// (the must-refuse (c)): edge 1 lifted `3ε` off the face's plane, which
/// check 5 would refuse, here read by a fixture that bypasses it
/// (`on_plane` false). The plane built through the lifted line meets the
/// corner, edge 1's end placed on the face's plane, `3ε` along the
/// normal, about `2.1ε` off it. Refused at `δ = 10⁻³` and at one member.
/// Red if the corner's offset off its face is taken as zero without
/// tier 3's reading of the edge on that plane.
#[test]
fn a_corner_off_its_face_by_more_than_the_band_is_read_by_its_value() {
    let surface = plane();
    for delta in [1e-3, 0.0] {
        let rim = edge_one(delta, 3.0 * eps());
        let (psi, on) = built_through(&rim);
        let unread = Some(CornerEdge {
            edge: edge(1),
            on_plane: false,
        });
        let p = corner_piece(&surface, end_of(&rim), unread);
        assert!(
            sign_on(&psi, Some(&on), &p, None, band()).is_none(),
            "δ {delta}: a corner 3ε off its face, its edge unread on the plane, is not signed"
        );
    }
}

/// **A corner read off the other edge is read by its value** (the
/// must-refuse (d)): the corner at vertex 1 read off edge 2, whose end
/// there stands `2ε` off edge 1's line across the face, as two edges'
/// ends a vertex joins may, each within its band of the vertex. The plane
/// built through edge 1 reads it by its value, `2ε/√2` off, and refuses
/// it, at `δ = 10⁻³` and at one member. Red if the along-part is dropped
/// for a corner whose edge is not the plane's.
#[test]
fn a_corner_read_off_the_other_edge_is_read_by_its_value() {
    let surface = plane();
    for delta in [1e-3, 0.0] {
        let rim = edge_one(delta, 0.0);
        let (psi, on) = built_through(&rim);
        let point = end_of(&rim) + across().map(iv0) * iv0(2.0 * eps());
        let p = corner_piece(&surface, point, read_on_plane(edge(2)));
        assert!(
            sign_on(&psi, Some(&on), &p, None, band()).is_none(),
            "δ {delta}: a corner read off edge 2, 2ε off edge 1's line, is not signed"
        );
    }
}

/// **A frame's departure from orthonormal is read, not assumed** (the
/// frame's slack): the face's frame held as an enclosure, its first leg
/// `x·[1 − w, 1 + w]` before it is squared, as a family's frame is;
/// squared, its legs read about `4·w²` off unit. With `w = 4·10⁻³·√ε`
/// that is about `6·10⁻⁵·ε`. Its origin stands `10⁵` m out, so edge 1's
/// end lies about `1.4·10⁵` m from it, and the chart placement could move
/// the corner by that times the frame's departure, several ε off the
/// edge's line. The corner, read off edge 1 which check 5 read on the
/// plane, is refused, at `δ = 10⁻³` and at one member. The same frame with
/// its origin near the corner signs it, its slack about `10⁻⁴·ε`. Red if
/// the frame is taken as orthonormal without reading it.
#[test]
fn a_corner_placed_through_a_frame_not_read_orthonormal_reads_its_slack() {
    let w = 4e-3 * eps().sqrt();
    for (origin, signs) in [((-1e5, -1e5), false), ((-0.5, -1.0), true)] {
        let surface = plane_at(origin, w);
        for delta in [1e-3, 0.0] {
            let rim = edge_one(delta, 0.0);
            let (psi, on) = built_through(&rim);
            let p = corner_piece(&surface, end_of(&rim), read_on_plane(edge(1)));
            assert_eq!(
                sign_on(&psi, Some(&on), &p, None, band()).is_some(),
                signs,
                "δ {delta}, the frame's origin at {origin:?}: the corner is signed"
            );
        }
    }
}

/// **Every member's corner lies within what the read concedes**: the
/// family of the first row, its edge on the face and lifted `0.5ε` off it
/// (which check 5 reads on the plane), at 41 members across `θ₀ ± 10⁻³`.
/// At each, in `f64`, the member's own plane through its own edge
/// ([`through_one_line::plane`] at the point family), its corner placed
/// through the frame: `|ψ(c)|/|n|` is within the edge's own offset off the
/// face and a rounding, so within ε. And the read in two parts signs the
/// family's corner. Red if the read concedes a member whose corner lies
/// off its plane by more than that.
#[test]
fn every_members_corner_lies_within_what_the_read_concedes() {
    let surface = plane();
    for lift in [0.0, 0.5 * eps()] {
        let family = edge_one(1e-3, lift);
        let (psi, on) = built_through(&family);
        let p = corner_piece(&surface, end_of(&family), read_on_plane(edge(1)));
        assert!(
            sign_on(&psi, Some(&on), &p, None, band()).is_some(),
            "lift {lift:e}: the family's corner is signed"
        );
        for k in 0..=40 {
            let theta = THETA - 1e-3 + 2e-3 * f64::from(k) / 40.0;
            let member = Rim {
                arc: Some((
                    Curve3::line(
                        Point3::new(iv0(0.0), iv0(0.0), iv0(lift)),
                        geom_core::UnitVec3::checked(
                            Vec3::new(theta.cos(), theta.sin(), 0.0).map(iv0),
                        ),
                    ),
                    (iv0(0.0), iv0(1.0)),
                )),
                ..edge_one(0.0, lift)
            };
            let (Psi::Linear { n, q }, _) = built_through(&member) else {
                unreachable!("a plane")
            };
            let end = end_of(&member);
            let placed = Point3::new(end.x, end.y, iv0(0.0));
            let offset = (n.dot(placed - q) / n.norm()).abs();
            assert!(
                offset.hi() <= lift + 1e-15 && offset.hi() <= eps(),
                "θ {theta}: the member's corner is {offset:?} off its plane, lift {lift:e}"
            );
        }
    }
}

/// **A corner read zero whose sector turns through the plane is not
/// signed** (the must-refuse (a)): the corner off edge 1, read zero in two
/// parts, its piece's axes turned with the family so that the axis across
/// the face leaves the plane above it at one end of the box and below it
/// at the other: the face crosses the other face's side at some members.
/// The order-zero read makes the corner a zero; the rates across it,
/// read over the family, hold both signs, so the piece is not signed.
/// Red if a corner read zero in parts is signed without its rates.
#[test]
fn a_corner_read_zero_whose_sector_turns_through_the_plane_is_not_signed() {
    let surface = plane();
    let rim = edge_one(1e-3, 0.0);
    let (psi, on) = built_through(&rim);
    let mut p = corner_piece(&surface, end_of(&rim), read_on_plane(edge(1)));
    let back = Vec3::new(-THETA.cos(), -THETA.sin(), 0.0);
    // The first axis back along edge 1, turned across it by `±0.05`: its
    // part across the face, and so its rate off the plane, holds zero.
    let turn = Interval::from_bounds(-0.05, 0.05);
    let a = across();
    if let Map::Affine { a: first, .. } = &mut p.map {
        *first = [
            iv0(0.1 * back.x) + turn * iv0(0.1 * a.x),
            iv0(0.1 * back.y) + turn * iv0(0.1 * a.y),
        ];
    }
    assert!(
        corner_on_its_edge(&psi, &on, &p, (Side::XLo, Side::YLo), band()),
        "the corner itself is read zero in parts"
    );
    assert!(
        sign_on(&psi, Some(&on), &p, None, band()).is_none(),
        "a piece whose axis turns through the plane over the family is not signed"
    );
}

#[path = "injective_corner_review_probes.rs"]
mod review_probes;
