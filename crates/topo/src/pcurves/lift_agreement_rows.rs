//! **The decided lift is the read lift.** [`Lift::decided`] runs the
//! mint's walk and stores nothing; [`Lift::read`] reads what the mint
//! stored. On one body the two are one chain, a joint through the
//! sphere's twin sheet and a joint on a pole included.
//!
//! The fixture is the unit sphere about `z`, cut into a quarter and its
//! complement by the `x z` great circle's upper half, from
//! `A = (1, 0, 0)` over the north pole to `B = (−1, 0, 0)`, and the
//! equator's half from `B` back to `A`. With no vertex at the pole the
//! half's image runs over it and ends on the chart's twin sheet, so the
//! joint at its far end closes through the twin; with a vertex there the
//! same region's loop has a pole joint instead.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, PI};

use geom::{Curve3, Surface};
use geom_brep::EdgeCurveSpec;
use geom_core::{Band, Point3, Tol, Vec3};

use crate::body::Body;
use crate::construction::{FaceSurface, MefSite, MevSite};
use crate::pcurves::{Lift, loop_rows, mint_pcurves};

/// The `x z` great circle by latitude: `eval(t) = (cos t, 0, sin t)`.
fn great_xz() -> Curve3<f64> {
    Curve3::circle(
        Point3::origin(),
        Vec3::new(0.0, -1.0, 0.0),
        geom_core::Size::fixture(1.0),
        Vec3::new(1.0, 0.0, 0.0),
    )
}

/// The equator from `B`: `eval(t) = (−cos t, −sin t, 0)`.
fn equator_from_b() -> Curve3<f64> {
    Curve3::circle(
        Point3::origin(),
        Vec3::new(0.0, 0.0, 1.0),
        geom_core::Size::fixture(1.0),
        Vec3::new(-1.0, 0.0, 0.0),
    )
}

fn quarter(vertex_at_pole: bool) -> Body<f64> {
    let tol = Tol::witness();
    let g = great_xz();
    let arc = |from: f64, to: f64| EdgeCurveSpec::arc_of_circle(g.clone(), from, to).unwrap();
    let mut body = Body::<f64>::new();
    let start = body.mvfs(g.eval(0.0), geom_brep::FaceSense::ALONG).unwrap();
    body.set_face_surface(
        start.face,
        FaceSurface::New {
            surface: Surface::Sphere {
                frame: geom::Frame::new(
                    Point3::origin(),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            },
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    let lone = MevSite::Lone {
        r#loop: start.r#loop,
    };
    let (first_plus, last_minus) = if vertex_at_pole {
        let up = body
            .mev(lone, g.eval(FRAC_PI_2), arc(0.0, FRAC_PI_2), tol)
            .unwrap();
        let down = body
            .mev(
                MevSite::Fan {
                    he1: up.he_minus,
                    he2: up.he_minus,
                },
                g.eval(PI),
                arc(FRAC_PI_2, PI),
                tol,
            )
            .unwrap();
        (up.he_plus, down.he_minus)
    } else {
        let over = body.mev(lone, g.eval(PI), arc(0.0, PI), tol).unwrap();
        (over.he_plus, over.he_minus)
    };
    body.mef(
        MefSite::Chords {
            he1: last_minus,
            he2: first_plus,
        },
        EdgeCurveSpec::arc_of_circle(equator_from_b(), 0.0, PI).unwrap(),
        FaceSurface::Inherit,
        tol,
    )
    .unwrap();
    body
}

#[test]
fn the_decided_lift_is_the_read_lift_through_a_twin_and_a_pole() {
    let band = Band::linear(Tol::witness()).unwrap();
    let mut twins = 0;
    let mut turns = 0;
    for vertex_at_pole in [false, true] {
        let mut body = quarter(vertex_at_pole);
        mint_pcurves(&mut body, Tol::witness()).unwrap();
        for face in body.face_views() {
            let outer = face.record().outer;
            let cycle = loop_rows(&body, outer);
            let decided = Lift::decided(
                &body,
                face.key(),
                face.surface().unwrap(),
                &cycle,
                true,
                band,
            )
            .unwrap_or_else(|refusal| {
                panic!("vertex at the pole {vertex_at_pole}: the decided lift: {refusal:?}")
            });
            let read = Lift::read(&body, outer).unwrap();
            let chain = |lift: &Lift<f64>| -> Vec<_> {
                lift.rows()
                    .iter()
                    .map(|row| (row.half_edge, row.lift))
                    .collect()
            };
            assert_eq!(
                chain(&decided),
                chain(&read),
                "vertex at the pole {vertex_at_pole}: the walk decides the chain the body stores"
            );
            assert_eq!(decided.winding(), read.winding());
            assert_eq!(decided.window(), read.window());
            twins += read.rows().iter().filter(|row| row.lift.twin).count();
            turns += cycle
                .iter()
                .filter(|&&he| {
                    let record = body.get_half_edge(he).unwrap();
                    let at_pole = body
                        .vertex_points()
                        .any(|(v, p)| v == record.start && (p.z - 1.0).abs() < 1e-12);
                    at_pole && body.joint(he).is_some_and(|e| !e.deck().twin)
                })
                .count();
        }
    }
    assert!(
        twins > 0,
        "the over-pole half closes through the twin sheet"
    );
    assert_eq!(turns, 2, "each face's loop turns once at the pole vertex");
}

/// **A split at a pole decides its children's turn.** The half great
/// circle over the pole is one edge whose image ends on the chart's
/// twin sheet. Split at the pole, each child is placed again over its
/// own span, on its own principal sheet, so the twin leaves the loop
/// and the children's joint is a turn at the pole: the face's, read
/// off the two carriers' tangents there. The split decides it, and the
/// body it leaves stores the lift the walk decides, with nothing for
/// tier 3 to find. (A child that stays on the twin sheet is the general
/// lane's: `sweep`'s `tilted_sphere_pair` rows.)
#[test]
fn a_split_at_the_pole_decides_its_childrens_turn() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let mut body = quarter(false);
    mint_pcurves(&mut body, tol).unwrap();
    let over_pole = body
        .edges()
        .map(|(key, _)| key)
        .find(|&key| {
            let (carrier, ..) =
                crate::pcurves::half_edge_carrier(&body, body.get_edge(key).unwrap().he_plus)
                    .unwrap();
            (carrier.eval(FRAC_PI_2).z - 1.0).abs() < 1e-12
        })
        .expect("the half great circle over the pole");
    body.split_edge(over_pole, FRAC_PI_2, tol)
        .unwrap_or_else(|e| panic!("the split at the pole: {e:?}"));
    assert_eq!(crate::pcurves::validate_pcurves(&body, band), vec![]);
    let mut turns = 0;
    for face in body.face_views() {
        let outer = face.record().outer;
        let cycle = loop_rows(&body, outer);
        assert_eq!(cycle.len(), 3, "two children and the equator's half");
        let decided = Lift::decided(
            &body,
            face.key(),
            face.surface().unwrap(),
            &cycle,
            true,
            band,
        )
        .unwrap_or_else(|refusal| panic!("the decided lift: {refusal:?}"));
        let read = Lift::read(&body, outer).unwrap();
        let chain = |lift: &Lift<f64>| -> Vec<_> {
            lift.rows()
                .iter()
                .map(|row| (row.half_edge, row.lift))
                .collect()
        };
        assert_eq!(chain(&decided), chain(&read));
        assert_eq!(decided.winding(), read.winding());
        assert!(
            cycle
                .iter()
                .all(|&he| body.joint(he).is_some_and(|e| !e.deck().twin)),
            "each child is on its own principal sheet"
        );
        turns += cycle
            .iter()
            .filter(|&&he| {
                let start = body.get_half_edge(he).unwrap().start;
                body.vertex_points()
                    .any(|(v, p)| v == start && (p.z - 1.0).abs() < 1e-12)
            })
            .count();
    }
    assert_eq!(turns, 2, "each face's loop turns once at the split vertex");
}

/// The circle through the north pole of [`quarter`]'s sphere on the plane
/// with unit normal `(sin τ cos φ, sin τ sin φ, cos τ)`: tilted `τ` off
/// the axis and turned `φ` about it, the pole at `t = π`.
fn pole_circle(tilt: f64, turn: f64) -> Curve3<f64> {
    let (s, c) = tilt.sin_cos();
    let (sp, cp) = turn.sin_cos();
    let normal = Vec3::new(s * cp, s * sp, c);
    let u_ref = Vec3::new(c * cp, c * sp, -s);
    Curve3::circle(
        Point3::origin() + normal * c,
        normal,
        geom_core::Size::fixture(s),
        u_ref,
    )
}

/// **A sphere cut by one circle through its pole, as a cap does.** The
/// circle is one closed edge whose vertex is the pole, bounding two
/// sphere faces, the cap and the rest. Its rows are images read off the
/// pole end: the minting pass's.
fn pole_cap() -> Body<f64> {
    pole_cap_on(0.6, 0.0)
}

fn pole_cap_on(tilt: f64, turn: f64) -> Body<f64> {
    let tol = Tol::witness();
    let circle = pole_circle(tilt, turn);
    let mut body = Body::<f64>::new();
    let start = body
        .mvfs(circle.eval(PI), geom_brep::FaceSense::ALONG)
        .unwrap();
    body.set_face_surface(
        start.face,
        FaceSurface::New {
            surface: Surface::Sphere {
                frame: geom::Frame::new(
                    Point3::origin(),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
            },
            sense: geom_brep::FaceSense::ALONG,
        },
    )
    .unwrap();
    body.mef(
        MefSite::Lone {
            r#loop: start.r#loop,
        },
        EdgeCurveSpec::arc_of_circle(circle, PI, 3.0 * PI).unwrap(),
        FaceSurface::Inherit,
        tol,
    )
    .unwrap();
    mint_pcurves(&mut body, tol).unwrap();
    body
}

/// **An edge ending on the pole lifts, decided as stored, and derives on
/// demand.** On [`pole_cap`] each face's decided lift — the walk that
/// derives every image afresh — is the chain the mint stored, and with a
/// row detached the derive-on-demand door answers that row again, an
/// image read off the pole end. Red if either derivation stops stating the
/// edge's pole end (the image then refuses at the piece holding it).
#[test]
fn an_edge_ending_on_the_pole_lifts_and_derives_as_minted() {
    let band = Band::linear(Tol::witness()).unwrap();
    let mut body = pole_cap();
    for face in body.face_views() {
        let outer = face.record().outer;
        let cycle = loop_rows(&body, outer);
        let decided = Lift::decided(
            &body,
            face.key(),
            face.surface().unwrap(),
            &cycle,
            true,
            band,
        )
        .unwrap_or_else(|refusal| panic!("the decided lift: {refusal:?}"));
        let read = Lift::read(&body, outer).unwrap();
        let chain = |lift: &Lift<f64>| -> Vec<_> {
            lift.rows()
                .iter()
                .map(|row| (row.half_edge, row.lift))
                .collect()
        };
        assert_eq!(chain(&decided), chain(&read));
        assert_eq!(decided.winding(), read.winding());
    }
    let he = body.half_edges().map(|(he, _)| he).next().unwrap();
    let stored = body.detach_pcurve(he).expect("the mint stored a row");
    let derived = crate::pcurves::pcurve_of(&body, he, band)
        .unwrap_or_else(|e| panic!("the row derives on demand: {e:?}"));
    assert!(
        matches!(&derived, geom_brep::Pcurve::Projected(p) if p.pole().is_some()),
        "the derived row reads its pole end: {derived:?}"
    );
    for k in 0..=8 {
        let t = PI + 2.0 * PI * f64::from(k) / 8.0;
        assert!(
            (derived.eval(t) - stored.pcurve().eval(t)).norm() < 1e-12,
            "t {t}: the derived row is the stored one"
        );
    }
}

/// **An operator's new edge from the pole mints its rows.** On
/// [`pole_cap`], whose faces are complete, a spur leaves the pole along
/// another circle through it (`mev`): the site mint derives the new edge's
/// images before the surgery, its end on the pole read at the carrier's
/// end, where the walk decides that joint. Red if the new halves' ends go
/// unstated (their images refuse at the piece holding the pole, and so
/// does the operator).
#[test]
fn a_spur_leaving_the_pole_mints_its_rows() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let mut body = pole_cap();
    let spur = pole_circle(0.3, 0.4);
    let he = body.half_edges().map(|(he, _)| he).next().unwrap();
    let made = body
        .mev(
            MevSite::Fan { he1: he, he2: he },
            spur.eval(PI + 1.0),
            EdgeCurveSpec::arc_of_circle(spur, PI, PI + 1.0).unwrap(),
            tol,
        )
        .unwrap_or_else(|e| panic!("the spur from the pole: {e:?}"));
    for half in [made.he_plus, made.he_minus] {
        let row = body
            .pcurve(half)
            .unwrap_or_else(|| panic!("the site mint stored {half:?}'s row"));
        assert!(
            matches!(row.pcurve(), geom_brep::Pcurve::Projected(p) if p.pole().is_some()),
            "the spur's row reads its pole end: {row:?}"
        );
    }
    assert_eq!(crate::pcurves::validate_pcurves(&body, band), vec![]);
}

/// **A re-described edge ending on the pole keeps its rows.** On
/// [`pole_cap`], whose faces are complete, the circle is restated under
/// its own description (`restate_stored_edge`, the door the Boolean's
/// `describe_edges` restates its section edges through): the site mint
/// re-derives the described halves' images, each read off the pole end,
/// and writes them. Red if the described halves' ends go unstated: their
/// derivation then refuses at the piece holding the pole, and the site
/// mint leaves the faces rowless (`SiteRows::Clear`) for a later pass.
#[test]
fn a_re_described_edge_ending_on_the_pole_keeps_its_rows() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let mut body = pole_cap();
    let edge = body.edges().map(|(edge, _)| edge).next().unwrap();
    let description = body.stored_curve(edge).unwrap().restated_spec().description;
    body.restate_stored_edge(edge, description, tol)
        .unwrap_or_else(|e| panic!("the circle restates: {e:?}"));
    let record = body.get_edge(edge).unwrap();
    for half in [record.he_plus, record.he_minus] {
        let row = body
            .pcurve(half)
            .unwrap_or_else(|| panic!("the site mint re-derived {half:?}'s row"));
        assert!(
            matches!(row.pcurve(), geom_brep::Pcurve::Projected(p) if p.pole().is_some()),
            "the re-described row reads its pole end: {row:?}"
        );
    }
    assert_eq!(crate::pcurves::validate_pcurves(&body, band), vec![]);
}

/// **Faces with a pole on their boundary lie in their covers**, the side of
/// each point told by the plane the boundary circles lie on.
#[test]
fn review_faces_with_a_pole_on_their_boundary_lie_in_their_covers() {
    let band = Band::linear(Tol::witness()).unwrap();
    let check = |what: String, body: &Body<f64>, on: &dyn Fn(Point3<f64>) -> bool| {
        let faces: Vec<_> = body.faces().map(|(k, _)| k).collect();
        let covers: Vec<_> = faces
            .iter()
            .map(|&f| crate::cover::face_cover(body, f, band).unwrap())
            .collect();
        let windows: Vec<_> = faces
            .iter()
            .map(|&f| {
                crate::cover::bounded_chart_window(
                    body,
                    f,
                    crate::cover::RowAllowance::decided_within(band.zero_width()),
                )
            })
            .collect();
        println!(
            "{what}: {:?}",
            windows
                .iter()
                .map(|w| w.map(|w| (w.u, w.v, w.poles, w.cap)))
                .collect::<Vec<_>>()
        );
        for i in 0..4000 {
            let h = 1.0 - 2.0 * (f64::from(i) + 0.5) / 4000.0;
            let (u, rho) = (2.399963229728653 * f64::from(i), (1.0 - h * h).sqrt());
            for p in [Point3::new(rho * u.cos(), rho * u.sin(), h)] {
                // the face holding p: the one whose outer loop runs plus along the circle holds its left
                for (k, &f) in faces.iter().enumerate() {
                    let first = loop_rows(body, body.face(f).unwrap().record().outer)[0];
                    let plus = body.edges().any(|(_, e)| e.he_plus == first);
                    if on(p) == plus {
                        let near = covers[k].distance_range(&geom::cover::Site::Point(p)).0;
                        assert!(
                            near < 1e-12,
                            "MISS {what}: {p:?} stands {near:e} off face {k}'s cover"
                        );
                    }
                }
            }
        }
    };
    for tilt in [0.01, 0.3, 0.6, 1.2, FRAC_PI_2, 1.9, 2.8] {
        for turn in [0.0, 0.7, 3.0, 5.5] {
            let (s, c) = f64::sin_cos(tilt);
            let normal = Vec3::new(s * f64::cos(turn), s * f64::sin(turn), c);
            let Ok(body) = std::panic::catch_unwind(|| pole_cap_on(tilt, turn)) else {
                println!("refused {tilt} {turn}");
                continue;
            };
            check(format!("cap {tilt} {turn}"), &body, &|p| {
                (p - Point3::origin()).dot(normal) > c
            });
        }
    }
    for vertex in [false, true] {
        let body = quarter(vertex);
        check(format!("quarter vertex {vertex}"), &body, &|p| {
            p.z > 0.0 && p.y < 0.0
        });
    }
}
