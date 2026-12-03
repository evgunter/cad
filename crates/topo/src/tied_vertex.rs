//! **Tier 3's tied vertex** (`docs/DESIGN.md` `[topology.tiers]`): two
//! sides that leave a vertex along one ray, one face's two edges (a horn)
//! or two faces' corners, are legal only where their jets decide them
//! apart one order down, and each such pair is kept as a fact of the
//! vertex ([`crate::TiedVertex`]), the vertex analogue of an edge's
//! [`crate::EdgeClass::End`].
//!
//! **What is read.** Every pair of half-edges leaving a vertex on two
//! different edges (or on one closed edge's two ends) is a tie where the
//! sine between their tangents, levered at the shorter one's extent
//! from below, is not decided past the band and their senses agree. A
//! tie is decided by [`geom_brep::tied_germ_turn`], the reading check
//! 4's end and the booleans' tied germs share: the difference of the
//! two curvature vectors along the direction square to the ray, as the
//! sagitta it makes at that arm, decided against the band. Where the
//! two are one face's corner it is read about that face's outward
//! normal, so its sign says which side of the ray the face lies (the
//! horn between them or the whole turn but it); elsewhere about the
//! direction their curvatures part along, where only its magnitude is
//! asked.
//!
//! **What is not read.** Two sides whose parting reads zero in the band
//! over the shorter one, so that they coincide to the tolerance there to
//! second order: two coincident edges are the census's overlap (tier
//! 3′), and two that part only at third order are read by nothing here. A side on an uncertified carrier (check 2's);
//! a face whose outward normal the corner door does not give at the
//! vertex, whose corner is then read as two faces' sides are, with no
//! horn kept; and a ray one side leaves along inside another face's
//! corner rather than along its edge: a face tangent at the vertex to
//! another's edge is not a pair of sides, and no row reaches it.

use geom_core::{Band, Decide, Indeterminate, Lever, Margin, Sign, Vec3};
use slotmap::SecondaryMap;

use crate::body::Body;
use crate::entity::{EdgeKey, FaceKey, HalfEdgeKey, VertexKey};
use crate::rest_facts::{TiedVertex, Tier3Facts};

/// The first order's ray decision: the sine between two sides' tangents
/// at the shorter extent.
const TIED_RAY: &str = "tied_vertex_ray";
/// The first order's sense decision: whether two sides that share a
/// line leave along it the same way.
const TIED_SENSE: &str = "tied_vertex_sense";

/// **One side leaving a vertex, to second order**: its half-edge and
/// edge, its unit tangent out of the vertex, its curvature vector there
/// ([`geom_brep::curvature_vector`]) and its edge's extent from below
/// ([`geom_brep::edge_extent_inf`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Leaving<T: geom_core::Real> {
    pub(crate) he: HalfEdgeKey,
    pub(crate) edge: EdgeKey,
    dir: Vec3<T>,
    bend: Vec3<T>,
    extent: Lever<T>,
}

/// `he`'s side out of its start; `None` where a key does not resolve or
/// the edge's carrier is not certified.
pub(crate) fn leaving<T: Decide>(body: &Body<T>, he: HalfEdgeKey) -> Option<Leaving<T>> {
    let h = body.half_edges.get(he)?;
    let record = body.edges.get(h.edge)?;
    let curve = body
        .get_curve_geom(record.curve)
        .and_then(crate::null::CurveGeom::certified)?;
    let plus = record.he_plus == he;
    let (deriv, _) = curve.walk_tangents(plus);
    let (t0, t1) = curve.params();
    Some(Leaving {
        he,
        edge: h.edge,
        dir: deriv.normalize(),
        bend: geom_brep::curvature_vector(deriv, curve.walk_departure_deriv2(plus)),
        extent: geom_brep::edge_extent_inf(curve.carrier(), t0, t1),
    })
}

/// Whether `x` and `y` leave their vertex along one ray: their sine,
/// levered at the shorter extent, not decided past the band, and their
/// senses decided alike.
pub(crate) fn tied<T: Decide>(x: &Leaving<T>, y: &Leaving<T>, band: Band) -> bool {
    let arm = x.extent.min(y.extent).length();
    let apart =
        crate::validate::decide(TIED_RAY, Margin::of(x.dir.cross(y.dir).norm() * arm), band);
    !matches!(apart, Ok(Sign::Positive))
        && matches!(
            crate::validate::decide(TIED_SENSE, Margin::of(x.dir.dot(y.dir) * arm), band),
            Ok(Sign::Positive)
        )
}

/// Why a tie was not decided apart one order down ([`turn_about`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum TieUnread {
    /// The two curve alike: the sagitta their curvatures' difference
    /// square to the ray makes over the arm reads zero in the band, so
    /// over the shorter side they lie within the tolerance of each
    /// other to second order (two lines along one ray coincide). Not
    /// refused at tier 3 ([`tied_vertex_errors`]).
    Alike,
    /// A curvature did not read (unbounded, or zero where its direction
    /// is asked).
    Unbounded,
    /// The parting, or the arm it is read at, landed in the band.
    InBand(Indeterminate),
}

/// Why tier 3 refused a tie ([`crate::ValidationError::TiedVertexUnread`]).
///
/// **NOT carried to the façade's curated list, and that is a decision
/// rather than an omission** (`scripts/payload-rung-sweep.py` names this
/// rung; the disposition table cites this paragraph), as `WedgeCheck` is
/// not: `pncad` re-exports `topo` whole, so a Rust caller can match it,
/// and the prelude row and the Python word are the façade crate's to
/// write (`work/bind/tie-refused-is-a-rung-under-tied-vertex-unread.md`).
///
/// **The falsifier is a Python caller who must tell an in-band tie from
/// a curvature that did not read**: the first's recourse is the
/// relative curvature's lever, the second's a defect report, and today
/// that caller reads which one out of the sentence. When the façade
/// carries it, delete this paragraph and the disposition row with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TieRefused {
    /// The parting, or the arm it is read at, landed in the band: whether
    /// the two part is not jet-determinate at this tolerance.
    InBand(Indeterminate),
    /// A curvature at the vertex did not read.
    Unbounded,
}

/// **`y` against `x` one order down, about `normal`**: Positive where
/// `y` curves counterclockwise of `x` about `normal`, Negative where
/// clockwise ([`geom_brep::tied_germ_turn`], at the shorter extent).
///
/// # Errors
///
/// [`TieUnread`]: the reading's exact zero, an unbounded bend, or its
/// escalation.
pub(crate) fn turn_about<T: Decide>(
    normal: Vec3<T>,
    x: &Leaving<T>,
    y: &Leaving<T>,
    band: Band,
) -> Result<Sign, TieUnread> {
    let across = normal.cross(x.dir);
    let arm = x.extent.min(y.extent);
    match geom_brep::tied_germ_turn(
        normal,
        x.dir,
        [x.bend.dot(across), y.bend.dot(across)],
        arm,
        band,
    ) {
        Ok(Sign::Zero) => Err(TieUnread::Alike),
        Ok(sign) => Ok(sign),
        Err(geom_brep::TiedGermsError::Singular) => Err(TieUnread::Unbounded),
        Err(geom_brep::TiedGermsError::Lever(escalation)) => {
            Err(TieUnread::InBand(escalation.diag()))
        }
    }
}

/// **A tie decided**: about `normal` where one face's corner holds it
/// (`horn`, the face and its normal there), else about the direction
/// the two curvatures part along.
fn decide_tie<T: Decide>(
    x: &Leaving<T>,
    y: &Leaving<T>,
    horn: Option<(FaceKey, Vec3<T>)>,
    band: Band,
) -> Result<TiedVertex<T>, TieUnread> {
    let (normal, face) = match horn {
        Some((face, normal)) => (normal, Some(face)),
        None => {
            let parting = y.bend - x.bend;
            let square = parting - x.dir * parting.dot(x.dir);
            (x.dir.cross(square.normalize()), None)
        }
    };
    // About the direction the curvatures part along, a bend that does
    // not read is their parting read exactly zero (the direction of a
    // zero vector): the two curve alike.
    let sign = turn_about(normal, x, y, band).map_err(|why| match (why, face) {
        (TieUnread::Unbounded, None) => TieUnread::Alike,
        _ => why,
    })?;
    let towards = match sign {
        Sign::Negative => -normal.cross(x.dir),
        _ => normal.cross(x.dir),
    };
    let across = towards.normalize();
    Ok(TiedVertex {
        sides: [x.he, y.he],
        ray: x.dir,
        across,
        kappa_rel: (y.bend - x.bend).dot(across),
        arm: x.extent.min(y.extent),
        horn: face.map(|f| {
            (
                f,
                match sign {
                    Sign::Negative => geom_brep::WedgeEnd::Slit,
                    _ => geom_brep::WedgeEnd::Cusp,
                },
            )
        }),
    })
}

/// **Every tie at every vertex, decided**: each decided one kept in
/// `facts`, each undecided one refused as
/// [`crate::ValidationError::TiedVertexUnread`], in vertex-arena order.
/// Two that curve alike ([`TieUnread::Alike`]) are neither: they
/// coincide to the tolerance, the census's overlap, confirmed against the
/// body's records at tier 3′, and no fact is kept for them.
pub(crate) fn tied_vertex_errors<T: Decide>(
    body: &Body<T>,
    band: Band,
    facts: &mut Tier3Facts<T>,
    errors: &mut Vec<crate::ValidationError>,
) {
    let mut sides: SecondaryMap<VertexKey, Vec<Leaving<T>>> = SecondaryMap::new();
    // A face's corner at a vertex: its leaving side and the side its
    // loop arrives along.
    let mut corners: SecondaryMap<VertexKey, Vec<(FaceKey, HalfEdgeKey, HalfEdgeKey)>> =
        SecondaryMap::new();
    for (he, h) in body.half_edges.iter() {
        let Some(side) = leaving(body, he) else {
            continue;
        };
        if !sides.contains_key(h.start) {
            sides.insert(h.start, Vec::new());
            corners.insert(h.start, Vec::new());
        }
        sides[h.start].push(side);
        if let (Some(face), Some(arriving)) = (
            body.face_of_half_edge(he),
            crate::validate::mate(body, h.prev),
        ) {
            corners[h.start].push((face, he, arriving));
        }
    }
    for (vertex, at) in sides.iter() {
        for (i, x) in at.iter().enumerate() {
            for y in &at[i + 1..] {
                if !tied(x, y, band) {
                    continue;
                }
                // One face's corner, read with its leaving side first.
                let corner = corners[vertex].iter().find_map(|&(face, out, back)| {
                    if (out, back) == (x.he, y.he) {
                        Some((face, *x, *y))
                    } else if (out, back) == (y.he, x.he) {
                        Some((face, *y, *x))
                    } else {
                        None
                    }
                });
                let normal = |face| {
                    crate::validate::corner_normal(body, face, vertex, band)
                        .ok()
                        .flatten()
                };
                let decided = match corner {
                    Some((face, out, back)) => match normal(face) {
                        Some(n) => decide_tie(&out, &back, Some((face, n)), band),
                        None => decide_tie(&out, &back, None, band),
                    },
                    None => decide_tie(x, y, None, band),
                };
                let refused = |cause| crate::ValidationError::TiedVertexUnread {
                    vertex,
                    edges: [x.edge, y.edge],
                    cause,
                };
                match decided {
                    Ok(tie) => facts.keep_tie(vertex, tie),
                    Err(TieUnread::Alike) => {}
                    Err(TieUnread::InBand(diag)) => errors.push(refused(TieRefused::InBand(diag))),
                    Err(TieUnread::Unbounded) => errors.push(refused(TieRefused::Unbounded)),
                }
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod rows {
    use super::{Leaving, TieUnread, tied, turn_about};
    use geom_core::{Band, Decide, Interval, Sign, Tol, Vec3};
    use slotmap::KeyData;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// A side leaving the origin along the unit `dir`, bending by `bend`,
    /// its edge `extent` long.
    fn side<T: Decide>(k: u64, dir: [f64; 3], bend: [f64; 3], extent: f64) -> Leaving<T> {
        let v = |a: [f64; 3]| Vec3::new(a[0], a[1], a[2]).map(T::from_f64);
        Leaving {
            he: KeyData::from_ffi(k | 1 << 32).into(),
            edge: KeyData::from_ffi(k | 1 << 32).into(),
            dir: v(dir).normalize(),
            bend: v(bend),
            extent: geom_brep::ExtentBall::point(
                geom_core::Point3::origin() + v([extent, 0.0, 0.0]),
            )
            .lever_from(geom_core::Point3::origin()),
        }
    }

    /// The band's midpoint, between its zero and its escalation: a
    /// margin there is in band.
    fn in_band() -> f64 {
        0.5 * (band().zero() + band().escalate())
    }

    /// **A small decided angle is no tie; one inside the band is.** Two
    /// lines a metre long leaving one point: at an angle whose sine over
    /// the metre is twice the band's escalation they are two rays; at
    /// one whose sine is in band, and at one whose sine reads zero, they
    /// leave along one. Read at both scalars. Red if the first order's
    /// strictness is dropped (an in-band sine read as apart).
    #[test]
    fn a_small_decided_angle_is_no_tie_and_one_in_band_is() {
        fn at<T: Decide>(what: &str) {
            let ray = side::<T>(1, [1.0, 0.0, 0.0], [0.0; 3], 1.0);
            let escalate = band().escalate();
            for (theta, want) in [(2.0 * escalate, false), (in_band(), true), (0.0, true)] {
                let other = side::<T>(2, [theta.cos(), theta.sin(), 0.0], [0.0; 3], 1.0);
                assert_eq!(tied(&ray, &other, band()), want, "{what}: θ = {theta:e}");
            }
        }
        at::<f64>("f64");
        at::<Interval>("interval");
    }

    /// **Two sides along one line the opposite ways are no tie**: a
    /// line running on through the vertex, or a line running tangent
    /// into an arc. Red if the sense is not asked.
    #[test]
    fn opposite_rays_are_no_tie() {
        let out = side::<f64>(1, [1.0, 0.0, 0.0], [0.0; 3], 1.0);
        let back = side::<f64>(2, [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1.0);
        assert!(!tied(&out, &back, band()));
    }

    /// **Which side a tie turns to, one order down.** About `+z`, a line
    /// along `x` and an arc of curvature 1 bending toward `+y`: the arc
    /// stands counterclockwise of the line (Positive), and the line
    /// clockwise of the arc (Negative), at both scalars. Red if the
    /// reading's normal or its order is reversed.
    #[test]
    fn a_tie_turns_to_the_side_its_curvatures_part() {
        fn at<T: Decide>(what: &str) {
            let n = Vec3::new(0.0, 0.0, 1.0).map(T::from_f64);
            let line = side::<T>(1, [1.0, 0.0, 0.0], [0.0; 3], 1.0);
            let arc = side::<T>(2, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1.0);
            assert_eq!(
                turn_about(n, &line, &arc, band()),
                Ok(Sign::Positive),
                "{what}"
            );
            assert_eq!(
                turn_about(n, &arc, &line, band()),
                Ok(Sign::Negative),
                "{what}"
            );
        }
        at::<f64>("f64");
        at::<Interval>("interval");
    }

    /// **Curvatures alike within the band refuse in band, at the shorter
    /// arm.** A line a metre long and an arc a kilometre long, tangent,
    /// their curvatures apart by twice the band's midpoint: the sagitta
    /// that makes over the metre is in band, so the tie is refused in
    /// band; over the kilometre it would read a million times that, past
    /// it. Red if the arm is the longer side's, or an in-band parting is
    /// read as a side.
    #[test]
    fn curvatures_alike_within_the_band_refuse_in_band() {
        fn at<T: Decide>(what: &str) {
            let n = Vec3::new(0.0, 0.0, 1.0).map(T::from_f64);
            let line = side::<T>(1, [1.0, 0.0, 0.0], [0.0; 3], 1.0);
            let arc = side::<T>(2, [1.0, 0.0, 0.0], [0.0, 2.0 * in_band(), 0.0], 1e3);
            let got = turn_about(n, &line, &arc, band());
            assert!(matches!(got, Err(TieUnread::InBand(_))), "{what}: {got:?}");
        }
        at::<f64>("f64");
        at::<Interval>("interval");
    }

    /// **Two lines along one ray curve alike**, and so does a line with
    /// an arc whose sagitta over the shorter side reads zero in the band:
    /// both coincide to the tolerance over that side, [`TieUnread::Alike`].
    /// Red if a zero parting is read as a side.
    #[test]
    fn two_lines_along_one_ray_curve_alike() {
        let n = Vec3::new(0.0, 0.0, 1.0);
        let a = side::<f64>(1, [1.0, 0.0, 0.0], [0.0; 3], 1.0);
        let b = side::<f64>(2, [1.0, 0.0, 0.0], [0.0; 3], 2.0);
        assert_eq!(turn_about(n, &a, &b, band()), Err(TieUnread::Alike));
        let c = side::<f64>(3, [1.0, 0.0, 0.0], [0.0, 0.5 * band().zero(), 0.0], 2.0);
        assert_eq!(turn_about(n, &a, &c, band()), Err(TieUnread::Alike));
    }

    /// REVIEW PROBES (embedcorner/review-tied-vertex-a; never merged).
    /// Results in review/tied-vertex.md.
    #[test]
    fn review_probes() {
        use super::decide_tie;
        use geom_core::Real;
        let b = band();
        eprintln!("band zero {:e} escalate {:e}", b.zero(), b.escalate());
        // P1: Interval, no horn, the parting straddles zero far past the band.
        let line = side::<Interval>(1, [1.0, 0.0, 0.0], [0.0; 3], 1.0);
        let mut wide = side::<Interval>(2, [1.0, 0.0, 0.0], [0.0; 3], 1.0);
        wide.bend = Vec3::new(Interval::from_f64(0.0), Interval::from_bounds(-1e-2, 1e-2), Interval::from_f64(0.0));
        eprintln!("P1 interval straddle no-horn: {:?}", decide_tie(&line, &wide, None, b).map(|t| t.kappa_rel));
        let n = Vec3::new(0.0, 0.0, 1.0).map(Interval::from_f64);
        eprintln!("P1h same about a face normal: {:?}", turn_about(n, &line, &wide, b));
        // P1b: interval parting decided nonzero along y but straddling along z.
        let mut tilt = side::<Interval>(3, [1.0, 0.0, 0.0], [0.0; 3], 1.0);
        tilt.bend = Vec3::new(Interval::from_f64(0.0), Interval::from_bounds(1e-1, 1e-1), Interval::from_bounds(-1e-1, 1e-1));
        eprintln!("P1b interval decided-y, straddling-z no-horn: {:?}", decide_tie(&line, &tilt, None, b).map(|t| t.kappa_rel));
        // P2: f64, a bend that does not read, without and with a horn.
        let l = side::<f64>(1, [1.0, 0.0, 0.0], [0.0; 3], 1.0);
        for bad in [f64::INFINITY, f64::NAN] {
            let y = side::<f64>(2, [1.0, 0.0, 0.0], [0.0, bad, 0.0], 1.0);
            eprintln!("P2 no-horn bend {bad}: {:?}", decide_tie(&l, &y, None, b).map(|t| t.kappa_rel));
            eprintln!("P2h horn bend {bad}: {:?}", decide_tie(&l, &y, Some((slotmap::KeyData::from_ffi(1 | 1 << 32).into(), Vec3::new(0.0,0.0,1.0))), b).map(|t| t.kappa_rel));
        }
        // P3: equal curvature vectors (circle r=0.5 vs ellipse a=2,b=1 at its major vertex).
        let c = side::<f64>(1, [1.0, 0.0, 0.0], [0.0, 2.0, 0.0], 0.5);
        let e = side::<f64>(2, [1.0, 0.0, 0.0], [0.0, 2.0, 0.0], 1.0);
        eprintln!("P3 osculating circle/ellipse: {:?}", decide_tie(&c, &e, None, b).map(|t| t.kappa_rel));
        // P4: a sub-band arm along one ray exactly.
        for ext in [1e-6, 1e-8, 5e-9, 1e-9, 1e-10] {
            let s1 = side::<f64>(1, [1.0, 0.0, 0.0], [0.0; 3], ext);
            let s2 = side::<f64>(2, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1.0);
            eprintln!("P4 extent {ext:e}: tied {}", tied(&s1, &s2, b));
        }
        // P5: an angle just past / just inside the band, long and short arm.
        for (ext, k) in [(1.0, 1.01), (1.0, 0.99), (1e-3, 1.01), (1e-3, 0.99)] {
            let th = k * b.escalate() / ext;
            let s1 = side::<f64>(1, [1.0, 0.0, 0.0], [0.0; 3], ext);
            let s2 = side::<f64>(2, [th.cos(), th.sin(), 0.0], [0.0; 3], 10.0);
            eprintln!("P5 extent {ext:e} theta {th:e}: tied {}", tied(&s1, &s2, b));
        }
    }
}
