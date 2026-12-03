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
//! both bounds, which no order read here decides. One exception
//! ([`settle`]): two straight edges along one ray coincide, and the
//! census reads two overlapping line edges, a shared bound included,
//! against the body's records at tier 3′ (`census::ee_collinear_lane`);
//! no fact is kept for them. It has no lane for two overlapping arcs, so
//! two arcs that curve alike refuse.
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

/// REVIEW-B probe: runtime mutant switch (never merged).
pub(crate) fn rb_mut(name: &str) -> bool {
    static M: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    M.get_or_init(|| std::env::var("RB_MUT").unwrap_or_default()) == name
}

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
        Margin::of(x.dir.cross(y.dir).norm() * arm * if rb_mut("detect_ulp") { T::from_f64(1.0 + f64::EPSILON) } else { T::one() }),
        band,
    );
    let opposed = crate::validate::decide(
        "tied_vertex_sense",
        Margin::of(x.dir.dot(y.dir) * arm),
        band,
    );
    if rb_mut("old_sense") { return !matches!(apart, Ok(Sign::Positive)) && matches!(opposed, Ok(Sign::Positive)); }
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
    let (across, size) = square.direction_and_length();
    let (arm, reach) = (x.extent.min(y.extent), x.reach.min(y.reach));
    match crate::validate::decide_agreed(
        ("tied_vertex_parting", "tied_vertex_parting_straddle"),
        Margin::sagitta(size * if rb_mut("order2_ulp") || rb_mut("order2_lower") { T::from_f64(1.0 + f64::EPSILON) } else { T::one() }, arm),
        Margin::sagitta(size * if rb_mut("order2_ulp") { T::from_f64(1.0 + f64::EPSILON) } else { T::one() }, reach),
        band,
    ) {
        Ok(Sign::Positive) => {}
        Ok(Sign::Zero) => return Err(TieRefused::HigherOrder),
        Ok(Sign::Negative) => return Err(TieRefused::Unread),
        Err(diag) => return Err(TieRefused::InBand(diag)),
    }
    let Some((face, normal)) = horn else {
        return Ok(TiedVertex {
            sides: [x.he, y.he],
            ray: x.dir,
            across,
            kappa_rel: size,
            arm,
            horn: None,
        });
    };
    let left = normal.cross(x.dir);
    let sign = match geom_brep::tied_germ_turn(
        normal,
        x.dir,
        [x.bend.dot(left), y.bend.dot(left)],
        arm,
        band,
    ) {
        Ok(Sign::Zero) | Err(geom_brep::TiedGermsError::Singular) => {
            return Err(TieRefused::Unread);
        }
        Ok(sign) => sign,
        Err(geom_brep::TiedGermsError::Lever(escalation)) => {
            return Err(TieRefused::InBand(escalation.diag()));
        }
    };
    let (across, end) = match sign {
        Sign::Negative => (-left.normalize(), geom_brep::WedgeEnd::Slit),
        _ => (left.normalize(), geom_brep::WedgeEnd::Cusp),
    };
    Ok(TiedVertex {
        sides: [x.he, y.he],
        ray: x.dir,
        across,
        kappa_rel: (y.bend - x.bend).dot(across),
        arm,
        horn: Some((face, end)),
    })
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
        Err(_) if rb_mut("normal_esc") => read_tie(x, y, None, band),
        Err(diag) => Err(TieRefused::InBand(diag)),
    }
}

/// **`tie`'s turn about `normal`**: Positive where its second side
/// stands counterclockwise of its first about `normal`, read one order
/// down from the kept parting ([`geom_brep::tied_germ_turn`] at the
/// tie's arm). For a reader of a kept tie in its own plane (check 9's
/// corner arm).
///
/// # Errors
///
/// The reading's escalation; [`TieRefused::Unread`] where the parting
/// stands square to that plane.
pub(crate) fn turn_of<T: Decide>(
    tie: &TiedVertex<T>,
    normal: Vec3<T>,
    band: Band,
) -> Result<Sign, TieRefused> {
    let left = normal.cross(tie.ray);
    match geom_brep::tied_germ_turn(
        normal,
        tie.ray,
        [T::zero(), tie.across.dot(left) * tie.kappa_rel],
        tie.arm,
        band,
    ) {
        Ok(Sign::Zero) | Err(geom_brep::TiedGermsError::Singular) => Err(TieRefused::Unread),
        Ok(sign) => Ok(sign),
        Err(geom_brep::TiedGermsError::Lever(escalation)) => {
            Err(TieRefused::InBand(escalation.diag()))
        }
    }
}

/// What tier 3 does with a tie it read ([`settle`]).
#[derive(Clone, Copy, Debug)]
pub(crate) enum Settled<T: geom_core::Real> {
    /// Decided: kept as a fact of the vertex.
    Kept(TiedVertex<T>),
    /// Two straight sides whose parting reads Zero: the two lines
    /// coincide along the shorter, the census's collinear overlap.
    Coincident,
    /// Refused, typed.
    Refused(TieRefused),
}

/// **What tier 3 does with a tie `x`, `y` read as `decided`**: keeps a
/// decided one; refuses every other, but two straight sides whose
/// parting reads Zero. Those coincide along the shorter, and the census
/// reads two line edges that overlap, a shared bound included, against
/// the body's records at tier 3′ (`census::ee_collinear_lane`; its row
/// `census::tests::an_overlap_with_one_shared_bound_is_owed_its_edge_edge_record`).
/// The census has no lane for two arcs that overlap, so two curved sides
/// that curve alike refuse [`TieRefused::HigherOrder`].
pub(crate) fn settle<T: geom_core::Real>(
    x: &Leaving<T>,
    y: &Leaving<T>,
    decided: Result<TiedVertex<T>, TieRefused>,
) -> Settled<T> {
    match decided {
        Ok(tie) => Settled::Kept(tie),
        Err(TieRefused::HigherOrder) if rb_mut("alike_pass") => Settled::Coincident,
        Err(TieRefused::HigherOrder) if x.straight && y.straight => Settled::Coincident,
        Err(cause) => Settled::Refused(cause),
    }
}

/// **Every tie at every vertex, decided**: each decided one kept in
/// `facts`, each undecided one refused as
/// [`crate::ValidationError::TiedVertexUnread`], in vertex-arena order,
/// but two coincident lines ([`settle`]). Where the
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
                            matches!(r, Ok(t) if matches!(t.horn, Some((_, geom_brep::WedgeEnd::Cusp))))
                        })
                        .map_or(read[0], |r| *r),
                };
                if std::env::var_os("TIED_TRACE").is_some() {
                    let test = std::env::args().skip(1).find(|a| !a.starts_with('-')).unwrap_or_default();
                    let p = crate::validate::vertex_point_pub(body, vertex);
                    let kind = |e: EdgeKey| {
                        body.edges.get(e).and_then(|r| body.get_curve_geom(r.curve)).and_then(crate::null::CurveGeom::certified).map(|c| format!("{:?}", c.carrier().kind()))
                    };
                    let line = format!(
                        "TIED {} | {} | v={vertex:?} p={p:?} | {:?}x{:?} | corners={} | {} | kinds={:?}/{:?}\n",
                        test,
                        std::any::type_name::<T>(),
                        x.edge,
                        y.edge,
                        read.len(),
                        match (&decided, settle(x, y, decided)) {
                            (Ok(t), _) => format!("DECIDED horn={:?} kappa_rel={:?} arm={:?}", t.horn, t.kappa_rel, t.arm.length()),
                            (_, Settled::Coincident) => "COINCIDENT".to_owned(),
                            (Err(e), _) => format!("REFUSED {e:?}"),
                        },
                        kind(x.edge), kind(y.edge),
                    );
                    if let Some(path) = std::env::var_os("TIED_TRACE_FILE") {
                        use std::io::Write;
                        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
                        let _ = f.write_all(line.as_bytes());
                    } else {
                        eprint!("{line}");
                    }
                }
                match settle(x, y, decided) {
                    Settled::Kept(tie) => facts.keep_tie(vertex, tie),
                    Settled::Coincident => {}
                    Settled::Refused(cause) => {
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
    use geom_core::{Band, Decide, Margin, Sign, Tol, Vec3};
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
            assert_eq!(horn.horn, Some((face(), WedgeEnd::Cusp)), "{what}");
            let whole = read_tie(&arc, &line, Some((face(), n)), band()).unwrap();
            assert_eq!(whole.horn, Some((face(), WedgeEnd::Slit)), "{what}");
            let alone = read_tie(&line, &arc, None, band()).unwrap();
            assert_eq!(alone.horn, None, "{what}");
            [horn, whole, alone]
        }
        at::<Interval>("interval");
        for tie in at::<f64>("f64") {
            assert!(
                (tie.kappa_rel - 1.0).abs() < 1e-12,
                "κ_rel {}",
                tie.kappa_rel
            );
            assert!(tie.across.dot(tie.ray).abs() < 1e-12, "across ⊥ ray");
        }
        let [horn, whole, _] = at::<f64>("f64");
        assert!(
            (horn.across - Vec3::new(0.0, 1.0, 0.0)).norm() < 1e-12,
            "the horn parts toward +y"
        );
        assert!(
            (whole.across - Vec3::new(0.0, -1.0, 0.0)).norm() < 1e-12,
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
    /// curvature 2), whose parting reads Zero at both bounds of the arm.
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

    /// **Two lines that curve alike are the census's; two arcs refuse.**
    /// Two straight sides along one ray read `HigherOrder` and are left
    /// to the census's collinear overlap, neither kept nor refused; two
    /// arcs of one circle along one ray read the same and refuse
    /// `HigherOrder`, the census having no lane for them; a line and an
    /// arc that part decide and are kept. Red if the exception is
    /// widened past two lines, or dropped.
    #[test]
    fn two_lines_that_curve_alike_pass_and_two_arcs_refuse() {
        let straight = |mut s: Leaving<f64>| {
            s.straight = true;
            s
        };
        let (a, b) = (
            straight(side::<f64>(1, [1.0, 0.0, 0.0], [0.0; 3], 1.0)),
            straight(side::<f64>(2, [1.0, 0.0, 0.0], [0.0; 3], 2.0)),
        );
        assert!(matches!(
            settle(&a, &b, read_tie(&a, &b, None, band())),
            Settled::Coincident
        ));
        let (c, d) = (
            side::<f64>(3, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1.0),
            side::<f64>(4, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 1.0),
        );
        assert!(matches!(
            settle(&c, &d, read_tie(&c, &d, None, band())),
            Settled::Refused(TieRefused::HigherOrder)
        ));
        assert!(matches!(
            settle(&a, &c, read_tie(&a, &c, None, band())),
            Settled::Kept(_)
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
        assert_eq!(alone.horn, None);
        let _ = Sign::Zero;
    }
}

/// REVIEW-B delta probes (never merged).
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod review_b_delta {
    use super::{Leaving, Settled, TieRefused, read_tie, settle, tied};
    use geom_core::{Band, Decide, Interval, Tol, Vec3};
    use slotmap::KeyData;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }
    fn lever<T: Decide>(l: f64) -> geom_core::Lever<T> {
        let o = geom_core::Point3::origin();
        geom_brep::ExtentBall::point(o + Vec3::new(l, 0.0, 0.0).map(T::from_f64)).lever_from(o)
    }
    fn side<T: Decide>(k: u64, dir: [f64; 3], bend: [f64; 3], inf: f64, sup: f64, straight: bool) -> Leaving<T> {
        let v = |a: [f64; 3]| Vec3::new(a[0], a[1], a[2]).map(T::from_f64);
        Leaving {
            he: KeyData::from_ffi(k | 1 << 32).into(),
            edge: KeyData::from_ffi(k | 1 << 32).into(),
            dir: v(dir).normalize(),
            bend: v(bend),
            extent: lever(inf),
            reach: lever(sup),
            straight,
        }
    }
    fn face() -> crate::entity::FaceKey {
        KeyData::from_ffi(9 | 1 << 32).into()
    }

    #[test]
    fn d1_old_probes_now_refuse() {
        let n = Vec3::new(0.0, 0.0, 1.0);
        // p3: inf / NaN, both paths.
        let a = side::<f64>(1, [1.0, 0.0, 0.0], [0.0; 3], 1.0, 1.0, false);
        for bad in [f64::INFINITY, f64::NAN] {
            let b = side::<f64>(2, [1.0, 0.0, 0.0], [0.0, bad, 0.0], 1.0, 1.0, false);
            let two = read_tie(&a, &b, None, band()).map(|_| ());
            let horn = read_tie(&a, &b, Some((face(), n)), band()).map(|_| ());
            println!("bend {bad}: two faces {two:?}, horn {horn:?}");
            assert_eq!(two, Err(TieRefused::Unread));
            assert_eq!(horn, Err(TieRefused::Unread));
        }
        // p4: Zero at inf 1.707, in band at the reach 2.0.
        let z = band().zero();
        let kappa = 2.0 * 0.9 * z / (1.707f64 * 1.707);
        let x = side::<f64>(1, [1.0, 0.0, 0.0], [0.0; 3], 1.707, 2.0, false);
        let y = side::<f64>(2, [1.0, 0.0, 0.0], [0.0, kappa, 0.0], 5.0, 5.0, false);
        let got = read_tie(&x, &y, None, band()).map(|_| ());
        println!("p4: {got:?}");
        assert!(matches!(got, Err(TieRefused::InBand(_))));
        // ellipse against its osculating circle: equal curvature 2 at the vertex.
        let e = side::<f64>(1, [0.0, 1.0, 0.0], [-2.0, 0.0, 0.0], 3.0, 4.0, false);
        let c = side::<f64>(2, [0.0, 1.0, 0.0], [-2.0, 0.0, 0.0], 0.7, 1.0, false);
        let got = read_tie(&e, &c, Some((face(), n)), band()).map(|_| ());
        println!("osculating: {got:?}; settled: {:?}", matches!(settle(&e, &c, read_tie(&e, &c, None, band())), Settled::Refused(TieRefused::HigherOrder)));
        assert_eq!(got, Err(TieRefused::HigherOrder));
        // Interval straddle of a parting.
        let ai = side::<Interval>(1, [1.0, 0.0, 0.0], [0.0; 3], 1.0, 1.0, false);
        let bi = side::<Interval>(2, [1.0, 0.0, 0.0], [0.0; 3], 2.0, 2.0, false);
        let mut bs = bi;
        bs.bend = Vec3::new(<Interval as geom_core::Real>::from_f64(0.0), Interval::from_bounds(-1.0, 1.0), <Interval as geom_core::Real>::from_f64(0.0));
        println!("interval zero parting: {:?}; straddle: {:?}",
            read_tie(&ai, &bi, None, band()).map(|_| ()),
            read_tie(&ai, &bs, None, band()).map(|_| ()));
        assert!(read_tie(&ai, &bs, None, band()).is_err());
        assert!(read_tie(&ai, &bs, Some((face(), Vec3::new(0.0, 0.0, 1.0).map(<Interval as geom_core::Real>::from_f64))), band()).is_err());
    }

    #[test]
    fn d3_sub_zero_sense_is_tied() {
        fn at<T: Decide>(what: &str) {
            let ray = side::<T>(1, [1.0, 0.0, 0.0], [0.0; 3], 1.0, 1.0, true);
            for arm in [0.5 * band().zero(), 0.5 * (band().zero() + band().escalate())] {
                let same = side::<T>(2, [1.0, 0.0, 0.0], [0.0; 3], arm, arm, true);
                let opp = side::<T>(3, [-1.0, 0.0, 0.0], [0.0; 3], arm, arm, true);
                println!("{what} arm {arm:e}: same {}, opposed {}", tied(&ray, &same, band()), tied(&ray, &opp, band()));
                assert!(tied(&ray, &same, band()), "{what}");
            }
        }
        at::<f64>("f64");
        at::<Interval>("interval");
    }

    /// Two lines along one ray, any lengths: Coincident; an arc and a line
    /// (one straight) alike: refused.
    #[test]
    fn d2_lines_coincide_whatever_their_lengths() {
        for (la, lb) in [(1.0, 1.0), (1.0, 3.0), (1e-3, 10.0)] {
            let a = side::<f64>(1, [1.0, 0.0, 0.0], [0.0; 3], la, la, true);
            let b = side::<f64>(2, [1.0, 0.0, 0.0], [0.0; 3], lb, lb, true);
            assert!(matches!(settle(&a, &b, read_tie(&a, &b, None, band())), Settled::Coincident));
        }
        let a = side::<f64>(1, [1.0, 0.0, 0.0], [0.0; 3], 1.0, 1.0, true);
        let b = side::<f64>(2, [1.0, 0.0, 0.0], [0.0, 1e-12, 0.0], 1.0, 1.0, false);
        assert!(matches!(settle(&a, &b, read_tie(&a, &b, None, band())), Settled::Refused(TieRefused::HigherOrder)));
    }

    /// A lower bound one ulp short of the edge, upper bound past it: must
    /// refuse in band (straddle). Red under a lower-only inflation.
    #[test]
    fn d4_lower_bound_at_the_edge_with_a_wider_upper() {
        use geom_core::Margin;
        let escalate = band().escalate();
        let mut kappa = 2.0 * escalate;
        while Margin::sagitta(kappa, lever::<f64>(1.0)).value() < escalate {
            kappa = kappa.next_up();
        }
        while Margin::sagitta(kappa.next_down(), lever::<f64>(1.0)).value() >= escalate {
            kappa = kappa.next_down();
        }
        let k = kappa.next_down();
        let line = side::<f64>(1, [1.0, 0.0, 0.0], [0.0; 3], 1.0, 2.0, false);
        let arc = side::<f64>(2, [1.0, 0.0, 0.0], [0.0, k, 0.0], 1.0, 2.0, false);
        let got = read_tie(&line, &arc, None, band()).map(|_| ());
        assert!(matches!(got, Err(TieRefused::InBand(_))), "{got:?}");
    }
}
