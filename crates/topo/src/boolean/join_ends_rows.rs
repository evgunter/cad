//! **A germ along an edge is matched with the germ at the edge's other
//! end** ([`super::ends_facing`]), read off which of the edge's ends each
//! site holds ([`super::locus_end`]).
//!
//! The rows stand on spline edges of both solids, where nothing else
//! could order the germs. They reduce a box stacked on a box, or a drum on
//! a drum, whose rims' germs run along edges of both, and restate those
//! edges on splines of the same points between the reduction and the join
//! ([`super::super::spline_join_fixtures::on_splines`]), so that the join alone reads them. The
//! curved arcs' rows are `sweep`'s (`germs_along_a_spline_edge`), and a
//! union of solids with such edges is
//! `one_run_rows::two_solids_unite_along_the_spline_edges_they_share`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::super::levers::JoinedOperands;
use super::super::spline_join_fixtures::on_splines;
use super::super::{BooleanError, BooleanOp, BooleanReduction};
use super::{
    Ahead, EdgeEnd, PartnerDistance, along_sign, edges_of_both, ends_facing, locus_end,
    matched_records, nearest_of,
};
use crate::VertexKey;
use crate::chord_join::JoinError;
use crate::test_support_fixtures::{prism_z, seamless_drum};
use geom_core::{Band, Point3, Tol, Vec3};

/// Its weights' ratio across a span: the pace at one end of a quadratic
/// is 900 times the other's.
const SKEW: f64 = 30.0;

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

/// A triangle on a triangle, their rims' three edges on wildly paced
/// splines.
fn stacked() -> BooleanReduction<f64> {
    let at = |z: f64| prism_z::<f64>(&[(0.0, 0.0), (3.0, 0.0), (0.0, 4.0)], z, z + 1.0, tol()).body;
    let (red, restated) =
        on_splines(BooleanOp::Union, &at(0.0), &at(1.0), Some(SKEW), tol()).unwrap();
    assert_eq!(restated, [3, 3], "the rims' edges");
    red
}

/// The segments' sites on A, each pair and the list sorted: every germ of
/// every record ends one of them.
fn sites(red: &BooleanReduction<f64>) -> Result<Vec<[[i64; 3]; 2]>, BooleanError> {
    let (segments, open, _) = matched_records(red, band())?;
    for (k, record) in open.iter().enumerate() {
        for slot in 0..record.a.len() {
            let ending = segments.iter().flat_map(|seg| seg.ends);
            let held = ending.filter(|&end| end == (k, slot)).count();
            assert_eq!(held, 1, "record {k}'s germ {slot} ends one segment");
        }
    }
    let mut out: Vec<_> = segments
        .iter()
        .map(|seg| {
            let mut ends = seg.ends.map(|(r, slot)| {
                let p = red.a.half_edge_start_point(open[r].a[slot].0.he).unwrap();
                #[allow(clippy::cast_possible_truncation)]
                [p.x, p.y, p.z].map(|c| (c * 1e3).round() as i64)
            });
            ends.sort_unstable();
            ends
        })
        .collect();
    out.sort_unstable();
    Ok(out)
}

/// **Each edge's two germs are one segment**: a triangle's three rim
/// edges, and no diagonal pairing though each corner holds two germs.
#[test]
fn each_spline_edges_two_ends_are_one_segment() {
    let (o, x, y) = ([0, 0, 1000], [3000, 0, 1000], [0, 4000, 1000]);
    assert_eq!(sites(&stacked()).unwrap(), [[o, y], [o, x], [y, x]]);
}

/// **A germ's site is an end of the very edge its germ runs along, or it
/// is a desync**: at each corner of the triangle the two edges that meet
/// there answer with an end each, and the third, whose ends are the two
/// neighbouring corners, refuses. It refuses as well with the corner's
/// point moved onto the middle of that edge: the reading is of the
/// site's vertices, not of where they stand.
#[test]
fn a_site_that_is_no_end_of_the_germs_edge_is_a_desync() {
    let mut red = stacked();
    let edges = edges_of_both(&red).unwrap()[0].clone();
    let corners = [(0.0, 0.0), (3.0, 0.0), (0.0, 4.0)].map(|(x, y)| Point3::new(x, y, 1.0));
    for (k, corner) in corners.into_iter().enumerate() {
        let he = super::open_records(&red)
            .unwrap()
            .iter()
            .map(|rec| rec.a[0].0.he)
            .find(|&he| (red.a.half_edge_start_point(he).unwrap() - corner).norm() < 1e-3)
            .unwrap();
        let read = |red: &BooleanReduction<f64>| {
            let ends = edges.iter().map(|&e| {
                match locus_end(&red.a, super::super::Locus::OnEdge(e), he) {
                    Ok(Some(EdgeEnd::Start | EdgeEnd::End)) => true,
                    Err(BooleanError::JoinDesync { what }) => {
                        assert_eq!(what, "an OnEdge germ's edge is not incident to its site");
                        false
                    }
                    other => panic!("{other:?}"),
                }
            });
            ends.collect::<Vec<_>>()
        };
        let standing = read(&red);
        assert_eq!(standing.iter().filter(|&&end| end).count(), 2, "{corner:?}");
        let (p, q) = (corners[(k + 1) % 3], corners[(k + 2) % 3]);
        move_site(&mut red, corner, p.mid(q));
        assert_eq!(read(&red), standing, "{corner:?} on the far edge's middle");
        move_site(&mut red, p.mid(q), corner);
    }
}

/// **Only the two ends of the edge are a segment**, on each solid whose
/// edge the germs run along: any other pair of ends is a desync, on
/// either solid, and so is a pair along no edge.
#[test]
fn two_sites_that_are_not_an_edges_two_ends_are_a_desync() {
    use EdgeEnd::{Both, End, Start};
    let all = [None, Some(Start), Some(End), Some(Both)];
    let opposite = |x, y| matches!((x, y), (Some(Start), Some(End)) | (Some(End), Some(Start)));
    let mut faced = [0; 3];
    for (a1, b1) in all.into_iter().flat_map(|a| all.map(|b| (a, b))) {
        for (a2, b2) in all.into_iter().flat_map(|a| all.map(|b| (a, b))) {
            let got = ends_facing([a1, b1], [a2, b2]);
            let (on_a, on_b) = (opposite(a1, a2), opposite(b1, b2));
            let in_face = |x: Option<EdgeEnd>, y: Option<EdgeEnd>| x.is_none() && y.is_none();
            let kind = match (on_a, on_b) {
                (true, true) => Some(0),
                (true, false) if in_face(b1, b2) => Some(1),
                (false, true) if in_face(a1, a2) => Some(2),
                _ => None,
            };
            if let Some(kind) = kind {
                faced[kind] += 1;
                assert!(got.is_ok(), "{a1:?} {b1:?} / {a2:?} {b2:?}");
            } else {
                assert!(
                    matches!(got, Err(BooleanError::JoinDesync { .. })),
                    "{a1:?} {b1:?} / {a2:?} {b2:?}: {got:?}"
                );
            }
        }
    }
    assert_eq!(faced, [4, 2, 2], "an edge of both, of A alone, of B alone");
}

/// **An edge's other end is one site**: two partners read there tie, and
/// refuse, and two sites apart are a desync, not an order.
#[test]
fn an_edges_other_end_holds_one_partner() {
    let partner = |x: f64| {
        let site = Point3::new(x, 0.0, 0.0);
        PartnerDistance {
            chord: x,
            ahead: Ahead::End(site),
        }
    };
    let nearest = |other: f64| {
        let cands = vec![(partner(1.0), 0), (partner(other), 1)];
        nearest_of(cands, |c, b| along_sign(c, b, band())).map(|best| best.map(|(_, k)| k))
    };
    let one = nearest(1.0);
    assert!(
        matches!(one, Err(BooleanError::JoinPartnersTied)),
        "{one:?}"
    );
    let two = nearest(2.0);
    assert!(
        matches!(two, Err(BooleanError::JoinDesync { .. })),
        "{two:?}"
    );
}

/// Moves every copy of the site at `from` to `to`, on both clones.
fn move_site(red: &mut BooleanReduction<f64>, from: Point3<f64>, to: Point3<f64>) {
    for body in [&mut red.a, &mut red.b] {
        let there: Vec<VertexKey> = body
            .vertex_points()
            .filter(|&(_, p)| (p - from).norm() < 1e-3)
            .map(|(k, _)| k)
            .collect();
        assert!(there.len() > 1, "the site's copies");
        let to = body.add_point(to);
        for v in there {
            body.get_vertex_mut(v).unwrap().point = to;
        }
    }
}

/// **Two ends of one edge nearer than the band are never paired in
/// silence.** One end of an edge is moved to stand `n` bands from the
/// other: within one band the two are one site, whose germs stay loose
/// for the join to count ([`JoinError::UnpairedLooseEnds`]); from there
/// to the escalation edge the reading refuses; past it they pair.
#[test]
fn ends_within_the_band_of_each_other_are_not_paired() {
    let b = band();
    let (at, onto) = (Point3::new(3.0, 0.0, 1.0), Point3::new(0.0, 0.0, 1.0));
    let past = b.escalate() / b.zero();
    for n in [0.5, 0.99, 1.01, 0.99 * past, 1.01 * past] {
        let mut red = stacked();
        move_site(&mut red, at, onto + Vec3::unit_x() * (n * b.zero()));
        let got = matched_records(&red, b).map(|(segments, open, _)| {
            let loose = open.iter().flat_map(|r| r.a).filter(|&(_, used)| !used);
            (segments.len(), loose.count())
        });
        if n < 1.0 {
            assert!(matches!(got, Ok((2, 2))), "{n} bands: {got:?}");
        } else if n < past {
            assert!(
                matches!(got, Err(BooleanError::Escalated(..))),
                "{n} bands: {got:?}"
            );
        } else {
            assert!(matches!(got, Ok((3, 0))), "{n} bands: {got:?}");
        }
    }
}

/// **A closed spline edge has one site and is refused as the closed loop
/// it is**: a drum on a drum, each rim one closed edge. No joiner copies
/// a closed spline edge (`crate::chord_join::copies_closed_edge`).
#[test]
fn a_closed_spline_edge_is_a_one_site_loop() {
    let drum = seamless_drum::<f64>(1.0, 1.0, tol());
    let up = geom_core::RigidMotion::translation(Vec3::unit_z()).unwrap();
    let upper = crate::transform_rigid(&drum, &up).unwrap();
    let want = BooleanError::from(JoinError::SingleSiteSectionLoop { count: 1 });
    for skew in [1.0, 3.0] {
        let got =
            JoinedOperands::on_splines(BooleanOp::Union, &drum, &upper, Some(skew), tol()).unwrap();
        assert_eq!(got.restated, [1, 1], "the rims");
        let refused = got.polygons.expect_err("no joiner copies a closed spline");
        assert_eq!(format!("{refused:?}"), format!("{want:?}"), "at {skew}");
    }
}
