//! **A sphere loop's junctions are read at the band** (the closed form's
//! cusp premise, `props::curved`'s `require_cusps_free`): two arcs that
//! meet at a vertex are a sliver the band holds where neither reaches
//! past the band from the other's ends (`geom_brep::SphereFaceRead::LoopCuspReach`)
//! or where their census number is not past the band
//! (`geom_brep::SphereFaceRead::LoopCusp`), and a tangent junction where they leave
//! the vertex along one direction to within the band
//! (`geom_brep::SphereFaceRead::LoopTurn`). Each refuses at props and leaves the
//! poles' side unread at `locate`, which never hands it to the chart
//! walk. The bodies are the review's of PR 9032 (`probes/rvhead.rs`,
//! `probes/rvprobe.rs` on `oneround/review-sphere-cusp-1ed478fa`), each
//! on a unit sphere at the band `(1e-9, 1e-8)`, so each row reads the
//! same pose at every run's ε.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{PI, TAU};
use geom::{Curve3, Surface};
use geom_brep::chart_singularity::{
    CuspKind, FaceLoop, InBand, Located, SideUnread, Undecided, Unread, locate, traversal_corners,
};
use geom_brep::props::{LoopEdge, MaterialSign, PropsError, boundary_material_sign};
use geom_core::{Band, Point3, Vec3};

type V = Vec3<f64>;

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

/// A tiny deterministic generator, for each arc's stored reference and
/// orientation.
struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        let top = u32::try_from(self.0 >> 32).unwrap();
        f64::from(top) / f64::from(u32::MAX)
    }
}

fn rot(v: V, k: V, ang: f64) -> V {
    v * ang.cos() + k.cross(v) * ang.sin() + k * (k.dot(v) * (1.0 - ang.cos()))
}

fn unit_sphere() -> Surface<f64> {
    Surface::Sphere {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            V::new(0.0, 0.0, 1.0),
            V::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
    }
}

/// The unit sphere's arc of its section by the plane normal to `n`
/// through the direction `p`, counter-clockwise about `n` from `p` to `q`
/// (a whole circle where `full`), stored with a drawn reference and
/// orientation.
fn edge(n: V, p: V, q: V, full: bool, tags: (u32, u32), rng: &mut Lcg) -> LoopEdge<f64> {
    let h = p.dot(n);
    let centre = Point3::new(0.0, 0.0, 0.0) + n * h;
    let rho = (1.0 - h * h).sqrt();
    let flip = rng.next() < 0.5;
    let a = if flip { -n } else { n };
    let u0 = (p - n * h) / rho;
    let u = rot(u0, n, rng.next() * TAU);
    let u = (u - a * u.dot(a)) / (u - a * u.dot(a)).norm();
    let ang = |x: V| {
        let w = (Point3::new(0.0, 0.0, 0.0) + x) - centre;
        w.dot(a.cross(u)).atan2(w.dot(u)).rem_euclid(TAU)
    };
    let (from, to) = if flip { (q, p) } else { (p, q) };
    let t0 = ang(from);
    let mut t1 = if full { t0 + TAU } else { ang(to) };
    while t1 <= t0 {
        t1 += TAU;
    }
    let curve = Curve3::circle(centre, a, geom_core::Size::fixture(rho), u);
    LoopEdge::hand_built(curve, t0, t1, !flip, tags.0, tags.1)
}

/// The plane normal through `p` and `q` tilted `psi` from the great
/// circle's, so the arc counter-clockwise about it runs `p` to `q`.
fn normal(p: V, q: V, psi: f64) -> V {
    let g = p.cross(q);
    let g = g / g.norm();
    let m = (p + q) / (p + q).norm();
    g * psi.cos() + m * psi.sin()
}

/// An arc of the circle of radius `rho` about `n` on the unit sphere,
/// from `from` to `to` the short way round.
fn small_edge(n: V, rho: f64, from: V, to: V, tags: (u32, u32)) -> LoopEdge<f64> {
    let centre = Point3::new(0.0, 0.0, 0.0) + n * (1.0 - rho * rho).sqrt();
    let u = {
        let x = n.cross(V::new(0.3, -0.5, 0.8));
        x / x.norm()
    };
    let ang = |x: V| {
        let w = (Point3::new(0.0, 0.0, 0.0) + x) - centre;
        w.dot(n.cross(u)).atan2(w.dot(u)).rem_euclid(TAU)
    };
    let (af, at) = (ang(from), ang(to));
    let delta = (at - af).rem_euclid(TAU);
    let (t0, t1, fwd) = if delta < PI {
        (af, af + delta, true)
    } else {
        (at, at + (TAU - delta), false)
    };
    let curve = Curve3::circle(centre, n, geom_core::Size::fixture(rho), u);
    LoopEdge::hand_built(curve, t0, t1, fwd, tags.0, tags.1)
}

fn located(edges: &[LoopEdge<f64>]) -> Vec<Located<f64>> {
    let corners = traversal_corners(edges);
    locate(
        &unit_sphere(),
        &[FaceLoop {
            edges,
            corners: &corners,
        }],
        &[edges],
        geom_brep::FaceSense::ALONG,
        band(),
    )
}

/// The predicate props refuses the loop on, in band or Zero.
fn props_refusal(edges: &[LoopEdge<f64>]) -> Option<geom_core::Predicate> {
    match boundary_material_sign(&unit_sphere(), edges, band()) {
        Err(PropsError::Escalated { cause, .. }) => cause.predicate,
        Err(PropsError::SphereLoop { what }) => Some(what),
        _ => None,
    }
}

/// Every pole's side unread by the closed form's own refusal: a premise in
/// band, or a cusp premise read zero.
fn no_side_read(name: &str, edges: &[LoopEdge<f64>]) {
    for l in &located(edges) {
        assert!(
            matches!(
                l.lies,
                Err(Unread::Side {
                    why: SideUnread::InBand(..) | SideUnread::Cusp(..),
                    ..
                })
            ),
            "{name}: {:?} reads {:?}",
            l.singularity,
            l.lies
        );
    }
}

/// Every pole's side unread on the premise `at` holds in band, ending on
/// that premise's lever (`lever`), never on the pole's.
fn held_in_band_ending_on(name: &str, edges: &[LoopEdge<f64>], at: InBand, lever: &str) {
    for l in &located(edges) {
        let Err(
            why @ Unread::Side {
                why: SideUnread::InBand(got, _),
                ..
            },
        ) = &l.lies
        else {
            panic!("{name}: {:?}: in band, {:?}", l.singularity, l.lies);
        };
        assert_eq!(*got, at, "{name}: {:?}", l.singularity);
        let text = Undecided::of(why)
            .expect("a side is no exempt reading")
            .recourse(geom_brep::recourse::Reading::AtRest);
        assert!(
            text.contains(lever)
                && text.contains("tighten the tolerance below")
                && !text.contains("clear of that point")
                && !text.contains("widen the face"),
            "{name}: {:?}: {text}",
            l.singularity
        );
    }
}

/// **A lens narrower than the band's escalation is refused however
/// narrow, on a chord under twice the escalation** (the review's MAJOR 1):
/// lenses on chords of 1.2 to 1.95 times the escalation, their arcs of
/// radius 0.61 to 100 times it, every one narrower than the escalation.
/// Where neither arc reaches past the band from the other's ends the two
/// are a sliver the band holds (`geom_brep::SphereFaceRead::LoopCuspReach`); where
/// one does, its census number is in band (`geom_brep::SphereFaceRead::LoopCusp`).
/// Either way it refuses, however its turn reads: the review's pair on
/// one chord of 1.95 times the escalation, the lens 0.326 of it wide, was
/// read where the one 0.720 wide refused. A lens more than 1.1 times the
/// escalation wide on the same chords is read.
#[test]
fn a_lens_inside_the_escalation_of_its_own_ends_refuses_however_narrow() {
    let esc = band().escalate();
    let d = V::new(0.6, 0.0, 0.8);
    let t = V::new(0.0, 1.0, 0.0);
    let g = d.cross(t);
    let mut narrow = 0;
    for kc in [1.2, 1.5, 1.8, 1.95] {
        for krho in [0.61, 0.8, 1.0, 1.5, 3.0, 10.0, 100.0] {
            if krho * 2.0 <= kc {
                continue;
            }
            let (c, rho) = (kc * esc, krho * esc);
            let dd = (rho * rho - c * c / 4.0).sqrt();
            let (n1, n2) = (rot(d, g, dd), rot(d, g, -dd));
            let mid = (n1 + n2) / (n1 + n2).norm();
            let (p, q) = {
                let (x, y) = (mid + g * (c / 2.0), mid - g * (c / 2.0));
                (x / x.norm(), y / y.norm())
            };
            let lens = [
                small_edge(n1, rho, p, q, (0, 1)),
                small_edge(n2, rho, q, p, (1, 0)),
            ];
            let width = 2.0 * (rho - dd);
            let name = format!(
                "chord {kc}, radius {krho}, width {} escalations",
                width / esc
            );
            if width >= esc {
                if width < 1.1 * esc {
                    continue;
                }
                assert!(
                    matches!(
                        boundary_material_sign(&unit_sphere(), &lens, band()),
                        Ok(MaterialSign::Encoded(_))
                    ),
                    "{name}: read past the band"
                );
                continue;
            }
            assert!(
                matches!(
                    props_refusal(&lens),
                    Some(what) if what == geom_brep::SphereFaceRead::LoopCuspReach.erased()
                        || what == geom_brep::SphereFaceRead::LoopCusp.erased()
                ),
                "{name}: {:?}",
                boundary_material_sign(&unit_sphere(), &lens, band())
            );
            no_side_read(&name, &lens);
            narrow += 1;
        }
    }
    assert!(narrow >= 19, "{narrow} lenses narrower than the escalation");
}

/// **A spur lying along a long arc from their shared vertex is a sliver
/// the census number holds, read as the lesser of the two arcs'
/// readings**: a 0.1 rad arc within 0.8 of the escalation of a 0.2 rad
/// great arc. The spur's reading against the long arc is in band; the
/// long arc's against the spur, past its far end, is not. Read as the
/// first of the two, or the greater, the face's side was read
/// (`Encoded(Positive)`, poles `Outside`). The poles' refusal ends on
/// widening the sliver, not on moving the boundary clear of a pole.
#[test]
fn a_spur_along_a_long_arc_is_refused_on_the_lesser_reading() {
    let esc = band().escalate();
    let mut rng = Lcg(0x9191);
    let v = V::new(0.6, 0.0, 0.8);
    let t = V::new(0.0, 1.0, 0.0);
    let up = t.cross(v);
    let along = |ang: f64| rot(v, up, -ang);
    let x = along(0.2);
    let w = {
        let p = along(0.1) + up * (0.5 * esc);
        p / p.norm()
    };
    let y = {
        let p = along(0.12) + up * 0.15;
        p / p.norm()
    };
    let psi = 0.5 * esc / (1.0 - 0.05_f64.cos());
    for (name, psi) in [("bulging away", psi), ("bulging toward", -psi)] {
        let lp = [
            edge(normal(v, w, psi), v, w, false, (0, 1), &mut rng),
            edge(normal(w, y, 0.0), w, y, false, (1, 2), &mut rng),
            edge(normal(y, x, 0.0), y, x, false, (2, 3), &mut rng),
            edge(normal(x, v, 0.0), x, v, false, (3, 0), &mut rng),
        ];
        assert_eq!(
            props_refusal(&lp),
            Some(geom_brep::SphereFaceRead::LoopCusp.erased()),
            "{name}"
        );
        held_in_band_ending_on(
            name,
            &lp,
            InBand::Junction(CuspKind::Sliver),
            "widen the sliver the two edges bound there",
        );
    }
}

/// **A near-tangent horn is refused on its turn, levered at the shorter
/// arc's reach**: arcs of 0.3 rad and 0.03 rad leaving one vertex on
/// circles of other curvature, turned half the escalation over 0.03
/// apart. Their census number is far past the band; the turn at the
/// shorter arc's reach is in band, and at the longer's it is not. In
/// either order round the loop, it refuses (`geom_brep::SphereFaceRead::LoopTurn`);
/// with no turn premise, or the turn levered at the arriving arc's reach
/// with the long arc arriving, the face's side was read
/// (`Encoded(Negative)`, poles `Interior`). The poles' refusal ends on
/// reshaping the corner, not on moving the boundary clear of a pole.
#[test]
fn a_near_tangent_horn_is_refused_on_its_turn_at_the_shorter_reach() {
    let esc = band().escalate();
    let mut rng = Lcg(0x9192);
    let v = V::new(0.6, 0.0, 0.8);
    let t = V::new(0.0, 1.0, 0.0);
    let side = t.cross(v);
    let (b1, b2) = (0.5_f64, 0.9_f64);
    let n1 = side * b1.cos() + v * b1.sin();
    let n2 = rot(side * b2.cos() + v * b2.sin(), v, 0.5 * esc / 0.03);
    let a = rot(v, n1, 0.3 / (1.0 - v.dot(n1).powi(2)).sqrt());
    let b = rot(v, n2, 0.03 / (1.0 - v.dot(n2).powi(2)).sqrt());
    for long_arriving in [true, false] {
        let lp = if long_arriving {
            vec![
                edge(n2, v, b, false, (0, 1), &mut rng),
                edge(normal(b, a, 0.0), b, a, false, (1, 2), &mut rng),
                edge(-n1, a, v, false, (2, 0), &mut rng),
            ]
        } else {
            vec![
                edge(n1, v, a, false, (0, 1), &mut rng),
                edge(normal(a, b, 0.0), a, b, false, (1, 2), &mut rng),
                edge(-n2, b, v, false, (2, 0), &mut rng),
            ]
        };
        let name = format!("the long arc arriving: {long_arriving}");
        assert_eq!(
            props_refusal(&lp),
            Some(geom_brep::SphereFaceRead::LoopTurn.erased()),
            "{name}"
        );
        held_in_band_ending_on(
            &name,
            &lp,
            InBand::Junction(CuspKind::Tangent),
            "reshape the corner so its edges are clearly not in line",
        );
    }
}

/// **A loop whose closing edge the band holds is refused, not walked**
/// (the review's m1): a horn at a tangent vertex closed by an arc 0.3 or
/// 0.9 of the escalation long, whose span is in band
/// (`geom_brep::SphereFaceRead::ArcSpanForward`). The closed form's premise in band
/// is its answer, ending on the loop's edges; handed to the chart walk,
/// the poles were read `Outside`.
#[test]
fn a_horn_whose_closing_edge_the_band_holds_is_refused_not_walked() {
    let esc = band().escalate();
    let mut rng = Lcg(0x9193);
    let v = V::new(0.6, 0.0, 0.8);
    let t = V::new(0.0, 1.0, 0.0);
    let side = t.cross(v);
    let (b1, b2) = (0.5_f64, 0.7_f64);
    let n1 = side * b1.cos() + v * b1.sin();
    let n2 = side * b2.cos() + v * b2.sin();
    let ends = |th: f64| {
        (
            rot(v, n1, th / (1.0 - v.dot(n1).powi(2)).sqrt()),
            rot(v, n2, th / (1.0 - v.dot(n2).powi(2)).sqrt()),
        )
    };
    for k in [0.3, 0.9] {
        let (mut lo, mut hi) = (0.0_f64, 0.5_f64);
        for _ in 0..200 {
            let m = 0.5 * (lo + hi);
            let (a, b) = ends(m);
            if (a - b).norm() < k * esc {
                lo = m;
            } else {
                hi = m;
            }
        }
        let (a, b) = ends(0.5 * (lo + hi));
        let lp = [
            edge(n1, v, a, false, (0, 1), &mut rng),
            edge(normal(a, b, 0.1), a, b, false, (1, 2), &mut rng),
            edge(-n2, b, v, false, (2, 0), &mut rng),
        ];
        let name = format!("closing edge {k} escalations");
        for l in &located(&lp) {
            assert!(
                matches!(
                    &l.lies,
                    Err(Unread::Side { why: SideUnread::InBand(InBand::Loop, cause), .. })
                        if cause.predicate == Some(geom_brep::SphereFaceRead::ArcSpanForward.erased())
                ),
                "{name}: {:?} reads {:?}",
                l.singularity,
                l.lies
            );
        }
        held_in_band_ending_on(
            &name,
            &lp,
            InBand::Loop,
            "state each edge of the loop as a circle on the sphere",
        );
    }
}

/// **A ball with two flat faces whose circles touch ends on the lever that
/// reads its junction** (the review's m2): the sphere face of a unit ball
/// less two caps whose planes meet along a line tangent to the sphere at
/// `(1, 0, 0)`, so its loop is the two circles, each traversed once, with
/// two exact cusps there. Both poles are in the face, far from the
/// junction. Props refuses it on the turn (`geom_brep::SphereFaceRead::LoopTurn`); at
/// `locate` each pole's side is unread as a tangent junction, ending on
/// reshaping the corner or moving a face off the tangent line, with no
/// tolerance a run admits reading it (its margin is the tangents'
/// rounding), and not on moving the boundary clear of the pole or
/// widening the face, which read the pole, not the junction.
#[test]
fn a_ball_with_two_touching_flats_ends_on_reshaping_its_corner() {
    let mut rng = Lcg(0x9194);
    let u = V::new(1.0, 0.0, 0.0);
    let w = V::new(0.0, -1.0, 0.0);
    for (b1, b2) in [(0.5_f64, 0.5_f64), (0.3, 0.9), (0.8, 0.2)] {
        let n1 = u * b1.cos() + w * b1.sin();
        let n2 = u * b2.cos() - w * b2.sin();
        // The face outside both caps: each circle clockwise about its cap.
        let lp = [
            edge(-n1, u, u, true, (0, 0), &mut rng),
            edge(-n2, u, u, true, (0, 0), &mut rng),
        ];
        let name = format!("caps {b1}, {b2}");
        assert_eq!(
            props_refusal(&lp),
            Some(geom_brep::SphereFaceRead::LoopTurn.erased()),
            "{name}"
        );
        let got = located(&lp);
        assert_eq!(got.len(), 2, "{name}: both poles read");
        for l in &got {
            let Err(
                why @ Unread::Side {
                    why: SideUnread::Cusp(CuspKind::Tangent, _),
                    ..
                },
            ) = &l.lies
            else {
                panic!(
                    "{name}: {:?}: a tangent junction, {:?}",
                    l.singularity, l.lies
                );
            };
            let text = Undecided::of(why)
                .expect("a side is no exempt reading")
                .recourse(geom_brep::recourse::Reading::AtRest);
            assert!(
                text.contains("reshape the corner so its edges are clearly not in line")
                    && text.contains("move a face off the line they are tangent along")
                    && text.contains("no tolerance a run admits decides")
                    && !text.contains("clear of that point")
                    && !text.contains("widen the face"),
                "{name}: {:?}: {text}",
                l.singularity
            );
        }
        assert!(
            !matches!(
                boundary_material_sign(&unit_sphere(), &lp, band()),
                Ok(MaterialSign::Encoded(_))
            ),
            "{name}"
        );
    }
}
