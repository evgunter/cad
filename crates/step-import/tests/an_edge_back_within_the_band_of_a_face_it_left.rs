//! **An edge that leaves a vertex along a face and comes back within the
//! band of that face, far from the vertex.** The edge is the quartic
//! `z = x²(x − 3)²/10 + dip·x²/9` in the plane `y = 0`, tangent at the
//! origin to a face in `z = 0` and `dip` over it at `x = 3`. The face on it
//! rises from it along `y`, so it shares the origin alone with the face in
//! `z = 0`. No distance between faces that meet asks about the rest of an
//! edge that meets what they share, so what answers here is the walk.
//! A second edge never comes back: it hugs the floor for 3 m and lifts off.
//! Two bodies hold each edge, each a hand-emitted file: a loft's segments
//! are lines and arcs, and no arc tangent to a line comes back to it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Point3, Tol, Vec3};
use step_import::{ImportOptions, StepImport, StepImportError, import_step};

use crate::hand_written_solid::{
    Carrier, Curve, Knots, P, Solid, X, Y, Z, at_rest, minus, walked_out,
};

/// How fast the face on the edge rises along `y`.
const RISE: f64 = 0.5;

/// A spline edge from the origin to `x = 4` in the plane `y = 0`, clamped
/// over `[0, 1]`, its interior knots each with its multiplicity and `x` linear in the
/// parameter: the heights of its control points.
struct Edge {
    degree: usize,
    interior: Vec<(f64, usize)>,
    heights: Vec<f64>,
}

impl Edge {
    /// The control points of the edge moved to `y` and up by the rise.
    fn placed(&self, y: f64) -> Vec<P> {
        let (n, up) = (self.degree, RISE * y.abs());
        let mut knots = vec![0.0; n + 1];
        for &(k, m) in &self.interior {
            knots.extend(vec![k; m]);
        }
        knots.extend(vec![1.0; n + 1]);
        assert_eq!(self.heights.len(), knots.len() - n - 1);
        #[allow(clippy::cast_precision_loss)]
        let x = |i: usize| 4.0 * knots[i + 1..=i + n].iter().sum::<f64>() / n as f64;
        let heights = self.heights.iter().enumerate();
        heights.map(|(i, &z)| (x(i), y, z + up)).collect()
    }
    fn ends(&self, y: f64) -> [P; 2] {
        let placed = self.placed(y);
        [placed[0], placed[placed.len() - 1]]
    }
    fn knots(&self) -> Knots {
        Knots {
            degree: self.degree,
            interior: self.interior.clone(),
        }
    }
    /// The edge as a curve of the body, moved to `y`.
    fn curve(&self, y: f64) -> Curve {
        Curve::Spline(self.knots(), self.placed(y))
    }
    /// The surface ruled between its places at `a` and `b`.
    fn ruled(&self, a: f64, b: f64, outward: bool) -> Carrier {
        Carrier::Ruled {
            knots: self.knots(),
            rows: [self.placed(a), self.placed(b)],
            outward,
        }
    }
}

/// The quartic `z = x²(x − 3)²/10 + dip·x²/9`.
fn quartic(dip: f64) -> Edge {
    let c2 = 16.0 * (0.9 + dip / 9.0);
    let (c3, c4) = (-38.4, 25.6);
    Edge {
        degree: 4,
        interior: Vec::new(),
        heights: vec![0.0, 0.0, c2 / 6.0, c2 / 2.0 + c3 / 4.0, c2 + c3 + c4],
    }
}

/// The C¹ edge that leaves the origin level and bends at each of `bends` in
/// turn between one of `breaks` and the next, the last at `x = 4`.
fn bending(breaks: &[f64], bends: &[f64]) -> Edge {
    assert_eq!(breaks.len(), bends.len());
    // Each control height is the polar form of the piece its four knots are
    // on, at those knots, a parabola's two at a time. Three equal knots leave
    // the edge C¹ at a joint, whose own height is no control's.
    let mut heights = Vec::new();
    let (mut from, mut height, mut slope) = (0.0, 0.0, 0.0);
    for (i, (&to, &bend)) in breaks.iter().zip(bends).enumerate() {
        let step = to - from;
        let at = |ends: usize| {
            // `ends` of the four knots at `to`, the rest at `from`.
            #[allow(clippy::cast_precision_loss)]
            let (m, pairs) = (ends as f64, (ends * ends.saturating_sub(1) / 2) as f64);
            height + slope * step * m / 4.0 + bend * step * step * pairs / 12.0
        };
        heights.extend((usize::from(i > 0)..4).map(at));
        height += slope * step + bend * step * step / 2.0;
        slope += bend * step;
        from = to;
    }
    heights.push(height);
    let last = breaks.len() - 1;
    Edge {
        degree: 4,
        interior: breaks[..last].iter().map(|b| (b / 4.0, 3)).collect(),
        heights,
    }
}

/// The parabola through the origin and `(end, at_end)`, with
/// `(x − end)²/10` added past `x = end`: a hug of the floor `end` long that
/// bends one way throughout.
fn hugging(end: f64, at_end: f64) -> Edge {
    let bend = 2.0 * at_end / (end * end);
    bending(&[end, 4.0], &[bend, bend + 0.2])
}

/// **A slab under a roof whose near edge is the quartic.** The slab's side
/// in `y = 0` closes to a horn at the origin, between the quartic and the
/// floor's edge along `x`: the two edges are tied there.
fn horn(edge: &Edge) -> Solid<'static> {
    let (near, far) = (edge.ends(0.0), edge.ends(2.0));
    Solid {
        points: vec![
            ("o", near[0]),
            ("a", (4.0, 0.0, 0.0)),
            ("b", (4.0, 2.0, 0.0)),
            ("c", (0.0, 2.0, 0.0)),
            ("ra", near[1]),
            ("rb", far[1]),
            ("rc", far[0]),
        ],
        curves: vec![("o", "ra", edge.curve(0.0)), ("rc", "rb", edge.curve(2.0))],
        faces: vec![
            (vec!["o", "c", "b", "a"], Carrier::Plane(minus(Z))),
            (vec!["o", "a", "ra"], Carrier::Plane(minus(Y))),
            (vec!["a", "b", "rb", "ra"], Carrier::Plane(X)),
            (vec!["b", "c", "rc", "rb"], Carrier::Plane(Y)),
            (vec!["o", "rc", "c"], Carrier::Plane(minus(X))),
            (vec!["o", "ra", "rb", "rc"], edge.ruled(0.0, 2.0, true)),
        ],
    }
}

/// **A blade over a floor, one block with a slot between them.** The
/// blade's edge is the quartic, over the middle of the floor, and the slot
/// closes on it at the origin. No edge of the floor leaves the origin along
/// it, so nothing is tied there.
fn blade(edge: &Edge) -> Solid<'static> {
    let (low, mid, high) = (edge.ends(-2.0), edge.ends(0.0), edge.ends(2.0));
    Solid {
        points: vec![
            ("a0", (-1.0, -2.0, -1.0)),
            ("a1", (-1.0, 2.0, -1.0)),
            ("a2", (-1.0, 2.0, 4.0)),
            ("a3", (-1.0, -2.0, 4.0)),
            ("b0", (4.0, -2.0, -1.0)),
            ("b1", (4.0, 2.0, -1.0)),
            ("b2", (4.0, 2.0, 4.0)),
            ("b3", (4.0, -2.0, 4.0)),
            ("c0", (4.0, -2.0, 0.0)),
            ("c1", (4.0, 2.0, 0.0)),
            ("d0", low[1]),
            ("dm", mid[1]),
            ("d1", high[1]),
            ("e0", (0.0, -2.0, 0.0)),
            ("e1", (0.0, 2.0, 0.0)),
            ("g0", low[0]),
            ("g1", high[0]),
            ("o", mid[0]),
        ],
        curves: vec![
            ("g0", "d0", edge.curve(-2.0)),
            ("o", "dm", edge.curve(0.0)),
            ("g1", "d1", edge.curve(2.0)),
        ],
        faces: vec![
            (vec!["a0", "a3", "a2", "a1"], Carrier::Plane(minus(X))),
            (vec!["a0", "a1", "b1", "b0"], Carrier::Plane(minus(Z))),
            (vec!["a3", "b3", "b2", "a2"], Carrier::Plane(Z)),
            (
                vec!["a0", "b0", "c0", "e0", "g0", "d0", "b3", "a3"],
                Carrier::Plane(minus(Y)),
            ),
            (
                vec!["a1", "a2", "b2", "d1", "g1", "e1", "c1", "b1"],
                Carrier::Plane(Y),
            ),
            (vec!["b0", "b1", "c1", "c0"], Carrier::Plane(X)),
            (vec!["d0", "dm", "d1", "b2", "b3"], Carrier::Plane(X)),
            (vec!["e0", "o", "g0"], Carrier::Plane(X)),
            (vec!["o", "e1", "g1"], Carrier::Plane(X)),
            (vec!["o", "e0", "c0", "c1", "e1"], Carrier::Plane(Z)),
            (vec!["g0", "o", "dm", "d0"], edge.ruled(-2.0, 0.0, false)),
            (vec!["o", "g1", "d1", "dm"], edge.ruled(0.0, 2.0, false)),
        ],
    }
}

/// **The blade over a floor on a ball or a ring**, its edge leaving along the
/// middle of the floor's corner, tangent to it: the slab's flat top bulges
/// (`bulge` 1) or sinks (−1) on a circle of radius 40 along the blade. On a
/// ball it bends as much across. On a ring (`tube` its tube's radius, the
/// ring's axis along `y`) it bends on the tube across, and the slab's far end
/// stands in a plane through the axis, so that every edge of the floor is a
/// circle. No edge of the floor leaves the origin along the blade.
fn blade_over_a_round(edge: &Edge, bulge: f64, tube: Option<f64>) -> Solid<'static> {
    const FAR: f64 = 40.0;
    let spine = tube.map_or(0.0, |tube| FAR - tube);
    // The floor's circle along the blade at `y = ±2`.
    let along = tube
        .map_or(FAR * FAR - 4.0, |tube| tube * tube - 4.0)
        .sqrt()
        + spine;
    // The far end: the plane `x = 4` under a ball, and a tenth of a radian
    // round a ring, at the sine and cosine off the vertical.
    let (sin, cos) = match tube {
        Some(_) => 0.1_f64.sin_cos(),
        None => (0.0, 1.0),
    };
    let (far, drop) = match tube {
        Some(_) => (along * sin, along * cos),
        None => (4.0, (along * along - 16.0).sqrt()),
    };
    let foot = if tube.is_some() {
        (FAR - bulge) * sin / cos
    } else {
        4.0
    };
    let at = |drop: f64| bulge * (drop - FAR);
    let mut solid = blade(edge);
    for (name, p) in &mut solid.points {
        match *name {
            "b0" | "b1" => p.0 = foot,
            "e0" | "e1" => p.2 = at(along),
            "c0" | "c1" => (p.0, p.2) = (far, at(drop)),
            _ => {}
        }
    }
    let circle = |centre: P, axis: P, major: P, radius: f64| Curve::Ellipse {
        centre,
        axis,
        major,
        radii: (radius, radius),
    };
    let across = tube.unwrap_or(FAR);
    let end = tube.unwrap_or((FAR * FAR - 16.0).sqrt());
    let middle = if tube.is_some() { spine * sin } else { 4.0 };
    let turn = |p: P| (p.0 * bulge, p.1 * bulge, p.2 * bulge);
    let normal = (cos, 0.0, -bulge * sin);
    solid.curves.extend([
        (
            "o",
            "e0",
            circle((0.0, 0.0, -bulge * across), turn(X), Z, across),
        ),
        (
            "o",
            "e1",
            circle((0.0, 0.0, -bulge * across), turn(minus(X)), Z, across),
        ),
        (
            "c0",
            "c1",
            circle(
                (middle, 0.0, at(spine * cos)),
                turn(minus(normal)),
                (bulge * sin, 0.0, cos),
                end,
            ),
        ),
        (
            "e0",
            "c0",
            circle((0.0, -2.0, -bulge * FAR), turn(Y), Z, along),
        ),
        (
            "e1",
            "c1",
            circle((0.0, 2.0, -bulge * FAR), turn(Y), Z, along),
        ),
    ]);
    let (centre, zero, outward) = ((0.0, 0.0, -bulge * FAR), turn(minus(Z)), bulge > 0.0);
    for (lp, carrier) in &mut solid.faces {
        match lp[..] {
            ["o", "e0", ..] => {
                *carrier = match tube {
                    Some(tube) => Carrier::Torus {
                        centre,
                        axis: Y,
                        zero,
                        radii: (spine, tube),
                        outward,
                    },
                    None => Carrier::Sphere {
                        centre,
                        axis: Y,
                        zero,
                        radius: FAR,
                        outward,
                    },
                };
            }
            ["b0", "b1", ..] => *carrier = Carrier::Plane(normal),
            _ => {}
        }
    }
    solid
}

/// **The quartic blade leaving along a cone's ruling and curving in over the
/// cone**: the floor rises flat to one side of the ruling along `x`, at a
/// quarter, half as fast as the blade, and is the cone's to the other, down to a second ruling, past which the slab ends in
/// a wall. The blade's edge curves up, and across by `x²/20` onto the cone. It
/// is tied to the ruling at the origin, and tier 3 keeps its side off the cone
/// too.
fn blade_on_a_cones_ruling(edge: &Edge) -> Solid<'static> {
    let (half_angle, before) = (0.3_f64, 16.0);
    const LEAN: f64 = 0.25;
    let ((sin, cos), (over, down)) = (half_angle.sin_cos(), 0.25_f64.sin_cos());
    let (apex, axis) = ((-before, 0.0, 0.0), (cos, 0.0, -sin));
    // The second ruling at `x`, a quarter of a radian round from the first.
    let second = |x: f64| {
        let t = (x + before) / (cos * cos + sin * sin * down);
        (x, t * sin * over, -t * sin * cos * (1.0 - down))
    };
    let (near, far) = (second(0.0), second(4.0));
    // The cone's section across the first ruling.
    let section = |x: f64| {
        let reach = x + before;
        let up = reach * (2.0 * half_angle).tan() / 2.0;
        Curve::Ellipse {
            centre: (x, 0.0, -up),
            axis: minus(X),
            major: Z,
            radii: (up, reach * sin / (2.0 * half_angle).cos().sqrt()),
        }
    };
    let mut solid = blade(edge);
    solid
        .points
        .retain(|(n, _)| !["b1", "c1", "e1"].contains(n));
    solid.points.extend([
        ("p", (4.0, 0.0, 0.0)),
        ("k0", near),
        ("k1", far),
        ("l", (near.0, near.1, -1.0)),
        ("m", (0.0, 2.0, -1.0)),
        ("q", (far.0, far.1, -1.0)),
    ]);
    for (name, p) in &mut solid.points {
        if ["e0", "c0"].contains(name) {
            p.2 = 2.0 * LEAN;
        }
    }
    // `x²/20` in the quartic's control points.
    let across = |row: &mut Vec<P>| {
        for (p, share) in row.iter_mut().zip([0.0, 0.0, 1.0 / 6.0, 0.5, 1.0]) {
            p.1 += 0.05 * 16.0 * share;
        }
    };
    let mut bent = edge.placed(0.0);
    across(&mut bent);
    for (name, p) in &mut solid.points {
        if *name == "dm" {
            *p = bent[4];
        }
    }
    for (a, _, curve) in &mut solid.curves {
        if *a == "o" {
            *curve = Curve::Spline(edge.knots(), bent.clone());
        }
    }
    for (_, carrier) in &mut solid.faces {
        if let Carrier::Ruled { rows, .. } = carrier {
            for row in rows.iter_mut().filter(|row| row[0].1 == 0.0) {
                row.clone_from(&bent);
            }
        }
    }
    solid
        .curves
        .extend([("o", "k0", section(0.0)), ("p", "k1", section(4.0))]);
    let gone = |lp: &[&str]| ["b1", "c1", "e1"].iter().any(|n| lp.contains(n));
    solid.faces.retain(|(lp, _)| !gone(lp));
    let run = (far.1 - near.1).hypot(4.0);
    let wall = (-(far.1 - near.1) / run, 4.0 / run, 0.0);
    let flat = LEAN.hypot(1.0);
    solid.faces.extend([
        (
            vec!["a0", "a1", "m", "l", "q", "b0"],
            Carrier::Plane(minus(Z)),
        ),
        (vec!["a1", "a2", "b2", "d1", "g1", "m"], Carrier::Plane(Y)),
        (vec!["b0", "q", "k1", "p", "c0"], Carrier::Plane(X)),
        (vec!["o", "k0", "l", "m", "g1"], Carrier::Plane(X)),
        (
            vec!["o", "e0", "c0", "p"],
            Carrier::Plane((0.0, LEAN / flat, 1.0 / flat)),
        ),
        (vec!["k0", "k1", "q", "l"], Carrier::Plane(wall)),
        (
            vec!["o", "p", "k1", "k0"],
            Carrier::Cone {
                apex,
                axis,
                zero: (-sin, 0.0, -cos),
                half_angle,
                outward: true,
            },
        ),
    ]);
    solid
}

/// Whether `errors` is tier 3's one refusal of an edge that leaves a vertex
/// along a face and bends off it by a sagitta within the band.
fn flat_along_the_face(errors: &[topo::ValidationError]) -> bool {
    matches!(
        errors,
        [topo::ValidationError::EdgeAlongFaceUnread {
            cause: topo::AlongRefused::Flat,
            ..
        }]
    )
}

/// **A tied edge that comes back within the band of the face it left is not
/// certified.** At 0.3 ε and at 3 ε the horn refuses the embedding question by
/// exhausting the walk: at the depth floor, or at the pair budget. Red if it
/// certifies: a reading that parts the two faces beside the origin does not
/// answer for the dip.
#[test]
fn an_edge_back_within_the_band_of_the_face_it_left_is_not_certified() {
    let tol = Tol::witness();
    for bands in [0.3, 3.0] {
        let errors = at_rest(&horn(&quartic(bands * tol.eps())), tol);
        assert!(walked_out(&errors), "{bands} ε: {errors:?}");
    }
}

/// **A blade builds where its edge clears the floor it left, and not where
/// it comes back to it** (`docs/DESIGN.md` `[topology.tiers]`). No edge of the
/// floor is tied to the blade's, which leaves along the middle of the floor:
/// what the question is held to at the vertex is tier 3's side of the edge
/// off the floor, the same in every body here. With the dip at 30 ε and at
/// 0.2 the blade is valid, as built, turned and mirrored, each image
/// finished afresh. With it at 0.3 ε and 3 ε the side is still kept, and the
/// question refuses for what the edge does 3 m on, not for want of a fact.
/// Red if a clear one refuses, or if the side is taken to answer for the
/// dip.
#[test]
fn a_blade_builds_where_its_edge_clears_the_floor_and_not_where_it_comes_back() {
    let tol = Tol::witness();
    let eps = tol.eps();
    for dip in [30.0 * eps, 0.2] {
        let body = match import_step(
            &blade(&quartic(dip)).step(eps),
            &ImportOptions::default(),
            tol,
        ) {
            Ok(StepImport::Solid { body, .. }) => body,
            other => panic!("a dip of {dip:e}: {other:?}"),
        };
        let axis = Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0);
        let at = Point3::new(0.3, -0.2, 0.1);
        let turn = Affine3::rotation_about_axis(at, axis, 0.7);
        let rigid = geom_core::test_support::rigid(&turn, tol);
        let across = topo::Reflection::across(at, axis, tol).unwrap();
        for (what, image) in [
            ("turned", topo::transform_rigid(&body, &rigid).unwrap()),
            ("mirrored", topo::mirror_body(&body, &across, tol).unwrap()),
        ] {
            let read = topo::finish(topo::Built::of(image), tol);
            assert!(read.is_ok(), "a dip of {dip:e}, {what}: {:?}", read.err());
        }
    }
    for bands in [0.3, 3.0] {
        let errors = at_rest(&blade(&quartic(bands * eps)), tol);
        assert!(walked_out(&errors), "a dip of {bands} ε: {errors:?}");
    }
}

/// **A blade builds over a floor on a ball and on a ring, bulging and
/// sinking** ([`blade_over_a_round`]): the side tier 3 keeps is read off a
/// sphere and off a ring torus, under either sense of the face. Red if either
/// kind is not read, or its sense is.
#[test]
fn a_blade_builds_over_a_floor_on_a_ball_or_a_ring() {
    let tol = Tol::witness();
    for (what, tube) in [("a ball", None), ("a ring", Some(10.0))] {
        for bulge in [1.0, -1.0] {
            let errors = at_rest(&blade_over_a_round(&quartic(0.2), bulge, tube), tol);
            assert!(errors.is_empty(), "{what}, bulging {bulge}: {errors:?}");
        }
    }
}

/// **A blade tied to a cone's ruling is held by its tie, though tier 3 also
/// keeps a side of it off the cone** ([`blade_on_a_cones_ruling`]), which the
/// question does not read. The question answers, and what is left is tier 3′'s
/// own reading of two tied edges beside their vertex
/// (`work/topo/census-reads-two-arcs-sharing-a-vertex-by-meets-stretches-not-their-largest-distance.md`).
/// Red if a side not read refuses the edge its tie holds.
#[test]
fn a_blade_on_a_cones_ruling_is_held_by_its_tie() {
    let errors = at_rest(&blade_on_a_cones_ruling(&quartic(0.2)), Tol::witness());
    assert!(
        matches!(
            errors.as_slice(),
            [topo::ValidationError::UnrecordedContact { .. }]
        ),
        "{errors:?}"
    );
}

/// **An edge that hugs the face it left is not certified, tied at the vertex
/// or not.** The edge bends one way throughout and stands at most `1e-4` ε,
/// and at most 0.3 ε, off the floor for 3 m, so its contact at the origin is
/// of order two with nothing conceded, and one cell can hold all of the
/// hug. On the horn tier 3 refuses the tie's bend; on the blade no edge is
/// tied, and tier 3 refuses the edge's bend off the floor. Red if tier 3
/// reads either by its sign.
#[test]
fn an_edge_that_hugs_the_face_it_left_is_not_certified() {
    let tol = Tol::witness();
    for bands in [1e-4, 0.3] {
        let tied = at_rest(&horn(&hugging(3.0, bands * tol.eps())), tol);
        assert!(
            matches!(
                tied.as_slice(),
                [topo::ValidationError::TiedVertexUnread { .. }]
            ),
            "the horn, {bands} ε: {tied:?}"
        );
        let untied = at_rest(&blade(&hugging(3.0, bands * tol.eps())), tol);
        assert!(
            flat_along_the_face(&untied),
            "the blade, {bands} ε: {untied:?}"
        );
    }
}

/// **The blade over a floor cut along an arc**, its curvature `1 / 10` at
/// the origin, that leaves the origin along the blade's edge in the floor's
/// own plane. Past the arc a trough falls away at [`FALL`]: a cylinder whose
/// rulings run along `y` and down, so that it stands under the blade as the
/// floor does. The blade's edge and the arc are tied at the origin.
fn blade_beside_an_arc(edge: &Edge) -> Solid<'static> {
    /// How fast the trough falls along `y`.
    const FALL: f64 = 0.25;
    let mut solid = blade(edge);
    let root = (1.0 + FALL * FALL).sqrt();
    let radius = 10.0 * root / FALL;
    // How far the trough stands off its lowest ruling's plane at `x = 4`.
    let off = (radius - (radius * radius - 16.0).sqrt()) * root;
    solid.points.retain(|(n, _)| !["c1", "e1"].contains(n));
    solid.points.extend([
        ("p", (4.0, off / FALL, 0.0)),
        ("q", (4.0, 2.0, off - 2.0 * FALL)),
        ("m", (0.0, 2.0, -2.0 * FALL)),
    ]);
    let (long, up) = (radius * root / FALL, radius * root);
    solid.curves.extend([
        (
            "o",
            "p",
            Curve::Ellipse {
                centre: (0.0, long, 0.0),
                axis: Z,
                major: minus(Y),
                radii: (long, radius),
            },
        ),
        (
            "m",
            "q",
            Curve::Ellipse {
                centre: (0.0, 2.0, up - 2.0 * FALL),
                axis: minus(Y),
                major: minus(Z),
                radii: (up, radius),
            },
        ),
    ]);
    solid
        .faces
        .retain(|(lp, _)| !(lp.contains(&"c1") || lp.contains(&"e1")));
    solid.faces.extend([
        (
            vec!["a1", "a2", "b2", "d1", "g1", "m", "q", "b1"],
            Carrier::Plane(Y),
        ),
        (vec!["b0", "b1", "q", "p", "c0"], Carrier::Plane(X)),
        (vec!["o", "m", "g1"], Carrier::Plane(X)),
        (vec!["o", "e0", "c0", "p"], Carrier::Plane(Z)),
        (
            vec!["o", "p", "q", "m"],
            Carrier::Cylinder {
                at: (0.0, radius * FALL / root, radius / root),
                axis: (0.0, 1.0 / root, -FALL / root),
                zero: (0.0, -FALL / root, -1.0 / root),
                radius,
                outward: false,
            },
        ),
    ]);
    solid
}

/// **The blade over a floor cut away along an arc** of radius 10 that leaves
/// the origin along the blade's edge in the floor's own plane: the slab under
/// the floor ends on the arc's upright cylinder, and past it the slot is open
/// to below. The blade's edge and the arc are tied at the origin.
fn blade_over_an_edge(edge: &Edge) -> Solid<'static> {
    let mut solid = blade(edge);
    let radius = 10.0f64;
    let across = radius - (radius * radius - 16.0).sqrt();
    solid
        .points
        .retain(|(n, _)| !["b1", "c1", "e1"].contains(n));
    solid.points.extend([
        ("l", (0.0, 0.0, -1.0)),
        ("m", (0.0, 2.0, -1.0)),
        ("p", (4.0, across, 0.0)),
        ("q", (4.0, across, -1.0)),
    ]);
    let arc = |z: f64| Curve::Ellipse {
        centre: (0.0, radius, z),
        axis: Z,
        major: minus(Y),
        radii: (radius, radius),
    };
    solid
        .curves
        .extend([("o", "p", arc(0.0)), ("l", "q", arc(-1.0))]);
    let gone = |lp: &[&str]| ["b1", "c1", "e1"].iter().any(|n| lp.contains(n));
    solid.faces.retain(|(lp, _)| !gone(lp));
    solid.faces.extend([
        (
            vec!["a0", "a1", "m", "l", "q", "b0"],
            Carrier::Plane(minus(Z)),
        ),
        (vec!["a1", "a2", "b2", "d1", "g1", "m"], Carrier::Plane(Y)),
        (vec!["b0", "q", "p", "c0"], Carrier::Plane(X)),
        (vec!["o", "l", "m", "g1"], Carrier::Plane(X)),
        (vec!["o", "e0", "c0", "p"], Carrier::Plane(Z)),
        (
            vec!["o", "p", "q", "l"],
            Carrier::Cylinder {
                at: (0.0, radius, 0.0),
                axis: Z,
                zero: minus(Y),
                radius,
                outward: false,
            },
        ),
    ]);
    solid
}

/// **An edge whose tie parts it from the floor's edge and not from the
/// floor is not certified**: the blade hugs the floor for 3 m, at `1e-4` ε
/// and at 0.3 ε, over a floor cut away along an arc
/// ([`blade_over_an_edge`]). The tie is tier 3's and far past the band, but
/// all of it lies in the floor's own plane, along which the floor runs under
/// the blade. Tier 3 refuses the edge's bend off the floor before the
/// question is asked. That the question holds no edge by such a tie is
/// `injective`'s own row
/// (`a_tangent_side_is_held_to_every_tie_of_its_edge`).
///
/// The neighbour that is certified is the blade a metre off the floor at 3 m,
/// tied to it by such an arc, over a trough and not an open side
/// ([`blade_beside_an_arc`]): against an upright wall the blade is tied by two
/// edges that bend in different planes, which no separator reads. What is
/// left of it is tier 3′'s own reading of two tied edges beside their vertex
/// (`work/topo/census-reads-two-arcs-sharing-a-vertex-by-meets-stretches-not-their-largest-distance.md`),
/// asked only once the embedding question has answered.
#[test]
fn an_edge_tied_only_within_the_faces_plane_is_not_certified() {
    use topo::ValidationError::UnrecordedContact;
    let tol = Tol::witness();
    let clear = at_rest(&blade_beside_an_arc(&hugging(3.0, 1.0)), tol);
    assert!(
        matches!(clear.as_slice(), [UnrecordedContact { .. }]),
        "clear of the floor: {clear:?}"
    );
    for bands in [1e-4, 0.3] {
        let errors = at_rest(&blade_over_an_edge(&hugging(3.0, bands * tol.eps())), tol);
        assert!(flat_along_the_face(&errors), "{bands} ε: {errors:?}");
    }
}

/// **An edge that keeps rising is embedded at any height, and one that goes
/// level within the band is not**: the horn, tied at the origin at 100 ε a
/// metre. Its edge rises on, at 0.1 ε a metre, to 0.3 ε over the floor at 3 m,
/// and lifts; what refuses the body is tier 3′'s reading of the two tied edges
/// beside their vertex, asked once the embedding question has answered. Or it
/// bends back at 0.3 ε, runs level to 3 m and lifts, and the question does not
/// certify it. Red if a height or a length is asked of an edge that rises, or
/// if the level run is certified.
#[test]
fn an_edge_that_keeps_rising_is_embedded_and_a_level_one_is_not() {
    use topo::ValidationError::{EmbeddingUncertified, UnrecordedContact};
    let tol = Tol::witness();
    let eps = tol.eps();
    let bend = 100.0 * eps;
    let rising = bending(&[1e-3, 3.0, 4.0], &[bend, 1e-4 * eps, 0.2]);
    let errors = at_rest(&horn(&rising), tol);
    assert!(
        matches!(errors.as_slice(), [UnrecordedContact { .. }]),
        "rising: {errors:?}"
    );
    let turn = (0.3 * eps / bend).sqrt();
    let level = bending(&[turn, 2.0 * turn, 3.0, 4.0], &[bend, -bend, 0.0, 0.2]);
    let errors = at_rest(&horn(&level), tol);
    assert!(
        matches!(errors.as_slice(), [EmbeddingUncertified { .. }]),
        "level: {errors:?}"
    );
}

/// **The blade over a floor that is cut away under it and comes back.** A pit
/// opens at the origin between the floor's edge to `(2, −1)` and the wall in
/// `x = 0`, so the blade's edge leaves along the floor's plane outside the
/// floor's corner, and nothing of the floor is on its ray. Past the pit the
/// floor runs under the blade again: from `x = 2`, or from a point of it that
/// curls back to `(tip, 0)`.
fn blade_over_a_pit(edge: &Edge, tip: Option<f64>) -> Solid<'static> {
    const DEEP: f64 = -0.5;
    let mut solid = blade(edge);
    solid.points.retain(|(n, _)| *n != "e1");
    solid.points.extend([
        ("r1", (2.0, -1.0, 0.0)),
        ("r2", (2.0, 2.0, 0.0)),
        ("k", (0.0, 0.0, DEEP)),
        ("u", (2.0, -1.0, DEEP)),
        ("n", (2.0, 2.0, DEEP)),
        ("m", (0.0, 2.0, DEEP)),
    ]);
    solid.faces.retain(|(lp, _)| !lp.contains(&"e1"));
    let (mut floor, mut pit) = (vec!["o", "e0", "c0", "c1", "r2"], vec!["k", "u"]);
    // The wall under the pit's side from `a` to `b`.
    let wall = |a: P, b: P| {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let run = dx.hypot(dy);
        Carrier::Plane((-dy / run, dx / run, 0.0))
    };
    let (r1, r2) = ((2.0, -1.0, 0.0), (2.0, 2.0, 0.0));
    solid
        .faces
        .push((vec!["o", "r1", "u", "k"], wall((0.0, 0.0, 0.0), r1)));
    if let Some(tip) = tip {
        let t = (tip, 0.0, 0.0);
        solid.points.extend([("t", t), ("w", (tip, 0.0, DEEP))]);
        floor.push("t");
        pit.push("w");
        solid.faces.extend([
            (vec!["r1", "t", "w", "u"], wall(r1, t)),
            (vec!["t", "r2", "n", "w"], wall(t, r2)),
        ]);
    } else {
        solid.faces.push((vec!["r1", "r2", "n", "u"], wall(r1, r2)));
    }
    floor.push("r1");
    pit.extend(["n", "m"]);
    solid.faces.extend([
        (floor, Carrier::Plane(Z)),
        (pit, Carrier::Plane(Z)),
        (vec!["o", "k", "m", "g1"], Carrier::Plane(X)),
        (
            vec!["a1", "a2", "b2", "d1", "g1", "m", "n", "r2", "c1", "b1"],
            Carrier::Plane(Y),
        ),
    ]);
    solid
}

/// **An edge that leaves outside a floor's corner is parted from the floor
/// wherever the floor comes back under it** ([`blade_over_a_pit`]): from 2 m
/// on, or from 5 cm. With the dip at 30 ε and at 0.2 the blade builds. At
/// 0.3 ε and 3 ε over the floor 3 m on, and where it hugs the floor within
/// 0.3 ε for 3 m, it is refused. No end of the edge has a fact of tier 3's:
/// planes part the pair near the origin, as they did before an edge on the
/// far side of a piece went unasked. Red if the edge's way at the origin
/// answers for what it does over the floor further on.
#[test]
fn a_blade_over_a_pit_builds_where_it_clears_the_floor_past_it() {
    let tol = Tol::witness();
    let eps = tol.eps();
    for tip in [None, Some(0.05)] {
        for dip in [30.0 * eps, 0.2] {
            let errors = at_rest(&blade_over_a_pit(&quartic(dip), tip), tol);
            assert!(errors.is_empty(), "{tip:?}, a dip of {dip:e}: {errors:?}");
        }
        for (what, edge) in [
            ("a dip of 0.3 ε", quartic(0.3 * eps)),
            ("a dip of 3 ε", quartic(3.0 * eps)),
            ("a hug of 0.3 ε", hugging(3.0, 0.3 * eps)),
        ] {
            let errors = at_rest(&blade_over_a_pit(&edge, tip), tol);
            assert!(!errors.is_empty(), "{tip:?}, {what}");
        }
    }
}

/// **A block whose top steps down from a plane to a round floor.** The roof is
/// the plane `z = -y/2` over `y < 0`, and its edge along the step is straight,
/// in two edges that meet at the origin. The floor, over `y > 0`, is a cylinder
/// of radius 40 under that line, tangent to it at the origin. To `x > 0` the
/// floor's own arc leaves the origin beside the roof's edge, and the two are
/// tied. To `x < 0` a pit opens in the floor, a metre deep and a metre across,
/// and past it, at `x = -gap`, the floor stands under the roof's edge again.
fn step_with_a_pit(gap: f64) -> Solid<'static> {
    const FAR: f64 = 40.0;
    let at = |x: f64| (FAR * FAR - x * x).sqrt() - FAR;
    let (low, lip) = (at(4.0), at(gap));
    let arc = |y: f64| Curve::Ellipse {
        centre: (0.0, y, -FAR),
        axis: Y,
        major: Z,
        radii: (FAR, FAR),
    };
    let root = 1.25_f64.sqrt();
    Solid {
        points: vec![
            ("o", (0.0, 0.0, 0.0)),
            ("pa", (-4.0, 0.0, 0.0)),
            ("pb", (4.0, 0.0, 0.0)),
            ("pc", (4.0, -2.0, 1.0)),
            ("pd", (-4.0, -2.0, 1.0)),
            ("fa", (-4.0, 0.0, low)),
            ("fb", (4.0, 0.0, low)),
            ("fc", (4.0, 2.0, low)),
            ("fd", (-4.0, 2.0, low)),
            ("o1", (0.0, 1.0, 0.0)),
            ("k", (0.0, 0.0, -1.0)),
            ("k1", (0.0, 1.0, -1.0)),
            ("t", (-gap, 0.0, lip)),
            ("t1", (-gap, 1.0, lip)),
            ("m", (-gap, 0.0, -1.0)),
            ("m1", (-gap, 1.0, -1.0)),
            ("a0", (-4.0, -2.0, -3.0)),
            ("a1", (-4.0, 2.0, -3.0)),
            ("b0", (4.0, -2.0, -3.0)),
            ("b1", (4.0, 2.0, -3.0)),
        ],
        curves: vec![
            ("o", "fb", arc(0.0)),
            ("fa", "t", arc(0.0)),
            ("t1", "o1", arc(1.0)),
            ("fd", "fc", arc(2.0)),
        ],
        faces: vec![
            (
                vec!["o", "pa", "pd", "pc", "pb"],
                Carrier::Plane((0.0, 0.5 / root, 1.0 / root)),
            ),
            (vec!["o", "pb", "fb"], Carrier::Plane(Y)),
            (vec!["o", "k", "m", "t", "fa", "pa"], Carrier::Plane(Y)),
            (
                vec!["o", "fb", "fc", "fd", "fa", "t", "t1", "o1"],
                Carrier::Cylinder {
                    at: (0.0, 0.0, -FAR),
                    axis: Y,
                    zero: Z,
                    radius: FAR,
                    outward: true,
                },
            ),
            (vec!["k", "k1", "m1", "m"], Carrier::Plane(Z)),
            (vec!["o", "o1", "k1", "k"], Carrier::Plane(minus(X))),
            (vec!["t", "m", "m1", "t1"], Carrier::Plane(X)),
            (vec!["o1", "t1", "m1", "k1"], Carrier::Plane(minus(Y))),
            (vec!["b0", "b1", "fc", "fb", "pb", "pc"], Carrier::Plane(X)),
            (
                vec!["a0", "pd", "pa", "fa", "fd", "a1"],
                Carrier::Plane(minus(X)),
            ),
            (vec!["a1", "fd", "fc", "b1"], Carrier::Plane(Y)),
            (vec!["a0", "b0", "pc", "pd"], Carrier::Plane(minus(Y))),
            (vec!["a0", "a1", "b1", "b0"], Carrier::Plane(minus(Z))),
        ],
    }
}

/// **A roof tied to a round floor at one end of its edge is parted from it at
/// the other wherever the floor comes back** ([`step_with_a_pit`]): the block
/// builds with the floor back at 2 m and where it stands 30 ε under the edge,
/// and is refused where it stands 3 ε, 1.1 ε, 0.9 ε or 0.3 ε under it. The
/// roof's own plane parts the pair at the origin. Red if the tie at one end
/// answers for the other.
#[test]
fn a_step_over_a_pit_builds_where_its_edge_clears_the_floor_past_it() {
    let tol = Tol::witness();
    // Where the floor stands so many bands under the edge.
    let gap = |bands: f64| (80.0 * bands * tol.eps()).sqrt();
    for gap in [2.0, gap(30.0)] {
        let errors = at_rest(&step_with_a_pit(gap), tol);
        assert!(errors.is_empty(), "the floor back at {gap:e}: {errors:?}");
    }
    for bands in [3.0, 1.1, 0.9, 0.3] {
        let errors = at_rest(&step_with_a_pit(gap(bands)), tol);
        assert!(!errors.is_empty(), "the floor {bands} ε under the edge");
    }
}

/// **A ledge over a round wall whose rim lies in the ledge's own plane.** The
/// ledge is `z = 0` over `y < 0`, and its edge along `y = 0` is straight, in two
/// edges that meet at the origin. The wall is a cylinder of radius 2, upright,
/// tangent to that line at the origin. To `x > 0` its rim leaves the origin
/// beside the ledge's edge, in the ledge's plane, under a block that stands on
/// both, its underside a cone through the rim, and the two are tied. To
/// `x < 0` the wall stops `drop` under the ledge: the ledge's edge leaves the
/// origin outside the wall's corner, and the wall runs on under it. The
/// ledge's plane holds the rim, so what parts the two faces at the origin is
/// the wall's cylinder. The body ends in a plane through the wall's axis. At a
/// `tilt` the wall is turned about the origin, its rim toward the ledge.
fn ledge_over_a_round_wall(drop: f64, tilt: f64) -> Solid<'static> {
    const FAR: f64 = 2.0;
    /// How far round the axis from the origin the body ends.
    const TURN: f64 = 0.5;
    /// How fast the block's underside rises toward the axis.
    const RISE: f64 = 0.5;
    /// How fast the wall under the ledge's other end leans back from it.
    const UNDER: f64 = 0.5;
    // The axis, `tilt` round the origin from the ledge's normal in its plane.
    let (lean, up) = tilt.sin_cos();
    let axis = (FAR * lean, FAR * up);
    let (sin, cos) = (TURN - tilt).sin_cos();
    let on = |radius: f64, z: f64| (axis.0 + radius * sin, axis.1 - radius * cos, z);
    let end = |y: f64, z: f64| (axis.0 + (axis.1 - y) * sin / cos, y, z);
    let back = axis.1 - (FAR * FAR - (1.0 + axis.0).powi(2)).sqrt();
    let toward = (-lean, -up, 0.0);
    let arc = |radius: f64, z: f64| Curve::Ellipse {
        centre: (axis.0, axis.1, z),
        axis: Z,
        major: toward,
        radii: (radius, radius),
    };
    let round = |radius: f64| Carrier::Cylinder {
        at: (axis.0, axis.1, 0.0),
        axis: Z,
        zero: toward,
        radius,
        outward: false,
    };
    Solid {
        points: vec![
            ("o", (0.0, 0.0, 0.0)),
            ("k", (0.0, 0.0, -drop)),
            ("a", (-1.0, 0.0, 0.0)),
            ("b", end(0.0, 0.0)),
            ("pc", end(-2.0, 0.0)),
            ("pd", (-1.0, -2.0, 0.0)),
            ("q0", (-1.0, -2.0, -1.0)),
            ("q1", end(-2.0, -1.0)),
            ("w0", (-1.0, back, -1.0)),
            ("w1", on(FAR, -1.0)),
            ("r", on(FAR, 0.0)),
            ("s", (-1.0, back, -drop)),
            ("d", (-1.0, -UNDER * drop, -drop)),
            ("e", (0.0, -UNDER * drop, -drop)),
            ("u", (0.0, 0.0, 1.0)),
            ("v", end(0.0, 1.0)),
            ("y1", (axis.0 - lean, axis.1 - up, RISE)),
            ("y2", on(1.0, RISE)),
            ("z1", (axis.0 - lean, axis.1 - up, 1.0)),
            ("z2", on(1.0, 1.0)),
        ],
        curves: vec![
            ("o", "r", arc(FAR, 0.0)),
            ("s", "k", arc(FAR, -drop)),
            ("w0", "w1", arc(FAR, -1.0)),
            ("y1", "y2", arc(1.0, RISE)),
            ("z1", "z2", arc(1.0, 1.0)),
        ],
        faces: vec![
            (vec!["o", "a", "pd", "pc", "b"], Carrier::Plane(Z)),
            (vec!["o", "b", "v", "u"], Carrier::Plane(minus(Y))),
            (vec!["o", "u", "z1", "y1"], Carrier::Plane((-up, lean, 0.0))),
            (
                vec!["o", "y1", "y2", "r"],
                Carrier::Cone {
                    apex: (axis.0, axis.1, RISE * FAR),
                    axis: minus(Z),
                    zero: toward,
                    half_angle: (1.0 / RISE).atan(),
                    outward: false,
                },
            ),
            (vec!["o", "r", "w1", "w0", "s", "k"], round(FAR)),
            (
                vec!["o", "e", "d", "a"],
                Carrier::Plane((0.0, 1.0 / UNDER.hypot(1.0), -UNDER / UNDER.hypot(1.0))),
            ),
            (vec!["o", "k", "e"], Carrier::Plane(minus(X))),
            (vec!["k", "s", "d", "e"], Carrier::Plane(Z)),
            (
                vec!["q1", "w1", "r", "y2", "z2", "v", "b", "pc"],
                Carrier::Plane((cos, sin, 0.0)),
            ),
            (
                vec!["q0", "pd", "a", "d", "s", "w0"],
                Carrier::Plane(minus(X)),
            ),
            (vec!["q0", "q1", "pc", "pd"], Carrier::Plane(minus(Y))),
            (vec!["q0", "w0", "w1", "q1"], Carrier::Plane(minus(Z))),
            (vec!["y1", "z1", "z2", "y2"], round(1.0)),
            (vec!["u", "v", "z2", "z1"], Carrier::Plane(Z)),
        ],
    }
}

/// Whether `errors` is the question's one refusal of a tangency at the origin
/// of the ledge and the cone under the block with no fact of tier 3's: the
/// import keys them 1 and 4.
fn untied_at_the_origin(errors: &[topo::ValidationError]) -> bool {
    let [
        topo::ValidationError::EmbeddingUncertified {
            refusal: topo::clearance::EngineRefusal::TangencyUnread { a, b, .. },
            ..
        },
    ] = errors
    else {
        return false;
    };
    [a, b].map(|f| format!("{f:?}")) == ["FaceKey(1v1)", "FaceKey(4v1)"]
}

/// **A ledge whose plane holds the rim of the wall under it is embedded**
/// ([`ledge_over_a_round_wall`]): no plane parts the ledge from the wall at
/// the origin, and the wall's own cylinder does, held to the tie at the one
/// end of the ledge's edge that has one. The other end leaves outside the
/// wall's corner, with no fact, and is parted from it by a plane. The body
/// builds with the wall half a metre, a centimetre and a millimetre under that
/// end. Red if the end with no fact is asked for one, or if the cylinder has to
/// part every piece of the ledge.
///
/// **With the rim turned toward the ledge it is refused**: tilted so that the
/// rim dips past the ledge's line by 0.1 ε to 30 ε. The two leave the origin at
/// a decided angle there, so tier 3 ties nothing, and the question refuses at
/// once for the tangency it finds with no fact, of the ledge and the cone under
/// the block, before it reads the wall. At ε 1e-12 the import does not place the
/// origin's vertex. What holds the reading above to its facts is the unit rows'
/// (`injective::presentation_rows`, `a_ledge_over_a_wall_hung_from_its_plane_…`
/// and `no_ledge_is_parted_from_a_wall_that_comes_through_it`): no dip that
/// goes with a kept tie is deeper than ε.
#[test]
fn a_ledge_in_the_plane_of_its_walls_rim_is_embedded_and_not_past_it() {
    let tol = Tol::witness();
    for drop in [0.5, 1e-2, 1e-3] {
        let errors = at_rest(&ledge_over_a_round_wall(drop, 0.0), tol);
        assert!(errors.is_empty(), "the wall {drop} m under: {errors:?}");
    }
    for dip in [0.1, 0.9, 1.1, 3.0, 30.0] {
        // A tilt `t` dips the rim by `t²`, at `2t` along the line.
        let tilt = (dip * tol.eps()).sqrt();
        let step = ledge_over_a_round_wall(0.5, tilt).step(tol.eps());
        match import_step(&step, &ImportOptions::default(), tol) {
            Err(StepImportError::TierInvalid { errors, .. }) => {
                assert!(untied_at_the_origin(&errors), "{dip} ε past: {errors:?}");
            }
            Err(other) => {
                assert!(tol.eps() < 1e-11, "{dip} ε past the line: {other:?}");
            }
            Ok(_) => panic!("the rim {dip} ε past the ledge's line"),
        }
    }
}
