//! The vertex-neighborhood corner readings that read a `Body`: which
//! corners are a slit's tip or a wrap edge's ([`SlitTips`]), whose face
//! wraps a full turn round its bounds, and a corner at a cone's apex
//! ([`apex_corner_shape`]), whose face has no tangent plane there and
//! whose interior is the fan of rulings between its bounds, read
//! against a plane through the apex. The rungs, and the corner reading
//! of a tangent-plane corner and of a slit tip's full turn, are
//! [`geom_brep::sector_shape`]'s; the apex reading takes the turn by
//! its rule ([`reads_slit_tip_turn`]).

use geom_brep::sector_shape::{
    CornerArm, CornerBounds, SectorFault, SectorRung, reads_slit_tip_turn, sector_arm,
};
use geom_core::{Band, Decide, Decided, Real, Sign, SizedPass, UnitVec3, Vec3};

use crate::body::Body;
use crate::entity::{FaceKey, VertexKey};

geom_core::decisions! {
    /// How the corner of a cone's apex stands to a plane.
    pub enum ApexSectorRead {
        /// A plane's side varies round the apex.
        ///
        /// How far a plane's side varies round the rulings of a
        /// cone's apex, `sin α·‖n_r‖` levered at the sector's arm
        /// (metres), `n_r` the plane normal's part square to the
        /// axis. Zero reads every ruling on one side as every
        /// other.
        Tilt,
        /// That tilt's two readings disagree.
        TiltStraddle,
        /// A ruling is off the corner's bounds.
        ///
        /// How far a ruling of a cone's apex stands from a bound of
        /// the apex sector it is read in, the chord between their
        /// points a lever from the apex (metres): the window's
        /// width between distinct edges, and an extremal ruling's
        /// distance in from each bound.
        Window,
        /// That window's two readings disagree.
        WindowStraddle,
    }
}

geom_core::decisions! {
    /// Whether a direction lies within a corner, by which side of each
    /// bound it is on; and, of a partner cone's extremal directions,
    /// whether it has any in the corner's plane.
    pub enum WithinSectorRead {
        /// The partner's axis tilts off the corner's normal.
        PartnerTilt,
        /// That tilt's two readings disagree.
        PartnerTiltStraddle,
        /// A direction is within the corner.
        Within,
        /// A ray lies within every one of the corners it is read against.
        RayWithin,
        /// That reading's two readings disagree.
        WithinStraddle,
    }
}

/// **The tips of an operand's slits and zero-area rings**, read from
/// the operand at rest: each `(vertex, face)` where two distinct line
/// edges on one segment by structure ([`crate::census::shared_segments`],
/// the same two point keys) both end at `vertex` and both bound `face`.
/// That is tier 3's two coincident distinct edges (`crates/topo/README.md`),
/// and `face` carries them as a slit of one of its loops or as a ring:
/// it wraps round the tip, so its corner there between the two edges is
/// a full turn ([`crate::star::Star::walk`]). A wrap edge's tip
/// (`validate::wrap_tips`, DESIGN `[topology]`'s seam clause) is the
/// one-edge form: its face's loop walks the edge out and straight back,
/// so the face wraps the same full turn round the one edge, at a pole or
/// a cone's apex. The Boolean's reduction may split the two edges apart
/// from the tip, each at its own vertex, so each lane takes the reading
/// before its reduction.
///
/// **The name covers both, and the two are kept apart inside it.**
/// Every corner reading ([`Self::holds`], [`Self::bounds`]) reads a tip
/// of either kind alike, as the full turn they share. A reader of a
/// slit's line, its two edges ([`Self::face_at`], for `recl::slit_line`,
/// and [`Self::slits`], for `join::slit_tip_on`), reads the two-edge tips alone: a wrap tip
/// has one edge, and no line of two.
#[derive(Clone, Debug, Default)]
pub(crate) struct SlitTips {
    /// The two-edge tips, of slits and rings.
    slits: std::collections::BTreeSet<(VertexKey, FaceKey)>,
    /// The one-edge tips, of wrap edges.
    wraps: std::collections::BTreeSet<(VertexKey, FaceKey)>,
}

impl SlitTips {
    /// The tips of `body` at rest.
    pub(crate) fn of<T: Real>(body: &Body<T>) -> Self {
        let mut tips = std::collections::BTreeSet::new();
        for pair in crate::census::shared_segments(body) {
            let [a, b] = pair.edges;
            let (ea, eb) = (
                crate::query::edge_ends(body, a),
                crate::query::edge_ends(body, b),
            );
            let (fa, fb) = (crate::edge_faces(body, a), crate::edge_faces(body, b));
            for v in [ea.0, ea.1] {
                if v != eb.0 && v != eb.1 {
                    continue;
                }
                for &f in fa.iter().filter(|f| fb.contains(f)) {
                    tips.insert((v, f));
                }
            }
        }
        let wraps = crate::validate::wrap_tips(body)
            .into_iter()
            .map(|(v, he)| (v, body.face_of_linked(he)))
            .collect();
        Self { slits: tips, wraps }
    }

    /// Whether `face`'s corner at `vertex` lies between a slit's two
    /// edges, or round a wrap edge's tip.
    pub(crate) fn holds(&self, vertex: VertexKey, face: FaceKey) -> bool {
        self.slits.contains(&(vertex, face)) || self.wraps.contains(&(vertex, face))
    }

    /// Both operands' tips at rest, A's first: the order the Boolean's
    /// reduction keeps them in (`boolean::BooleanReduction::slit_tips`).
    pub(crate) fn of_operands<T: Real>(a: &Body<T>, b: &Body<T>) -> [Self; 2] {
        [Self::of(a), Self::of(b)]
    }

    /// What the structure says about `face`'s corner at `vertex`, whose
    /// bounds are one orbit half-edge where `one_edge`: a tip's, a wrap
    /// tip's one edge among them, before a strut's.
    pub(crate) fn bounds(&self, vertex: VertexKey, face: FaceKey, one_edge: bool) -> CornerBounds {
        if self.holds(vertex, face) {
            CornerBounds::SlitTip
        } else if one_edge {
            CornerBounds::OneEdge
        } else {
            CornerBounds::Distinct
        }
    }

    /// Tips named outright, for a unit row that has no body to read.
    #[cfg(test)]
    pub(crate) fn of_pairs(pairs: impl IntoIterator<Item = (VertexKey, FaceKey)>) -> Self {
        Self {
            slits: pairs.into_iter().collect(),
            wraps: std::collections::BTreeSet::new(),
        }
    }

    /// Every two-edge tip, in key order.
    pub(crate) fn slits(&self) -> impl Iterator<Item = (VertexKey, FaceKey)> + '_ {
        self.slits.iter().copied()
    }

    /// The face carrying a slit `vertex` is the tip of, if it is one: a
    /// two-edge tip, whose edges the reduction may part or glue. A wrap
    /// edge's tip is not one.
    pub(crate) fn face_at(&self, vertex: VertexKey) -> Option<FaceKey> {
        self.slits
            .iter()
            .find(|(v, _)| *v == vertex)
            .map(|&(_, f)| f)
    }
}

/// What [`apex_shape`] decided about a corner at a cone's apex.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ApexShape<T: Real> {
    /// The azimuth the face's sweep turns through from the next bound to
    /// its own ([`crate::sector_face::ConeApex::azimuth_from`]), as the
    /// window was decided: the whole turn `2π` where the corner is one
    /// (a strut's one edge, a wrap edge's tip), whatever the two bounds'
    /// rounding reads.
    pub window: T,
    /// Whether the window is the whole turn, decided by the corner's
    /// bounds ([`Self::window`]).
    pub whole_turn: bool,
}

/// The chord between the points a lever out along two rulings of `apex`
/// `angle` apart, decided at the corner's `arm` ([`CornerArm::decide_levered_reading`]).
fn ruling_chord<T: Decide>(
    apex: &crate::sector_face::ConeApex<T>,
    angle: T,
    arm: CornerArm<T>,
    band: Band,
) -> Result<Decided, geom_core::Escalation<ApexSectorRead>> {
    let x = (angle * T::from_f64(0.5)).sin() * apex.half_angle.sin() * T::from_f64(2.0);
    arm.decide_levered_reading(
        (ApexSectorRead::Window, ApexSectorRead::WindowStraddle),
        x,
        band,
    )
}

/// **A corner at a cone's apex, in its own geometry.**
///
/// The corner's interior is not the positive cone of its bounds: its
/// directions are the cone's rulings between them, round the axis, at
/// every width. The window is read in the face's own sweep: azimuth zero
/// along `dir_next`, increasing into the sector (the interior leaves a
/// bound along `n × b̂`, `n` the outward normal along it), to `dir_own`,
/// or the whole turn where `full_circle`.
///
/// # Errors
///
/// As [`geom_brep::sector_shape::sector_shape`]'s arm rungs; a window
/// between distinct edges whose width is not decided positive as
/// [`SectorRung::Straight`] (whether the corner folds back on itself).
fn apex_shape<T: Decide>(
    (own, next): (UnitVec3<T>, UnitVec3<T>),
    arm: CornerArm<T>,
    apex: &crate::sector_face::ConeApex<T>,
    full_circle: bool,
    band: Band,
) -> Result<ApexShape<T>, SectorFault> {
    sector_arm(arm, band)?;
    let window = if full_circle {
        T::tau()
    } else {
        let w = apex.azimuth_from(next.get(), own.get());
        let width = ruling_chord(apex, w, arm, band).map_err(|diag| straight(false, diag))?;
        if width.sign != Sign::Positive {
            return Err(straight(
                false,
                geom_core::k_stats::gate_rejection(
                    ApexSectorRead::Window,
                    width,
                    band,
                    SizedPass::Positive,
                ),
            ));
        }
        w
    };
    Ok(ApexShape {
        window,
        whole_turn: full_circle,
    })
}

fn straight(full_circle: bool, raised: geom_core::Escalation<ApexSectorRead>) -> SectorFault {
    SectorFault::Rung {
        rung: SectorRung::Straight { full_circle },
        diag: raised.erased(),
    }
}

/// [`apex_shape`], with a window that reads no width read by `bounds`
/// ([`reads_slit_tip_turn`]): at a slit's tip the face's whole turn round
/// the apex, otherwise the refusal.
///
/// # Errors
///
/// As [`apex_shape`], but for the whole turn at a slit's tip.
pub(crate) fn apex_corner_shape<T: Decide>(
    dirs: (UnitVec3<T>, UnitVec3<T>),
    arm: CornerArm<T>,
    apex: &crate::sector_face::ConeApex<T>,
    bounds: CornerBounds,
    band: Band,
) -> Result<ApexShape<T>, SectorFault> {
    let shape = |full_circle| apex_shape(dirs, arm, apex, full_circle, band);
    match shape(bounds == CornerBounds::OneEdge) {
        Err(fault) if reads_slit_tip_turn(bounds, &fault, Sign::Zero) => shape(true),
        read => read,
    }
}

/// **Whether a window at a cone's apex is not under a half-turn**: the
/// chord across the rest of the half-turn, `π − window`, not decided
/// positive. Such a window is halved ([`crate::star::Star`]): every
/// sector at an apex then spans less than a half-turn, which is what
/// makes its rulings' sides monotone between its bounds against any
/// datum with no extremum inside it.
///
/// # Errors
///
/// A reading in the band, as [`SectorRung::Straight`].
pub(crate) fn apex_over_half_turn<T: Decide>(
    apex: &crate::sector_face::ConeApex<T>,
    window: T,
    arm: CornerArm<T>,
    band: Band,
) -> Result<bool, SectorFault> {
    let rest = T::tau() * T::from_f64(0.5) - window;
    Ok(ruling_chord(apex, rest, arm, band)
        .map_err(|diag| straight(false, diag))?
        .sign
        != Sign::Positive)
}

/// **The extremal rulings of a plane through the apex strictly inside a
/// window**, in orbit order (the larger azimuth first).
///
/// Along the ruling at azimuth `φ` the plane (unit normal `across`)
/// reads `s(φ) = n·d(φ) = σ cos α (n·a) + sin α (n_r·r̂(φ))`, monotone
/// between its two extrema, the rulings along `±n_r`: the apex lane's own
/// ([`geom_brep::plane_cone_apex_extrema`]), each turned onto the face's
/// nappe. The window runs from the unit ruling `from` through `window`
/// in the face's sweep. A plane square to the axis
/// (`ApexSectorRead::Tilt`, `sin α·‖n_r‖` levered at `arm`) has none, and an
/// extremum within the band of a bound is that bound
/// (`ApexSectorRead::Window`), which reads its side already.
///
/// # Errors
///
/// A reading in the band, as [`SectorRung::Straight`].
pub(crate) fn apex_extrema_inside<T: Decide>(
    apex: &crate::sector_face::ConeApex<T>,
    (from, window): (Vec3<T>, T),
    across: Vec3<T>,
    arm: CornerArm<T>,
    band: Band,
) -> Result<Vec<Vec3<T>>, SectorFault> {
    let rung = |diag| straight(false, diag);
    let axis = apex.axis().get();
    let n_r = across - axis * across.dot(axis);
    if arm
        .decide_levered(
            (ApexSectorRead::Tilt, ApexSectorRead::TiltStraddle),
            n_r.norm() * apex.half_angle.sin(),
            band,
        )
        .map_err(rung)?
        != Sign::Positive
    {
        return Ok(Vec::new());
    }
    let [toward, away] = geom_brep::plane_cone_apex_extrema(&apex.surface(), across)
        .unwrap_or_else(|| unreachable!("an apex reading's surface is a cone"))
        .map(|g| apex.onto_nappe_of(g, from));
    let (psi_toward, psi_away) = (
        apex.azimuth_from(from, toward),
        apex.azimuth_from(from, away),
    );
    let later_first = psi_away - psi_toward;
    let mut rulings = Vec::with_capacity(2);
    for (g, psi) in [
        (
            Vec3::select(later_first, toward, away),
            psi_toward.max(psi_away),
        ),
        (
            Vec3::select(later_first, away, toward),
            psi_toward.min(psi_away),
        ),
    ] {
        let from_start = ruling_chord(apex, psi, arm, band).map_err(rung)?.sign;
        let to_end = ruling_chord(apex, window - psi, arm, band)
            .map_err(rung)?
            .sign;
        if from_start == Sign::Positive && to_end == Sign::Positive {
            rulings.push(g);
        }
    }
    Ok(rulings)
}

/// **A partner cone's extremal directions strictly inside a sector of a
/// tangent plane**: [`apex_extrema_inside`]'s question asked in the other
/// geometry. Both ask whether the datum's side turns inside the sector,
/// and they stay two readings because the sectors are two kinds.
///
/// - **At a cone's apex** the sector is the cone's fan of rulings between
///   its bounds, which span no plane. "Inside" is the ruling's azimuth
///   from the sector's start, read as the chord between rulings
///   (`ApexSectorRead::Window`).
/// - **In a tangent plane** the sector's bounds are two directions in the
///   plane of unit normal `n`, and "inside" is the sign of `(start × d)·n`
///   and of `(d × end)·n` (`WithinSectorRead::Within`).
///
/// Both are displacements at the sector's arm, levered at the same
/// length, so neither reading is the other's in another spelling. The
/// partner's extrema are the directions along the plane's trace on its
/// cone ([`geom_brep::cone_plane_apex_extrema`]), and a partner whose axis
/// lies within the band of square to the plane has none
/// (`WithinSectorRead::PartnerTilt`, `‖axis − n(axis·n)‖` at `arm`). The
/// first extremum inside is returned.
///
/// # Errors
///
/// A reading in the band, as read.
pub(crate) fn tangent_extrema_inside<T: Decide>(
    n: Vec3<T>,
    (start, end): (Vec3<T>, Vec3<T>),
    partner: &crate::sector_face::ConeApex<T>,
    arm: CornerArm<T>,
    band: Band,
) -> Result<Option<Vec3<T>>, geom_core::Escalation<WithinSectorRead>> {
    let tilt = partner.axis().get() - n * partner.axis().get().dot(n);
    if arm.decide_levered(
        (
            WithinSectorRead::PartnerTilt,
            WithinSectorRead::PartnerTiltStraddle,
        ),
        tilt.norm(),
        band,
    )? != Sign::Positive
    {
        return Ok(None);
    }
    let extrema = geom_brep::cone_plane_apex_extrema(&partner.surface(), n)
        .unwrap_or_else(|| unreachable!("an apex reading's surface is a cone"));
    for d in extrema {
        let d = d.normalize();
        let inside = |a: Vec3<T>, b: Vec3<T>| {
            arm.decide_levered(
                (WithinSectorRead::Within, WithinSectorRead::WithinStraddle),
                a.cross(b).dot(n),
                band,
            )
        };
        if inside(start, d)? == Sign::Positive && inside(d, end)? == Sign::Positive {
            return Ok(Some(d));
        }
    }
    Ok(None)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_brep::OutwardNormal;
    use geom_brep::sector_shape::{SectorShape, sector_shape};
    use geom_core::{Point3, Tol};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// The corner between two line bounds from the origin along the
    /// chords `own` and `next`: their unit directions and its arm.
    fn corner(own: Vec3<f64>, next: Vec3<f64>) -> ((UnitVec3<f64>, UnitVec3<f64>), CornerArm<f64>) {
        let o = Point3::origin();
        let reach = |v| geom_brep::EdgeReach::of_chord(o, o + v);
        (
            (UnitVec3::chord(own).0, UnitVec3::chord(next).0),
            CornerArm::of(reach(own), reach(next)),
        )
    }

    fn shape(
        own: Vec3<f64>,
        next: Vec3<f64>,
        full_circle: bool,
    ) -> Result<SectorShape<f64>, SectorFault> {
        let n = OutwardNormal::from_chart(Vec3::new(0.0, 0.0, 1.0), geom_brep::FaceSense::ALONG);
        let (dirs, arm) = corner(own, next);
        sector_shape(dirs, arm, n, full_circle, band())
    }

    /// At a cone's apex the window between a slit's two coincident
    /// rulings reads no width: between distinct edges it refuses, at a
    /// slit's tip it is the whole turn, which holds both extremal rulings
    /// of a tilted plane. A corner between two rulings apart reads the same
    /// whichever bounds it is given, so a tip's reading reaches no other
    /// corner of its face.
    #[test]
    fn an_apex_window_of_no_width_is_a_slit_tips_whole_turn() {
        let apex = crate::sector_face::ConeApex::stated(
            Point3::new(0.0, 0.0, 0.0),
            geom_core::UnitVec3::exact_z(),
            core::f64::consts::FRAC_PI_4,
            Vec3::new(1.0, 0.0, 0.0),
            geom_brep::FaceSense::ALONG,
        );
        let across = Vec3::new(0.3, 1.0, -0.2);
        let read = |own, next, bounds| {
            let (dirs, arm) = corner(own, next);
            apex_corner_shape(dirs, arm, &apex, bounds, band())
        };
        let inside = |own: Vec3<f64>, next: Vec3<f64>, shape: ApexShape<f64>| {
            apex_extrema_inside(
                &apex,
                (next.normalize(), shape.window),
                across,
                corner(own, next).1,
                band(),
            )
            .unwrap()
        };
        let ruling = Vec3::new(0.0, 1.0, 1.0);
        let refused = read(ruling, ruling, CornerBounds::Distinct)
            .expect_err("a window of no width between distinct edges");
        assert!(
            matches!(
                refused,
                SectorFault::Rung {
                    rung: SectorRung::Straight { full_circle: false },
                    ..
                }
            ),
            "the window's own rung refuses: {refused:?}"
        );
        let turn = read(ruling, ruling, CornerBounds::SlitTip).expect("the slit tip's whole turn");
        assert!(turn.whole_turn, "the tip reads its whole turn: {turn:?}");
        assert_eq!(
            inside(ruling, ruling, turn).len(),
            2,
            "both extremal rulings lie inside the turn: {turn:?}"
        );
        let apart = Vec3::new(1.0, 0.0, 1.0);
        for (own, next) in [(apart, ruling), (ruling, apart)] {
            let (distinct, tip) = (
                read(own, next, CornerBounds::Distinct).unwrap(),
                read(own, next, CornerBounds::SlitTip).unwrap(),
            );
            assert!(
                distinct.window == tip.window,
                "a corner between rulings apart reads alike under either bounds: {distinct:?} \
                 against {tip:?}"
            );
            assert_eq!(
                inside(own, next, distinct).len(),
                1,
                "one extremal ruling lies inside it"
            );
        }
    }

    /// **At a slit's tip only an agreed Zero is the whole turn.** Two
    /// rulings of a cone's apex `w` apart, `w` small, at an arm known only
    /// between 1 and 10: their window's chord reads within the band at 1
    /// and past it at 10, a straddle, which refuses at a slit's tip as
    /// between distinct edges; the same rulings coincident read Zero at
    /// both bounds, the tip's whole turn. A plane whose tilt round the
    /// apex straddles likewise reads no extremum, refused, where the
    /// bound from below alone would read none inside.
    #[test]
    fn at_a_slit_tip_a_straddle_is_no_whole_turn() {
        let band = Band::new(1e-9, 2e-9).unwrap();
        let apex = crate::sector_face::ConeApex::stated(
            Point3::new(0.0, 0.0, 0.0),
            geom_core::UnitVec3::exact_z(),
            core::f64::consts::FRAC_PI_4,
            Vec3::new(1.0, 0.0, 0.0),
            geom_brep::FaceSense::ALONG,
        );
        let arm = CornerArm::fixture(geom_brep::LeverBounds::Between {
            below: geom_core::test_support::fixture_lever(1.0),
            above: geom_core::test_support::fixture_lever(10.0),
        });
        let ruling = |u: f64| UnitVec3::squared(Vec3::new(u.cos(), u.sin(), 1.0));
        // The chord `2·sin(w/2)·sin α ≈ w/√2`: 7e-10 at 1, 7e-9 at 10.
        let w = 1e-9;
        let straddle = apex_corner_shape(
            (ruling(w), ruling(0.0)),
            arm,
            &apex,
            CornerBounds::SlitTip,
            band,
        )
        .expect_err("a straddle is no whole turn");
        assert!(
            matches!(straddle, SectorFault::Rung { rung: SectorRung::Straight { .. }, diag } if diag.predicate == Some(ApexSectorRead::WindowStraddle.erased())),
            "refused as the window's straddle: {straddle:?}"
        );
        let turn = apex_corner_shape(
            (ruling(0.0), ruling(0.0)),
            arm,
            &apex,
            CornerBounds::SlitTip,
            band,
        )
        .expect("an agreed Zero is the tip's whole turn");
        assert!(turn.whole_turn);
        // A plane tilted `s` off square to the axis: `s·sin α` within the
        // band at 1 and past it at 10.
        let s = 1e-9;
        let across = Vec3::new(s, 0.0, 1.0);
        let refused = apex_extrema_inside(
            &apex,
            (ruling(0.0).get(), core::f64::consts::PI),
            across,
            arm,
            band,
        )
        .expect_err("the tilt straddles");
        assert!(
            matches!(refused, SectorFault::Rung { diag, .. } if diag.predicate == Some(ApexSectorRead::TiltStraddle.erased())),
            "{refused:?}"
        );
    }

    /// **A rung's refusal of a definite verdict is on the frame's
    /// escalation log**, beside that verdict: the funnel mints it, so a
    /// bracket around the call holds exactly the escalation the caller
    /// receives. One row per gate — a collapsed chord at the arm rung,
    /// a spike between distinct edges at the straightness rung.
    /// **The straightness margin's sign is the recourse's polarity.** A
    /// corner whose bounds are too short to read decides `geom_brep::SectorRead::Straight`
    /// in band; the Boolean's ending offers a tighter tolerance exactly
    /// when a tighter one would decide the corner PASSING — a negative
    /// `cos θ`, a straight corner — and nothing on the spike side, where
    /// no tolerance makes it pass. Flipping the metered sign here reds
    /// this row while the ending table still reads `Negative`.
    #[test]
    fn a_straight_corner_offers_to_tighten_and_a_spike_does_not() {
        // At the least ε the straight corner's offer is withheld (its
        // ending says no tolerance decides it); the rung rows still run.
        let tightens = !test_utils::the_offer_stands_down(
            geom_core::Tol::witness().eps(),
            "a_straight_corner_offers_to_tighten_and_a_spike_does_not",
        );
        // Arm just past the escalation band, so `sin θ` and `cos θ` at
        // 45° off either axis both land in band.
        let arm = 1.2 * band().escalate();
        let next = Vec3::new(arm, 0.0, 0.0);
        for (theta_deg, offers) in [(135.0_f64, true), (45.0, false)] {
            let theta = theta_deg.to_radians();
            let own = Vec3::new(arm * theta.cos(), arm * theta.sin(), 0.0);
            let Err(SectorFault::Rung { rung, diag }) = shape(own, next, false) else {
                panic!("{theta_deg}°: an in-band corner is a rung refusal");
            };
            assert_eq!(
                rung,
                SectorRung::Straight { full_circle: false },
                "{theta_deg}°"
            );
            let text = crate::boolean::refusal_routes::BooleanDecision::Corner(rung)
                .written(&diag, Some(geom_brep::recourse::Reading::Build.into()))
                .to_string();
            assert_eq!(
                text.contains("tighten the tolerance"),
                offers && tightens,
                "{theta_deg}°: {text}"
            );
        }
    }

    /// **The anti-re-fork row, for this crate's sources.** The three
    /// sector-shape rungs are decided in `geom_brep::sector_shape` (whose
    /// own suite guards that crate), so no file's code under `topo/src`
    /// names their variants.
    #[test]
    fn the_rungs_are_decided_in_one_place() {
        let rungs =
            ["Arm", "Reflex", "Straight"].map(|rung| format!("geom_brep::SectorRead::{rung}"));
        for path in crate::source_walk::crate_sources() {
            let raw = std::fs::read_to_string(&path).expect("a readable source file");
            if !rungs
                .iter()
                .any(|name| test_utils::source::holds(&raw, name))
            {
                continue;
            }
            let code = test_utils::source::code_only(&raw);
            for name in &rungs {
                assert!(
                    !test_utils::source::holds(&code, name),
                    "{} names the sector-shape rung `{name}`: the rungs are decided in \
                     `geom_brep::sector_shape`; call it",
                    path.display()
                );
            }
        }
    }
}
