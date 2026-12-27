//! **Where a pair's section is searched** ([`SectionDomain`]), apart from
//! the region its pose is levered at.
//!
//! A ruled pair's section (two cylinders, a cone and a cylinder, two
//! cones) is counted by the ruling sweep and marched inside one ball. The
//! ball a caller asks for its section over is its operation's region, and
//! the pose's angles are levered there.
//!
//! **A caller that asks for the section near one edge lists it over a ball
//! wider than the edge's own** ([`widths_past_an_edge`]), and the pose's
//! levers stay the edge's. The edge touches its own ball's sphere, at its
//! ends or its farthest points, and that sphere cuts the section there:
//!
//! - a cell of the sweep can lie in the band along the sphere whatever its
//!   width, where the edge is a whole loop, or an arc whose loop runs close
//!   to the sphere past the arc's ends. Which side of the sphere the section
//!   is on is then undecided;
//! - a march fits its curve most loosely beside a cut, so a carrier cut at
//!   the edge's own end is loosest on the edge, by more than the band where
//!   the surfaces cross at a small angle, or the edge is short beside the
//!   march's step.
//!
//! **Where a ball leaves a cell undecided the next wider one is asked**
//! ([`read_widening`]), and so it is where a carrier's cut falls within a
//! span of its fit of the edge ([`clears_its_cuts`]). The sphere is not
//! geometry, so neither reading says anything about the section. Where no
//! wider ball answers, the edge's own does ([`read_past_an_edge`]). That is
//! no retry: each ball is another question, whose answer is proved whole on
//! its own, and neither a refusal that a ball does decide nor a miss of the
//! printed edge is asked again. `geom-brep`'s "nothing is retried" is about
//! the locus certificate, which halves its spans until one rule stops it.
//!
//! **A spline wall's section takes no ball**: its two charts bound it, and it
//! is marched from a point of the edge. The place of that point is the
//! caller's choice as a ball is, so a march whose step lands in the band is
//! asked from the next of [`seed_shares`].
//!
//! **A curve read over a wider ball is the one a narrower ball holds.** The
//! two surfaces alone fix the section, and a ball only says which of it is
//! listed; the march certifies each component within the band of both
//! surfaces over its whole length, whichever ball it was found in. Two
//! marches of one curve differ, then, as two fits of it at the band do. A
//! wider ball can list more components, and so what the caller asks of the
//! list is still read on the edge: import takes the one component that the
//! edge's printed middle lies on, and refuses where two are in contention.
//! It then holds the printed edge to the carrier at the file's band over
//! the edge's own span, and certifies the built edge on both surfaces at
//! the run's band.
//!
//! How far past the edge the ball must reach is not a width of the band.
//! Beside a branch point of the sweep a cell's meetings are enclosed only
//! to about the root of the band times the loop's size, some hundreds of
//! bands. The widths are therefore shares of the ball's radius.

use geom_core::ladder::{Answering, Climb, Rung, climb};
use geom_core::{Indeterminate, Point3, Real};

use crate::ExtentBall;
use crate::pair_section::RulingRead;

/// **The ball a pair's section is swept and marched in** (module docs):
/// what the section is listed over and cut by. It gives no lever, so no
/// pose reading can take its size: [`crate::ExtentBall`] is the type that
/// does, and the region a pose is decided over stays one.
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub struct SectionDomain<T: Real> {
    center: Point3<T>,
    radius: T,
}

impl<T: Real> SectionDomain<T> {
    /// The region itself, which every caller but one that widens reads
    /// its section over.
    #[must_use]
    pub fn own(region: ExtentBall<T>) -> Self {
        Self {
            center: region.center(),
            radius: region.radius(),
        }
    }

    /// The ball about `region`'s centre `wide` times its radius.
    #[must_use]
    pub fn wider(region: ExtentBall<T>, wide: T) -> Self {
        Self {
            center: region.center(),
            radius: region.radius() * wide,
        }
    }

    /// The ball's centre.
    #[must_use]
    pub fn center(self) -> Point3<T> {
        self.center
    }

    /// The ball's radius.
    #[must_use]
    pub fn radius(self) -> T {
        self.radius
    }
}

/// **The widths a section is read over, in turn** ([`read_widening`]): the
/// ball asked for, then wider ones.
#[must_use]
pub fn section_widths<T: Real>() -> [T; 4] {
    [
        T::one(),
        T::from_f64(1.25),
        T::from_f64(1.75),
        T::from_f64(3.0),
    ]
}

/// **The widths a section near an edge is read over, in turn**, times the
/// edge's own ball. The ball must not cut the section at the edge: a
/// marched carrier is loosest beside its cut, and a cell along the sphere may
/// be undecided (module docs). Whether a carrier's cut is far enough off is
/// read on the carrier ([`clears_its_cuts`]); this list says only what to
/// try. *Today's means*: the widths of [`section_widths`] past the first,
/// whose cut is always at the edge.
#[must_use]
pub fn widths_past_an_edge<T: Real>() -> [T; 3] {
    let [_, near, middle, far] = section_widths();
    [near, middle, far]
}

/// **Where on an edge a spline wall's section is marched from, in turn**
/// ([`read_widening`]), as shares of the edge's parameter: its middle, then
/// places apart from it and from the edge's ends. *Today's means*, as the
/// widths are.
#[must_use]
pub fn seed_shares<T: Real>() -> [T; 4] {
    [0.5, 0.375, 0.625, 0.25].map(T::from_f64)
}

/// Whether `source` is the ruling sweep's reading of a cell against the
/// sphere of its [`SectionDomain`], which another domain may decide. Every
/// other reading is of the two surfaces, and stands on any domain.
#[must_use]
pub fn reads_the_domain(source: &Indeterminate) -> bool {
    [
        RulingRead::Cut,
        RulingRead::CutStraddle,
        RulingRead::Monotone,
        RulingRead::MonotoneStraddle,
        RulingRead::Branch,
        RulingRead::BranchStraddle,
    ]
    .iter()
    .any(|read| source.predicate == read.erased())
}

/// Which of a ladder's balls a reading is of ([`read_widening`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Width {
    /// The first.
    First,
    /// A wider one, read because no narrower one answered.
    Wider,
    /// A wider one, read because a narrower one's answer is cut beside what
    /// is asked for ([`Standing::Cut`]).
    PastACut,
    /// The edge's own, read last ([`read_past_an_edge`]).
    Own,
}

/// What a caller makes of one ball's reading ([`read_widening`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// It answers, whatever a wider ball would read.
    Answers,
    /// It answers, and the ball cuts it beside what is asked for
    /// ([`clears_its_cuts`]): a wider ball's is taken in its place where
    /// one answers.
    Cut,
    /// It is passed over for a wider ball's.
    PassedOver,
}

/// **The first of `widths` whose reading answers**; where none does, the
/// widest that is only cut close, and else the first reading (module docs).
/// What a wider ball may be believed on is the caller's: where the first
/// ball holds all that is asked for, a wider one's refusal can be of
/// something past it, and is no answer; where the first is a guess
/// (`replace_face`'s, of where a moved edge lands), it may be one.
pub fn read_widening<T: Real, R>(
    widths: &[T],
    mut read: impl FnMut(T) -> R,
    standing: impl Fn(Width, &R) -> Standing,
) -> R {
    let mut width = Width::First;
    let mut cut = None;
    let climbed = climb(Answering::First, widths.iter().copied(), |wide| {
        let got = read(wide);
        let stands = standing(width, &got);
        if width == Width::First {
            width = Width::Wider;
        }
        match stands {
            Standing::Answers => Rung::Answers(got),
            Standing::Cut => {
                width = Width::PastACut;
                cut = Some(got);
                Rung::Passes
            }
            Standing::PassedOver => Rung::InBand(got),
        }
    });
    match (climbed, cut) {
        (Climb::Answered { answer: got, .. }, _)
        | (Climb::Undecided(_) | Climb::Passed, Some(got))
        | (Climb::Undecided(got), None) => got,
        (Climb::Passed, None) => {
            unreachable!("a reading answers or is kept, and there is a width")
        }
    }
}

/// **A section near an edge, read past the edge** ([`read_widening`] over
/// [`widths_past_an_edge`]), and over the edge's own ball where no wider one
/// answers. That ball holds the edge and least besides, so what refuses a
/// wider one can lie past the edge: two walls that run toward a tangency
/// there, whose branch does not certify. The section it cuts at the edge's
/// end is then the answer there is, and the caller's own checks hold it.
pub fn read_past_an_edge<T: Real, R>(
    mut read: impl FnMut(T) -> R,
    standing: impl Fn(Width, &R) -> Standing,
) -> R {
    let stood = core::cell::Cell::new(false);
    let got = read_widening(&widths_past_an_edge(), &mut read, |width, got| {
        let stands = standing(width, got);
        stood.set(stood.get() || stands != Standing::PassedOver);
        stands
    });
    if stood.get() {
        return got;
    }
    let own = read(T::one());
    match standing(Width::Own, &own) {
        Standing::PassedOver => got,
        Standing::Answers | Standing::Cut => own,
    }
}

/// **Whether a marched branch stands clear of its cuts between `t0` and
/// `t1`**: a whole span of its fit lies between them and each of its ends.
/// The fit's first span and its last cover two gaps between samples where
/// the others cover one, with no sample's condition past the end to hold
/// them, so the curve stands tens of times farther off the section there
/// than one span in.
#[must_use]
pub fn clears_its_cuts(branch: &geom::NurbsCurve3<f64>, (t0, t1): (f64, f64)) -> bool {
    let knots = branch.knot_values().values();
    let (lo, hi) = branch.domain();
    let (from, to) = (t0.min(t1), t0.max(t1));
    // The knots stand in order, so one inside is the end of a whole span.
    let past_the_first = knots.iter().any(|&k| lo < k && k <= from);
    past_the_first && knots.iter().any(|&k| to <= k && k < hi)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::{Reach, SectionError, SectionRead, SsiLane};
    use geom::{Curve3, Surface};
    use geom_core::{Band, Tol, Vec3};

    /// Three pairs of walls across each other, each meeting in two loops: a
    /// rod about `y` and a thinner one, a taper about `y` and a rod, and the
    /// taper and a slenderer one.
    fn walls() -> [(&'static str, Surface<f64>, Surface<f64>); 3] {
        let (x, y) = (Vec3::unit_x(), Vec3::unit_y());
        let rod = |at: Point3<f64>, (axis, u): (Vec3<f64>, Vec3<f64>), r: f64| Surface::Cylinder {
            frame: geom::Frame::new(at, axis, u),
            radius: geom::Radius::fixture(r, Tol::witness()),
        };
        // The cone along `axis` whose radius falls by `fall` a unit of it, to
        // its apex.
        let taper = |apex: Point3<f64>, (axis, u): (Vec3<f64>, Vec3<f64>), fall: f64| {
            Surface::Cone(geom::Cone::at_apex(
                geom::Frame::new(apex, axis, u),
                geom::ConeSlope::fixture_half_angle(fall.atan()),
            ))
        };
        let thick = taper(Point3::new(0.0, 5.0, 0.0), (y, x), 0.1);
        [
            (
                "rods",
                rod(Point3::origin(), (y, x), 0.5),
                rod(Point3::new(0.0, 0.0, 0.1), (x, y), 0.3),
            ),
            (
                "a taper and a rod",
                thick.clone(),
                rod(Point3::new(0.0, 0.0, 0.15), (x, y), 0.2),
            ),
            (
                "tapers",
                thick,
                taper(Point3::new(3.0, 0.0, 0.0), (x, y), 0.2 / 3.0),
            ),
        ]
    }

    /// The section's marched carriers over `domain`.
    fn carriers(
        (a, b): (&Surface<f64>, &Surface<f64>),
        (region, domain): (ExtentBall<f64>, SectionDomain<f64>),
        band: Band,
    ) -> Read {
        let march = Some(SsiLane::marched());
        match crate::pair_section_over(a, b, (region, domain), march, band)? {
            SectionRead::Built(section) => Ok(section
                .carry(march, band)
                .expect("the section is carried")
                .components()
                .iter()
                .map(|c| c.carrier().curve().clone())
                .collect()),
            SectionRead::Elsewhere(door) => panic!("no closed form: {door:?}"),
        }
    }

    /// How far the loop `a` stands from the loop `b`, at 16 of its points:
    /// each point's nearest on `b`, of 256 and then by halving.
    fn loop_gap(a: &Curve3<f64>, b: &Curve3<f64>) -> f64 {
        let turn = |c: &Curve3<f64>| c.period().expect("a loop").length();
        let step = turn(b) / 256.0;
        let nearest = |p: Point3<f64>| {
            let off = |t: f64| (b.eval(t) - p).norm();
            let mut at = (0..256)
                .map(|j| f64::from(j) * step)
                .min_by(|s, t| off(*s).total_cmp(&off(*t)))
                .expect("256 points");
            let mut by = step;
            for _ in 0..40 {
                by *= 0.6;
                for t in [at - by, at + by] {
                    if off(t) < off(at) {
                        at = t;
                    }
                }
            }
            off(at)
        };
        (0..16)
            .map(|k| nearest(a.eval(turn(a) * f64::from(k) / 16.0)))
            .fold(0.0, f64::max)
    }

    /// What a section's marched carriers over one ball are.
    type Read = Result<Vec<Curve3<f64>>, SectionError>;

    /// A loop, and what it reads as over each width.
    type LoopRead = (Curve3<f64>, Vec<(f64, Read)>);

    /// Each loop of `(a, b)`'s section, and its readings over its own ball
    /// and wider ones.
    fn loops_read((a, b): (&Surface<f64>, &Surface<f64>), band: Band) -> Vec<LoopRead> {
        let whole = ExtentBall::fixture(Point3::origin(), 2.0);
        let read = |region, domain| carriers((a, b), (region, domain), band);
        let loops = read(whole, whole.into()).unwrap();
        assert_eq!(loops.len(), 2);
        loops
            .into_iter()
            .map(|edge| {
                let turn = edge.period().expect("a loop").length();
                let region = Reach::of_span(&edge, (0.0, turn)).unwrap().ball();
                let over = |wide| (wide, read(region, SectionDomain::wider(region, wide)));
                let read = section_widths().map(over).into();
                (edge, read)
            })
            .collect()
    }

    /// **A loop read over its own ball and over a wider one is one loop**,
    /// to the band, wherever both are read; and a loop no ball reads is
    /// undecided for the ball's sphere alone.
    #[test]
    fn a_loop_is_the_same_over_its_own_ball_and_a_wider_one() {
        for eps in [1e-8, 1e-6, 3e-6] {
            let band = Band::new(eps, 10.0 * eps).unwrap();
            for (what, a, b) in &walls() {
                for (edge, read) in loops_read((a, b), band) {
                    for (wide, read) in read {
                        let at = format!("{what} at {eps:e} over {wide}");
                        match read {
                            Ok(found) => {
                                let gap = found.iter().map(|c| loop_gap(&edge, c));
                                let gap = gap.fold(f64::INFINITY, f64::min);
                                assert!(gap <= eps, "{at}: {gap:e} apart");
                            }
                            Err(SectionError::Escalated(margin)) => {
                                assert!(reads_the_domain(&margin.reading()), "{at}: {margin:?}");
                            }
                            Err(e) => panic!("{at}: {e:?}"),
                        }
                    }
                }
            }
        }
    }

    /// **Every loop is answered over one of the balls it is asked over**, the
    /// edge's own or a wider one. Which of them answers first is the march's:
    /// a loop that runs along a ball's own sphere has a crossing in the band
    /// of it, and where its samples fall moves which ball that is.
    #[test]
    fn a_loop_is_answered_over_one_of_its_balls() {
        let band = Band::new(1e-8, 1e-7).unwrap();
        for (name, a, b) in walls() {
            for (_, read) in loops_read((&a, &b), band) {
                assert!(read.iter().any(|(_, got)| got.is_ok()), "{name}: {read:?}");
            }
        }
    }

    /// The width a ladder settles on, and the widths it asked, where each
    /// stands as `stands` says of it.
    fn climbed(stands: impl Fn(f64) -> Standing) -> (f64, Vec<f64>) {
        let mut asked = Vec::new();
        let got = read_widening(
            &section_widths(),
            |wide: f64| {
                asked.push(wide);
                wide
            },
            |width, wide| {
                let cut = section_widths()
                    .into_iter()
                    .take_while(|w| w < wide)
                    .any(|w| stands(w) == Standing::Cut);
                let expected = match cut {
                    true => Width::PastACut,
                    false if *wide == 1.0 => Width::First,
                    false => Width::Wider,
                };
                assert_eq!(width, expected);
                stands(*wide)
            },
        );
        (got, asked)
    }

    /// **A reading that answers is not asked again**; where none does, the
    /// widest of those only cut close is taken, and with none of those the
    /// first reading is what is reported.
    #[test]
    fn the_first_ball_that_answers_is_the_last_one_asked() {
        use Standing::{Answers, Cut, PassedOver};
        let all = section_widths().to_vec();
        assert_eq!(climbed(|_| Answers), (1.0, vec![1.0]));
        let late = |wide| if wide > 1.5 { Answers } else { PassedOver };
        assert_eq!(climbed(late), (1.75, vec![1.0, 1.25, 1.75]));
        let cut_then = |wide| if wide > 1.5 { Answers } else { Cut };
        assert_eq!(climbed(cut_then), (1.75, vec![1.0, 1.25, 1.75]));
        assert_eq!(climbed(|_| PassedOver), (1.0, all.clone()));
        assert_eq!(climbed(|_| Cut), (3.0, all.clone()));
        let cut_once = |wide| if wide == 1.25 { Cut } else { PassedOver };
        assert_eq!(climbed(cut_once), (1.25, all));
    }

    /// **The edge's own ball is asked last, and only where no wider one
    /// answers**; where it does not either, the first reading is what is
    /// reported.
    #[test]
    fn the_edges_own_ball_is_asked_where_no_wider_one_answers() {
        use Standing::{Answers, Cut, PassedOver};
        let asked = |stands: &dyn Fn(f64) -> Standing| {
            let mut asked = Vec::new();
            let read = |wide: f64| {
                asked.push(wide);
                wide
            };
            let got = read_past_an_edge(read, |width, wide| {
                assert_eq!(width == Width::Own, *wide == 1.0);
                stands(*wide)
            });
            (got, asked)
        };
        assert_eq!(asked(&|_| Answers), (1.25, vec![1.25]));
        assert_eq!(asked(&|_| Cut), (3.0, vec![1.25, 1.75, 3.0]));
        let whole = vec![1.25, 1.75, 3.0, 1.0];
        let own = |wide| if wide == 1.0 { Cut } else { PassedOver };
        assert_eq!(asked(&own), (1.0, whole.clone()));
        assert_eq!(asked(&|_| PassedOver), (1.25, whole));
    }

    /// **A branch stands clear of its cuts where a whole span of its fit
    /// lies past each end asked of**, whichever way it is asked.
    #[test]
    fn a_whole_span_keeps_an_edge_off_a_cut() {
        let knots = vec![0.0, 0.0, 0.0, 0.0, 0.3, 0.7, 1.0, 1.0, 1.0, 1.0];
        let control = (0..6).map(|k| Point3::new(f64::from(k), 0.0, 0.0));
        let branch = geom::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(knots, 3).unwrap(),
            control.collect(),
            vec![1.0; 6],
        )
        .unwrap();
        for (from, to, clear) in [
            (0.3, 0.7, true),
            (0.7, 0.3, true),
            (0.29, 0.6, false),
            (0.4, 0.71, false),
            (0.0, 0.5, false),
        ] {
            assert_eq!(clears_its_cuts(&branch, (from, to)), clear, "{from} {to}");
        }
    }
}
