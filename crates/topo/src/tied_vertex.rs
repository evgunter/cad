//! **Tier 3's tied vertex** (`docs/DESIGN.md` `[topology.tiers]`): two
//! sides that leave a vertex along one ray, one face's two edges (a horn)
//! or two faces' corners, are legal only where their jets decide them
//! apart one order down, and each such pair is kept as a fact of the
//! vertex ([`crate::TiedVertex`]), the vertex analogue of an edge's
//! [`crate::EdgeClass::End`].
//!
//! **What is read.** Every pair of half-edges leaving a vertex on two
//! different edges (or on one closed edge's two ends) is a tie unless
//! the sine between their tangents, levered at the shorter one's extent
//! from below, is decided past the band, or their senses are decided
//! opposed ([`tied`]): an undecided pair is a tie. A tie is decided by
//! the size of the two curvature vectors' difference square to the ray,
//! as the sagitta it makes at the shorter side's extent, read at that
//! extent from below and from above and acted on only where the two
//! agree ([`read_tie`]). Where the two are one face's corner, the side
//! it turns to is then read about that face's outward normal by
//! [`geom_brep::tied_germ_turn`], the reading check 4's end and the
//! booleans' tied germs share, so the fact says which side of the ray
//! the face lies (the horn between them, or the whole turn but it).
//!
//! **What refuses** ([`TieRefused`]): a parting the band leaves
//! undecided at either bound, a corner normal whose reading escalated,
//! a curvature that does not read, and a parting that reads Zero at
//! both bounds, which no order read here decides. Two exceptions
//! ([`settle`]), each a coincidence the census reads at tier 3′, a
//! shared bound included, against the body's records and then by its
//! two material wedges, and keeps no fact: two straight edges along one
//! ray (`census::ee_collinear_lane`, `census::ee_overlap_sides`), and two
//! edges whose carriers its curved pass reads as one curve overlapping
//! on both interiors (`census::curved_overlap`, whose wedges
//! `census::curved_overlap_sides` reads). A gate that stops at tier 3
//! ships either unread. Two that curve alike on two curves refuse.
//!
//! **What is not read.** A side on an uncertified carrier (check 2's);
//! and a ray one side leaves along inside another face's corner rather
//! than along its edge: a face tangent at the vertex to another's edge is
//! not a pair of sides, and no row reaches it.

use geom_core::{Band, Decide, Indeterminate, Lever, Margin, Sign, Vec3};
use slotmap::SecondaryMap;

use crate::body::Body;
use crate::entity::{EdgeKey, FaceKey, HalfEdgeKey, VertexKey};
use crate::rest_facts::{TiedVertex, Tier3Facts};

/// **One side leaving a vertex, to second order**: its half-edge and
/// edge, its unit tangent out of the vertex, its curvature vector there
/// ([`geom_brep::curvature_vector`]), its edge's extent from below
/// ([`geom_brep::edge_extent_inf`]) and from above
/// ([`geom_brep::edge_extent_sup`]), and whether its carrier is a line.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Leaving<T: geom_core::Real> {
    pub(crate) he: HalfEdgeKey,
    pub(crate) edge: EdgeKey,
    dir: Vec3<T>,
    bend: Vec3<T>,
    extent: Lever<T>,
    reach: Lever<T>,
    straight: bool,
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
        reach: geom_brep::edge_extent_sup(curve.carrier(), t0, t1),
        straight: matches!(curve.carrier(), geom::Curve3::Line(_)),
    })
}

/// Whether `x` and `y` leave their vertex along one ray: `false` only
/// where their sine, levered at the shorter extent from below, is
/// decided past the band, or their senses are decided opposed. Every
/// other pair, an undecided one included, is a tie, and is decided or
/// refused one order down.
pub(crate) fn tied<T: Decide>(x: &Leaving<T>, y: &Leaving<T>, band: Band) -> bool {
    let arm = x.extent.min(y.extent).length();
    let apart = crate::validate::decide(
        "tied_vertex_ray",
        Margin::of(x.dir.cross(y.dir).norm() * arm),
        band,
    );
    let opposed = crate::validate::decide(
        "tied_vertex_sense",
        Margin::of(x.dir.dot(y.dir) * arm),
        band,
    );
    !matches!(apart, Ok(Sign::Positive)) && !matches!(opposed, Ok(Sign::Negative))
}

/// Why a tie was not decided apart one order down, and why tier 3
/// refused it ([`crate::ValidationError::TiedVertexUnread`]).
///
/// **NOT carried to the façade's curated list, and that is a decision
/// rather than an omission** (`scripts/payload-rung-sweep.py` names this
/// rung; the disposition table cites this paragraph), as `WedgeCheck` is
/// not: `pncad` re-exports `topo` whole, so a Rust caller can match it,
/// and the prelude row and the Python word are the façade crate's to
/// write (`work/bind/tie-refused-is-a-rung-under-tied-vertex-unread.md`).
///
/// **The falsifier is a Python caller who must tell an in-band tie from
/// a curvature that did not read or a higher-order tie**: the first's
/// recourse is the relative curvature's lever, the second's a defect
/// report, the third's to part the edges at second order, and today
/// that caller reads which one out of the sentence. When the façade
/// carries it, delete this paragraph and the disposition row with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TieRefused {
    /// The parting, a reading it needs (the face's normal at the vertex),
    /// or the arm it is read at, landed in the band, or the two bounds of
    /// the arm read it differently: whether the two part is not
    /// jet-determinate at this tolerance.
    InBand(Indeterminate),
    /// A curvature at the vertex did not read, or the face's two sides
    /// part out of its tangent plane there.
    Unread,
    /// The parting reads Zero at both bounds of the arm: the two curve
    /// alike to second order there, and part, if at all, past it.
    HigherOrder,
}

/// The parting square to `x`'s ray: `y`'s curvature vector less `x`'s,
/// less its part along the ray.
fn parting<T: Decide>(x: &Leaving<T>, y: &Leaving<T>) -> Vec3<T> {
    let parting = y.bend - x.bend;
    parting - x.dir * parting.dot(x.dir)
}

/// **A tie decided**: the size of its parting first, then, where one
/// face's corner holds it (`horn`, the face and its outward normal
/// there), the side it turns to about that normal; `x` is the corner's
/// leaving side.
///
/// # Errors
///
/// [`TieRefused`]: a parting that does not read, reads in band or
/// differently at the arm's two bounds, or reads Zero at both; a horn
/// whose turn about the face's normal is not decided.
pub(crate) fn read_tie<T: Decide>(
    x: &Leaving<T>,
    y: &Leaving<T>,
    horn: Option<(FaceKey, Vec3<T>)>,
    band: Band,
) -> Result<TiedVertex<T>, TieRefused> {
    let square = parting(x, y);
    if ![square.x, square.y, square.z]
        .into_iter()
        .all(geom_core::Real::is_bounded)
    {
        return Err(TieRefused::Unread);
    }
    let (direction, size) = square.direction_and_length();
    let (arm, reach) = (x.extent.min(y.extent), x.reach.min(y.reach));
    match crate::validate::decide_agreed(
        ("tied_vertex_parting", "tied_vertex_parting_straddle"),
        Margin::sagitta(size, arm),
        Margin::sagitta(size, reach),
        band,
    ) {
        Ok(Sign::Positive) => {}
        Ok(Sign::Zero) => return Err(TieRefused::HigherOrder),
        // A size is no less than zero, so a definite Negative is a
        // poisoned reading, which reads nothing.
        Ok(Sign::Negative) => return Err(TieRefused::Unread),
        Err(diag) => return Err(TieRefused::InBand(diag)),
    }
    let Some((face, normal)) = horn else {
        return Ok(TiedVertex {
            sides: [x.he, y.he],
            edges: [x.edge, y.edge],
            ray: x.dir,
            kappa_rel: size,
            parting: square,
            parting_dir: direction,
            arm,
            horn: None,
        });
    };
    let left = normal.cross(x.dir);
    let sign = turn_about(normal, x.dir, square.dot(left), arm, band)?;
    let (across, end) = match sign {
        Sign::Negative => (-left.normalize(), geom_brep::WedgeEnd::Slit),
        _ => (left.normalize(), geom_brep::WedgeEnd::Cusp),
    };
    Ok(TiedVertex {
        sides: [x.he, y.he],
        edges: [x.edge, y.edge],
        ray: x.dir,
        kappa_rel: square.dot(across),
        parting: square,
        parting_dir: direction,
        arm,
        horn: Some(crate::rest_facts::Horn { face, end, across }),
    })
}

/// **A parting's turn about `normal`**: Positive where a side leaving
/// along `ray` that parts from another by `bend` toward `normal × ray`
/// stands counterclockwise of it, read at `arm`
/// ([`geom_brep::tied_germ_turn`]). The one reading of a tie's side,
/// for tier 3's horn and for a reader of a kept tie.
///
/// # Errors
///
/// The reading's escalation; [`TieRefused::Unread`] where it reads Zero
/// (the parting stands square to that plane) or does not read.
fn turn_about<T: Decide>(
    normal: Vec3<T>,
    ray: Vec3<T>,
    bend: T,
    arm: Lever<T>,
    band: Band,
) -> Result<Sign, TieRefused> {
    match geom_brep::tied_germ_turn(normal, ray, [T::zero(), bend], arm, band) {
        Ok(Sign::Zero) | Err(geom_brep::TiedGermsError::Singular) => Err(TieRefused::Unread),
        Ok(sign) => Ok(sign),
        Err(geom_brep::TiedGermsError::Lever(escalation)) => {
            Err(TieRefused::InBand(escalation.diag()))
        }
    }
}

/// **A tie read at a face's corner**, `x` its leaving side: about the
/// outward normal the corner door reads there, or, where it gives none,
/// as two faces' sides are.
///
/// # Errors
///
/// As [`read_tie`], and [`TieRefused::InBand`] where the normal's
/// reading escalated.
pub(crate) fn read_at_corner<T: Decide>(
    normal: Result<Option<Vec3<T>>, Indeterminate>,
    face: FaceKey,
    x: &Leaving<T>,
    y: &Leaving<T>,
    band: Band,
) -> Result<TiedVertex<T>, TieRefused> {
    match normal {
        Ok(Some(n)) => read_tie(x, y, Some((face, n)), band),
        Ok(None) => read_tie(x, y, None, band),
        Err(diag) => Err(TieRefused::InBand(diag)),
    }
}

/// **`tie`'s turn about `normal`**: Positive where its second side
/// stands counterclockwise of its first about `normal`, read one order
/// down from the kept parting, the whole of it ([`turn_about`] at the
/// tie's arm). For a reader of a kept tie in its own plane (check 9's
/// corner arm).
///
/// # Errors
///
/// As [`turn_about`].
pub(crate) fn turn_of<T: Decide>(
    tie: &TiedVertex<T>,
    normal: Vec3<T>,
    band: Band,
) -> Result<Sign, TieRefused> {
    turn_about(
        normal,
        tie.ray,
        tie.parting.dot(normal.cross(tie.ray)),
        tie.arm,
        band,
    )
}

/// What tier 3 does with a tie it read ([`settle`]).
#[derive(Clone, Copy, Debug)]
pub(crate) enum Settled<T: geom_core::Real> {
    /// Decided: kept as a fact of the vertex.
    Kept(TiedVertex<T>),
    /// Two straight sides whose parting reads Zero, which no order down
    /// tells apart: two lines that coincide along the shorter (the
    /// census's collinear overlap), or, on an arm shorter than the band,
    /// two whose sense it does not decide.
    StraightPair,
    /// Two sides whose parting reads Zero and whose edges the census's
    /// curved pass reads overlapping along one curve
    /// (`census::curved_overlap`), which it owes the pair's edge-edge
    /// record at tier 3′ and whose wedges it reads there.
    OneCurve,
    /// Refused, typed.
    Refused(TieRefused),
}

/// **What tier 3 does with a tie `x`, `y` read as `decided`**: keeps a
/// decided one; refuses every other, but two straight sides whose
/// parting reads Zero. Those coincide along the shorter, and the census
/// reads two line edges that overlap, a shared bound included, against
/// the body's records at tier 3′ (`census::ee_collinear_lane`; its row
/// `census::records_by_carrier::an_overlap_with_one_shared_bound_is_owed_its_edge_edge_record`);
/// or their shorter is below the band, so their sense is not decided
/// either way (two opposed lines there pass too): two straight sides
/// leave nothing for a tie to read beyond their direction.
/// Any other pair whose parting reads Zero passes only where
/// `one_curve` holds: the census's curved pass reads the two edges
/// overlapping along one curve (`census::curved_overlap`, the one
/// reading both act on), and owes them their record at tier 3′, then
/// reads their two wedges for overlap (`census::curved_overlap_sides`).
/// Two that curve alike on two curves (an ellipse against its osculating
/// circle) refuse [`TieRefused::HigherOrder`].
pub(crate) fn settle<T: geom_core::Real>(
    x: &Leaving<T>,
    y: &Leaving<T>,
    decided: Result<TiedVertex<T>, TieRefused>,
    one_curve: impl FnOnce() -> bool,
) -> Settled<T> {
    match decided {
        Ok(tie) => Settled::Kept(tie),
        Err(TieRefused::HigherOrder) if x.straight && y.straight => Settled::StraightPair,
        // REVIEW PROBE toggles (not for merge): PRE8097 passes every curved
        // HigherOrder; MAINSETTLE (or the flag file) refuses every one, as main.
        Err(TieRefused::HigherOrder) if std::env::var_os("PRE8097").is_some() => Settled::OneCurve,
        Err(TieRefused::HigherOrder)
            if (std::env::var_os("MAINSETTLE").is_none()
                && !std::path::Path::new("/tmp/claude-0/s/487587905612/scratchpad/mainsettle").exists())
                && one_curve() =>
        {
            Settled::OneCurve
        }
        Err(cause) => Settled::Refused(cause),
    }
}

/// **Every tie at every vertex, decided**: each decided one kept in
/// `facts`, each undecided one refused as
/// [`crate::ValidationError::TiedVertexUnread`], in vertex-arena order,
/// but two coincident lines or arcs of one curve ([`settle`]). Where the
/// pair is the corner of more than one face, every corner is read, and
/// the horn kept is the face's that is the horn between them.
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
                let mut read = corners[vertex]
                    .iter()
                    .filter_map(|&(face, out, back)| {
                        let (out, back) = if (out, back) == (x.he, y.he) {
                            (x, y)
                        } else if (out, back) == (y.he, x.he) {
                            (y, x)
                        } else {
                            return None;
                        };
                        let normal = crate::validate::corner_normal(body, face, vertex, band);
                        Some(read_at_corner(normal, face, out, back, band))
                    })
                    .collect::<Vec<_>>();
                if read.is_empty() {
                    read.push(read_tie(x, y, None, band));
                }
                let decided = match read.iter().find(|r| r.is_err()) {
                    Some(refused) => *refused,
                    None => read
                        .iter()
                        .find(|r| {
                            matches!(r, Ok(t) if matches!(t.horn(), Some((_, geom_brep::WedgeEnd::Cusp))))
                        })
                        .map_or(read[0], |r| *r),
                };
                let one_curve = || crate::census::curved_overlap(body, x.edge, y.edge, band);
                match settle(x, y, decided, one_curve) {
                    Settled::Kept(tie) => facts.keep_tie(vertex, tie),
                    Settled::StraightPair => {}
                    Settled::OneCurve => {
                        // REVIEW PROBE (not for merge): log each OneCurve pass.
                        if let Some(path) = std::env::var_os("REVIEWLOG") {
                            use std::io::Write as _;
                            if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
                                let _ = writeln!(f, "ONECURVE {vertex:?} {:?} {:?}", x.edge, y.edge);
                            }
                        }
                    }
                    Settled::Refused(cause) => {
                        if matches!(cause, TieRefused::HigherOrder) {
                            if let Some(path) = std::env::var_os("REVIEWLOG") {
                                use std::io::Write as _;
                                if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
                                    let _ = writeln!(f, "REFUSED_HIGHER {vertex:?}");
                                }
                            }
                        }
                        errors.push(crate::ValidationError::TiedVertexUnread {
                            vertex,
                            edges: [x.edge, y.edge],
                            cause,
                        });
                    }
                }
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod rows {
    use super::{Leaving, Settled, TieRefused, read_at_corner, read_tie, settle, tied};
    use crate::entity::FaceKey;
    use geom_brep::WedgeEnd;
    use geom_core::interval::Interval;
    use geom_core::{Band, Decide, Margin, Tol, Vec3};
    use slotmap::KeyData;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// A lever of exactly `length`, read as a reach is.
    fn lever<T: Decide>(length: f64) -> geom_core::Lever<T> {
        let o = geom_core::Point3::origin();
        geom_brep::ExtentBall::point(o + Vec3::new(length, 0.0, 0.0).map(T::from_f64)).lever_from(o)
    }

    /// A side leaving the origin along the unit `dir`, bending by `bend`,
    /// its edge's extent `inf` from below and `sup` from above.
    fn side_between<T: Decide>(
        k: u64,
        dir: Vec3<T>,
        bend: Vec3<T>,
        inf: f64,
        sup: f64,
    ) -> Leaving<T> {
        Leaving {
            he: KeyData::from_ffi(k | 1 << 32).into(),
            edge: KeyData::from_ffi(k | 1 << 32).into(),
            dir: dir.normalize(),
            bend,
            extent: lever(inf),
            reach: lever(sup),
            straight: false,
        }
    }

    /// [`side_between`] with one extent.
    fn side<T: Decide>(k: u64, dir: [f64; 3], bend: [f64; 3], extent: f64) -> Leaving<T> {
        let v = |a: [f64; 3]| Vec3::new(a[0], a[1], a[2]).map(T::from_f64);
        side_between(k, v(dir), v(bend), extent, extent)
    }

    fn face() -> FaceKey {
        KeyData::from_ffi(7 | 1 << 32).into()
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

    /// **The detection's sine at the band's edge.** Two unit tangents,
    /// the second levered at an arm placed so their sine times it is
    /// exactly the band's escalation, read as apart, and one ulp of arm
    /// shorter, tied: the boundary is the decision's own, read by
    /// nothing else. Red if the sine or the arm is moved by an ulp.
    #[test]
    fn the_detections_sine_at_the_bands_edge() {
        let escalate = band().escalate();
        let (x, y) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(1.0, 1e-3, 0.0));
        let sine = x.normalize().cross(y.normalize()).norm();
        // The least arm whose margin reaches the escalation.
        let mut arm = escalate / sine;
        while sine * arm < escalate {
            arm = arm.next_up();
        }
        while sine * arm.next_down() >= escalate {
            arm = arm.next_down();
        }
        let at = |arm: f64| {
            let a = side_between::<f64>(1, x, Vec3::zero(), arm, arm);
            let b = side_between::<f64>(2, y, Vec3::zero(), 1.0, 1.0);
            tied(&a, &b, band())
        };
        assert!(!at(arm), "at the escalation: two rays (arm {arm:e})");
        assert!(at(arm.next_down()), "an ulp short: one ray");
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

    /// **An undecided sense is a tie.** Two sides along one ray whose
    /// shorter edge is shorter than the band's zero: neither their sine
    /// nor their sense decides at that arm, and the pair is a tie, to be
    /// decided or refused one order down; so are two along opposite
    /// rays there. Red if "not tied" is read off a sense not decided
    /// opposed.
    #[test]
    fn an_undecided_sense_on_a_short_arm_is_a_tie() {
        fn at<T: Decide>(what: &str) {
            let short = 0.5 * band().zero();
            let a = side::<T>(1, [1.0, 0.0, 0.0], [0.0; 3], short);
            let b = side::<T>(2, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1.0);
            let c = side::<T>(3, [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1.0);
            assert!(tied(&a, &b, band()), "{what}: one ray");
            assert!(tied(&a, &c, band()), "{what}: opposed, undecided");
        }
        at::<f64>("f64");
        at::<Interval>("interval");
    }

    /// **Which side a horn turns to.** About `+z`, a line along `x`
    /// leaving and an arc of curvature 1 bending toward `+y` arriving:
    /// the face is the horn between them (`Cusp`, κ_rel 1, `across` +y);
    /// read the other way round it is the whole turn but the horn
    /// (`Slit`); with no face, the same tie, no horn. At both scalars.
    /// Red if the reading's normal or its order is reversed.
    #[test]
    fn a_tie_turns_to_the_side_its_curvatures_part() {
        fn at<T: Decide>(what: &str) -> [crate::TiedVertex<T>; 3] {
            let n = Vec3::new(0.0, 0.0, 1.0).map(T::from_f64);
            let line = side::<T>(1, [1.0, 0.0, 0.0], [0.0; 3], 1.0);
            let arc = side::<T>(2, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1.0);
            let horn = read_tie(&line, &arc, Some((face(), n)), band()).unwrap();
            assert_eq!(horn.horn(), Some((face(), WedgeEnd::Cusp)), "{what}");
            let whole = read_tie(&arc, &line, Some((face(), n)), band()).unwrap();
            assert_eq!(whole.horn(), Some((face(), WedgeEnd::Slit)), "{what}");
            let alone = read_tie(&line, &arc, None, band()).unwrap();
            assert_eq!(alone.horn(), None, "{what}");
            [horn, whole, alone]
        }
        at::<Interval>("interval");
        for tie in at::<f64>("f64") {
            assert!(
                (tie.kappa_rel - 1.0).abs() < 1e-12,
                "κ_rel {}",
                tie.kappa_rel
            );
            assert!(tie.across().dot(tie.ray).abs() < 1e-12, "across ⊥ ray");
        }
        let [horn, whole, _] = at::<f64>("f64");
        assert!(
            (horn.across() - Vec3::new(0.0, 1.0, 0.0)).norm() < 1e-12,
            "the horn parts toward +y"
        );
        assert!(
            (whole.across() - Vec3::new(0.0, -1.0, 0.0)).norm() < 1e-12,
            "read back, toward −y"
        );
    }

    /// **Curvatures alike within the band refuse in band, at the shorter
    /// arm.** A line a metre long and an arc a kilometre long, tangent,
    /// their curvatures apart by twice the band's midpoint: the sagitta
    /// that makes over the metre is in band, so the tie is refused in
    /// band, with a horn and without; over the kilometre it would read a
    /// million times that, past it. Red if the arm is the longer side's,
    /// or an in-band parting is read as a side.
    #[test]
    fn curvatures_alike_within_the_band_refuse_in_band() {
        fn at<T: Decide>(what: &str) {
            let n = Vec3::new(0.0, 0.0, 1.0).map(T::from_f64);
            let line = side::<T>(1, [1.0, 0.0, 0.0], [0.0; 3], 1.0);
            let arc = side::<T>(2, [1.0, 0.0, 0.0], [0.0, 2.0 * in_band(), 0.0], 1e3);
            for horn in [Some((face(), n)), None] {
                let got = read_tie(&line, &arc, horn, band());
                assert!(matches!(got, Err(TieRefused::InBand(_))), "{what}: {got:?}");
            }
        }
        at::<f64>("f64");
        at::<Interval>("interval");
    }

    /// **The parting's sagitta at the band's edge.** A line and an arc
    /// tangent, both a metre long: at the least curvature whose sagitta
    /// over the metre, `κ·1²/2`, reaches the band's escalation the tie
    /// is decided; an ulp of curvature less, it is refused in band. The
    /// boundary is computed from the margin's own formula, apart from
    /// the reading. Red if the bend or the arm is moved by an ulp.
    #[test]
    fn the_partings_sagitta_at_the_bands_edge() {
        let escalate = band().escalate();
        let mut kappa = 2.0 * escalate;
        while Margin::sagitta(kappa, lever::<f64>(1.0)).value() < escalate {
            kappa = kappa.next_up();
        }
        while Margin::sagitta(kappa.next_down(), lever::<f64>(1.0)).value() >= escalate {
            kappa = kappa.next_down();
        }
        let n = Vec3::new(0.0, 0.0, 1.0);
        let at = |k: f64, horn| {
            let line = side::<f64>(1, [1.0, 0.0, 0.0], [0.0; 3], 1.0);
            let arc = side::<f64>(2, [1.0, 0.0, 0.0], [0.0, k, 0.0], 1.0);
            read_tie(&line, &arc, horn, band())
        };
        for horn in [Some((face(), n)), None] {
            assert!(
                at(kappa, horn).is_ok(),
                "at the escalation: decided (κ {kappa:e})"
            );
            assert!(
                matches!(at(kappa.next_down(), horn), Err(TieRefused::InBand(_))),
                "an ulp less: in band"
            );
        }
    }

    /// **Two that curve alike refuse as higher order**: two lines along
    /// one ray, and an ellipse at the end of its major axis against its
    /// osculating circle (`a = 2, b = 1` against `r = 1/2`, both of
    /// curvature 2: four-point contact, parting at fourth order), whose
    /// parting reads Zero at both bounds of the arm.
    /// Red if a Zero parting is read as a side, or passed.
    #[test]
    fn two_that_curve_alike_refuse_as_higher_order() {
        let n = Vec3::new(0.0, 0.0, 1.0);
        let a = side::<f64>(1, [1.0, 0.0, 0.0], [0.0; 3], 1.0);
        let b = side::<f64>(2, [1.0, 0.0, 0.0], [0.0; 3], 2.0);
        assert_eq!(
            read_tie(&a, &b, None, band()).err(),
            Some(TieRefused::HigherOrder)
        );
        let ellipse = side::<f64>(3, [1.0, 0.0, 0.0], [0.0, 2.0, 0.0], 1.0);
        let circle = side::<f64>(4, [1.0, 0.0, 0.0], [0.0, 2.0, 0.0], 1.0);
        for horn in [Some((face(), n)), None] {
            assert_eq!(
                read_tie(&ellipse, &circle, horn, band()).err(),
                Some(TieRefused::HigherOrder)
            );
        }
    }

    /// **The both-bounds guard at the band's edge.** A line and an arc
    /// whose shorter side's extent is 1 from below and 2 from above, their
    /// curvatures apart by one ulp less than the escalation's over a
    /// metre: the sagitta over the lower bound is an ulp short of
    /// deciding, over the upper bound four times past it, so the two
    /// disagree and the tie refuses in band. Red if the lower bound alone
    /// is moved by an ulp, or one bound is read without the other.
    #[test]
    fn the_lower_bound_at_the_edge_with_a_wider_upper_refuses_in_band() {
        let escalate = band().escalate();
        let mut kappa = 2.0 * escalate;
        while Margin::sagitta(kappa, lever::<f64>(1.0)).value() < escalate {
            kappa = kappa.next_up();
        }
        while Margin::sagitta(kappa.next_down(), lever::<f64>(1.0)).value() >= escalate {
            kappa = kappa.next_down();
        }
        let k = kappa.next_down();
        let x = Vec3::new(1.0, 0.0, 0.0);
        let line = side_between::<f64>(1, x, Vec3::zero(), 1.0, 2.0);
        let arc = side_between::<f64>(2, x, Vec3::new(0.0, k, 0.0), 1.0, 2.0);
        let got = read_tie(&line, &arc, None, band()).map(|_| ());
        assert!(matches!(got, Err(TieRefused::InBand(_))), "{got:?}");
    }

    /// **A Zero is acted on only where the arm's two bounds agree.** A
    /// parting whose sagitta reads Zero at the shorter side's extent
    /// from below but in band at its extent from above is refused in
    /// band, not passed as higher order. Red if the Zero is levered at
    /// the extent from below alone.
    #[test]
    fn a_zero_at_the_lower_bound_alone_refuses_in_band() {
        let (inf, sup) = (1.0_f64, 3.0);
        let k = 2.0 * 0.5 * band().zero() / inf.powi(2);
        let x = side_between::<f64>(1, Vec3::new(1.0, 0.0, 0.0), Vec3::zero(), inf, sup);
        let y = side_between::<f64>(
            2,
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, k, 0.0),
            5.0,
            5.0,
        );
        assert!(matches!(
            read_tie(&x, &y, None, band()),
            Err(TieRefused::InBand(_))
        ));
    }

    /// **A parting that does not read refuses, with a horn and without**:
    /// an infinite or NaN curvature reads `Unread`; at the interval
    /// scalar, a parting whose enclosure straddles zero far past the band
    /// reads in band. Red if either is laundered into a pass.
    #[test]
    fn a_parting_that_does_not_read_refuses_on_every_path() {
        let n = Vec3::new(0.0, 0.0, 1.0);
        let line = side::<f64>(1, [1.0, 0.0, 0.0], [0.0; 3], 1.0);
        for bad in [f64::INFINITY, f64::NAN] {
            let arc = side::<f64>(2, [1.0, 0.0, 0.0], [0.0, bad, 0.0], 1.0);
            for horn in [Some((face(), n)), None] {
                assert_eq!(
                    read_tie(&line, &arc, horn, band()).err(),
                    Some(TieRefused::Unread),
                    "{bad}"
                );
            }
        }
        let i = |x: f64| Interval::from_bounds(x, x);
        let x =
            side_between::<Interval>(1, Vec3::new(i(1.0), i(0.0), i(0.0)), Vec3::zero(), 1.0, 1.0);
        let y = side_between::<Interval>(
            2,
            Vec3::new(i(1.0), i(0.0), i(0.0)),
            Vec3::new(i(0.0), Interval::from_bounds(-1e-2, 1e-2), i(0.0)),
            1.0,
            1.0,
        );
        let ni = n.map(i);
        for horn in [Some((face(), ni)), None] {
            let got = read_tie(&x, &y, horn, band());
            assert!(matches!(got, Err(TieRefused::InBand(_))), "{got:?}");
        }
    }

    /// **Two lines that curve alike are the census's; two arcs are only
    /// where it reads them on one curve.** Two straight sides along one
    /// ray read `HigherOrder` and are left to the census's collinear
    /// overlap whatever it reads; two arcs read the same and pass where
    /// the census reads them overlapping along one curve, and refuse
    /// `HigherOrder` where it does not; a line and an arc that part
    /// decide and are kept. Red if the straight exception is widened past
    /// two lines or dropped, or the curved one passes without the
    /// census's reading.
    #[test]
    fn two_lines_that_curve_alike_pass_and_two_arcs_only_on_one_curve() {
        let straight = |mut s: Leaving<f64>| {
            s.straight = true;
            s
        };
        let (a, b) = (
            straight(side::<f64>(1, [1.0, 0.0, 0.0], [0.0; 3], 1.0)),
            straight(side::<f64>(2, [1.0, 0.0, 0.0], [0.0; 3], 2.0)),
        );
        assert!(matches!(
            settle(&a, &b, read_tie(&a, &b, None, band()), || false),
            Settled::StraightPair
        ));
        let (c, d) = (
            side::<f64>(3, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1.0),
            side::<f64>(4, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1.0),
        );
        assert!(matches!(
            settle(&c, &d, read_tie(&c, &d, None, band()), || false),
            Settled::Refused(TieRefused::HigherOrder)
        ));
        assert!(matches!(
            settle(&c, &d, read_tie(&c, &d, None, band()), || true),
            Settled::OneCurve
        ));
        assert!(matches!(
            settle(&a, &c, read_tie(&a, &c, None, band()), || true),
            Settled::Kept(_)
        ));
    }

    /// **An ellipse and its osculating circle tie at higher order**: the
    /// ellipse `a = 2`, `b = 1` and its osculating circle at `θ = π/4`, off
    /// its vertices, leaving that point together. Their curvature vectors
    /// there are one, so the tie reads `HigherOrder`, and `settle` refuses
    /// it unless the census reads the two as one curve, which it does not
    /// (`census::curved::tests::an_ellipse_and_its_osculating_circle_cross_again_and_are_no_overlap`:
    /// they cross again on both interiors). Red if the parting is read
    /// past second order here, or passed without the census's reading.
    #[test]
    fn an_ellipse_and_its_osculating_circle_tie_at_higher_order() {
        let e = geom::Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(geom_core::Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            geom_core::Size::fixture(2.0),
            geom_core::Size::fixture(1.0),
        ));
        let theta = core::f64::consts::FRAC_PI_4;
        let (d1, d2) = (e.deriv(theta), e.deriv2(theta));
        let bend = geom_brep::curvature_vector(d1, d2);
        let ellipse = side_between::<f64>(1, d1, bend, 1.0, 1.0);
        let circle = side_between::<f64>(2, d1, bend, 1.0, 1.0);
        let read = read_tie(&ellipse, &circle, None, band());
        assert_eq!(read.err(), Some(TieRefused::HigherOrder));
        assert!(matches!(
            settle(
                &ellipse,
                &circle,
                read_tie(&ellipse, &circle, None, band()),
                || false
            ),
            Settled::Refused(TieRefused::HigherOrder)
        ));
    }

    /// **A corner normal whose reading escalated refuses the tie in
    /// band**, never read as two faces' sides; one the door does not give
    /// is. Red if the escalation is dropped to `None`.
    #[test]
    fn an_escalated_corner_normal_refuses_the_tie() {
        let line = side::<f64>(1, [1.0, 0.0, 0.0], [0.0; 3], 1.0);
        let arc = side::<f64>(2, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1.0);
        let diag = crate::validate::decide("tied_vertex_ray", Margin::of(in_band()), band())
            .expect_err("in band");
        assert!(matches!(
            read_at_corner(Err(diag), face(), &line, &arc, band()),
            Err(TieRefused::InBand(_))
        ));
        let alone = read_at_corner(Ok(None), face(), &line, &arc, band()).unwrap();
        assert_eq!(alone.horn(), None);
    }
}

/// Rows of two arcs leaving one vertex in a wire body: tier 3 passes the
/// pair where the census's curved pass reads it overlapping along one
/// curve ([`crate::census::curved_overlap`]), and only there.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod one_curve_rows {
    use core::f64::consts::FRAC_PI_2;

    use geom::Curve3;
    use geom_core::{Band, Point3, Tol, Vec3};

    use crate::EdgeCurveSpec;
    use crate::body::Body;
    use crate::construction::MevSite;
    use crate::entity::EdgeKey;
    use crate::rest_facts::Tier3Facts;
    use crate::{TieRefused, ValidationError};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// A circle about `centre` in the plane square to `normal`, its
    /// parameter 0 at `centre + r·x`.
    fn circle(centre: Point3<f64>, normal: Vec3<f64>, r: f64, x: Vec3<f64>) -> Curve3<f64> {
        Curve3::circle(centre, normal, geom_core::Size::fixture(r), x)
    }

    /// Two arcs leaving `v`, each of its circle from parameter 0 (at `v`)
    /// to its own end, in one wire body.
    fn fan(v: Point3<f64>, arcs: [(&Curve3<f64>, f64); 2]) -> (Body<f64>, [EdgeKey; 2]) {
        let tol = Tol::witness();
        let mut body = Body::<f64>::new();
        let born = body.mvfs(v, true).unwrap();
        let [(c, t), (d, s)] = arcs;
        let a = body
            .mev(
                MevSite::Lone {
                    r#loop: born.r#loop,
                },
                c.eval(t),
                EdgeCurveSpec::arc_of_circle(c.clone(), 0.0, t).unwrap(),
                tol,
            )
            .unwrap()
            .edge;
        let at_v = body.get_edge(a).unwrap().he_plus;
        let b = body
            .mev(
                MevSite::Fan {
                    he1: at_v,
                    he2: at_v,
                },
                d.eval(s),
                EdgeCurveSpec::arc_of_circle(d.clone(), 0.0, s).unwrap(),
                tol,
            )
            .unwrap()
            .edge;
        (body, [a, b])
    }

    /// Tier 3's tied-vertex findings on `body`, the ties it kept, and
    /// whether the census's curved pass reads `a` and `b` overlapping.
    fn read(body: &Body<f64>, [a, b]: [EdgeKey; 2]) -> (Vec<ValidationError>, usize, bool) {
        let mut facts = Tier3Facts::default();
        let mut errors = Vec::new();
        super::tied_vertex_errors(body, band(), &mut facts, &mut errors);
        let kept = body.vertices.keys().map(|v| facts.ties(v).len()).sum();
        (
            errors,
            kept,
            crate::census::curved_overlap(body, a, b, band()),
        )
    }

    fn refused_higher_order(errors: &[ValidationError]) -> bool {
        matches!(
            errors,
            [ValidationError::TiedVertexUnread {
                cause: TieRefused::HigherOrder,
                ..
            }]
        )
    }

    /// The unit circle in `xy`, its parameter 0 at `v = (1, 0, 0)`.
    fn unit() -> Curve3<f64> {
        circle(Point3::origin(), Vec3::unit_z(), 1.0, Vec3::unit_x())
    }

    /// **Two arcs of one circle leaving a vertex together pass tier 3 as
    /// the census reads them**: a quarter and an eighth of the unit
    /// circle from `(1, 0, 0)` overlap along the eighth; their parting is
    /// zero, the census's curved pass reads them overlapping along one
    /// curve, and tier 3 neither keeps nor refuses the tie. Red if the
    /// curved pass is not consulted, or does not read the overlap.
    #[test]
    fn arcs_of_one_circle_leaving_a_vertex_pass_as_the_census_reads_them() {
        let c = unit();
        let pair = fan(
            Point3::new(1.0, 0.0, 0.0),
            [(&c, FRAC_PI_2), (&c, 0.5 * FRAC_PI_2)],
        );
        let (errors, kept, overlap) = read(&pair.0, pair.1);
        assert!(overlap, "the census reads the overlap");
        assert!(errors.is_empty(), "tier 3 passes the pair: {errors:?}");
        assert_eq!(kept, 0, "no tie is kept");
    }

    /// **Two arcs of one circle touching only at the vertex are no
    /// overlap**: a quarter of the unit circle from `(1, 0, 0)` turning
    /// counterclockwise and one turning clockwise share their carrier and
    /// their vertex and nothing else. The census reads no overlap, and
    /// tier 3 no tie. Red if the census's reading is taken from the
    /// carriers alone.
    #[test]
    fn arcs_of_one_circle_touching_only_at_the_vertex_are_no_overlap() {
        let (c, d) = (
            unit(),
            circle(Point3::origin(), -Vec3::unit_z(), 1.0, Vec3::unit_x()),
        );
        let pair = fan(
            Point3::new(1.0, 0.0, 0.0),
            [(&c, FRAC_PI_2), (&d, FRAC_PI_2)],
        );
        let (errors, kept, overlap) = read(&pair.0, pair.1);
        assert!(!overlap, "the census reads no overlap");
        assert!(
            errors.is_empty() && kept == 0,
            "no tie: {errors:?}, {kept} kept"
        );
    }

    /// **Two circles of one radius on two carriers, tangent at the
    /// vertex, refuse higher order**: the unit circle in `xy` and the unit
    /// circle through `(1, 0, 0)` with the same tangent, its plane turned
    /// `φ = 1e-3` about that tangent. Their arcs are cut where the
    /// parting's sagitta is half the band's zero, so the tie reads Zero;
    /// their centres stand `φ` apart, far past the band, so the census
    /// reads no overlap, and tier 3 refuses `HigherOrder`. Red if tier 3
    /// passes a curved `HigherOrder` the census does not read.
    #[test]
    fn two_circles_of_one_radius_tangent_at_the_vertex_refuse_higher_order() {
        let phi = 1e-3_f64;
        let v = Point3::new(1.0, 0.0, 0.0);
        let (s, c) = phi.sin_cos();
        let inward = Vec3::new(-c, 0.0, -s);
        let turned = circle(v + inward, Vec3::new(-s, 0.0, c), 1.0, -inward);
        let arm = (band().zero() / phi).sqrt();
        let pair = fan(v, [(&unit(), arm), (&turned, arm)]);
        let (errors, kept, overlap) = read(&pair.0, pair.1);
        assert!(!overlap, "the census reads no overlap");
        assert!(
            refused_higher_order(&errors) && kept == 0,
            "tier 3 refuses HigherOrder: {errors:?}, {kept} kept"
        );
    }

    /// **The one-curve reading decides tier 3 and the census at one
    /// ulp**: the unit circle in `xy` against the circle of radius
    /// `1 + δ` about `(−δ, 0, 0)`, tangent inside it at `(1, 0, 0)`, each
    /// cut to a half-radian arc, over which a parting of `δ` reads Zero
    /// for every `δ` searched. Bisected over `δ` to the two neighbouring
    /// `f64`s where the census's curved pass stops reading one curve,
    /// which lie inside the band: at the lower tier 3 passes the pair,
    /// at the upper it refuses `HigherOrder`. Red if tier 3 decides a
    /// coincidence by a reading of its own.
    #[test]
    fn the_one_curve_reading_decides_tier_3_and_the_census_at_one_ulp() {
        let v = Point3::new(1.0, 0.0, 0.0);
        let arm = 0.5;
        let pair = |delta: f64| {
            let outer = circle(
                Point3::new(-delta, 0.0, 0.0),
                Vec3::unit_z(),
                1.0 + delta,
                Vec3::unit_x(),
            );
            fan(v, [(&unit(), arm), (&outer, arm / (1.0 + delta))])
        };
        let overlap = |delta: f64| {
            let (body, edges) = pair(delta);
            read(&body, edges).2
        };
        let (mut lo, mut hi) = (0.0_f64, band().escalate());
        assert!(overlap(lo) && !overlap(hi), "the search brackets the flip");
        while lo.next_up() < hi {
            let mid = 0.5 * (lo + hi);
            let mid = if mid <= lo { lo.next_up() } else { mid };
            if overlap(mid) { lo = mid } else { hi = mid }
        }
        assert!(
            lo > 0.0 && hi < band().escalate(),
            "the flip lies in the band: {lo:e}"
        );
        let (body, edges) = pair(lo);
        let (errors, kept, overlap) = read(&body, edges);
        assert!(
            overlap && errors.is_empty() && kept == 0,
            "δ = {lo:e}: passes: {errors:?}"
        );
        let (body, edges) = pair(hi);
        let (errors, kept, overlap) = read(&body, edges);
        assert!(
            !overlap && refused_higher_order(&errors) && kept == 0,
            "δ = {hi:e}: refuses HigherOrder: {errors:?}"
        );
    }

    /// REVIEW PROBE (not for merge): coaxial unit circles `δ` apart in
    /// height, quarter arcs from `(1, 0, 0)`; bisect `δ` where the census's
    /// one-curve reading flips, and read tier 3 one ulp each side.
    #[test]
    fn review_coaxial_circles_apart_in_height_flip_with_the_census() {
        let v = Point3::new(1.0, 0.0, 0.0);
        let arm = FRAC_PI_2;
        let pair = |delta: f64| {
            let lifted = circle(
                Point3::new(0.0, 0.0, delta),
                Vec3::unit_z(),
                1.0,
                Vec3::unit_x(),
            );
            fan(v, [(&unit(), arm), (&lifted, 0.5 * arm)])
        };
        let overlap = |delta: f64| {
            let (body, edges) = pair(delta);
            read(&body, edges).2
        };
        let b = band();
        println!("REVIEW band zero {:e} escalate {:e}", b.zero(), b.escalate());
        for d in [0.0, 0.25 * b.zero(), 0.5 * b.zero(), b.zero()] {
            let (body, edges) = pair(d);
            let (errors, kept, ov) = read(&body, edges);
            println!("REVIEW coax δ={d:e}: overlap {ov}, kept {kept}, errors {errors:?}");
        }
        let (mut lo, mut hi) = (0.0_f64, b.zero());
        assert!(overlap(lo) && !overlap(hi), "brackets");
        while lo.next_up() < hi {
            let mid = 0.5 * (lo + hi);
            let mid = if mid <= lo { lo.next_up() } else { mid };
            if overlap(mid) { lo = mid } else { hi = mid }
        }
        for d in [lo, hi] {
            let (body, edges) = pair(d);
            let (errors, kept, ov) = read(&body, edges);
            println!("REVIEW coax flip δ={d:e} (zero×{:.3}): overlap {ov}, kept {kept}, errors {errors:?}", d / b.zero());
            assert!(ov || !errors.is_empty() || kept > 0, "δ={d:e}: a tie passed that the census does not read");
        }
    }
}
