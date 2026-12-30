//! Rows of [`super`]: a face that passes one point at several corners, each
//! answer held to the directions that the face holds there.
//!
//! The face is the cap of a prism over one polygon that runs through the origin
//! several times, once round each gap that the face leaves about it, with the
//! runs joined by bridges to the outline. The prism is no solid; its corners at
//! the point are those that a Boolean's reduction leaves.

use geom_core::{Band, Point3, Tol, Vec3};

use super::{Holds, Overlap, Pinches, ReadPair, Unplaced};
use crate::Body;
use crate::boolean::sectors::{BoolSector, PairRecord};
use crate::boolean::{BooleanError, Operand, SideCode};
use crate::bound_side::BoundSupport;
use crate::entity::VertexKey;
use crate::link::TouchUnread;
use crate::sector_shape::SlitTips;
use crate::star::Star;
use crate::test_support_fixtures as fx;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn ray(degrees: f64) -> Vec3<f64> {
    let (sin, cos) = degrees.to_radians().sin_cos();
    Vec3::new(cos, sin, 0.0)
}

/// Whether `at` lies between `from` and `to`, turning counterclockwise.
fn between(at: f64, (from, to): (f64, f64)) -> bool {
    let on = (at - from).rem_euclid(360.0);
    on > 0.0 && on < (to - from).rem_euclid(360.0)
}

/// A run of the polygon through the point: the edge that it leaves by and the
/// one that it comes back by, in degrees. A slit's tip has them alike.
type Run = (f64, f64);

/// A corner of the cap at the point.
struct At {
    vertex: VertexKey,
    run: Run,
    sectors: Vec<BoolSector<f64>>,
    /// The vertex's sectors on every face.
    all: Vec<BoolSector<f64>>,
}

/// The cap's corners there, and what was read of them.
struct Cap {
    corners: Vec<At>,
    pinches: Pinches<f64>,
    /// A corner of the outline, away from the point.
    aside: Vec<BoolSector<f64>>,
}

/// The cap that passes the point by `runs`, as operand `A` of outward `+z`, or
/// as `B`.
fn cap(operand: Operand, runs: &[Run]) -> Cap {
    let outline: [(f64, f64); 8] = core::array::from_fn(|k| {
        let d = ray(45.0 * k as f64) * 8.0;
        (d.x, d.y)
    });
    let mut profile = Vec::new();
    let mut tips = Vec::new();
    for (k, corner) in outline.into_iter().enumerate() {
        profile.push(corner);
        // The first corners fix the cap's plane; a run hangs off a later one.
        let Some(&(out, back)) = k.checked_sub(2).and_then(|k| runs.get(k)) else {
            continue;
        };
        let [out_end, back_end] = [out, back].map(|angle| (ray(angle).x, ray(angle).y));
        profile.push(out_end);
        if out != back {
            profile.push(back_end);
        }
        profile.push((0.0, 0.0));
        tips.push((profile.len() - 1, (out, back)));
        profile.extend([out_end, corner]);
    }
    let mut body = Body::<f64>::new();
    let built = fx::prism_ops(
        &mut body,
        &profile,
        (-1.0, 0.0),
        fx::identity_map,
        fx::FaceGeometry::Certified,
        Tol::witness(),
    );
    let face = built.seed.face;
    let held: Vec<_> = tips
        .iter()
        .map(|&(k, run)| (built.struts[k].vertex, run))
        .collect();
    let slits = held.iter().filter(|(_, (out, back))| out == back);
    let slits = SlitTips::of_pairs(slits.map(|&(v, _)| (v, face)));
    let mut stars: Vec<_> = held
        .iter()
        .map(|&(v, _)| ((operand, v), Star::walk(&body, v, &slits, band())))
        .collect();
    let mut pinches = Pinches::default();
    pinches
        .read_point([(&body, &slits); 2], &mut stars, band())
        .unwrap();
    let corners = held
        .iter()
        .zip(stars)
        .map(|(&(vertex, run), (_, star))| {
            let all = BoolSector::of_star(&star.unwrap(), &body, operand, None, band());
            let sectors = all.iter().filter(|s| s.face == face).cloned().collect();
            At {
                vertex,
                run,
                sectors,
                all,
            }
        })
        .collect();
    let star = Star::walk(&body, built.struts[0].vertex, &slits, band()).unwrap();
    Cap {
        corners,
        pinches,
        aside: BoolSector::of_star(&star, &body, operand, None, band()),
    }
}

impl Cap {
    /// The face's arcs, each by its two corners: from each run's edge out to
    /// the first edge back that any run comes in by.
    fn arcs(&self) -> Vec<(usize, usize)> {
        let turn = |out: f64, back: f64| match (back - out).rem_euclid(360.0) {
            0.0 => 360.0,
            on => on,
        };
        let first = |k: usize| {
            let out = self.corners[k].run.0;
            let on = |j: &usize| turn(out, self.corners[*j].run.1);
            (0..self.corners.len()).min_by(|i, j| on(i).total_cmp(&on(j)))
        };
        (0..self.corners.len())
            .map(|k| (k, first(k).unwrap()))
            .collect()
    }

    /// The arc that holds the ray at `angle` inside it.
    fn over(&self, angle: f64) -> Option<(usize, usize)> {
        self.arcs().into_iter().find(|&(out, back)| {
            let ends = (self.corners[out].run.0, self.corners[back].run.1);
            if ends.0 == ends.1 {
                angle != ends.0
            } else {
                between(angle, ends)
            }
        })
    }

    /// Whether corner `k` is an arc of the face by itself.
    fn whole(&self, k: usize) -> bool {
        self.arcs().contains(&(k, k))
    }
}

/// The faces that the rows read: three gaps; two gaps, the first with a corner
/// of the face inside it; a gap on another whose two arcs are 40° and 230°; a
/// slit's tip in a gap's corner; and two gaps with a slit's tip between them.
fn drawn() -> [Vec<Run>; 5] {
    [
        vec![(70.0, 10.0), (190.0, 130.0), (310.0, 260.0)],
        vec![(100.0, 10.0), (40.0, 70.0), (300.0, 200.0)],
        vec![(50.0, 10.0), (140.0, 90.0)],
        vec![(80.0, 20.0), (200.0, 200.0)],
        vec![(60.0, 15.0), (220.0, 170.0), (110.0, 110.0)],
    ]
}

/// **A crossing is kept at one corner, the one whose edge its ray runs along,
/// and is told apart where its ray runs between two.** Every ray at 5° steps,
/// along the edges too, as the line of a leaning plane, both ways round. Red
/// where a ray along an edge is kept at whichever corner the arc has an end
/// at, where one inside an arc between two is kept, and where one off every
/// arc is.
#[test]
fn a_crossing_is_one_corners_or_runs_between_two() {
    for runs in drawn() {
        let cap = cap(Operand::A, &runs);
        for step in 0..72 {
            let angle = 5.0 * f64::from(step);
            let edge = cap
                .corners
                .iter()
                .position(|c| [c.run.0, c.run.1].contains(&angle));
            for (lean, k) in [0.0, 0.7, -0.4]
                .into_iter()
                .flat_map(|lean| (0..cap.corners.len()).map(move |k| (lean, k)))
            {
                let corner = &cap.corners[k];
                // `z × n` runs along the ray, or against it.
                let n = (ray(angle - 90.0) + Vec3::unit_z() * lean).normalize();
                let falls = Vec3::unit_z().cross(n).dot(ray(angle)) > 0.0;
                let want = if cap.whole(k) || edge == Some(k) {
                    Holds::Here
                } else {
                    let arc = cap.over(angle).filter(|_| edge.is_none());
                    match arc.filter(|&(out, back)| out == k || back == k) {
                        Some((out, back)) => Holds::Unplaced(Unplaced {
                            operand: Operand::A,
                            face: corner.sectors[0].face,
                            vertices: [out, back].map(|k| cap.corners[k].vertex),
                            tied: false,
                        }),
                        None => Holds::Elsewhere,
                    }
                };
                for (n, falls) in [(n, falls), (-n, !falls)] {
                    let site = (Operand::A, corner.vertex);
                    let got = cap
                        .pinches
                        .crossing(site, &corner.sectors[0], n, falls, band());
                    assert_eq!(got.unwrap(), want, "{runs:?}, corner {k}, at {angle}");
                }
            }
        }
    }
}

/// **A ray runs into the face inside an arc that the corner's edge ends, and
/// along the corner's own edge**, which the caller has read one order down.
/// Red where a ray along another corner's edge is taken, and where one outside
/// the face is.
#[test]
fn a_ray_runs_into_the_face_inside_the_corners_arcs() {
    for runs in drawn() {
        let cap = cap(Operand::A, &runs);
        for step in 0..72 {
            let angle = 5.0 * f64::from(step);
            let edges = |c: &At| [c.run.0, c.run.1].contains(&angle);
            for (k, corner) in cap.corners.iter().enumerate() {
                let want = match cap.over(angle) {
                    _ if cap.whole(k) || edges(corner) => true,
                    _ if cap.corners.iter().any(edges) => false,
                    Some((out, back)) => out == k || back == k,
                    None => false,
                };
                let far = Point3::origin() + ray(angle);
                let chord = BoundSupport::Chord {
                    base: Point3::origin(),
                    far,
                };
                let site = (Operand::A, corner.vertex);
                let ray = (ray(angle), chord);
                let got = cap
                    .pinches
                    .runs_inside(site, &corner.sectors[0], ray, band());
                assert_eq!(got.unwrap(), want, "{runs:?}, corner {k}, at {angle}");
            }
        }
    }
}

/// **Two sectors overlap where both faces are, at a direction inside the
/// part**, whichever operand has the face that passes the point more than once
/// and whichever way the other's looks. Red where the other face's arc is not
/// turned round, where the corners' spans are taken, and where the direction
/// named is not in the part.
#[test]
fn an_overlap_is_where_both_faces_are() {
    let mut read = [0usize; 3];
    let lone = |start: f64| (start, start + 50.0);
    for ((runs, start), operand) in drawn()
        .iter()
        .flat_map(|runs| (0..12).map(move |k| (runs, 30.0 * f64::from(k) + 2.5)))
        .flat_map(|at| Operand::BOTH.map(|operand| (at, operand)))
    {
        let several = cap(operand, runs);
        let mut one = cap(operand.other(), &[lone(start)]).corners.remove(0);
        for aligned in [true, false] {
            if !aligned {
                one.sectors = one.sectors.iter().map(turned_over).collect();
            }
            for (k, corner) in several.corners.iter().enumerate() {
                for s in &corner.sectors {
                    let what = format!("{runs:?} as {operand:?}, corner {k}, {start}, {aligned}");
                    let hold = |t: f64| {
                        let over = several.over(t);
                        several.whole(k) || over.is_some_and(|(out, back)| out == k || back == k)
                    };
                    // The piece's own span, in degrees, under the other's.
                    let angle = |d: Vec3<f64>| d.y.atan2(d.x).to_degrees().rem_euclid(360.0);
                    let span = (angle(s.start), angle(s.end));
                    let at = |t: f64| between(t, span) && between(t, lone(start));
                    let all = || {
                        (0..720)
                            .map(|k| 0.5 * f64::from(k) + 0.1)
                            .filter(|&t| at(t))
                    };
                    if all().next().is_none() {
                        continue;
                    }
                    let mut pair = ([corner.vertex, one.vertex], [s, &one.sectors[0]]);
                    if operand == Operand::B {
                        pair.0.reverse();
                        pair.1.reverse();
                    }
                    let got = several.pinches.overlap(pair.0, pair.1, aligned, band());
                    let case = match got.unwrap() {
                        Overlap::AsRead => {
                            assert!(several.whole(k), "{what}");
                            0
                        }
                        Overlap::None => {
                            assert!(!all().any(hold), "{what}");
                            1
                        }
                        Overlap::At(d) => {
                            assert!(at(angle(d)) && hold(angle(d)), "{what}: {}", angle(d));
                            2
                        }
                    };
                    read[case] += 1;
                }
            }
        }
    }
    assert!(read.iter().all(|&n| n > 9), "{read:?}");
}

/// **Arcs that did not read refuse whatever a pair asks of the face**: two
/// edges of two corners lie in band of each other, so nothing says which comes
/// first. The vertex's other faces are read as they are. Red where the corners
/// are left to stand for such a face.
#[test]
fn a_face_whose_arcs_did_not_read_refuses_where_it_is_asked() {
    let off = (3.0 * band().zero()).to_degrees();
    let whole = cap(Operand::B, &[(40.0, 80.0)]);
    let cap = cap(Operand::A, &[(100.0, 10.0), (200.0, 100.0 + off)]);
    let vertices = [cap.corners[0].vertex, cap.corners[1].vertex];
    for corner in &cap.corners {
        let site = (Operand::A, corner.vertex);
        let s = &corner.sectors[0];
        let n = Vec3::new(0.6, 0.8, 0.0);
        let along = ray(250.0);
        let chord = BoundSupport::Chord {
            base: Point3::origin(),
            far: Point3::origin() + along,
        };
        let one = &whole.corners[0];
        let asked = [
            cap.pinches.crossing(site, s, n, true, band()).err(),
            cap.pinches
                .runs_inside(site, s, (along, chord), band())
                .err(),
            cap.pinches
                .overlap(
                    [corner.vertex, one.vertex],
                    [s, &one.sectors[0]],
                    true,
                    band(),
                )
                .err(),
        ];
        for why in asked {
            assert!(
                matches!(
                    why,
                    Some(BooleanError::SelfTouchUnread { operand: Operand::A, vertices: at, why, .. })
                        if at == vertices && why == TouchUnread::PieceInBand
                ),
                "{why:?}"
            );
        }
        for s in corner.all.iter().filter(|other| other.face != s.face) {
            let got = cap.pinches.crossing(site, s, n, true, band());
            assert_eq!(got.unwrap(), Holds::Here);
        }
    }
}

/// **Two odd counts are a run's where an arc joins their vertices and one of
/// the crossings left is beside an edge that the arc ends at.** Red where two
/// odd counts at an arc's ends are enough, and where one is.
#[test]
fn a_run_is_read_at_both_ends_of_an_arc_and_beside_one_of_its_edges() {
    let cap = cap(Operand::A, &[(50.0, 10.0), (140.0, 90.0)]);
    let left = |k: usize| PairRecord {
        a: k,
        b: 0,
        sa: (SideCode::In, SideCode::Out),
        sb: (SideCode::Out, SideCode::In),
        intersect: true,
        coincident: None,
        ray: None,
        unplaced: None,
        silent: [false; 2],
    };
    let [one, other] = [&cap.corners[0], &cap.corners[1]];
    let partner = VertexKey::default();
    let read = |[first, second]: [&[BoolSector<f64>]; 2], odd: [&[PairRecord]; 2]| {
        let pair = |vertex, sectors, records| ReadPair {
            vertices: [vertex, partner],
            sectors: [sectors, &cap.aside[..]],
            records,
        };
        let pairs = [
            pair(one.vertex, first, odd[0]),
            pair(other.vertex, second, odd[1]),
        ];
        cap.pinches.run(&pairs).map(|run| (run.vertices, run.tied))
    };
    let record = [left(0)];
    let odd = [&record[..], &record[..]];
    let beside = [&one.all[..], &other.all[..]];
    let aside = &cap.aside[..];
    let found = |got: Option<([VertexKey; 2], bool)>| {
        got.is_some_and(|(at, tied)| {
            !tied && at.contains(&one.vertex) && at.contains(&other.vertex)
        })
    };
    assert!(found(read(beside, odd)));
    assert!(found(read([beside[0], aside], odd)));
    assert!(found(read([aside, beside[1]], odd)));
    assert_eq!(read([aside, aside], odd), None);
    assert_eq!(read(beside, [&record, &[]]), None);
    assert_eq!(read(beside, [&[], &record]), None);
}

/// The sector over the same directions of a face that looks the other way.
fn turned_over(s: &BoolSector<f64>) -> BoolSector<f64> {
    use crate::star::StarFace;
    let StarFace::Tangent(n) = s.at_vertex else {
        unreachable!("a cap is a plane")
    };
    BoolSector {
        start: s.end,
        end: s.start,
        start_reach: s.end_reach,
        end_reach: s.start_reach,
        at_vertex: StarFace::Tangent(geom_brep::OutwardNormal::from_chart(
            n.vec(),
            geom_brep::FaceSense::AGAINST,
        )),
        ..s.clone()
    }
}

/// **A divider along the other pass's edge runs no farther than that edge where
/// the face ends at its far end.** A cap passes the point at two vertices, and
/// halfway round the corner at the first lies an edge of the second, 0.99 long.
/// There the face ends, and it lies across the ray again 2.83 out. Turned 60 ways,
/// so that rounding puts the edge after it on either side, and with that edge in
/// one piece and in two. Red where an edge from the point is passed over whole: a
/// third of the runs then go on to 2.83; and where a piece that lies along the ray
/// is taken to leave it where rounding says: the run then ends short, 0.61 out.
#[test]
fn a_divider_along_another_passs_edge_ends_where_the_face_does() {
    let ends = (0.98_f64).sqrt();
    for broken in [false, true] {
        let mut profile = vec![
            (0.0, 0.0),
            (4.0, 0.0),
            (4.0, 4.0),
            (-4.0, 4.0),
            (-4.0, 2.0),
            (0.0, 2.0),
            (0.0, 0.0),
        ];
        profile.extend(broken.then_some((-0.3, 0.3)));
        profile.extend([(-0.7, 0.7), (-1.4, 0.0), (-1.4, -1.0), (0.0, -1.0)]);
        for k in 0..60 {
            let turn = geom_core::Affine3::rotation_about_axis(
                Point3::origin(),
                Vec3::new(1.0, 2.0, 3.0),
                0.1 * f64::from(k),
            );
            let mut body = Body::<f64>::new();
            let built = fx::prism_ops(
                &mut body,
                &profile,
                (-1.0, 0.0),
                |x, y, z| turn.transform_point(Point3::new(x, y, z)),
                fx::FaceGeometry::Certified,
                Tol::witness(),
            );
            let (face, slits) = (built.seed.face, SlitTips::of_pairs([]));
            let mut stars: Vec<_> = [0, 6]
                .map(|k: usize| built.struts[k].vertex)
                .map(|v| ((Operand::A, v), Star::walk(&body, v, &slits, band())))
                .into();
            Pinches::default()
                .read_point([(&body, &slits); 2], &mut stars, band())
                .unwrap();
            let star = stars[0].1.as_ref().unwrap();
            let along = turn.transform_vec(Vec3::new(-1.0, 1.0, 0.0)).normalize();
            let (bound, _) = (star.bounds.iter().zip(&star.sectors))
                .find(|(b, s)| !b.real() && s.face == face)
                .expect("a divider");
            assert!((bound.dir.get() - along).norm() < 1e-9, "{:?}", bound.dir);
            let BoundSupport::Bisector { run: Some(run), .. } = bound.support() else {
                panic!("a run along the edge: {bound:?}");
            };
            let (least, most) = (run.below().length(), run.above().length());
            // In two pieces the first's end bounds the run from below, short of it.
            assert!(
                least < ends + 1e-9 && ends - 1e-9 < most,
                "broken {broken}, turn {k}: {least} to {most}"
            );
        }
    }
}
