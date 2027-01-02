//! Rows for the two faces' reading of two implicit faces ([`super::patch`]).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};

use geom::{ConeSlope, Frame, Radius, RingTorus, Surface};
use geom_core::{Band, Point3, Tol, Vec3};

use super::implicit_fuzz::{Face, cleared, moved, traced, upright};
use super::patch::Patch;
use super::{FaceEnds, FacesDeclined, FacesRead, read_implicit};
use crate::pair_section::ChartReach;
use crate::ssi::boundary::ChartEnd;
use crate::ssi::{ChartAxis, ChartSide};

pub(super) fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn radius(r: f64) -> Radius<f64> {
    Radius::new(r, band()).unwrap()
}

/// A face of `surface` over the angles `turn` and, along the meridian, the
/// heights or the angles `along`.
fn face(surface: Surface<f64>, turn: (f64, f64), along: (f64, f64)) -> Face {
    Face {
        surface,
        turn,
        along,
    }
}

fn torus(frame: Frame<f64>, major: f64, minor: f64) -> Surface<f64> {
    Surface::Torus {
        frame,
        ring: RingTorus::new(major, minor, band()).unwrap(),
    }
}

/// The bottle's two faces that no reading of their whole surfaces settles:
/// the bulb's inner blend from neck to flare, and half of the loop's outer
/// wall on its 270° arc, that half the angles `tube`.
fn the_bottles(tube: (f64, f64)) -> [Face; 2] {
    let at = |x, z, axis, u| Frame::new(Point3::new(x, 0.0, z), axis, u);
    let blend = torus(at(0.0, 2.58, Vec3::unit_z(), Vec3::unit_x()), 0.55, 0.325);
    let wall = torus(at(1.2, 3.0, Vec3::unit_y(), -Vec3::unit_x()), 1.2, 0.275);
    [
        face(blend, (0.0, TAU), (PI, PI + PI / 6.0)),
        face(wall, (0.0, 1.5 * PI), tube),
    ]
}

/// **The bottle's pair clears**, in either order: the tori nearly touch
/// 0.4 mm apart at (−0.234, 0, 2.656), above the blend's end and on the
/// quarter turn that the loop's wall leaves out, and the two faces stand well
/// apart.
#[test]
fn the_bottles_blend_and_loop_wall_clear() {
    for tube in [(0.0, PI), (PI, TAU)] {
        let [blend, wall] = the_bottles(tube);
        assert!(cleared(&blend, &wall), "{tube:?}");
        assert!(cleared(&wall, &blend), "{tube:?}, swapped");
    }
}

/// One face of each kind, bulging at the angle 0 and the middle of its
/// meridian, where the curvature of each is known to be outward: its chart
/// window a third of a turn, and as wide along the meridian as `half` a
/// side.
fn bulges() -> [(&'static str, Face); 4] {
    let turn = (-1.0, 1.0);
    let frame = upright();
    [
        (
            "cylinder",
            face(
                Surface::Cylinder {
                    frame,
                    radius: radius(0.5),
                },
                turn,
                (-0.4, 0.4),
            ),
        ),
        (
            "cone",
            face(
                Surface::Cone(geom::Cone::at_apex(
                    frame,
                    ConeSlope::fixture_half_angle(0.5),
                )),
                turn,
                (0.6, 1.4),
            ),
        ),
        (
            "sphere",
            face(
                Surface::Sphere {
                    frame,
                    radius: radius(0.6),
                },
                turn,
                (-0.4, 0.4),
            ),
        ),
        ("torus", face(torus(frame, 0.8, 0.4), turn, (-1.0, 1.0))),
    ]
}

/// The point of `f` at the shares `(a, s)` of its two windows, its normal
/// there and the direction round the axis.
fn on(f: &Face, (a, s): (f64, f64)) -> (Point3<f64>, Vec3<f64>, Vec3<f64>) {
    let lerp = |(lo, hi): (f64, f64), t: f64| lo + (hi - lo) * t;
    let turn = lerp(f.turn, a);
    let p = f.at(turn, lerp(f.along, s));
    let round = f.frame().tangential(turn).get();
    (p, f.normal(p), round)
}

/// `b` stood outside `a` against it, their normals opposed, at the shares
/// `at` of `a`'s windows and `there` of `b`'s, pressed `depth` in, with their
/// meridians `spin` apart; and the point of `a` it stands at.
fn pressed(
    (a, at): (&Face, (f64, f64)),
    (b, there): (&Face, (f64, f64)),
    depth: f64,
    spin: f64,
) -> (Face, Point3<f64>) {
    let (p, n, u) = on(a, at);
    let (q, m, x) = on(b, there);
    let (s, c) = spin.sin_cos();
    let u = u * c + n.cross(u) * s;
    (moved(b, (q, m, x), (p - n * depth, -n, u)), p)
}

/// The kinds two by two, each pair with its place in the list.
fn kinds() -> Vec<(usize, String, Face, Face)> {
    let faces = bulges();
    let pairs = (0..faces.len()).flat_map(|i| (i..faces.len()).map(move |j| (i, j)));
    pairs
        .enumerate()
        .map(|(k, (i, j))| {
            let ((ka, a), (kb, b)) = (&faces[i], &faces[j]);
            (k, format!("{ka} against {kb}"), a.clone(), b.clone())
        })
        .collect()
}

/// The depths a loop is pressed to, a third of a metre across to three ε
/// deep.
fn depths() -> [f64; 6] {
    let eps = band().zero_width().get();
    [0.02, 1e-3, 1e-5, 1e3 * eps, 30.0 * eps, 3.0 * eps]
}

/// **A loop in the middle of both faces does not clear**, at every depth
/// for some two kinds and at two of them for each two. That it lies inside
/// both is traced ([`traced`]).
#[test]
fn a_loop_in_the_middle_of_two_faces_declines() {
    for (k, kinds, a, b) in kinds() {
        for depth in [depths()[k % 6], depths()[(k + 3) % 6]] {
            let (b, p) = pressed((&a, (0.5, 0.5)), (&b, (0.5, 0.5)), depth, 0.7);
            let room = traced(&a, &b, p, 4.0 * depth.sqrt()).expect("the loop closes");
            assert!(room > 0.0, "{kinds}, {depth:e} deep: not inside, {room:e}");
            assert!(!cleared(&a, &b), "{kinds}, {depth:e} deep");
        }
    }
}

/// **A loop just inside an end does not clear, and one past it does**: the
/// end of one of the two faces is brought down to a twentieth of the loop's
/// own reach beyond it, and then to twice that reach short of its middle.
#[test]
fn a_loop_at_an_end_declines_and_one_past_it_clears() {
    let eps = band().zero_width().get();
    for (k, kinds, a, b) in kinds() {
        let depth = depths()[(k + 1) % 6];
        let (b, p) = pressed((&a, (0.5, 0.5)), (&b, (0.5, 0.5)), depth, 0.7);
        let first = k % 2 == 0;
        let f = if first { &a } else { &b };
        // The pair with that face's high end at `at`.
        let ended = |at: f64| {
            let cut = Face {
                along: (f.along.0, at),
                ..f.clone()
            };
            if first {
                (cut, b.clone())
            } else {
                (a.clone(), cut)
            }
        };
        let inside = |(a, b): &(Face, Face)| {
            traced(a, b, p, 4.0 * depth.sqrt()).expect("the loop closes") > 0.0
        };
        let mid = 0.5 * (f.along.0 + f.along.1);
        let (mut lo, mut hi) = (mid, f.along.1);
        for _ in 0..60 {
            let m = 0.5 * (lo + hi);
            if inside(&ended(m)) {
                hi = m;
            } else {
                lo = m;
            }
        }
        let what = format!("{kinds}, {depth:e} deep, the first's end {first}");
        let held = ended(hi + 0.05 * (hi - mid));
        assert!(inside(&held), "{what}: the loop is not inside");
        assert!(!cleared(&held.0, &held.1), "{what}: at the end");
        // Short of the loop, and of where the two stand within the band.
        let left = ended(mid - 2.0 * (hi - mid) - 10.0 * eps.sqrt());
        assert!(cleared(&left.0, &left.1), "{what}: past the end");
    }
}

/// **Either face may be the wall that shows it**: a loop beside a
/// cylinder's face about its axis is past none of the ends read of the
/// cylinder as a partner, and off its patch as the wall. Both orders clear.
#[test]
fn a_loop_past_a_cylinders_side_clears_in_either_order() {
    let [(_, a), ..] = bulges();
    let (b, p) = pressed((&a, (0.5, 0.5)), (&a, (0.5, 0.5)), 1e-3, 0.7);
    assert!(traced(&a, &b, p, 0.2).is_some_and(|room| room > 0.0));
    let beside = Face {
        turn: (0.4, 1.0),
        ..a.clone()
    };
    assert!(cleared(&beside, &b) && cleared(&b, &beside));
    assert!(!cleared(&a, &b) && !cleared(&b, &a));
}

/// **A touch just inside an end is nothing's to clear**: half an ε inside
/// the end of either face, where [`super::read`] would set a wall aside as
/// the edge's. Nothing is left to an edge here.
#[test]
fn a_touch_within_the_band_of_an_end_declines() {
    let eps = band().zero_width().get();
    for (kind, a) in &bulges() {
        let share = |f: &Face, metres: f64| {
            let long = (f.at(0.0, f.along.1) - f.at(0.0, f.along.0)).norm();
            1.0 - metres / long
        };
        let at = (0.5, share(a, 0.5 * eps));
        let [.., (_, ball), _] = bulges();
        let (ball, _) = pressed((a, at), (&ball, (0.5, 0.5)), 0.0, 0.0);
        assert!(!cleared(a, &ball), "{kind}");
        assert!(!cleared(&ball, a), "{kind}, swapped");
        // As far past it: the face's heights are its own, and the reading
        // takes the band's room at each end. A torus's tube is read as it is
        // handed ([`super::FaceChart`]).
        if *kind != "torus" {
            let at = (0.5, share(a, -0.5 * eps));
            let [.., (_, ball), _] = bulges();
            let (ball, _) = pressed((a, at), (&ball, (0.5, 0.5)), 0.0, 0.0);
            assert!(!cleared(a, &ball), "{kind}, past the end");
            assert!(!cleared(&ball, a), "{kind}, past the end, swapped");
        }
    }
}

/// **Every side a loop may cross has to bound the face**, and not one of
/// them: a loop round a post a whole turn wide, close under its rim, where
/// the live cells touch the rim, an edge, as well as the seam. The other
/// face is a ball's, held whole, so that the loop crosses its seam or its
/// pole too.
#[test]
fn a_loop_round_a_post_beside_its_rim_declines() {
    let frame = |z: f64, axis, u| Frame::new(Point3::new(0.1, 0.0, z), axis, u);
    let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
    let post = face(
        Surface::Cylinder {
            frame: upright(),
            radius: radius(0.5),
        },
        (0.0, TAU),
        (0.0, 1.0),
    );
    for (what, axis, u) in [("coaxial", z, x), ("laid over", x, y)] {
        // It meets the post at heights from 0.80 to 0.92, and again below 0.
        let ball = face(
            Surface::Sphere {
                frame: frame(0.0, axis, u),
                radius: radius(1.0),
            },
            (0.0, TAU),
            (-1.0, 1.0),
        );
        assert!(!cleared(&post, &ball), "{what}");
        assert!(!cleared(&ball, &post), "{what}, swapped");
    }
}

/// **A loop that crosses a side of the rectangle inside the face does not
/// clear**: round a post through a ball, across both faces' seams; round a
/// ball's pole, across it and through it; round a cone's apex and through
/// it; and round a ring's tube and about its axis. The two faces hold every one of them.
#[test]
fn a_loop_across_a_seam_a_pole_or_an_apex_declines() {
    let round = (0.0, TAU);
    let frame = |o: [f64; 3], axis: Vec3<f64>, u: Vec3<f64>| {
        Frame::new(Point3::new(o[0], o[1], o[2]), axis, u)
    };
    let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
    let post = |frame, r: f64, half: f64| {
        let surface = Surface::Cylinder {
            frame,
            radius: radius(r),
        };
        face(surface, round, (-half, half))
    };
    let ball = |frame, r: f64| {
        let surface = Surface::Sphere {
            frame,
            radius: radius(r),
        };
        face(surface, round, (-r, r))
    };
    let cone = |along| {
        let surface = Surface::Cone(geom::Cone::at_apex(
            upright(),
            ConeSlope::fixture_half_angle(0.5),
        ));
        face(surface, round, along)
    };
    let ring = face(torus(upright(), 1.0, 0.3), round, round);
    let cap = Face {
        along: (0.5, 1.0),
        ..ball(upright(), 1.0)
    };
    for (what, a, b) in [
        (
            "a post along a ball's axis",
            post(upright(), 0.3, 2.0),
            ball(upright(), 1.0),
        ),
        (
            "a post across a ball's pole",
            post(frame([0.1, 0.0, 0.0], z, x), 0.1, 2.0),
            ball(upright(), 1.0),
        ),
        (
            "a post round a cap's pole",
            post(frame([0.1, 0.0, 0.0], z, x), 0.2, 2.0),
            cap.clone(),
        ),
        (
            "a rod's loop through a cap's pole",
            post(frame([-0.1, 0.0, 1.0 + 0.08_f64.sqrt()], y, z), 0.3, 0.6),
            cap,
        ),
        (
            "a cone's tip inside a ball",
            cone((0.0, 0.6)),
            ball(frame([0.0, 0.1, -0.1], x, y), 0.4),
        ),
        (
            "a post through a ball off its poles",
            post(frame([0.0, 0.2, 0.1], x, y), 0.3, 2.0),
            ball(upright(), 1.0),
        ),
        (
            "a ball about a cone's apex",
            cone((0.0, 2.0)),
            ball(frame([0.05, 0.0, 0.02], x, y), 0.5),
        ),
        (
            "a ball through a cone's apex",
            cone((0.0, 2.0)),
            ball(frame([0.0, 0.0, 0.5], x, y), 0.5),
        ),
        // Through the collapsed side and back, and no seam crossed.
        (
            "a rod's loop through a ball's pole",
            post(frame([-0.1, 0.0, 1.0 + 0.08_f64.sqrt()], y, z), 0.3, 0.6),
            ball(upright(), 1.0),
        ),
        (
            "a ball's loop through a cone's apex",
            cone((0.0, 2.0)),
            ball(frame([-0.5, 0.0, 0.1], y, x), 0.26_f64.sqrt()),
        ),
        (
            "a ball on a ring's core",
            ring.clone(),
            ball(frame([1.0, 0.0, 0.0], y, x), 0.5),
        ),
        (
            "a post cutting a ring's tube about its axis",
            ring,
            post(frame([0.05, 0.0, 0.0], z, x), 1.0, 2.0),
        ),
    ] {
        assert!(!cleared(&a, &b), "{what}");
        assert!(!cleared(&b, &a), "{what}, swapped");
        // A whole turn can round to less than one.
        let short = |f: &Face| {
            let less = |(lo, hi): (f64, f64)| (lo, if hi == TAU { hi.next_down() } else { hi });
            Face {
                turn: less(f.turn),
                along: less(f.along),
                ..f.clone()
            }
        };
        assert!(!cleared(&short(&a), &short(&b)), "{what}, a rounding short");
        assert!(!cleared(&short(&b), &short(&a)), "{what}, short, swapped");
    }
}

/// **Faces of one surface clear only where they are decided apart**: two
/// bands of one cylinder with a gap between them, and two that overlap.
#[test]
fn two_faces_of_one_surface_clear_only_apart() {
    let [(_, wall), ..] = bulges();
    let band_of = |along| Face {
        along,
        ..wall.clone()
    };
    let low = band_of((-0.4, -0.1));
    assert!(cleared(&low, &band_of((0.0, 0.4))));
    assert!(!cleared(&low, &band_of((-0.2, 0.4))));
}

/// **Two walls tangent along the rim they share decline**: a pipe that goes
/// on as a bend. A spline wall's reading would set the rim aside as its
/// edge's to answer; nothing here is taken at an end, so that no clear of
/// two implicit faces rests on another reading.
#[test]
fn two_walls_tangent_along_their_rim_decline() {
    let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
    let round = (0.0, TAU);
    let pipe = Surface::Cylinder {
        frame: Frame::new(Point3::new(1.2, 0.0, 0.0), y, x),
        radius: radius(0.275),
    };
    let bend = Frame::new(Point3::new(0.0, 0.0, 0.0), z, x);
    let pipe = |end| face(pipe.clone(), round, (-1.0, end));
    let bend = face(torus(bend, 1.2, 0.275), (0.0, 0.5 * PI), round);
    assert!(!cleared(&pipe(0.0), &bend) && !cleared(&bend, &pipe(0.0)));
    // Ended short of the bend, the pipe is apart from it.
    assert!(cleared(&pipe(-0.01), &bend) && cleared(&bend, &pipe(-0.01)));
}

/// **A patch stands on its surface, over the whole of the face and the band
/// past its ends**, for each kind, on arcs up to a whole
/// turn.
#[test]
fn a_patch_holds_its_face_and_stands_on_the_surface() {
    let tilted = Frame::new(
        Point3::new(0.3, -0.2, 0.5),
        Vec3::new(2.0, 3.0, 6.0) / 7.0,
        Vec3::new(6.0, 2.0, -3.0) / 7.0,
    );
    let mut faces: Vec<_> = bulges().into_iter().collect();
    for (name, f) in bulges() {
        let along = if name == "torus" { (0.0, TAU) } else { f.along };
        faces.push((
            name,
            Face {
                turn: (0.3, 0.3 + TAU),
                along,
                ..f
            },
        ));
    }
    for (name, f) in faces {
        let (at, n, x) = on(&f, (0.5, 0.5));
        let f = moved(
            &f,
            (at, n, x),
            (tilted.origin(), tilted.axis(), tilted.u_ref()),
        );
        let patch = Patch::of(&f.surface, &f.read().chart, band()).expect("it reads");
        for i in 0..=40 {
            for j in 0..=40 {
                let p = patch.wall.eval(f64::from(i) / 40.0, f64::from(j) / 40.0);
                assert!(f.off(p).abs() <= 1e-14, "{name}: {i} {j}");
            }
        }
        for (v, end) in [(0.0, f.along.0), (1.0, f.along.1)] {
            let p = patch.wall.eval(0.0, v);
            let past = (p - f.at(f.turn.0, end)).norm();
            assert!(
                past < 3.0 * band().escalate(),
                "{name}: {past:e} past an end"
            );
            if !matches!(f.surface, Surface::Torus { .. }) {
                let height = (p - f.frame().origin()).dot(f.frame().axis());
                let beyond = if v == 0.0 { end - height } else { height - end };
                assert!(
                    beyond > 0.9 * band().escalate(),
                    "{name}: {beyond:e} past an end"
                );
            }
        }
    }
}

/// **A torus partner's edges and the angles that hold it stand together**:
/// a pair that clears clears still where the face is held ε past its edges'
/// images, and declines where it is held well past the band, or where the
/// images pass what holds the face.
#[test]
fn a_ring_held_far_past_its_edges_declines() {
    let zero = band().zero_width().get();
    // The blend is the wall, and the loop's outer half its partner.
    let [blend, wall] = the_bottles((0.0, PI));
    let held = |metres: f64| {
        let mut read = wall.read();
        let FaceEnds::Ring { holds, .. } = &mut read.ends else {
            panic!("a torus's ends");
        };
        holds.tube.0 -= metres / 0.275;
        holds.tube.1 += metres / 0.275;
        read
    };
    let blend_face = blend.read();
    // A turn that ends at NaN orders nothing, so the loop's wall gives no
    // patch: it is no wall here, and the blend alone can clear.
    let of = |metres: f64| {
        let mut partner = held(metres);
        partner.chart.turn = (0.0, f64::NAN);
        read_implicit(
            [(&blend.surface, &blend_face), (&wall.surface, &partner)],
            band(),
        )
    };
    assert!(matches!(of(0.0), FacesRead::Clear(_)));
    assert!(matches!(of(zero), FacesRead::Clear(_)));
    for metres in [100.0 * zero, -zero] {
        assert_eq!(
            of(metres),
            FacesRead::Declined(FacesDeclined::Unread),
            "{metres:e} past the edges"
        );
    }
}

/// **A side within the band of a pole or an apex is no edge of the face**:
/// a face's heights are rounded where it stands, so one that holds the pole
/// can be held to a little short of it, on either side of a cone's apex. One
/// that ends well short of it ends at an edge. Red with the patch longer by
/// ε alone, which holds less rounding than the band admits.
#[test]
fn a_face_held_a_rounding_short_of_a_pole_reaches_it() {
    let (zero, outer) = (band().zero_width().get(), band().escalate());
    let ball = Surface::Sphere {
        frame: upright(),
        radius: radius(1.0),
    };
    let cone = Surface::Cone(geom::Cone::at_apex(
        upright(),
        ConeSlope::fixture_half_angle(0.5),
    ));
    let sides = [ChartEnd::Low, ChartEnd::High].map(|end| ChartSide {
        fixed: ChartAxis::V,
        end,
    });
    for (short, edge) in [(0.0, false), (zero * 2.0, false), (outer * 2.0, true)] {
        for (what, surface, along, bounds) in [
            ("a cap", &ball, (0.5, 1.0 - short), [true, edge]),
            ("a cap below", &ball, (short - 1.0, 0.5), [edge, true]),
            ("a tip", &cone, (short, 1.0), [edge, true]),
            ("a tip below", &cone, (-1.0, -short), [true, edge]),
        ] {
            let chart = face(surface.clone(), (0.0, TAU), along).read().chart;
            let patch = Patch::of(surface, &chart, band()).expect("it reads");
            assert_eq!(
                sides.map(|side| patch.bounds(side)),
                bounds,
                "{what}, {short:e} short"
            );
        }
    }
}

/// **An answer that rests on the gap of a turn puts it on the record, and no
/// other does**: a gap in the band sends the reading to a decline, as one
/// escalation and not one a side; one shown is why no loop crosses there;
/// and a side that no loop is free to reach asks nothing.
#[test]
fn a_gap_is_on_the_record_where_the_answer_rests_on_it() {
    let (zero, outer) = (band().zero_width().get(), band().escalate());
    let tube = Surface::Cylinder {
        frame: upright(),
        radius: radius(1.0),
    };
    let side = |fixed| {
        [ChartEnd::Low, ChartEnd::High]
            .map(|end| ChartReach::side(ChartSide { fixed, end }))
            .into_iter()
            .fold(ChartReach::default(), ChartReach::or)
    };
    let (seam, rims) = (side(ChartAxis::U), side(ChartAxis::V));
    for (what, gap, reach, held, verdicts, escalations) in [
        ("in the band", 0.5 * (zero + outer), seam, false, 0, 1),
        ("a whole turn", 0.0, seam, false, 1, 0),
        ("shown", 1.0, seam, true, 1, 0),
        (
            "in the band, not reached",
            0.5 * (zero + outer),
            rims,
            true,
            0,
            0,
        ),
        ("nothing reached", 1.0, ChartReach::default(), true, 0, 0),
    ] {
        let chart = face(tube.clone(), (0.0, TAU - gap), (0.0, 1.0))
            .read()
            .chart;
        let (answer, record) = geom_core::k_stats::detached(|| {
            Patch::of(&tube, &chart, band())
                .expect("it reads")
                .holds(reach)
        });
        assert_eq!(answer, held, "{what}");
        let record = record.recorded();
        assert_eq!(record.verdicts.len(), verdicts, "{what}: verdicts");
        assert_eq!(record.escalations.len(), escalations, "{what}: escalations");
    }
}

/// **A touch on a joint of the wall's arcs, and two faces of one surface,
/// decline by name**, and so without the sweep, which halves its cells to
/// the floor there and can say no more than `Undecided`: a ball and its copy
/// are read with every op, so what it costs to say so counts.
#[test]
fn a_touch_and_a_copy_are_named_without_the_sweep() {
    let at = |x, z| Frame::new(Point3::new(x, 0.0, z), Vec3::unit_z(), Vec3::unit_x());
    let ball = |x, z, r, turn| {
        let ball = Surface::Sphere {
            frame: at(x, z),
            radius: radius(r),
        };
        face(ball, turn, (-r, r))
    };
    let rod = |r| Surface::Cylinder {
        frame: at(0.0, 0.0),
        radius: radius(r),
    };
    let ring = |tube| face(torus(at(0.0, 0.0), 1.0, 0.3), (-1.0, 1.0), tube);
    let (full, half) = ((0.0, TAU), (0.0, PI));
    let (east, west) = ((-0.5 * PI, 0.5 * PI), (0.5 * PI, 1.5 * PI));
    let one = |f: Face| [f.clone(), f];
    for (what, [a, b], why) in [
        (
            "a ball and its copy",
            one(ball(0.0, 0.0, 1.0, full)),
            FacesDeclined::Coincident,
        ),
        (
            "half a ball and its copy",
            one(ball(0.0, 0.0, 1.0, half)),
            FacesDeclined::Coincident,
        ),
        (
            "a ring and its copy",
            one(face(torus(at(0.0, 0.0), 1.0, 0.3), full, full)),
            FacesDeclined::Coincident,
        ),
        (
            "a rod and its copy",
            one(face(rod(0.5), half, (0.0, 1.0))),
            FacesDeclined::Coincident,
        ),
        (
            "two rods end to end",
            [
                face(rod(0.5), half, (0.0, 1.0)),
                face(rod(0.5), half, (1.0, 2.0)),
            ],
            FacesDeclined::Coincident,
        ),
        (
            "a ball in a ball",
            [ball(0.0, 0.0, 1.0, east), ball(0.5, 0.0, 0.5, east)],
            FacesDeclined::Touch,
        ),
        (
            "a ball beside a ball",
            [ball(0.0, 0.0, 1.0, east), ball(1.5, 0.0, 0.5, west)],
            FacesDeclined::Touch,
        ),
        (
            "a ball in a ball, at the pole",
            [ball(0.0, 0.0, 1.0, full), ball(0.0, 0.5, 0.5, full)],
            FacesDeclined::Touch,
        ),
        (
            "a ball beside a rod",
            [face(rod(0.5), east, (-1.0, 1.0)), ball(1.0, 0.0, 0.5, west)],
            FacesDeclined::Touch,
        ),
        (
            "a ball on a ring",
            [ring((0.0, PI)), ball(1.0, 0.6, 0.3, half)],
            FacesDeclined::Touch,
        ),
    ] {
        for (x, y) in [(&a, &b), (&b, &a)] {
            assert_eq!(
                read_implicit([(&x.surface, &x.read()), (&y.surface, &y.read())], band()),
                FacesRead::Declined(why),
                "{what}"
            );
        }
    }
}
