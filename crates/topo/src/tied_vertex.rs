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

/// REVIEW-B probe: runtime mutant switch (never merged).
pub(crate) fn rb_mut(name: &str) -> bool {
    static M: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    M.get_or_init(|| std::env::var("RB_MUT").unwrap_or_default()) == name
}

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
    let ulp = if rb_mut("detect_ulp") { T::from_f64(1.0 + f64::EPSILON) } else { T::one() };
    let apart =
        crate::validate::decide(TIED_RAY, Margin::of(x.dir.cross(y.dir).norm() * arm * ulp), band);
    let first = !matches!(apart, Ok(Sign::Positive));
    let sense = matches!(
            crate::validate::decide(TIED_SENSE, Margin::of(x.dir.dot(y.dir) * arm), band),
            Ok(Sign::Positive)
        );
    if rb_mut("M2") { first || sense } else { first && sense }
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
    let arm = if rb_mut("order2_ulp") {
        geom_brep::ExtentBall::point(
            geom_core::Point3::origin()
                + Vec3::new(T::one(), T::zero(), T::zero()) * (arm.length() * T::from_f64(1.0 + f64::EPSILON)),
        )
        .lever_from(geom_core::Point3::origin())
    } else {
        arm
    };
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
}

/// REVIEW-B probes (never merged).
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod review_b_probes {
    use super::{Leaving, TieUnread, decide_tie, tied};
    use geom_core::{Band, Decide, Interval, Tol, Vec3};
    use slotmap::KeyData;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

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

    /// P1: the arm is the shorter extent; P2: the boundary at the band.
    #[test]
    fn p1_p2_detection_arm_and_boundary() {
        fn at<T: Decide>(what: &str) {
            let e = band().escalate();
            let ray = side::<T>(1, [1.0, 0.0, 0.0], [0.0; 3], 1.0);
            let theta = 2.0 * e;
            let long = side::<T>(2, [theta.cos(), theta.sin(), 0.0], [0.0; 3], 1.0);
            let short = side::<T>(3, [theta.cos(), theta.sin(), 0.0], [0.0; 3], 1e-3);
            assert!(!tied(&ray, &long, band()), "{what}: decided on the long arm");
            assert!(tied(&ray, &short, band()), "{what}: on a short arm, a tie");
            for (k, want) in [(1.0 + 1e-6, false), (1.0 - 1e-6, true)] {
                let th = (e * k).asin();
                let o = side::<T>(4, [th.cos(), th.sin(), 0.0], [0.0; 3], 1.0);
                println!("{what}: sine at escalate*{k}: tied = {}", tied(&ray, &o, band()));
                assert_eq!(tied(&ray, &o, band()), want, "{what}: k {k}");
            }
            // An opposite ray on a short arm: the sense cannot be decided?
            let tiny = side::<T>(5, [-1.0, 0.0, 0.0], [0.0; 3], 0.5 * band().zero());
            println!("{what}: opposed ray on a sub-zero arm tied = {}", tied(&ray, &tiny, band()));
            let tiny_same = side::<T>(6, [1.0, 0.0, 0.0], [0.0; 3], 0.5 * band().zero());
            println!("{what}: same ray on a sub-zero arm tied = {}", tied(&ray, &tiny_same, band()));
        }
        at::<f64>("f64");
        at::<Interval>("interval");
    }

    /// P3: on two faces' sides an unbounded curvature reads Alike (passed
    /// silently); on a horn it refuses Unbounded.
    #[test]
    fn p3_two_faces_unbounded_reads_alike() {
        let n = Vec3::new(0.0, 0.0, 1.0);
        let a = side::<f64>(1, [1.0, 0.0, 0.0], [0.0; 3], 1.0);
        let b = side::<f64>(2, [1.0, 0.0, 0.0], [0.0, f64::INFINITY, 0.0], 1.0);
        let c = side::<f64>(3, [1.0, 0.0, 0.0], [0.0, f64::NAN, 0.0], 1.0);
        let face = KeyData::from_ffi(9 | 1 << 32).into();
        for (what, y) in [("inf", &b), ("nan", &c)] {
            let two = decide_tie(&a, y, None, band()).map(|_| ());
            let horn = decide_tie(&a, y, Some((face, n)), band()).map(|_| ());
            println!("{what}: two faces {two:?}, horn {horn:?}");
            assert_eq!(two, Err(TieUnread::Alike), "{what}");
            assert_eq!(horn, Err(TieUnread::Unbounded), "{what}");
        }
        // And at Interval, an exactly zero parting in the two-faces path.
        let ai = side::<Interval>(1, [1.0, 0.0, 0.0], [0.0; 3], 1.0);
        let bi = side::<Interval>(2, [1.0, 0.0, 0.0], [0.0; 3], 2.0);
        println!("interval zero parting: {:?}", decide_tie(&ai, &bi, None, band()).map(|_| ()));
    }

    /// P4: Alike acts on its Zero but is levered at the extent from below.
    #[test]
    fn p4_alike_levered_from_below() {
        let frame = geom::Frame::new(
            geom_core::Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        for span in [0.5, 1.0, 1.25, 1.5, 1.75, 1.95] {
            let c = geom::Curve3::Circle(geom::Circle::new(frame, 1.0));
            let t1 = span * std::f64::consts::PI;
            let inf = geom_brep::edge_extent_inf(&c, 0.0, t1).length();
            let sup = geom_brep::edge_extent_sup(&c, 0.0, t1).length();
            // true reach from the start point
            let p0 = c.eval(0.0);
            let reach = (0..=10000)
                .map(|k| c.eval(t1 * f64::from(k) / 1e4).distance(p0))
                .fold(0.0, f64::max);
            println!("span {span}π: inf {inf:.4} reach-from-vertex {reach:.4} sup {sup:.4} (reach/inf)^2 {:.3}", (reach / inf).powi(2));
        }
        // A tie whose sagitta at the inf arm reads Zero and at the reach
        // reads in band.
        let z = band().zero();
        let inf: f64 = 1.707;
        let kappa = 2.0 * 0.9 * z / (inf * inf);
        let a = side::<f64>(1, [1.0, 0.0, 0.0], [0.0; 3], inf);
        let b = side::<f64>(2, [1.0, 0.0, 0.0], [0.0, kappa, 0.0], 5.0);
        let a2 = side::<f64>(3, [1.0, 0.0, 0.0], [0.0; 3], 2.0);
        println!(
            "at inf: {:?}; at reach 2.0: {:?}",
            decide_tie(&a, &b, None, band()).map(|_| ()),
            decide_tie(&a2, &b, None, band()).map(|_| ())
        );
    }
}
