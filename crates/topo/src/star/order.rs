//! **The germs' order round a vertex, the one door** (`star`'s module
//! docs, "The germs' order"): unit directions in one plane, ordered
//! clockwise about its normal, every reading levered as a distance, and
//! every tie the caller's.

use geom_core::decision::Escalation;
use geom_core::{Band, Decide, Decided, Lever, Margin, NonzeroSign, Sign, SizedPass, Vec3};

use super::Leaned;

geom_core::decisions! {
    /// How germs are ordered about a direction.
    pub enum GermOrderRead {
        /// Which half-turn a germ is in.
        Side,
        /// Which of two germs in one half-turn comes first.
        Order,
        /// Two directions on one line point one way.
        Sense,
    }
}

/// **Why the order refuses** ([`before`], [`germ_order`]); each verb maps
/// it into its own error by the reading that refused.
///
/// - `Side` or `Order`: it reads in the band, or reads zero where nothing
///   orders the tie, or the zeros read do not agree (two germs each along
///   the first and opposite each other). The germs coincide to the
///   tolerance.
/// - `Sense`: two directions on one line whose sense reads in the band.
pub(crate) type OrderRefusal = Escalation<GermOrderRead>;

/// **A reading of two directions' sides, foreshortened by their leans**:
/// `x · min(lean₀, lean₁)` ([`Leaned`]), a pure number. Its caller
/// levers it at the sector's arm, which is the metering arm, not a read
/// of anything this factor changes.
///
/// A unit face line is steeper than its faces' own tilt: a tilt `δ` of
/// either face, a displacement `δ·L ≤ zero` at the reach `L` it governs,
/// turns their line in the reading's plane by up to `δ / sin φ`. A side
/// read at `lever` therefore carries noise up to
/// `lever · (δ₀ / s₀ + δ₁ / s₁)`, `sᵢ` each direction's lean (an edge's
/// `δ` its own departure, its lean 1). Levered at `lever · min(s₀, s₁)`
/// that noise is at most `lever · (δ₀ + δ₁)`: the two directions' own
/// tolerances, whatever the faces' angle. One direction tilted within
/// the zero therefore decides as the upright pose; two tilted the same
/// way can add past it, as they do between two edges. Against an edge
/// lying in the reading's plane, the reading is the edge's far end's
/// offset from the face line's other face; an edge off that plane adds
/// its own departure, foreshortened by `cos φ` (`boolean::sectors::rays_within`).
pub(crate) fn leaned<T: geom_core::Real>(x: T, (l0, l1): (T, T)) -> T {
    x * l0.min(l1)
}

/// Whether two directions read parallel point the same way (`true`) or
/// opposite ways, their cosine levered at `arm` (`GermOrderRead::Sense`). A
/// decided zero is returned with its margin, as the in-band reading is:
/// both say the arm is too short to tell.
///
/// # Errors
///
/// The reading's zero or band.
pub(crate) fn same_sense<T: Decide>(
    u: Vec3<T>,
    v: Vec3<T>,
    arm: Lever<T>,
    band: Band,
) -> Result<bool, OrderRefusal> {
    crate::validate::decide_nonzero(GermOrderRead::Sense, Margin::levered(u.dot(v), arm), band)
        .map(|sign| sign == NonzeroSign::Positive)
}

/// **Two germs whose sine reads zero** ([`order_sine`]): on one line, as far as
/// their leans let it be read. That is an answer, and stands on the record as one.
/// Where nothing orders the two it is a refusal, and [`Self::refuse`] puts that on
/// the record too.
#[derive(Debug)]
pub(crate) struct OneLine {
    name: GermOrderRead,
    read: Decided,
    band: Band,
}

impl OneLine {
    /// **The refusal of two germs that coincide to the tolerance**, which this puts
    /// on the record: asked once, and only where nothing orders the two.
    pub(crate) fn refuse(&self) -> OrderRefusal {
        geom_core::k_stats::gate_rejection(self.name, self.read, self.band, SizedPass::NonZero)
    }

    /// **The two germs' order by the caller's `tie` rule**, and the refusal
    /// ([`Self::refuse`]) wherever it gives none.
    ///
    /// # Errors
    ///
    /// The refusal as `fault` has it, where the rule says nothing or reads zero;
    /// the rule's own, with the refusal on the record beside it.
    pub(crate) fn ordered_by<E>(
        &self,
        tie: Result<Option<Sign>, E>,
        fault: impl FnOnce(OrderRefusal) -> E,
    ) -> Result<NonzeroSign, E> {
        match tie {
            Ok(Some(Sign::Negative)) => Ok(NonzeroSign::Negative),
            Ok(Some(Sign::Positive)) => Ok(NonzeroSign::Positive),
            Ok(Some(Sign::Zero) | None) => Err(fault(self.refuse())),
            Err(why) => {
                let _ = self.refuse();
                Err(why)
            }
        }
    }
}

/// Two germs' turn: off each other's line (the sign of `(g₀ × g₁)·n`) or on one
/// line, decided so.
#[derive(Debug)]
pub(crate) enum Turn {
    /// `Negative` where `g₁` follows `g₀` clockwise about `n`.
    Off(NonzeroSign),
    /// On one line, along each other or opposite: no reading of the turn says
    /// which.
    OnOneLine(OneLine),
}

/// **The order's one sine**: `(g × h)·n` under `name`, one of
/// [`GermOrderRead::Side`] and [`GermOrderRead::Order`], levered at `arm`
/// and the two directions' smaller lean ([`leaned`]).
///
/// # Errors
///
/// The reading in the band.
fn order_sine<T: Decide>(
    name: GermOrderRead,
    (g, h): (Leaned<T>, Leaned<T>),
    normal: Vec3<T>,
    arm: Lever<T>,
    band: Band,
) -> Result<Turn, OrderRefusal> {
    let leaned = Margin::levered(
        leaned(g.dir.cross(h.dir).dot(normal), (g.lean, h.lean)),
        arm,
    );
    let read = crate::validate::decide_reported(name, leaned, band)?;
    Ok(match read.sign.nonzero() {
        Some(sign) => Turn::Off(sign),
        None => Turn::OnOneLine(OneLine { name, read, band }),
    })
}

/// Where germ `h` lies from germ `g` about the normal (`germ_side`).
enum Place {
    /// Off `g`'s line: the sign of `(g × h)·n`.
    Off(NonzeroSign),
    /// Along `g`'s direction, decided so.
    Along(OneLine),
    /// Along the ray opposite `g`.
    Opposite,
}

/// [`order_sine`] under `germ_side`, a zero placed by its sense.
fn place<T: Decide>(
    gh: (Leaned<T>, Leaned<T>),
    normal: Vec3<T>,
    arm: Lever<T>,
    band: Band,
) -> Result<Place, OrderRefusal> {
    match order_sine(GermOrderRead::Side, gh, normal, arm, band)? {
        Turn::Off(sign) => Ok(Place::Off(sign)),
        Turn::OnOneLine(line) => Ok(if same_sense(gh.0.dir, gh.1.dir, arm, band)? {
            Place::Along(line)
        } else {
            Place::Opposite
        }),
    }
}

/// **How `g₁` turns from `g₀` about `normal`** ([`order_sine`] under
/// `germ_order`). Two germs that it puts on one line are the caller's tie
/// ([`Turn::OnOneLine`]): it reads no sense, and the caller's two lie in one
/// half-turn or in one convex sector, where they are not opposite.
///
/// # Errors
///
/// [`order_sine`]'s.
pub(crate) fn turn<T: Decide>(
    germs: (Leaned<T>, Leaned<T>),
    normal: Vec3<T>,
    arm: Lever<T>,
    band: Band,
) -> Result<Turn, OrderRefusal> {
    order_sine(GermOrderRead::Order, germs, normal, arm, band)
}

/// **Whether `germs.0` comes before `germs.1` clockwise about `normal`
/// from `e`**, the order's one comparison.
///
/// Each germ is first placed in its half-turn by its side of `e`,
/// `(g × e)·n` (`germ_side`, levered at `e`'s `reach`): the near
/// half-turn `[0, π)` reads positive, the far one `[π, 2π)` negative, and
/// a germ on `e`'s line is placed by its sense (`GermOrderRead::Sense`: along
/// `e`, angle 0, near; against it, π, far). A germ in the near half-turn
/// comes first. Within one half-turn the earlier germ is the one the
/// other follows clockwise, `(g₀ × g₁)·n < 0` ([`turn`], at `arm`).
/// Every reading is [`order_sine`]: levered as a distance and by the smaller
/// lean of the directions it reads; a sine is linear in the spacing at
/// every angle, where a cosine is flat beside 0 and π. Two germs along
/// one direction are the caller's `tie`: the sign of `(g₀ × g₁)·n` one
/// order down (`geom_brep::tied_germ_turn`), or `None` where nothing
/// orders them, which refuses with the first-order reading.
///
/// # Errors
///
/// [`OrderRefusal`], and the tie's own.
pub(crate) fn before<T: Decide, E>(
    (e, reach): (Leaned<T>, Lever<T>),
    normal: Vec3<T>,
    germs: (Leaned<T>, Leaned<T>),
    arm: Lever<T>,
    tie: impl FnOnce() -> Result<Option<Sign>, E>,
    fault: impl Fn(OrderRefusal) -> E,
    band: Band,
) -> Result<bool, E> {
    let far = |g: Leaned<T>| -> Result<bool, OrderRefusal> {
        Ok(match place((g, e), normal, reach, band)? {
            Place::Off(sign) => sign == NonzeroSign::Negative,
            Place::Along(_) => false,
            Place::Opposite => true,
        })
    };
    let (far0, far1) = (far(germs.0).map_err(&fault)?, far(germs.1).map_err(&fault)?);
    if far0 != far1 {
        return Ok(far1);
    }
    match turn(germs, normal, arm, band).map_err(&fault)? {
        Turn::Off(sign) => Ok(sign == NonzeroSign::Negative),
        Turn::OnOneLine(line) => Ok(line.ordered_by(tie(), &fault)? == NonzeroSign::Negative),
    }
}

/// The caller's two tie rules ([`germ_order`]).
pub(crate) struct Ties<A, P> {
    /// Of germs `i` and `j` read along one direction (the reading's
    /// zero), whether `i` comes after `j` clockwise.
    pub along: A,
    /// Two germs off the first's line tied in one half-turn: the sign of
    /// `(gᵢ × gⱼ)·n` one order down at the arm, or `None`
    /// ([`before`]'s `tie`).
    pub pair: P,
}

/// **The germs' cyclic order**: indices into `germs` (each a direction
/// and its arm), clockwise about `normal` from `germs[0]`. Every
/// comparison is [`before`]'s from `germs[0]`, levered at the shortest of
/// its three germs' arms. A germ along `germs[0]` has no place before or
/// after it at first order, so each germ's side of `germs[0]` is read
/// first at every arm a reading of it uses: in band with its sense along,
/// it refuses as the germs' coincidence rather than stand at `germs[0]`,
/// unless the reading decides it along; then the caller's `along` tie
/// places it just after `germs[0]` or, a full turn round, just before.
/// Two germs each decided along `germs[0]` that read opposite each other
/// coincide to the tolerance, and refuse so.
///
/// # Errors
///
/// [`OrderRefusal`], and the ties' own.
pub(crate) fn germ_order<T: Decide, E, A, P>(
    germs: &[(Leaned<T>, Lever<T>)],
    normal: Vec3<T>,
    ties: Ties<A, P>,
    fault: impl Fn(OrderRefusal) -> E,
    band: Band,
) -> Result<Vec<usize>, E>
where
    A: FnMut(usize, usize, &OneLine) -> Result<bool, E>,
    P: Fn(usize, usize, Lever<T>) -> Result<Option<Sign>, E>,
{
    let Ties {
        along: mut after,
        pair,
    } = ties;
    let Some(&(from, from_arm)) = germs.first() else {
        return Ok(Vec::new());
    };
    let side =
        |i: usize, j: usize, arm: Lever<T>| place((germs[i].0, germs[j].0), normal, arm, band);
    let along = |i: usize, j: usize, arm: Lever<T>| -> Result<Option<OneLine>, OrderRefusal> {
        Ok(match side(i, j, arm)? {
            Place::Along(line) => Some(line),
            Place::Off(_) | Place::Opposite => None,
        })
    };
    // A germ off `germs[0]`'s line at one arm is off it at every arm a
    // comparison of it uses.
    let apart = |g: Leaned<T>, arm: Lever<T>| -> Result<(), OrderRefusal> {
        match order_sine(GermOrderRead::Side, (g, from), normal, arm, band)? {
            Turn::OnOneLine(line) if same_sense(g.dir, from.dir, arm, band)? => Err(line.refuse()),
            _ => Ok(()),
        }
    };
    // `order` holds the germs strictly off `germs[0]`'s direction; a
    // germ along it stands just after it (`head`) or, a full turn
    // round, just before it (`tail`), each in its own order.
    let (mut order, mut head, mut tail): (Vec<usize>, Vec<usize>, Vec<usize>) =
        (vec![0], Vec::new(), Vec::new());
    for (i, &(g, g_arm)) in germs.iter().enumerate().skip(1) {
        if let Some(line) = along(i, 0, from_arm.min(g_arm)).map_err(&fault)? {
            let ray = if after(0, i, &line)? {
                &mut tail
            } else {
                &mut head
            };
            let mut at = ray.len();
            for (slot, &j) in ray.iter().enumerate() {
                // Two germs each along `germs[0]` may still read apart.
                let later = match side(i, j, g_arm.min(germs[j].1)).map_err(&fault)? {
                    Place::Along(line) => after(i, j, &line)?,
                    Place::Off(sign) => sign == NonzeroSign::Positive,
                    Place::Opposite => return Err(fault(line.refuse())),
                };
                if !later {
                    at = slot;
                    break;
                }
            }
            ray.insert(at, i);
            continue;
        }
        apart(g, from_arm.min(g_arm)).map_err(&fault)?;
        let mut at = order.len();
        for (slot, &j) in order.iter().enumerate().skip(1) {
            let (h, h_arm) = germs[j];
            let arm = from_arm.min(g_arm).min(h_arm);
            if let Some(line) = along(i, j, g_arm.min(h_arm)).map_err(&fault)? {
                if !after(i, j, &line)? {
                    at = slot;
                    break;
                }
                continue;
            }
            apart(g, arm).map_err(&fault)?;
            apart(h, arm).map_err(&fault)?;
            if before(
                (from, arm),
                normal,
                (g, h),
                arm,
                || pair(i, j, arm),
                &fault,
                band,
            )? {
                at = slot;
                break;
            }
        }
        order.insert(at, i);
    }
    Ok([&order[..1], &head, &order[1..], &tail].concat())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    /// **Germs whose leaned zeros disagree refuse typed, never panic** (the
    /// FULL review's probe on PR 6871): germs at 0°, ±60° and 180°, each a
    /// face line leaning `1e-7` or `1e-6`, at arm `1e-3`. Levered by their
    /// lean the sines between them read zero, so the ±60° germs read along
    /// `germs[0]`, as the lean doctrine reads a face line within its
    /// faces' tolerance, and opposite each other: the zeros do not agree,
    /// and the order refuses as the germs' coincidence.
    #[test]
    fn germs_far_apart_on_steep_face_lines_refuse_as_coincident() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let n = Vec3::new(0.0, 0.0, 1.0_f64);
        let at = |deg: f64, lean: f64| {
            let t = deg.to_radians();
            (
                Leaned {
                    dir: Vec3::new(t.cos(), t.sin(), 0.0),
                    lean,
                },
                geom_core::test_support::fixture_lever(1e-3),
            )
        };
        for lean in [1e-7, 1e-6] {
            let germs = [
                at(0.0, lean),
                at(60.0, lean),
                at(-60.0, lean),
                at(180.0, lean),
            ];
            let got = germ_order(
                &germs,
                n,
                Ties {
                    along: |_, _, _: &OneLine| Ok::<_, OrderRefusal>(false),
                    pair: |_, _, _| Ok(None),
                },
                |f| f,
                band,
            );
            assert!(
                matches!(got, Err(why) if why.decision() != GermOrderRead::Sense),
                "lean {lean}: the far-apart germs refuse as coincident, got {got:?}"
            );
        }
        // Upright, the same germs order: 0°, then clockwise −60°, 180°, 60°.
        let germs = [at(0.0, 1.0), at(60.0, 1.0), at(-60.0, 1.0), at(180.0, 1.0)];
        let got = germ_order(
            &germs,
            n,
            Ties {
                along: |_, _, _: &OneLine| Ok::<_, OrderRefusal>(false),
                pair: |_, _, _| Ok(None),
            },
            |f| f,
            band,
        )
        .unwrap();
        assert_eq!(got, vec![0, 2, 3, 1], "upright germs order clockwise");
    }

    /// **Opposite germs leave nothing open, and germs that nothing orders
    /// refuse.** Four germs, two pairs of them opposite each other, order with
    /// each zero sine on the record as an answer. Two germs along one direction
    /// refuse by the zero that found them so, and the refusal is on the record
    /// once. Red where a zero is asked to be a side.
    #[test]
    fn opposite_germs_order_with_nothing_left_open() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let n = Vec3::new(0.0, 0.0, 1.0_f64);
        let order = |degrees: &[f64]| {
            let germs: Vec<_> = degrees
                .iter()
                .map(|t| t.to_radians())
                .map(|t| {
                    let dir = Vec3::new(t.cos(), t.sin(), 0.0);
                    let arm = geom_core::test_support::fixture_lever(1.0);
                    (Leaned { dir, lean: 1.0 }, arm)
                })
                .collect();
            let ties = Ties {
                along: |_, _, line: &OneLine| Err::<bool, _>(line.refuse()),
                pair: |_, _, _| Ok(None),
            };
            let (got, run) =
                geom_core::k_stats::detached(|| germ_order(&germs, n, ties, |f| f, band));
            (got, run.recorded().escalations.len())
        };
        let (got, open) = order(&[0.0, 90.0, 180.0, 270.0]);
        assert_eq!(got.unwrap(), vec![0, 3, 2, 1], "clockwise");
        assert_eq!(open, 0, "opposite germs are an answer");
        let (got, open) = order(&[0.0, 90.0, 0.0]);
        let why = got.unwrap_err();
        assert_eq!(why.decision(), GermOrderRead::Side);
        assert_eq!(why.source().margin.rejected_sign(), Some(Sign::Zero));
        assert_eq!(open, 1, "one refusal, once");
    }

    /// **A box of germs is opposite where every member is.** The third germ
    /// stands `off` the ray opposite the first. Within the zero the box orders
    /// with nothing open, as its members do; one that is within it at some
    /// members only is left open.
    #[test]
    fn a_box_that_is_opposite_at_some_members_stays_open() {
        use geom_core::{Interval, Real};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let order = |lo: f64, hi: f64| {
            let k = Interval::from_f64;
            let n = Vec3::new(k(0.0), k(0.0), k(1.0));
            let off = Interval::from_bounds(lo, hi);
            let arm = geom_core::test_support::fixture_lever(k(1.0));
            let germs = [
                Vec3::new(k(1.0), k(0.0), k(0.0)),
                Vec3::new(k(0.0), k(1.0), k(0.0)),
                Vec3::new(k(-1.0), off, k(0.0)),
            ]
            .map(|dir| (Leaned { dir, lean: k(1.0) }, arm));
            let ties = Ties {
                along: |_, _, line: &OneLine| Err::<bool, _>(line.refuse()),
                pair: |_, _, _| Ok(None),
            };
            let (got, run) =
                geom_core::k_stats::detached(|| germ_order(&germs, n, ties, |f| f, band));
            (got, run.recorded().escalations.len())
        };
        let (got, open) = order(-5e-10, 5e-10);
        assert_eq!(
            (got.unwrap(), open),
            (vec![0, 2, 1], 0),
            "opposite throughout"
        );
        for (lo, hi) in [(0.0, 5e-9), (0.0, 1e-6), (-1e-6, 1e-6)] {
            let (got, open) = order(lo, hi);
            assert!(got.is_err() && open > 0, "{lo:e} to {hi:e}: {got:?}");
        }
    }
}
