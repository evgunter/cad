//! Rows of [`corner_on_its_anchor`]: a plane face's corner spelled from
//! the cell its separator is anchored on (a line edge's end or the stored
//! vertex), read by its parts at order zero; a corner spelled from the
//! shared edge's end under the vertex's plane, read by the composed sum
//! of its recorded residuals; and the corners that are read by their
//! value instead.
//!
//! Each fixture of the first rows is a family over a parameter box, as
//! the engine holds a body at `Sym<Interval>`: edge 1 runs from the
//! origin at an angle `θ ∈ θ₀ ± δ` to vertex 1 at its end. At `δ = 0` it
//! is one member, as a point scalar's body is. The face is the plane
//! `z = 0`; its corner piece at vertex 1 is the cone off edge 1 into the
//! face, its origin edge 1's end placed in the plane's chart, as
//! `present_plane` reads it. Whether edge 1 is on the face's plane is
//! check 5's own answer ([`checked`]). The last rows read a corner
//! through `present_plane` and `planes_through`, and run tier 3's chain on
//! a body: its records kept, read into a face's facts, and read at the
//! corner. One asks the embedding question of a body whose corners move.

use super::*;
use geom_core::Tol;

const THETA: f64 = 0.4;

fn eps() -> f64 {
    Tol::witness().eps()
}

/// The plane `z = 0`, its frame's origin at `origin`, off edge 1's
/// line, its first leg `x` turned in the plane through `[−w, w]`.
fn plane_at(origin: (f64, f64), w: f64) -> Surface<Interval> {
    Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(iv0(origin.0), iv0(origin.1), iv0(0.0)),
            Vec3::new(iv0(0.0), iv0(0.0), iv0(1.0)),
            Vec3::new(iv0(1.0), Interval::from_bounds(-w, w), iv0(0.0)),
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
        arc: Some(RunEdge::new(
            Curve3::line(
                Point3::new(iv0(0.0), iv0(0.0), iv0(lift)),
                geom_core::UnitVec3::along(Vec3::new(c, s, iv0(0.0))),
            ),
            (iv0(0.0), iv0(1.0)),
        )),
        stated: None,
        ends: [vertex(2), vertex(1)],
        tied_ends: false,
        uses: Vec::new(),
        pair_chart: Default::default(),
        plane_image: super::super::PlaneImage::default(),
    }
}

/// The unit in-plane normal of edge 1 at `θ₀`, into the face.
fn across() -> Vec3<f64> {
    Vec3::new(-THETA.sin(), THETA.cos(), 0.0)
}

/// The plane through `rim`, leaned `π/4` out of the face across it
/// ([`anchored::Anchored::through`]), listing it and its ends.
fn built_through(rim: &Rim) -> (anchored::Anchored, On) {
    let a = across();
    leaned(rim, Vec3::new(a.x, a.y, 1.0).map(iv0))
}

/// The plane through `rim` along `m`, less its part along the line.
fn leaned(rim: &Rim, m: Vec3<Interval>) -> (anchored::Anchored, On) {
    let plane = anchored::Anchored::through(rim, |_| Some(m)).expect("a line edge");
    let on = On {
        edges: vec![rim.key],
        vertices: rim.ends.to_vec(),
        whole: true,
        ..On::default()
    };
    (plane, on)
}

/// **`rim` as check 5 reads it on the face `surface`**
/// ([`crate::validate::edge_on_plane`]), kept as tier 3 keeps it and
/// read into the face's facts as the question does ([`Facts::of`]).
fn checked(rim: &Rim, surface: &Surface<Interval>) -> Origin {
    let mut kept = crate::Tier3Facts::<Interval>::default();
    let (carrier, (t0, t1)) = rim.over().expect("a carrier");
    let finding = crate::validate::edge_on_plane(
        &mut kept,
        (face(1), rim.key),
        carrier,
        (*t0, *t1),
        surface,
        band(),
    );
    let facts = Facts::of(
        &crate::rest_facts::FaceFacts::of(&kept, face(1), [rim.key], []),
        std::slice::from_ref(rim),
        &BTreeMap::new(),
        &Default::default(),
    );
    let held = facts.on_plane.get(&rim.key);
    assert_eq!(
        held.is_some(),
        finding.is_none(),
        "kept where check 5 finds nothing"
    );
    Origin {
        at: anchored::Anchor::Through(rim.key),
        on_plane: held.is_some(),
        held: held.copied().flatten(),
        pin: None,
        // These rows place the origin by hand: the round trip reads them.
        end: None,
    }
}

/// The corner piece at vertex 1 on `surface`, its origin `point` placed
/// in the plane's chart, read off `from`; its axes leave into the face,
/// across edge 1 and back along it.
fn corner_piece<'a>(
    surface: &'a Surface<Interval>,
    point: Point3<Interval>,
    from: Origin,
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
        zero: Zero::Point(Side::XLo, Side::YLo, CornerAt::built_at(vertex(1))),
        corner: false,
        dip: iv0(0.0),
        cache: Cache::default(),
        origin: Some(from),
    }
}

/// Edge 1's end, its corner's point.
fn end_of(rim: &Rim) -> Point3<Interval> {
    let (line, _) = rim.over().unwrap();
    line.eval(iv0(1.0))
}

/// **A corner presented off the edge its plane was built through reads
/// zero where its value does not**: over a family whose edge turns by
/// `2·10⁻³`, the corner's value under the plane reads about `7·10⁻⁴` wide
/// (the plane's point and normal and the corner each carry the turn),
/// where it is zero at every member. With the corner read off edge 1, which
/// check 5 reads on the face's plane, the face is signed; the same plane
/// claiming nothing ([`anchored::Anchored::bare`]) reads the value and
/// signs nothing. At one member (`δ = 0`) both sign. Red if the corner off
/// its own edge is read by its value alone, or check 5's reading does not
/// reach the face's facts.
#[test]
fn a_corner_off_the_edge_its_plane_was_built_through_reads_zero_where_its_value_does_not() {
    let surface = plane();
    for (delta, value_signs) in [(1e-3, false), (0.0, true)] {
        let rim = edge_one(delta, 0.0);
        let (plane, on) = built_through(&rim);
        let psi = Psi::Anchored(plane);
        let p = corner_piece(&surface, end_of(&rim), checked(&rim, &surface));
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
        assert_eq!(
            sign_on(&plane.bare(), Some(&on), &p, None, band()).is_some(),
            value_signs,
            "δ {delta}: with no claim the corner is read by its value"
        );
    }
}

/// **A plane listing the edge, not built through it, is read by its
/// value** (the must-refuse (b)): the plane built through edge 1, its
/// point moved off the line along the normal by `[0, 10ε]`, so off it
/// by up to `10ε` at some members, listing edge 1 and its ends as a plane
/// built through it does. The moved plane is a new value and holds no
/// claim: an [`anchored::Anchored`]'s plane cannot be re-paired with
/// its claim. Its corner is read by its value and refused, at
/// `δ = 10⁻³` and at one member. Red if a plane's along-part is dropped
/// by the keys it lists rather than by how it was built.
#[test]
fn a_plane_listing_the_edge_but_not_built_through_it_is_read_by_its_value() {
    let surface = plane();
    for delta in [1e-3, 0.0] {
        let rim = edge_one(delta, 0.0);
        let (plane, listing) = built_through(&rim);
        let Psi::Linear { n, q } = plane.bare() else {
            unreachable!("a plane")
        };
        let unit = n * (iv0(1.0) / n.norm());
        let off = Psi::Linear {
            n,
            q: q + unit * Interval::from_bounds(0.0, 10.0 * eps()),
        };
        let p = corner_piece(&surface, end_of(&rim), checked(&rim, &surface));
        assert!(
            sign_on(&off, Some(&listing), &p, None, band()).is_none(),
            "δ {delta}: a plane up to 10ε off the edge's line, listing its keys, is not signed"
        );
    }
}

/// **A corner off its face by more than ε is read by its value** (the
/// must-refuse (c)): edge 1 lifted `3ε` off the face's plane, which check
/// 5 refuses. The plane built through the lifted line meets the corner,
/// edge 1's end placed on the face's plane, `3ε` along the normal, about
/// `2.1ε` off it. Refused at `δ = 10⁻³` and at one member. Red if the
/// corner's offset off its face is taken as zero without tier 3's reading
/// of the edge on that plane.
#[test]
fn a_corner_off_its_face_by_more_than_the_band_is_read_by_its_value() {
    let surface = plane();
    for delta in [1e-3, 0.0] {
        let rim = edge_one(delta, 3.0 * eps());
        let (plane, on) = built_through(&rim);
        let from = checked(&rim, &surface);
        assert!(!from.on_plane, "δ {delta}: check 5 refuses the lifted edge");
        let p = corner_piece(&surface, end_of(&rim), from);
        assert!(
            sign_on(&Psi::Anchored(plane), Some(&on), &p, None, band()).is_none(),
            "δ {delta}: a corner 3ε off its face, its edge refused on the plane, is not signed"
        );
    }
}

/// **A corner read off the other edge is read by its value** (the
/// must-refuse (d)): the corner at vertex 1 read off edge 2, which check 5
/// reads on the face's plane, whose end there stands `2ε` off edge 1's
/// line across the face, as two edges' ends a vertex joins may, each
/// within its band of the vertex. The plane built through edge 1 reads it
/// by its value, `2ε/√2` off, and refuses it, at `δ = 10⁻³` and at one
/// member. Red if the along-part is dropped for a corner whose edge is
/// not the plane's.
#[test]
fn a_corner_read_off_the_other_edge_is_read_by_its_value() {
    let surface = plane();
    for delta in [1e-3, 0.0] {
        let rim = edge_one(delta, 0.0);
        let (plane, on) = built_through(&rim);
        let point = end_of(&rim) + across().map(iv0) * iv0(2.0 * eps());
        let other = Rim {
            key: edge(2),
            arc: Some(run_edge(chord_segment(point, point + across().map(iv0)))),
            ends: [vertex(1), vertex(3)],
            ..edge_one(0.0, 0.0)
        };
        let p = corner_piece(&surface, point, checked(&other, &surface));
        assert!(
            sign_on(&Psi::Anchored(plane), Some(&on), &p, None, band()).is_none(),
            "δ {delta}: a corner read off edge 2, 2ε off edge 1's line, is not signed"
        );
    }
}

/// **Only the origin's corner is read in parts**: the piece of the first
/// row with its rectangle cut to start off the origin, at `x = 0.5` or
/// `y = 0.5`, its zero still named at its low corner. That corner lies
/// `0.05` m into the face from edge 1's line, so its value is far off
/// the plane, and it is refused; so are the rectangle's three far
/// corners named as its zero. The rectangle from the origin signs. Red
/// if a corner other than the edge's end is read as the edge's end.
#[test]
fn a_corner_that_is_not_the_origin_is_read_by_its_value() {
    let surface = plane();
    let rim = edge_one(1e-3, 0.0);
    let (plane, on) = built_through(&rim);
    let psi = Psi::Anchored(plane);
    let piece = || corner_piece(&surface, end_of(&rim), checked(&rim, &surface));
    assert!(
        sign_on(&psi, Some(&on), &piece(), None, band()).is_some(),
        "the rectangle from the origin is signed"
    );
    let (mut along, mut up) = (piece(), piece());
    along.x = (0.5, 1.0);
    up.y = (0.5, 1.0);
    for (p, what) in [(along, "x from 0.5"), (up, "y from 0.5")] {
        assert!(
            sign_on(&psi, Some(&on), &p, None, band()).is_none(),
            "the rectangle's {what}: its low corner is not signed"
        );
    }
    for (s, t) in [
        (Side::XHi, Side::YLo),
        (Side::XLo, Side::YHi),
        (Side::XHi, Side::YHi),
    ] {
        let mut far = piece();
        far.zero = Zero::Point(s, t, CornerAt::built_at(vertex(1)));
        assert!(
            sign_on(&psi, Some(&on), &far, None, band()).is_none(),
            "the far corner {s:?} {t:?} named as the zero is not signed"
        );
    }
}

/// **A frame is read as the rotation its type holds at each member**
/// (the frame's part): the face's frame held as an enclosure, its first
/// leg `x` turned in the plane through `[−w, w]`, as a family's frame is,
/// `w = 6·10⁻⁵·ε`. Its origin stands `10⁵` m out, so edge 1's end lies
/// about `1.4·10⁵` m from it, and a read over the family would place the
/// corner several ε off the edge's line. The corner, read off
/// edge 1 which check 5 reads on the plane, is signed at `δ = 10⁻³` and
/// at one member, with the frame's origin far and near; its value alone
/// does not settle it. Red if the frame's part is read over the family.
#[test]
fn a_corner_placed_through_a_turning_frame_is_read_per_member() {
    let w = 6e-5 * eps();
    for origin in [(-1e5, -1e5), (-0.5, -1.0)] {
        let surface = plane_at(origin, w);
        let Surface::Plane { frame } = surface else {
            unreachable!("a plane")
        };
        let (u, v) = (frame.u_ref(), frame.v_ref());
        let det = u.dot(u) * v.dot(v) - u.dot(v).powi(2);
        assert!(
            det.hi() > det.lo(),
            "{origin:?}: the frame's Gram enclosure is wide, {det:?}"
        );
        for delta in [1e-3, 0.0] {
            let rim = edge_one(delta, 0.0);
            let (plane, on) = built_through(&rim);
            let psi = Psi::Anchored(plane);
            let p = corner_piece(&surface, end_of(&rim), checked(&rim, &surface));
            assert!(
                sign_on(&psi, Some(&on), &p, None, band()).is_some(),
                "δ {delta}, the frame's origin at {origin:?}: the corner is signed"
            );
            if origin.0 < -1.0 {
                let value = psi
                    .corner_value(p.corner(Side::XLo, Side::YLo))
                    .is_some_and(|x| is_zero(x / psi.gradient_norm(), band()));
                assert!(
                    !value,
                    "δ {delta}: the far corner's value alone does not settle it"
                );
            }
        }
    }
}

/// **A short normal changes nothing the frame's part rests on**: the far
/// frame of the row above, under the plane through edge 1 leaned off the
/// line by `10⁻²` rad, as a separator built from a bisector near the
/// line's own direction is: its normal `n` is the lean less its part
/// along the line, about `10⁻²` long at every member. The corner is
/// signed at `δ = 10⁻³` and at one member.
#[test]
fn a_short_normal_reads_the_frames_part_per_member() {
    let surface = plane_at((-1e5, -1e5), 6e-5 * eps());
    let a = across();
    let lean = 1e-2_f64;
    let m = Vec3::new(
        lean.cos() * THETA.cos() + lean.sin() * a.x / 2f64.sqrt(),
        lean.cos() * THETA.sin() + lean.sin() * a.y / 2f64.sqrt(),
        lean.sin() / 2f64.sqrt(),
    )
    .map(iv0);
    for delta in [1e-3, 0.0] {
        let rim = edge_one(delta, 0.0);
        let (plane, on) = leaned(&rim, m);
        let norm = plane.n().norm();
        assert!(norm.hi() < 2e-2, "δ {delta}: the normal is short, {norm:?}");
        let p = corner_piece(&surface, end_of(&rim), checked(&rim, &surface));
        assert!(
            sign_on(&Psi::Anchored(plane), Some(&on), &p, None, band()).is_some(),
            "δ {delta}: the corner is signed"
        );
    }
}

/// **Every member's corner lies within what the read concedes**: the
/// family of the first row, its edge on the face and lifted `0.5ε` off it
/// (which check 5 reads on the plane), at 41 members across `θ₀ ± 10⁻³`.
/// The read by its parts signs the family's corner; at each member, in
/// `f64`, the member's own plane through its own edge, its corner placed
/// through the frame lies within ε of that plane. Red if the read signs a
/// family with a member whose corner lies more than ε off its own plane.
#[test]
fn every_members_corner_lies_within_what_the_read_concedes() {
    let surface = plane();
    for lift in [0.0, 0.5 * eps()] {
        let family = edge_one(1e-3, lift);
        let (plane, on) = built_through(&family);
        let p = corner_piece(&surface, end_of(&family), checked(&family, &surface));
        assert!(
            sign_on(&Psi::Anchored(plane), Some(&on), &p, None, band()).is_some(),
            "lift {lift:e}: the family's corner is signed"
        );
        for k in 0..=40 {
            let theta = THETA - 1e-3 + 2e-3 * f64::from(k) / 40.0;
            let member = Rim {
                arc: Some(RunEdge::new(
                    Curve3::line(
                        Point3::new(iv0(0.0), iv0(0.0), iv0(lift)),
                        geom_core::UnitVec3::along(
                            Vec3::new(theta.cos(), theta.sin(), 0.0).map(iv0),
                        ),
                    ),
                    (iv0(0.0), iv0(1.0)),
                )),
                ..edge_one(0.0, lift)
            };
            let Psi::Linear { n, q } = built_through(&member).0.bare() else {
                unreachable!("a plane")
            };
            let end = end_of(&member);
            let placed = Point3::new(end.x, end.y, iv0(0.0));
            let offset = (n.dot(placed - q) / n.norm()).abs();
            assert!(
                offset.hi() <= eps(),
                "θ {theta}: the member's corner is {offset:?} off its plane, lift {lift:e}"
            );
        }
    }
}

/// **A corner read zero whose sector turns through the plane is not
/// signed** (the must-refuse (a)): the corner off edge 1, read zero in
/// its parts, its piece's axes turned with the family so that the axis
/// across the face leaves the plane above it at one end of the box and
/// below it at the other: the face crosses the other face's side at some
/// members. The order-zero read makes the corner a zero; the rates across
/// it, read over the family, hold both signs, so the piece is not signed.
/// Red if a corner read zero in parts is signed without its rates.
#[test]
fn a_corner_read_zero_whose_sector_turns_through_the_plane_is_not_signed() {
    let surface = plane();
    let rim = edge_one(1e-3, 0.0);
    let (plane, on) = built_through(&rim);
    let psi = Psi::Anchored(plane);
    let mut p = corner_piece(&surface, end_of(&rim), checked(&rim, &surface));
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
        corner_on_its_anchor(&psi, &p, (Side::XLo, Side::YLo), band()).is_some(),
        "the corner itself is read zero in parts"
    );
    assert!(
        sign_on(&psi, Some(&on), &p, None, band()).is_none(),
        "a piece whose axis turns through the plane over the family is not signed"
    );
}

/// **A plane face cornered at vertex 1**, the floor sector of `z = 0`
/// from `+x` round to `170°` ([`sector_at_vertex_1`]): rim 1 (key 1)
/// along `+x` from the vertex, rim 0 (key 2) back along `170°` into it,
/// that rim's start moved `gap` up the chart's `v` and each rim lifted
/// `lift` off the plane. Its facts hold what check 5 reads of each rim
/// on the face's plane ([`checked`]) and what check 3 reads of each
/// vertex, and end pins the floor states by hand: each rim's ends'
/// distances from its vertices, recorded as value reads whatever their
/// size. Check 2 would keep no pin of a rim whose end stands more than ε
/// off its vertex, so a floor with `gap` past ε is a state tier 3 does not
/// reach; the rows that take one read the shared spelling alone, and the
/// production chain's pins are read by
/// [`a_corner_spelled_from_an_edge_carries_its_certificates_pin_at_that_vertex`].
fn floor(gap: f64, lift: f64) -> (Surface<Interval>, Boundary) {
    let (surface, mut boundary) = sector_at_vertex_1(PZ, PX, heading(170.0), (1, 2));
    let up = Vec3::new(iv0(0.0), iv0(gap), iv0(lift));
    let d = heading(170.0);
    let far = Vec3::new(iv0(4.0 * d[0]), iv0(4.0 * d[1]), iv0(lift));
    boundary.edges[0].arc = Some(run_edge(chord_segment(origin() + up, origin() + far)));
    let lifted = Vec3::new(iv0(0.0), iv0(0.0), iv0(lift));
    boundary.edges[1].arc = Some(run_edge(chord_segment(
        origin() + lifted,
        origin() + Vec3::new(iv0(4.0), iv0(0.0), iv0(lift)),
    )));
    let on_plane = boundary
        .edges
        .iter()
        .filter_map(|r| {
            let read = checked(r, &surface);
            read.on_plane.then_some((r.key, read.held))
        })
        .collect();
    let mut kept = crate::Tier3Facts::<Interval>::default();
    for (&v, &p) in &boundary.vertices {
        crate::validate::vertex_on_plane(&mut kept, (face(1), v), p, &surface, band());
    }
    let read = Facts::of(
        &crate::rest_facts::FaceFacts::of(&kept, face(1), [], []),
        &[],
        &BTreeMap::new(),
        &Default::default(),
    );
    // Each rim's end pins, stated: its ends' distances from the vertices
    // they end at, read off the fixture's points.
    let pins = boundary
        .edges
        .iter()
        .map(|r| {
            let (line, (t0, t1)) = r.over().expect("a carrier");
            let pin = |t: Interval, v: VertexKey| {
                let gap = (line.eval(t) - boundary.vertices[&v]).norm();
                Some(geom_brep::Recorded::stated(
                    gap,
                    geom_brep::DecidedBy::Value,
                ))
            };
            (r.key, [pin(*t0, r.ends[0]), pin(*t1, r.ends[1])])
        })
        .collect();
    let facts = boundary.facts.as_mut().expect("the fixture's runs");
    facts.on_plane = on_plane;
    facts.vertices_on_plane = read.vertices_on_plane;
    facts.end_pins = pins;
    (surface, boundary)
}

/// **A corner piece's origin is the point it names** (the shared
/// spelling's naming alone, in a state the floor states by hand): the
/// floor's two rims' ends at vertex 1 a millimetre apart, their end pins
/// stated, so that each piece `present_plane` cuts at the corner has its
/// origin at one rim's end or at the stored vertex. Near rim 0 the origin is rim 0's end, near rim 1
/// rim 1's, near the vertex alone the stored vertex's
/// ([`Presented::origin`]), each with tier 3's reading of it, check 5's
/// or check 3's. Red if a piece names a point its origin is not at, or a
/// reading other than tier 3's.
#[test]
fn a_corner_piece_names_the_edge_its_origin_is_the_end_of() {
    let gap = 1e-3;
    let f = floor(gap, 0.0);
    let local = both_rims_and_vertex_1();
    let about = (-0.5, 0.5);
    let x = cell_keyed(1, &f, &local, about, about);
    let mut named = 0;
    for (edges, vertices, spelled) in [
        (&[0][..], &[][..], anchored::Anchor::Through(edge(2))),
        (&[1], &[], anchored::Anchor::Through(edge(1))),
        (&[], &[vertex(1)], anchored::Anchor::At(vertex(1))),
    ] {
        let read = present_plane(&x, edges, vertices, band()).expect("presented");
        for p in read.pieces() {
            let (Some(from), Map::Affine { o, .. }) = (p.origin, p.map) else {
                continue;
            };
            named += 1;
            assert_eq!(
                from.at, spelled,
                "near {edges:?} {vertices:?}: the origin is spelled from what the pair shares"
            );
            assert!(from.on_plane, "near {edges:?}: check 5 reads both rims on");
            // Rim 1 (key 1) starts at the vertex, rim 0 (key 2) `gap` up,
            // and the stored vertex is at the origin.
            let v = match from.at {
                anchored::Anchor::Through(e) if e == edge(1) => 0.0,
                anchored::Anchor::Through(_) => gap,
                anchored::Anchor::At(_) => 0.0,
            };
            assert!(
                o[1].lo() <= v && v <= o[1].hi() && o[1].hi() - o[1].lo() < 1e-9,
                "near {edges:?}: the piece names {:?}, whose point is at v = {v}, from {:?}",
                from.at,
                o[1]
            );
        }
    }
    assert!(named > 0, "no piece named an edge");
}

/// **The read is reached through the presentation**: the floor against a
/// face folded `0.5` rad up off rim 0, the pair sharing that rim.
/// `present_plane` cuts the floor's corner into pieces off its origin,
/// rim 0's end; `planes_through` builds the plane through rim 0; the
/// piece whose zero is the vertex is read zero in parts and signed. With
/// both rims lifted `10ε` off the floor's plane, which check 5 refuses,
/// the same piece is read by its value, `10ε` off at that lean, and not
/// signed. Folded off rim 1 instead, the pieces' origin is spelled from
/// rim 1's end, the plane's own edge, and the corner is again read in
/// parts and signed. Red if the presentation, the plane or check 5's
/// reading does not reach the read, or if the origin is left at the first
/// edge's end whichever edge the pair shares.
///
/// **A poke past a rim at the vertex end, within the residual, is held**
/// (the module docs' sliver past a corner's unspelled rim, row
/// `the-two-edge-frame-concedes-an-unstated-sliver-past-its-second-rim`):
/// rim 0's end at the vertex `0.5ε` off rim 1's, so the frame spelled
/// from rim 0's end has its second rim a chord that rim 1's own line
/// misses by `0.5ε` at the vertex, tapering to nothing at its far end.
/// The corner is read in parts and signed. A residual-wide poke at
/// mid-rim has no fixture here: each rim is a chord to its own edge's far
/// end, so a line edge's miss tapers to nothing there by construction.
#[test]
fn the_read_is_reached_through_the_presentation() {
    let read = |shared: usize, gap: f64, lift: f64| {
        let (key, d) = [(2, heading(170.0)), (1, PX)][shared];
        let phi = 0.5_f64;
        let w = [-d[1] * phi.cos(), d[0] * phi.cos(), phi.sin()];
        let n = [d[1] * phi.sin(), -d[0] * phi.sin(), phi.cos()];
        let f = floor(gap, lift);
        let g = sector_at_vertex_1(n, d, w, (key, 9));
        let local = both_rims_and_vertex_1();
        let about = (-0.5, 0.5);
        let (x, y) = (
            cell_keyed(1, &f, &local, about, about),
            cell_keyed(2, &g, &local, about, about),
        );
        let near = Near {
            edges: vec![(shared, 1)],
            vertices: Vec::new(),
        };
        let (Ok(px), Ok(py)) = (
            present_plane(&x, &[shared], &[], band()),
            present_plane(&y, &[1], &[], band()),
        ) else {
            panic!("shared {shared}, lift {lift:e}: both presented");
        };
        let mut at_the_vertex = Vec::new();
        for p in px.pieces() {
            let Zero::Point(s, t, _) = p.zero else {
                continue;
            };
            for q in py.pieces() {
                for (psi, on) in planes_through(&x, &y, &near, p, q) {
                    at_the_vertex.push((
                        corner_on_its_anchor(&psi, p, (s, t), band()).is_some(),
                        sign_on(&psi, Some(&on), p, Some(q), band()).is_some(),
                    ));
                }
            }
        }
        assert!(
            !at_the_vertex.is_empty(),
            "shared {shared}, lift {lift:e}: a piece at the vertex under a plane"
        );
        at_the_vertex
    };
    assert!(
        read(0, 0.0, 0.0)
            .iter()
            .all(|&(parts, signed)| parts && signed),
        "folded off rim 0: read zero in parts and signed"
    );
    assert!(
        read(0, 0.0, 10.0 * eps())
            .iter()
            .all(|&(parts, signed)| !parts && !signed),
        "rims lifted 10ε: read by value and not signed"
    );
    assert!(
        read(1, 0.0, 0.0)
            .iter()
            .all(|&(parts, signed)| parts && signed),
        "folded off rim 1: the origin is spelled from rim 1, read in parts and signed"
    );
    assert!(
        read(0, 0.5 * eps(), 0.0)
            .iter()
            .all(|&(parts, signed)| parts && signed),
        "rim 0's end 0.5ε off rim 1's: the poke past rim 1 at the vertex end is held"
    );
}

/// The plane through vertex 1 alone ([`anchored::Anchored::at`]), at
/// `rim`'s end and with the normal of the plane built through `rim`,
/// listing the vertex alone: the separator the vertex-alone arm builds.
fn at_the_vertex(rim: &Rim) -> (Psi, On) {
    let (through, _) = built_through(rim);
    let plane = anchored::Anchored::at(vertex(1), end_of(rim), through.n());
    let on = On {
        vertices: vec![vertex(1)],
        ..On::default()
    };
    (Psi::Anchored(plane), on)
}

/// `rim`'s corner piece spelled from its own end, read under the vertex's
/// plane with check 5's residual `held` and its end pin `pin` recorded.
fn spelled_from_the_edge<'a>(
    surface: &'a Surface<Interval>,
    rim: &Rim,
    held: geom_brep::Recorded<Interval>,
    pin: geom_brep::Recorded<Interval>,
) -> Presented<'a> {
    let from = Origin {
        at: anchored::Anchor::Through(rim.key),
        on_plane: true,
        held: Some(held),
        pin: Some((vertex(1), pin)),
        end: None,
    };
    corner_piece(surface, end_of(rim), from)
}

/// A residual recorded as `by` decided it, its value `[0, x·ε]`.
fn recorded(x: f64, by: geom_brep::DecidedBy) -> geom_brep::Recorded<Interval> {
    geom_brep::Recorded::stated(Interval::from_bounds(0.0, x * eps()), by)
}

/// **A corner spelled from the shared edge, under the vertex's plane, is
/// settled by the composed bound where its value is not** (row (h)): the
/// family of the first row, its corner spelled from edge 1's end and read
/// under the plane through vertex 1 alone. Between them lie two recorded
/// residuals, check 5's on the plane and edge 1's end pin at the vertex.
/// The value reads the family's turn and does not settle at `δ = 10⁻³`.
/// With an identity and a value read `[0, ε/2]` recorded, the sum is
/// within the band and the corner is signed; the same plane claiming
/// nothing ([`anchored::Anchored::bare`]) is read by its value and signs
/// nothing. Red if the composed read is not reached, or reads its sum
/// past the band.
#[test]
fn a_corner_spelled_from_the_shared_edge_under_the_vertex_plane_is_settled_by_the_composed_bound() {
    use geom_brep::DecidedBy::{Identity, Value};
    let surface = plane();
    let rim = edge_one(1e-3, 0.0);
    let (psi, on) = at_the_vertex(&rim);
    let p = spelled_from_the_edge(
        &surface,
        &rim,
        recorded(0.0, Identity),
        recorded(0.5, Value),
    );
    let value = psi.corner_value(p.corner(Side::XLo, Side::YLo)).unwrap();
    assert!(
        !is_zero(value / psi.gradient_norm(), band()),
        "the corner's value {value:?} does not settle it"
    );
    assert!(
        sign_on(&psi, Some(&on), &p, None, band()).is_some(),
        "the composed bound signs the corner"
    );
    let Psi::Anchored(plane) = psi else {
        unreachable!("an anchored plane")
    };
    assert!(
        sign_on(&plane.bare(), Some(&on), &p, None, band()).is_none(),
        "with no claim the corner is read by its value"
    );
}

/// **Each residual enters the sum as its decision kind counts it, and the
/// sum is decided once at the band** (rows (h)): the composed read of the
/// row above over check 5's residual and the end pin, each recorded `[0,
/// x·ε]` as an identity, a value read or a pass at the band. An identity
/// counts nothing however wide its value; a value read counts its
/// enclosure; a pass counts the band. Two value reads of `0.4ε` sign and
/// two of `0.6ε` do not; a pass beside an identity signs, beside a value
/// read of `0.1ε` it does not, and two passes never do. Red if a pass
/// counts as nothing (the last two sign), or an identity counts its
/// value (the first refuses).
#[test]
fn each_recorded_residual_enters_the_sum_as_its_kind_counts_it() {
    use geom_brep::DecidedBy::{Band, Identity, Value};
    let surface = plane();
    let rim = edge_one(1e-3, 0.0);
    let (psi, on) = at_the_vertex(&rim);
    for ((x, by), (y, also), signs) in [
        ((2.0, Identity), (0.5, Value), true),
        ((0.4, Value), (0.4, Value), true),
        ((0.6, Value), (0.6, Value), false),
        ((1.0, Band), (0.0, Identity), true),
        ((1.0, Band), (0.1, Value), false),
        ((1.0, Band), (1.0, Band), false),
    ] {
        let p = spelled_from_the_edge(&surface, &rim, recorded(x, by), recorded(y, also));
        assert_eq!(
            sign_on(&psi, Some(&on), &p, None, band()).is_some(),
            signs,
            "check 5 {x}ε as {by:?}, the pin {y}ε as {also:?}: the corner is signed"
        );
    }
}

/// **A corner reads alike over a narrow box and over the wide one it was
/// split from, where its residuals are zero by an identity that only the
/// ring's attempt proves.** Edge 1 is lifted, and a vertex too, by
/// `c⁶·x² − c³·(c³·x·x)`, zero at every `x`: tier 3's checks 5 and 3 read them on
/// the plane, and their records are summed at the corner. Over `x` in `±h`
/// each number is within `0.6ε`, a zero already, and two of those pass the
/// band; over `±1` each is open. With the ring in the ladder both boxes hold
/// identities, which count nothing, and the corner is signed. Without it the
/// narrow box holds the two values, and the corner is not. Red with the proof
/// not sought where the record is made.
#[test]
fn a_corner_is_signed_by_an_identity_that_only_the_ring_proves() {
    use geom_core::sym::with_session_retry;
    use geom_core::{ParamSymbol, Sym, SymBudget, SymRetry, SymRules};
    type S = Sym<Interval>;
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let records = |half: f64, bits| {
        let ladder = SymRetry {
            bits,
            ..SymRetry::none()
        };
        with_session_retry(budget, SymRules::shipped(), ladder, || {
            let f = |x: f64| S::from_f64(x);
            let over = Interval::from_bounds(-half, half);
            let symbol = ParamSymbol::new(test_utils::symbol_id("corner_by_the_ring"));
            let x = S::param_over(symbol, over, -half, half);
            let c = || f(1.0 / 3.0);
            let three = || c() * c() * c();
            let lift = three() * three() * (x * x) - three() * (three() * x * x);
            let plane = Surface::Plane {
                frame: geom::Frame::new(
                    Point3::new(f(0.0), f(0.0), f(0.0)),
                    Vec3::new(f(0.0), f(0.0), f(1.0)),
                    Vec3::new(f(1.0), f(0.0), f(0.0)),
                ),
            };
            let at_the_lift = Point3::new(f(0.0), f(0.0), lift);
            let along = geom_core::UnitVec3::along(Vec3::new(f(0.6), f(0.8), f(0.0)));
            let mut facts = crate::Tier3Facts::<S>::default();
            let line = Curve3::line(at_the_lift, along);
            let span = (f(0.0), f(1.0));
            let five = crate::validate::edge_on_plane(
                &mut facts,
                (face(1), edge(1)),
                &line,
                span,
                &plane,
                band(),
            );
            assert!(five.is_none(), "check 5, over ±{half}: {five:?}");
            let three = geom_brep::read_point_incidence_held(at_the_lift, &plane, band());
            let three = three.expect("check 3 reads the vertex on the plane");
            let mut on_plane = facts.on_plane(face(1));
            let (_, five) = on_plane.next().expect("kept");
            [crossed::<S>(five), crossed::<S>(&three)]
                .map(|record| record.expect("a line's and a point's are held"))
        })
        .0
    };
    let surface = plane();
    let rim = edge_one(1e-3, 0.0);
    let (psi, on) = at_the_vertex(&rim);
    let signed = |[five, pin]: [geom_brep::Recorded<Interval>; 2]| {
        let p = spelled_from_the_edge(&surface, &rim, five, pin);
        sign_on(&psi, Some(&on), &p, None, band()).is_some()
    };
    let narrow = (250.0 * eps()).sqrt();
    let alone = records(narrow, None);
    for record in alone {
        assert_eq!(record.by(), geom_brep::DecidedBy::Value);
        let size = record.count(band()).hi() / eps();
        assert!((0.5..1.0).contains(&size), "{size}ε");
    }
    assert!(!signed(alone), "two values past the band together");
    for half in [narrow, 1.0] {
        let kept = records(half, Some(1024));
        assert_eq!(
            kept.map(|record| record.by()),
            [geom_brep::DecidedBy::Identity; 2],
            "over ±{half}"
        );
        assert!(signed(kept), "over ±{half}");
    }
}

/// **Check 5 keeps the residual it decided, with how it was decided**
/// ([`crate::Tier3Facts::on_plane`]): a line on the plane `z = 0`, read by
/// [`crate::validate::edge_on_plane`] at a point scalar and at an
/// enclosure scalar. At `f64` its zero is a pass at the band; at
/// `Interval` it is a value read, the enclosure of the line's farthest
/// distance from the plane, here exactly zero. Red if the record's kind
/// is not its scalar's, or no record is kept.
#[test]
fn check_five_keeps_its_residual_with_how_it_was_decided() {
    fn kept<T: geom_core::Decide>(lift: f64) -> crate::Tier3Facts<T> {
        let f = |x: f64| T::from_f64(x);
        let plane = Surface::Plane {
            frame: geom::Frame::new(
                Point3::new(f(0.0), f(0.0), f(0.0)),
                Vec3::new(f(0.0), f(0.0), f(1.0)),
                Vec3::new(f(1.0), f(0.0), f(0.0)),
            ),
        };
        let line = Curve3::line(
            Point3::new(f(0.0), f(0.0), f(lift)),
            geom_core::UnitVec3::along(Vec3::new(f(0.6), f(0.8), f(0.0))),
        );
        let mut facts = crate::Tier3Facts::<T>::default();
        let finding = crate::validate::edge_on_plane(
            &mut facts,
            (face(1), edge(1)),
            &line,
            (f(0.0), f(1.0)),
            &plane,
            band(),
        );
        assert!(finding.is_none(), "the line is on the plane");
        facts
    }
    // Both scalars hold a record as itself (`Real::Carries`).
    let at_f64 = kept::<f64>(0.0)
        .on_plane(face(1))
        .next()
        .and_then(|(_, held)| *held)
        .expect("a record");
    assert_eq!(
        at_f64.by(),
        geom_brep::DecidedBy::Band,
        "a pass at the band at f64"
    );
    let at_interval = kept::<Interval>(0.0)
        .on_plane(face(1))
        .next()
        .and_then(|(_, held)| *held)
        .expect("a record");
    assert_eq!(
        at_interval.by(),
        geom_brep::DecidedBy::Value,
        "a value read at Interval"
    );
    let count = at_interval.count(band());
    assert!(count.hi() == 0.0, "the value read's enclosure, {count:?}");
}

/// **The slotted plate** (PR 9639's reviewer's): an extruded `3 × 2`
/// plate with a slot `[1, 2]` wide cut down from its top to the floor
/// `y = t`, extruded along `z` (pose 0) or posed with its axes turned
/// (pose 1), described as its faces' intersections.
fn slotted<T: geom_core::Decide + crate::props::AtRestPolicy>(t: T, pose: usize) -> crate::Body<T> {
    const MARK: f64 = 0.625;
    let profile = [
        (0.0, 0.0),
        (3.0, 0.0),
        (3.0, 2.0),
        (2.0, 2.0),
        (2.0, MARK),
        (1.0, MARK),
        (1.0, 2.0),
        (0.0, 2.0),
    ];
    let c = T::from_f64;
    let mut body = crate::Body::<T>::new();
    crate::test_support_fixtures::prism_ops(
        &mut body,
        &profile,
        (0.0, 1.0),
        |x, y, z| {
            let py = if y == MARK { t } else { c(y) };
            match pose {
                0 => Point3::new(c(x), py, c(z)),
                _ => Point3::new(c(z), c(x), py),
            }
        },
        crate::test_support_fixtures::FaceGeometry::Certified,
        Tol::witness(),
    );
    crate::test_support_fixtures::describe_as_intersections(&mut body, Tol::witness());
    body
}

/// The slotted plate whose floor is the family `t ∈ [0.999, 1.001]`, as
/// the engine holds it at `Sym<Interval>`, asked whether its faces are
/// embedded ([`crate::clearance::embedded`]).
fn the_slot_is_embedded(pose: usize) -> crate::clearance::Embedding {
    use crate::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, embedded};
    use geom_core::{ParamSymbol, Sym, SymBudget};
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    geom_core::sym::with_session(budget, || {
        let t = Sym::param_over(
            ParamSymbol::new(test_utils::symbol_id("corner_on_its_edge_rows_slot_floor")),
            Interval::from_bounds(0.999, 1.001),
            0.999,
            1.001,
        );
        let body = slotted::<Sym<Interval>>(t, pose);
        let g = crate::geometric(&body, Tol::witness()).expect("the slotted plate is valid");
        let budgets = Budgets {
            max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
            max_cell_pairs: 65_536,
            max_decisions: crate::clearance::DEFAULT_MAX_DECISIONS,
        };
        let faces = body.faces().map(|(k, _)| k).collect();
        embedded(&g, faces, band(), budgets).verdict
    })
    .0
}

/// **A slot whose floor moves is embedded through the corners read off
/// its anchors** (the production chain, on a body): the slotted plate,
/// its floor a family `t ∈ [0.999, 1.001]` at `Sym<Interval>`. Tier 3 keeps
/// every edge's end pins and each plane face's check 5 and check 3
/// residuals, all identities here; the question reads them into each
/// face's facts ([`Facts::of`]); the floor's corners are spelled from what
/// each pair shares and read under planes through a shared edge, through
/// the stored vertex alone, and, where a corner spelled from the shared
/// edge's end meets the vertex's plane, by the composed sum of the edge's
/// end pin at that vertex and check 5's residual. Every face is embedded
/// in each pose. Red if tier 3 keeps no end pins, the question drops
/// them, the vertex-alone plane claims no anchor, or the composed read is
/// not taken.
#[test]
fn a_slot_whose_floor_moves_is_embedded_in_pose_0() {
    let verdict = the_slot_is_embedded(0);
    assert!(
        matches!(verdict, crate::clearance::Embedding::Embedded),
        "pose 0: the slotted plate is embedded, {verdict:?}"
    );
}

/// [`a_slot_whose_floor_moves_is_embedded_in_pose_0`], posed with its axes
/// turned.
#[test]
fn a_slot_whose_floor_moves_is_embedded_in_pose_1() {
    let verdict = the_slot_is_embedded(1);
    assert!(
        matches!(verdict, crate::clearance::Embedding::Embedded),
        "pose 1: the slotted plate is embedded, {verdict:?}"
    );
}

/// **A corner spelled from an edge carries that edge's end pin at its
/// vertex, as tier 3 decided it** (the production chain from tier 3 to the
/// presentation): a unit cube at `Interval` whose vertex at the origin is
/// stored `0.6ε` along `x` off the point its three edges' carriers end at,
/// so each of those edges' end pin there reads `0.6ε` and its pin at its
/// far end reads nothing. Tier 3 validates it and keeps the pins with the
/// edges' certificates ([`geom_brep::Certificate::ends`]); the question
/// reads them into each face's facts ([`crate::clearance::Side::windows_of`],
/// [`Facts::of`]). On every face at the vertex, each edge's pin there is
/// its `0.6ε` and its far pin is nothing, and the corner piece spelled
/// from each edge's end carries that edge's pin at the vertex
/// ([`Origin`]), as a composed read sums it. Red if tier 3 keeps no pins,
/// the question drops them, a certificate holds its ends' pins swapped,
/// or a corner is handed the pin of its edge's other end.
#[test]
fn a_corner_spelled_from_an_edge_carries_its_certificates_pin_at_that_vertex() {
    use crate::test_support_fixtures::{FaceGeometry, describe_as_intersections, prism_ops};
    let mut body = crate::Body::<Interval>::new();
    prism_ops(
        &mut body,
        &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        (0.0, 1.0),
        |x, y, z| Point3::new(iv0(x), iv0(y), iv0(z)),
        FaceGeometry::Certified,
        Tol::witness(),
    );
    describe_as_intersections(&mut body, Tol::witness());
    let (v, _) = body
        .vertex_points()
        .find(|(_, p)| {
            [p.x, p.y, p.z]
                .iter()
                .all(|c| c.lo() == 0.0 && c.hi() == 0.0)
        })
        .expect("a vertex at the origin");
    let at = body.vertices[v].point;
    body.points[at] = Point3::new(iv0(0.6 * eps()), iv0(0.0), iv0(0.0));
    let g = crate::geometric(&body, Tol::witness()).expect("a vertex 0.6ε off its edges is valid");
    let faces = body.faces().map(|(k, _)| k).collect();
    let windows = crate::clearance::Side::windows_of(&g, faces, crate::clearance::Which::First)
        .expect("the cube's windows");
    let (moved, none) = (0.5 * eps(), 0.1 * eps());
    let mut corners = 0;
    for (face, surface, boundary) in windows.boundaries() {
        let at_v: Vec<usize> = (0..boundary.edges.len())
            .filter(|&i| boundary.edges[i].ends.contains(&v))
            .collect();
        if at_v.is_empty() {
            continue;
        }
        let facts = boundary
            .facts
            .as_ref()
            .expect("tier 3's facts on the window");
        for &i in &at_v {
            let r = &boundary.edges[i];
            let far = if r.ends[0] == v { r.ends[1] } else { r.ends[0] };
            let (Some(near_pin), Some(far_pin)) = (facts.pin(r, v), facts.pin(r, far)) else {
                panic!("{face:?}, {:?}: tier 3 keeps both its end pins", r.key)
            };
            let (n, f) = (near_pin.count(band()), far_pin.count(band()));
            assert!(
                n.lo() >= moved && n.hi() <= eps(),
                "{face:?}, {:?}: its pin at the moved vertex reads 0.6ε, {n:?}",
                r.key
            );
            assert!(
                f.hi() <= none,
                "{face:?}, {:?}: its far pin reads nothing, {f:?}",
                r.key
            );
        }
        let Surface::Plane { frame } = surface else {
            unreachable!("the cube's faces are planes")
        };
        let d = body.points[at] - frame.origin();
        let mid = |c: Interval| 0.5 * (c.lo() + c.hi());
        let (cu, cv) = (mid(d.dot(frame.u_ref())), mid(d.dot(frame.v_ref())));
        let local = Local {
            edges: at_v.clone(),
            vertices: vec![v],
        };
        let piece = Piece {
            face,
            surface,
            whole: false,
            boundary,
            u: (cu - 0.25, cu + 0.25),
            v: (cv - 0.25, cv + 0.25),
            local: &local,
            ball: Ball::holding(origin(), origin()),
            toward: None,
        };
        for &i in &at_v {
            let key = boundary.edges[i].key;
            let read = present_plane(&piece, &[i], &[], band()).expect("the corner is presented");
            for p in read.pieces() {
                let Some(from) = p.origin else { continue };
                corners += 1;
                assert_eq!(
                    from.at,
                    anchored::Anchor::Through(key),
                    "{face:?}: the corner is spelled from the shared edge's end"
                );
                let Some((w, pin)) = from.pin else {
                    panic!("{face:?}, {key:?}: the corner carries the edge's pin")
                };
                let n = pin.count(band());
                assert!(
                    w == v && n.lo() >= moved,
                    "{face:?}, {key:?}: the corner carries the pin at its vertex, {n:?}"
                );
            }
        }
    }
    assert!(corners > 0, "no corner piece was spelled from an edge");
}

/// **The vertex's plane reads a corner at the stored vertex by check 3's
/// verdict** (the production chain from check 3 to the read): the floor
/// against a face that shares vertex 1 alone, folded `0.5` rad up off
/// `60°`, read through `present_plane`, `planes_through` and [`sign_on`].
/// Each piece at the vertex is spelled at the stored vertex, the plane is
/// built through it ([`anchored::Anchored::at`]), and the corner is read
/// in parts and signed. With the stored vertex lifted `10ε` off the
/// floor's plane, check 3 ([`crate::validate::vertex_on_plane`]) refuses
/// it on the floor, so its piece is not read in parts and is not signed:
/// its value is several ε off the plane through the lifted point. Red if
/// the vertex-alone plane claims no anchor, or the anchor's read is taken
/// without check 3's verdict.
#[test]
fn the_vertex_plane_reads_a_corner_at_the_stored_vertex_by_check_threes_verdict() {
    let read = |lift: f64| {
        let d = heading(60.0);
        let phi = 0.5_f64;
        let w = [-d[1] * phi.cos(), d[0] * phi.cos(), phi.sin()];
        let n = [d[1] * phi.sin(), -d[0] * phi.sin(), phi.cos()];
        let mut f = floor(0.0, 0.0);
        if lift != 0.0 {
            let at = f.1.vertices.get_mut(&vertex(1)).expect("vertex 1");
            *at = *at + Vec3::new(iv0(0.0), iv0(0.0), iv0(lift));
            let mut kept = crate::Tier3Facts::<Interval>::default();
            for (&v, &p) in &f.1.vertices {
                crate::validate::vertex_on_plane(&mut kept, (face(1), v), p, &f.0, band());
            }
            let read = Facts::of(
                &crate::rest_facts::FaceFacts::of(&kept, face(1), [], []),
                &[],
                &BTreeMap::new(),
                &Default::default(),
            );
            f.1.facts
                .as_mut()
                .expect("the floor's facts")
                .vertices_on_plane = read.vertices_on_plane;
        }
        let g = sector_at_vertex_1(n, d, w, (8, 9));
        let local = both_rims_and_vertex_1();
        let about = (-0.5, 0.5);
        let (x, y) = (
            cell_keyed(1, &f, &local, about, about),
            cell_keyed(2, &g, &local, about, about),
        );
        let near = Near {
            edges: Vec::new(),
            vertices: vec![vertex(1)],
        };
        let (Ok(px), Ok(py)) = (
            present_plane(&x, &[], &[vertex(1)], band()),
            present_plane(&y, &[], &[vertex(1)], band()),
        ) else {
            panic!("lift {lift:e}: both presented");
        };
        let mut at_the_vertex = Vec::new();
        for p in px.pieces() {
            let Zero::Point(s, t, _) = p.zero else {
                continue;
            };
            let from = p.origin.expect("a two-line corner piece names its origin");
            assert_eq!(
                from.at,
                anchored::Anchor::At(vertex(1)),
                "lift {lift:e}: spelled at the stored vertex"
            );
            assert_eq!(
                from.on_plane,
                lift == 0.0,
                "lift {lift:e}: check 3's verdict"
            );
            for q in py.pieces() {
                for (psi, on) in planes_through(&x, &y, &near, p, q) {
                    at_the_vertex.push((
                        corner_on_its_anchor(&psi, p, (s, t), band()).is_some(),
                        sign_on(&psi, Some(&on), p, Some(q), band()).is_some(),
                    ));
                }
            }
        }
        assert!(
            !at_the_vertex.is_empty(),
            "lift {lift:e}: a piece at the vertex under a plane"
        );
        at_the_vertex
    };
    assert!(
        read(0.0).iter().all(|&(parts, signed)| parts && signed),
        "the stored vertex on the floor: read in parts and signed"
    );
    assert!(
        read(10.0 * eps())
            .iter()
            .all(|&(parts, signed)| !parts && !signed),
        "the stored vertex lifted 10ε: check 3 refuses it, so it is neither read in parts nor signed"
    );
}

/// **A notched plate over a narrow family is embedded**, its tip moving
/// down, toward a corner and toward an edge over `t ∈ [0.5, 0.501]`: its
/// caps' corners at the moving tip are read in parts off their anchors
/// ([`corner_on_its_anchor`]), through the embedding question.
#[test]
fn a_notched_plate_over_a_narrow_family_is_embedded() {
    use crate::injective::crossing_search_rows::{Tip, embedding, notched};
    for tip in [Tip::Down, Tip::Corner, Tip::Right] {
        let got = notched(tip, (0.5, 0.501), |plate| embedding(plate, 65_536));
        assert_eq!(got, crate::clearance::Embedding::Embedded, "{tip:?}");
    }
}
