//! **A plane's horn of two arcs** ([`horn_tied`]): two circles on a
//! plane face leaving a vertex `V` along one ray, tangent there inside
//! one another, the face the crescent between them, one of them shared.
//! The curve's graph reading ([`graph_read`]) reads the other one leaving
//! back along its own ray from tier 3's tie, one order up, so the
//! shared arc is read alone; its reflex twin (the face all round the
//! two), a horn tied the other way, one whose arcs bend alike to second
//! order, and one whose other arc recrosses inside the cell, are not.

use super::super::margin_rows::{band, iv0, key, v3};
use super::*;

/// Which circle of [`two_arc_horn`] the face's shared edge `E` is.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Shared {
    /// The outer circle (the larger radius, bending less).
    Outer,
    /// The inner circle.
    Inner,
}

/// What tier 3 keeps at `V` in [`two_arc_horn`].
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kept {
    /// The tie true to the geometry: `O` parted past `E` toward the
    /// inner circle's side, by the arcs' difference of curvature.
    True,
    /// The tie parting the other way, by the same amount.
    Away,
    /// No tie.
    None,
}

/// The other arc `O`'s carrier in [`two_arc_horn`].
#[derive(Clone, Copy, Debug, PartialEq)]
enum Other {
    /// The circle of the given radius.
    Circle,
    /// An ellipse tangent to the ray at `V` at an end of its axis along
    /// the ray, `a` along it and `b` across: its curvature at `V` is
    /// `b/a²`, set to `E`'s, so the two part only at fourth order.
    Osculating,
    /// The circle of the given radius turned about `V` by the given
    /// angle toward the bend's other side: it leaves `V` leaning onto
    /// `E`'s far side, and crosses `E` only past the cell.
    Leaning(f64),
    /// An ellipse through `V` tangent to the ray off its axes, bending at
    /// `V` more than `E` toward `E`'s centre but flattening along the
    /// ray, so it recrosses `E` a few hundredths from `V`.
    Recrossing,
}

/// A pose of the program: the ray's angle on the plane, the reflection
/// across it (`bend` `±1`: the arcs bend toward `bend` times the ray's
/// left), and where `V` is.
#[derive(Clone, Copy, Debug)]
struct Pose {
    theta: f64,
    bend: f64,
    at: (f64, f64),
}

/// The poses rows walk: as built (along `+x`, `V` the origin), turned
/// about a generic angle, a hundred units out at non-dyadic coordinates,
/// and each mirrored across the ray's line.
fn poses() -> Vec<Pose> {
    let mut all = Vec::new();
    for (theta, at) in [
        (0.0, (0.0, 0.0)),
        (0.8, (0.0, 0.0)),
        (2.6, (0.0, 0.0)),
        (4.1, (60.0 + 1.0 / 3.0, -80.0 - 1.0 / 7.0)),
    ] {
        for bend in [1.0, -1.0] {
            all.push(Pose { theta, bend, at });
        }
    }
    all
}

/// The cell holding `V` in the ray's frame (along it, across it toward
/// the bend): a hundredth behind `V` and five ahead, a hundredth across.
const AT_V: ((f64, f64), (f64, f64)) = ((-0.01, 0.05), (-0.01, 0.01));

/// [`AT_V`] ten times smaller, where arcs in ratio two are read in every
/// pose: over [`AT_V`] the curve's own slope over `R` spreads the bend's
/// enclosure past its size once the ray is turned off the column axis.
const NEAR_V: ((f64, f64), (f64, f64)) = ((-1e-3, 5e-3), (-1e-3, 1e-3));

/// [`AT_V`] ten thousand times smaller, for arcs whose curvatures are a
/// thousandth apart.
const AT_TIP: ((f64, f64), (f64, f64)) = ((-1e-6, 5e-6), (-1e-6, 1e-6));

/// A cell in the ray's frame: its range along the ray, and across it.
type Cell = ((f64, f64), (f64, f64));

/// An arc with its span, and its far end in the ray's frame.
type Arc = ((Curve3<Interval>, (Interval, Interval)), (f64, f64));

/// The radii rows walk, each with the cell holding `V` it is read in:
/// radii in ratio two, and a thousandth over one.
const RADII: [((f64, f64), Cell); 2] = [((0.5, 0.25), NEAR_V), ((0.5005, 0.5), AT_TIP)];

/// **A plane's horn of two arcs**: on `z = 0` in `pose`, the outer
/// circle of radius `big` and the inner of radius `small` (`small <
/// big`), each tangent to the ray at `V` (key 11), leaving it along the
/// ray and bending toward the pose's bend, each over a half unit of its
/// length to its far end (keys 12, 13). `E` (key 2) is the `shared` one,
/// `O` (key 1) the other, with `O`'s carrier `other`. The loop runs out
/// along the outer and back along the inner (the face the crescent
/// between them) where `between`, else the other way (the face all round
/// them). Tier 3 keeps `kept` at `V`. `E` is shared, and `V`. Read by
/// [`present_plane`] in the cell `cell` of the ray's frame (across it
/// toward the bend), taken as its chart hull: the zero, or why it is not
/// presented.
#[allow(clippy::too_many_arguments)]
fn two_arc_horn(
    pose: Pose,
    (big, small): (f64, f64),
    shared: Shared,
    other: Other,
    between: bool,
    kept: Kept,
    (s, w): ((f64, f64), (f64, f64)),
) -> Result<Zero, Option<Unpresented>> {
    let Pose { theta, bend, at: o } = pose;
    let along = (theta.cos(), theta.sin());
    let left = (-theta.sin(), theta.cos());
    // The ray's frame `(s, w)`, `w` toward the bend, onto the plane.
    let frame = |(a, b): (f64, f64)| {
        let b = b * bend;
        (
            o.0 + a * along.0 + b * left.0,
            o.1 + a * along.1 + b * left.1,
        )
    };
    let v = frame((0.0, 0.0));
    // The circle of radius `r` tangent at `V`, its centre toward the bend,
    // over a half unit of length; its far end in the ray's frame.
    let circle = |r: f64| {
        let span = 0.5 / r;
        (
            (
                circle_from(frame((0.0, r)), v, r, bend),
                (iv0(0.0), iv0(span)),
            ),
            (r * span.sin(), r * (1.0 - span.cos())),
        )
    };
    let (outer, outer_far) = circle(big);
    let (inner, inner_far) = circle(small);
    let (e_arc, e_far, o_circle, o_far) = match shared {
        Shared::Outer => (outer, outer_far, inner, inner_far),
        Shared::Inner => (inner, inner_far, outer, outer_far),
    };
    let r_e = if shared == Shared::Outer { big } else { small };
    let r_o = if shared == Shared::Outer { small } else { big };
    let (o_arc, o_far) = match other {
        Other::Circle => (o_circle, o_far),
        Other::Leaning(lean) => {
            let turn = |(x, y): (f64, f64)| {
                let (sn, cs) = (-lean).sin_cos();
                (x * cs - y * sn, x * sn + y * cs)
            };
            let span = 0.5 / r_o;
            (
                (
                    circle_from(frame(turn((0.0, r_o))), v, r_o, bend),
                    (iv0(0.0), iv0(span)),
                ),
                turn((r_o * span.sin(), r_o * (1.0 - span.cos()))),
            )
        }
        Other::Osculating => {
            // `b/a² = 1/r_e`, `a` a tenth longer than `r_e`.
            let a = 1.1 * r_e;
            let b = a * a / r_e;
            ellipse_at(&frame, bend, (a, b), 0.0, 0.5 / a)
        }
        Other::Recrossing => {
            // An ellipse started a fifth of a turn off its minor axis's
            // end, its tangent there along the ray: its curvature at `V`
            // a few hundredths above `E`'s and its rate of change of
            // curvature against it.
            recrossing(&frame, bend, r_e)
        }
    };
    let outer_is_e = shared == Shared::Outer;
    // The face on the loop's left: out along the outer and back along
    // the inner, both counted along the ray where the bend is `+1`.
    let outer_plus = between == (bend > 0.0);
    let (e_plus, o_plus) = if outer_is_e {
        (outer_plus, !outer_plus)
    } else {
        (!outer_plus, outer_plus)
    };
    let edges = vec![
        rim(1, [11, 13], o_arc, o_plus),
        rim(2, [11, 12], e_arc, e_plus),
    ];
    // `O` past `E` toward the inner side where `E` is the outer.
    let toward = |sign: f64| {
        let d = 1.0 / small - 1.0 / big;
        let k = sign * bend * if outer_is_e { d } else { -d };
        v3(k * left.0, k * left.1, 0.0)
    };
    let ties = match kept {
        Kept::None => Vec::new(),
        Kept::True | Kept::Away => {
            let mut parting = toward(if kept == Kept::True { 1.0 } else { -1.0 });
            let swap = std::env::var_os("TAH_SWAP").is_some();
            if swap {
                parting = parting * at(-1.0);
            }
            if std::env::var_os("TAH_ALONGRAY").is_some() {
                parting = v3(along.0, along.1, 0.0);
            }
            vec![(
                11,
                Tie {
                    edges: if swap {
                        [1, 2].map(key)
                    } else {
                        [2, 1].map(key)
                    },
                    ends: [End::Start; 2],
                    ray: v3(along.0, along.1, 0.0),
                    parting,
                    parting_dir: parting,
                    arm: Some(geom_core::test_support::fixture_lever(at(1.0))),
                },
            )]
        }
    };
    let corners = [(s.0, w.0), (s.0, w.1), (s.1, w.0), (s.1, w.1)].map(&frame);
    let hull = |axis: fn((f64, f64)) -> f64| {
        corners
            .iter()
            .map(|&c| axis(c))
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(l, h), x| {
                (l.min(x), h.max(x))
            })
    };
    let local: &'static Local = Box::leak(Box::new(Local {
        edges: vec![0, 1],
        vertices: vec![key(11)],
    }));
    let piece = Piece {
        local,
        ..plane_piece(
            edges,
            &[(11, v), (12, frame(e_far)), (13, frame(o_far))],
            ties,
            (hull(|c| c.0), hull(|c| c.1)),
        )
    };
    let shared_edges: &[usize] = if std::env::var_os("TAH_ALONE").is_some() {
        &[]
    } else {
        &[1]
    };
    match present_plane(&piece, shared_edges, &[key(11)], band()) {
        Ok(Presentation::Of(q)) => Ok(q.zero),
        Ok(_) => Err(None),
        Err(e) => Err(Some(e)),
    }
}

/// The ellipse of semi-axes `a` (along its first axis) and `b`, whose
/// point at angle `t0` from the end of its second axis nearest `V` is
/// `V`, its tangent there along the ray (`frame`'s `+s`) and its centre
/// toward the bend, over `span` of angle from there; its far end in the
/// ray's frame.
fn ellipse_at(
    frame: &impl Fn((f64, f64)) -> (f64, f64),
    bend: f64,
    (a, b): (f64, f64),
    t0: f64,
    span: f64,
) -> Arc {
    // In its own frame the ellipse is `(a sin τ, b(1 − cos τ))` from its
    // point nearest `V`'s side, `τ = t0` at `V`: rotate it so that its
    // tangent there is along `+s`, and shift it so the point is `V`.
    let p = |tau: f64| (a * tau.sin(), b * (1.0 - tau.cos()));
    let d = (a * t0.cos(), b * t0.sin());
    let phi = d.1.atan2(d.0);
    let (c, s) = (phi.cos(), phi.sin());
    let p0 = p(t0);
    // The ray's frame of a point of the ellipse's own.
    let to_ray = |q: (f64, f64)| {
        let (x, y) = (q.0 - p0.0, q.1 - p0.1);
        (c * x + s * y, -s * x + c * y)
    };
    let centre = to_ray((0.0, b));
    // The ellipse's `cos` axis points from its centre to its point at
    // `τ = 0` (`(0, 0)` of its own, `−b` along its second axis), its
    // `sin` axis along its first.
    let x_axis = to_ray((0.0, 0.0));
    let x_axis = (x_axis.0 - centre.0, x_axis.1 - centre.1);
    let to_world_dir = |q: (f64, f64)| {
        let (o, e) = (frame((0.0, 0.0)), frame(q));
        (e.0 - o.0, e.1 - o.1)
    };
    let cos_dir = to_world_dir((x_axis.0 / b, x_axis.1 / b));
    let centre_w = frame(centre);
    // The `sin` axis is the ellipse's first; the frame's normal picks the
    // turn from `cos` to `sin` (`n × u`), which the bend mirrors.
    let curve = Curve3::Ellipse(geom::Ellipse::new(
        geom::Frame::new(
            Point3::new(centre_w.0, centre_w.1, 0.0),
            Vec3::new(0.0, 0.0, bend),
            Vec3::new(cos_dir.0, cos_dir.1, 0.0),
        ),
        geom_core::Size::fixture(b),
        geom_core::Size::fixture(a),
    ))
    .fixture_at(geom_core::lift::Embed);
    ((curve, (iv0(t0), iv0(t0 + span))), to_ray(p(t0 + span)))
}

/// [`Other::Recrossing`]'s ellipse against `E` of radius `r_e`: its
/// semi-axes and starting angle chosen so that its curvature at `V` is
/// `E`'s and three hundredths, falling off along the ray.
fn recrossing(frame: &impl Fn((f64, f64)) -> (f64, f64), bend: f64, r_e: f64) -> Arc {
    let t0 = 0.3_f64;
    let kappa = 1.03 / r_e;
    // Curvature `ab/(a² cos² t0 + b² sin² t0)^{3/2}` at `t0` with
    // `b = 2a`: solve for `a`.
    let q = (t0.cos().powi(2) + 4.0 * t0.sin().powi(2)).powf(1.5);
    let a = 2.0 / (kappa * q);
    ellipse_at(frame, bend, (a, 2.0 * a), t0, 0.5 / a)
}

/// Whether the read is `E` (key 2) alone.
fn read_alone(read: &Result<Zero, Option<Unpresented>>) -> bool {
    matches!(read, Ok(Zero::Curve(_, c)) if c.along.edges == [key(2)] && c.run.is_none())
}

/// **A plane's horn of two arcs, one shared, is read from its tie in
/// every pose** ([`two_arc_horn`] at the [`RADII`], each in its cell,
/// either arc shared, in each pose of [`poses`]):
/// the crescent between them, tier 3's tie true to it, is read from the
/// shared arc alone. Red if the tie's reading is dropped
/// ([`horn_tied`]): the other arc then leaves back along the ray, which
/// [`curve_onward`] refuses as `Structural`.
#[test]
fn a_plane_horn_of_two_arcs_shared_along_one_is_read_in_every_pose() {
    for pose in poses() {
        for (radii, cell) in RADII {
            for shared in [Shared::Outer, Shared::Inner] {
                let read = two_arc_horn(pose, radii, shared, Other::Circle, true, Kept::True, cell);
                assert!(
                    read_alone(&read),
                    "{pose:?}, radii {radii:?}, {shared:?} shared: read alone: {read:?}"
                );
            }
        }
    }
}

/// **A two-arc horn's reflex twin, or one tied away or not at all, is
/// not read** ([`two_arc_horn`] in each pose): the same arcs with the
/// face all round them, tier 3's tie true; and the crescent with its tie
/// parting the other way, or with none. Red if the tie's side is not
/// read against the shared arc's face side ([`horn_tied`]'s sign), or a
/// horn is read with no tie.
#[test]
fn a_two_arc_horns_reflex_twin_or_untied_horn_is_not_read() {
    for pose in poses() {
        for (radii, cell) in RADII {
            for shared in [Shared::Outer, Shared::Inner] {
                for (between, kept, what) in [
                    (false, Kept::True, "the reflex twin"),
                    (true, Kept::Away, "tied away"),
                    (true, Kept::None, "untied"),
                ] {
                    let read =
                        two_arc_horn(pose, radii, shared, Other::Circle, between, kept, cell);
                    assert!(
                        !read_alone(&read),
                        "{pose:?}, radii {radii:?}, {shared:?} shared, {what}: not read: {read:?}"
                    );
                }
            }
        }
    }
}

/// **A horn whose arcs part only past second order, or recross inside
/// the cell, is not read** ([`two_arc_horn`] in each pose): `O` an
/// ellipse osculating `E` at `V` (equal curvature, parting at fourth
/// order), and `O` an ellipse bending past `E` at `V` but recrossing it
/// within the cell, each under a tie that puts it on `E`'s face side.
/// Red if the bend over the walked piece is not decided strictly
/// ([`bends_onto_face`]), so a tie carries what the arcs do not.
#[test]
fn a_horn_parting_past_second_order_or_recrossing_is_not_read() {
    for pose in poses() {
        for (other, what) in [
            (Other::Osculating, "osculating"),
            (Other::Recrossing, "recrossing"),
            (Other::Leaning(1e-3), "leaning 1e-3 onto E's far side"),
            (Other::Leaning(1e-9), "leaning 1e-9 onto E's far side"),
        ] {
            let read = two_arc_horn(
                pose,
                (0.5, 0.25),
                Shared::Outer,
                other,
                true,
                Kept::True,
                AT_V,
            );
            assert!(!read_alone(&read), "{pose:?}, {what}: not read: {read:?}");
        }
    }
}

/// **Arcs a thousandth apart in curvature are left to a smaller cell,
/// not refused for good** ([`two_arc_horn`] at radii `0.5005` and `0.5`
/// over [`AT_V`], in each pose): the bend's enclosure over `R` is not
/// decided there, and the corner is `Local`, so the walk splits to
/// [`AT_TIP`]'s size, where it is read. Red if the undecided bend were
/// typed `Structural`, which no depth reads: the reading at a straight
/// angle's exit, [`curve_onward`], refuses the two as one run.
#[test]
fn a_horn_of_nearly_equal_arcs_is_left_to_a_smaller_cell() {
    for pose in poses() {
        for shared in [Shared::Outer, Shared::Inner] {
            let read = two_arc_horn(
                pose,
                (0.5005, 0.5),
                shared,
                Other::Circle,
                true,
                Kept::True,
                AT_V,
            );
            assert!(
                matches!(read, Err(Some(Unpresented::Local(_)))),
                "{pose:?}, {shared:?} shared: Local over the wide cell: {read:?}"
            );
        }
    }
}

/// Review probe: every case's verdict, printed.
#[test]
fn review_probe_verdicts() {
    for pose in poses() {
        for (radii, cell) in RADII {
            for shared in [Shared::Outer, Shared::Inner] {
                for (between, kept, what) in [
                    (true, Kept::True, "horn"),
                    (false, Kept::True, "reflex twin"),
                    (true, Kept::Away, "tied away"),
                    (true, Kept::None, "untied"),
                ] {
                    let read =
                        two_arc_horn(pose, radii, shared, Other::Circle, between, kept, cell);
                    eprintln!(
                        "PROBE circle {pose:?} {radii:?} {shared:?} {what}: alone={} {read:?}",
                        read_alone(&read)
                    );
                }
            }
        }
        for (other, what) in [
            (Other::Osculating, "osculating"),
            (Other::Recrossing, "recrossing"),
            (Other::Leaning(1e-3), "lean 1e-3"),
            (Other::Leaning(1e-9), "lean 1e-9"),
        ] {
            for (cell, cname) in [(AT_V, "AT_V"), (NEAR_V, "NEAR_V"), (AT_TIP, "AT_TIP")] {
                let read = two_arc_horn(
                    pose,
                    (0.5, 0.25),
                    Shared::Outer,
                    other,
                    true,
                    Kept::True,
                    cell,
                );
                eprintln!(
                    "PROBE other {pose:?} {what} {cname}: alone={} {read:?}",
                    read_alone(&read)
                );
            }
        }
        for (radii, cname, cell) in [((0.5, 0.25), "AT_V", AT_V), ((0.5005, 0.5), "AT_V", AT_V)] {
            for shared in [Shared::Outer, Shared::Inner] {
                let read = two_arc_horn(pose, radii, shared, Other::Circle, true, Kept::True, cell);
                eprintln!(
                    "PROBE wide {pose:?} {radii:?} {cname} {shared:?}: alone={} {read:?}",
                    read_alone(&read)
                );
            }
        }
    }
}
