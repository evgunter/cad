//! **Tier 3's edge along a face at a vertex** (`docs/DESIGN.md`
//! `[topology.tiers]`, the body's tangency: "the edge leaves along a ray
//! in the face's tangent plane, inside its corner"): legal only where the
//! edge's bend off the face is decided one order down, and kept as a fact
//! of the vertex ([`crate::EdgeAlongFace`]). An edge along the corner's
//! own rim is two edges on one ray, the tied vertex's
//! ([`crate::tied_vertex`]).
//!
//! **What is read.** Each edge leaving a vertex against each face with a
//! corner there that the edge does not bound. The edge is along the face
//! unless the sine of its ray off the face's tangent plane, levered at the
//! edge's own extent, is decided past the band, or its ray is decided
//! outside the corner. The corner's sides do not shorten that lever: an
//! edge at a plain angle to a face is no tangency however short the
//! corner's side is. The edge's curvature toward the face's outward normal,
//! less the face's own along the ray, is then read as the sagitta it makes
//! at the arm, from below and from above, and acted on only where the two
//! agree. That arm is the shortest of the edge's extent and the corner's
//! two sides': past it the face or the edge may have ended.
//!
//! **What refuses** ([`crate::ValidationError::EdgeAlongFaceUnread`]): a
//! sagitta in band or read differently at the two bounds, one within the
//! band's zero, and a curvature that does not read.
//!
//! **An edge lying on the face is no tangency** but a coincidence
//! ([`lies`]), as two edges along one carrier are: tier 3 keeps no fact
//! of it and refuses nothing for it, and the at-rest gate, which reads the
//! record that states it, refuses it where there is none.
//!
//! **What is not read.** A face with no normal at the vertex (a cone at
//! its apex, or a normal in band); a spline face, which has no certified
//! bend; a corner whose own two sides' order was refused; an edge with no
//! certified carrier (check 2's); and an edge of another vertex on the
//! same point, which is a tie of the solid with itself, tier 3′'s.

use geom_core::{Band, Decide, Lever, Margin, Sign};

use crate::body::Body;
use crate::entity::{FaceKey, HalfEdgeKey, VertexKey};
use crate::rest_facts::{EdgeAlongFace, Tier3Facts};
use crate::tied_vertex::{Leaving, TieGap, TieRefused, leaving};

/// A face's corner at a vertex: the face, its leaving side and the side
/// its loop arrives along.
type Corner = (FaceKey, HalfEdgeKey, HalfEdgeKey);

/// **Every edge along a face inside its corner at a vertex, decided**:
/// each decided one kept in `facts`, each other refused, in vertex-arena
/// order. After the tied vertices, whose kept order a cusp corner is read
/// by.
pub(crate) fn edge_in_corner_errors<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    band: Band,
    facts: &mut Tier3Facts<T>,
    errors: &mut Vec<crate::ValidationError>,
) {
    let mut fans: slotmap::SecondaryMap<VertexKey, (Vec<Leaving<T>>, Vec<Corner>)> =
        slotmap::SecondaryMap::new();
    for (he, h) in body.half_edges.iter() {
        if !fans.contains_key(h.start) {
            fans.insert(h.start, (Vec::new(), Vec::new()));
        }
        fans[h.start].0.extend(leaving(body, he));
        if let (Some(face), Some(back)) = (
            body.face_of_half_edge(he),
            crate::validate::mate(body, h.prev),
        ) {
            fans[h.start].1.push((face, he, back));
        }
    }
    let mut kept = Vec::new();
    let mut refused = Vec::new();
    for (vertex, (sides, corners)) in &fans {
        for &corner in corners {
            for side in sides {
                match along(body, facts, errors, (vertex, corner), side, band) {
                    None => {}
                    Some(Ok(fact)) => kept.push((vertex, fact)),
                    Some(Err(cause)) => {
                        refused.push(crate::ValidationError::EdgeAlongFaceUnread {
                            vertex,
                            edge: side.edge,
                            face: corner.0,
                            cause,
                        });
                    }
                }
            }
        }
    }
    for (vertex, fact) in kept {
        facts.keep_edge_along(vertex, fact);
    }
    errors.extend(refused);
}

/// **`side` read against the corner**: `None` where it is not along the
/// face inside the corner, or is not read (module docs).
fn along<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    facts: &Tier3Facts<T>,
    errors: &[crate::ValidationError],
    (vertex, (face, out, back)): (VertexKey, Corner),
    side: &Leaving<T>,
    band: Band,
) -> Option<Result<EdgeAlongFace, TieRefused>> {
    let bounds = |he| body.face_of_half_edge(he) == Some(face);
    if bounds(side.he) || crate::validate::mate(body, side.he).is_some_and(bounds) {
        return None;
    }
    let (a, b) = (leaving(body, out)?, leaving(body, back)?);
    // Along the corner's rim: the tied vertex's.
    if [&a, &b]
        .into_iter()
        .any(|rim| crate::tied_vertex::tied(rim, side, band))
    {
        return None;
    }
    let normal = crate::validate::corner_normal(body, face, vertex, band).ok()??;
    let off = crate::validate::decide(
        "edge_along_face_ray",
        Margin::levered(side.dir.dot(normal), side.extent),
        band,
    );
    if matches!(off, Ok(Sign::Positive | Sign::Negative)) {
        return None;
    }
    // An undecided place is read on: a bend decided is a fact wherever the
    // ray runs, and one not decided refuses.
    if matches!(
        crate::validate::corner_holds_side(body, facts, errors, normal, [&a, &b], side, band),
        Some(Ok(false)) | None
    ) {
        return None;
    }
    let arm = side.extent.min(a.extent).min(b.extent);
    let reach = side.reach.min(a.reach).min(b.reach);
    let record = body.face(face)?;
    let surface = record.surface().ok()?;
    let at = crate::validate::vertex_point(body, vertex)?;
    let section =
        crate::bound_side::FaceBend::at(surface, record.sense(), at).section(side.dir, normal)?;
    let fact = read(side, (face, normal, section), (arm, reach), band);
    if matches!(fact, Err(TieRefused::Narrow(TieGap::Zero))) && lies(body, side, surface, band) {
        return None;
    }
    Some(fact)
}

/// **The edge's bend off the face, decided** (module docs): `section` the
/// face's curvature toward `normal` along the edge's ray.
///
/// # Errors
///
/// [`TieRefused::Unread`], [`TieRefused::InBand`], and
/// [`TieRefused::Narrow`] at [`TieGap::Zero`].
pub(crate) fn read<T: Decide>(
    side: &Leaving<T>,
    (face, normal, section): (FaceKey, geom_core::Vec3<T>, T),
    (arm, reach): (Lever<T>, Lever<T>),
    band: Band,
) -> Result<EdgeAlongFace, TieRefused> {
    let kappa_rel = side.bend.dot(normal) - section;
    if !geom_core::Real::is_bounded(kappa_rel) {
        return Err(TieRefused::Unread);
    }
    let decided = geom_brep::decide_at_lever(
        ("edge_along_face_bend", "edge_along_face_bend_straddle"),
        geom_brep::LeverBounds::Between {
            below: arm,
            above: reach,
        },
        |lever| Margin::sagitta(kappa_rel, lever),
        band,
    );
    match decided.map(|d| d.sign) {
        Ok(sign @ (Sign::Positive | Sign::Negative)) => Ok(EdgeAlongFace {
            side: side.he,
            edge: side.edge,
            from_start: side.leaves_edge_start(),
            face,
            outward: sign == Sign::Positive,
        }),
        Ok(Sign::Zero) => Err(TieRefused::Narrow(TieGap::Zero)),
        Err(diag) => Err(TieRefused::InBand(diag)),
    }
}

/// Whether the edge lies on the face's carrier over its whole span, by the
/// curve × surface reading the census takes; `false` where that does not
/// read, which leaves the refusal standing.
fn lies<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    side: &Leaving<T>,
    surface: &geom::Surface<T>,
    band: Band,
) -> bool {
    crate::census::edge_lies_on(body, side.edge, surface, band)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod rows {
    use super::{along, edge_in_corner_errors};
    use crate::tied_vertex::{Leaving, TieGap, TieRefused, leaving};
    use crate::{Body, EdgeAlongFace, Tier3Facts};
    use geom_core::interval::Interval;
    use geom_core::{Band, Lever, Point3, Tol, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// A length whose sagitta reading lies between the band's zero and its
    /// escalation.
    fn in_band() -> f64 {
        0.5 * (band().zero() + band().escalate())
    }

    fn v<T: geom_core::Decide>(a: [f64; 3]) -> Vec3<T> {
        Vec3::new(a[0], a[1], a[2]).map(T::from_f64)
    }

    fn lever<T: geom_core::Decide>(length: f64) -> Lever<T> {
        let o = Point3::origin();
        geom_brep::ExtentBall::point(o + v([length, 0.0, 0.0])).lever_from(o)
    }

    /// **The box `[0, x] × [0, 1] × [0, 1]`'s upright edge at the origin,
    /// stated to leave along `dir` bending by `bend`, `extent` long**, read
    /// against the floor's corner there, the quadrant `x, y ≥ 0` of
    /// `z = 0`, whose outward normal is `−z`. The box itself is not changed:
    /// the reading takes the side it is handed.
    fn read<T: crate::props::AtRestPolicy>(
        x: f64,
        dir: [f64; 3],
        bend: [f64; 3],
        extent: f64,
    ) -> Option<Result<EdgeAlongFace, TieRefused>> {
        fn built<T: crate::props::AtRestPolicy>(x: f64) -> Body<T> {
            crate::test_support_fixtures::brick::<T>(
                (0.0, x),
                (0.0, 1.0),
                (0.0, 1.0),
                Tol::witness(),
            )
        }
        // The corner's entities by their place on the f64 body, which the
        // same operators build with the same keys.
        let placed = built::<f64>(x);
        let origin = placed
            .vertex_points()
            .find(|(_, p)| (*p - Point3::origin()).norm() < 1e-12)
            .unwrap()
            .0;
        let up = placed
            .half_edges()
            .filter(|(_, h)| h.start == origin)
            .find(|&(he, _)| leaving(&placed, he).unwrap().dir.z > 0.5)
            .unwrap()
            .0;
        let body = built::<T>(x);
        let at: Vec<Leaving<T>> = body
            .half_edges()
            .filter(|(_, h)| h.start == origin)
            .map(|(he, _)| leaving(&body, he).unwrap())
            .collect();
        let up = at.iter().find(|l| l.he == up).unwrap();
        let mate = |he| crate::validate::mate(&body, he).unwrap();
        let (out, face) = at
            .iter()
            .filter(|l| l.he != up.he)
            .find_map(|l| {
                let f = body.face_of_half_edge(l.he)?;
                let up_on = |he| body.face_of_half_edge(he) == Some(f);
                (!up_on(up.he) && !up_on(mate(up.he))).then_some((l.he, f))
            })
            .unwrap();
        let back = mate(body.get_half_edge(out).unwrap().prev);
        let mut side = *up;
        side.dir = v(dir).normalize();
        side.bend = v(bend);
        (side.extent, side.reach) = (lever(extent), lever(extent));
        let facts = Tier3Facts::default();
        along(
            &body,
            &facts,
            &[],
            (origin, (face, out, back)),
            &side,
            band(),
        )
    }

    /// The diagonal of the floor's corner.
    const INSIDE: [f64; 3] = [1.0, 1.0, 0.0];

    /// **An edge along the floor inside its corner is decided off it,
    /// whichever side it bends to**: kept with its side, about the floor's
    /// outward normal `−z`. At both scalars. Red if the reading drops the
    /// sign or reads about another normal.
    #[test]
    fn an_edge_bending_clear_of_the_face_is_kept_with_its_side() {
        fn at<T: crate::props::AtRestPolicy>(what: &str) {
            for up in [2.0, -2.0] {
                let got = read::<T>(1.0, INSIDE, [0.0, 0.0, up], 1.0);
                let Some(Ok(fact)) = got else {
                    panic!("{what}, bend {up}: {got:?}");
                };
                assert_eq!(fact.outward(), up < 0.0, "{what}, bend {up}");
            }
        }
        at::<f64>("f64");
        at::<Interval>("interval");
    }

    /// **An edge off the face, outside the corner, or along its rim is not
    /// along the face**: a ray leaning off the floor by twice the band's
    /// escalation over the edge; one in the floor's plane past the corner;
    /// one along the corner's own edge, the tied vertex's. A lean in band is
    /// along it. Red if any of the three exits is dropped, or a lean in band
    /// is read as off.
    #[test]
    fn an_edge_off_the_face_or_its_corner_is_not_along_it() {
        let bend = [0.0, 0.0, 2.0];
        let lean = |s: f64| [1.0, 1.0, s * core::f64::consts::SQRT_2];
        for (what, dir) in [
            ("off the floor", lean(2.0 * band().escalate())),
            ("past the corner", [1.0, -1.0, 0.0]),
            ("opposite it", [-1.0, -1.0, 0.0]),
            ("along its rim", [1.0, 0.0, 0.0]),
        ] {
            let got = read::<f64>(1.0, dir, bend, 1.0);
            assert!(got.is_none(), "{what}: {got:?}");
        }
        let got = read::<f64>(1.0, lean(in_band()), bend, 1.0);
        assert!(matches!(got, Some(Ok(_))), "a lean in band: {got:?}");
    }

    /// **A bend not decided refuses**: the edge's sagitta off the floor
    /// within the band's zero, and in band. At both scalars. Red if a bend is
    /// kept on its sign alone.
    #[test]
    fn an_edge_that_hugs_the_face_refuses() {
        fn at<T: crate::props::AtRestPolicy>(what: &str) {
            let hug = |s: f64| read::<T>(1.0, INSIDE, [0.0, 0.0, 2.0 * s], 1.0);
            let zero = hug(0.3 * band().zero());
            assert!(
                matches!(zero, Some(Err(TieRefused::Narrow(TieGap::Zero)))),
                "{what}: {zero:?}"
            );
            let gap = hug(in_band());
            assert!(
                matches!(gap, Some(Err(TieRefused::InBand(_)))),
                "{what}: {gap:?}"
            );
        }
        at::<f64>("f64");
        at::<Interval>("interval");
    }

    /// **A bend within the face's plane is not a bend off it**: an edge
    /// curving at 2 per metre along the floor and flat off it refuses. Red if
    /// the whole curvature is read for the part off the face.
    #[test]
    fn an_edge_curving_only_within_the_faces_plane_refuses() {
        let got = read::<f64>(1.0, INSIDE, [2.0, -2.0, 0.0], 1.0);
        assert!(
            matches!(got, Some(Err(TieRefused::Narrow(TieGap::Zero)))),
            "{got:?}"
        );
    }

    /// **The arm is the shorter of the edge and the corner.** An edge a
    /// metre long whose sagitta over the metre is far past the band, against
    /// a corner one of whose sides is a thousandth long: over the corner it
    /// never leaves the band, so it refuses. Red if the arm is the edge's
    /// alone.
    #[test]
    fn a_bend_clear_only_past_the_corners_side_refuses() {
        let x = 1e-3;
        // Half the band's zero over `x`, 5e5 times the zero over a metre.
        let kappa = band().zero() / (x * x);
        let bend = [0.0, 0.0, kappa];
        assert!(matches!(read::<f64>(1.0, INSIDE, bend, 1.0), Some(Ok(_))));
        let got = read::<f64>(x, INSIDE, bend, 1.0);
        assert!(
            matches!(got, Some(Err(TieRefused::Narrow(TieGap::Zero)))),
            "{got:?}"
        );
    }

    /// **A corner's short side does not make a leaning edge a tangency.** A
    /// straight edge a metre long leaning off the floor past the band, whose
    /// lean over the corner's millimetre side is within the band's zero: it
    /// is off the floor. Red if the lean is levered at the corner's side,
    /// which refuses every edge beside a face a band high.
    #[test]
    fn an_edge_leaning_off_the_face_is_off_it_beside_a_short_side() {
        let lean = 2.0 * band().escalate();
        let x = 1e-3;
        assert!(lean * x < band().zero());
        let dir = [1.0, 1.0, lean * core::f64::consts::SQRT_2];
        let got = read::<f64>(x, dir, [0.0; 3], 1.0);
        assert!(got.is_none(), "{got:?}");
    }

    /// **An edge lying on a face is told from one that hugs it**: a box's
    /// edge lies on the plane of a face it bounds and not on the opposite
    /// face's.
    #[test]
    fn an_edge_lying_on_a_face_is_told() {
        let body = crate::test_support_fixtures::brick::<f64>(
            (0.0, 1.0),
            (0.0, 1.0),
            (0.0, 1.0),
            Tol::witness(),
        );
        let (edge, record) = body.edges().next().unwrap();
        let own = body.face_of_half_edge(record.he_plus).unwrap();
        let other = body.face_of_half_edge(record.he_minus).unwrap();
        for (face, _) in body.faces() {
            let on = super::lies(
                &body,
                &leaving(&body, record.he_plus).unwrap(),
                body.face(face).unwrap().surface().unwrap(),
                band(),
            );
            assert_eq!(on, face == own || face == other, "{edge:?} on {face:?}");
        }
    }

    /// A box has no edge along a face: nothing kept, nothing refused.
    #[test]
    fn a_box_keeps_no_edge_along_a_face() {
        let body: Body<f64> =
            crate::test_support_fixtures::brick((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), Tol::witness());
        let (mut facts, mut errors) = (Tier3Facts::default(), Vec::new());
        edge_in_corner_errors(&body, band(), &mut facts, &mut errors);
        assert!(errors.is_empty(), "{errors:?}");
        assert!(
            body.vertices()
                .all(|(v, _)| facts.edges_along(v).is_empty())
        );
    }
}
