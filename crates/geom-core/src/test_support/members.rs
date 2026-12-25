//! **A box against its members**: whether a question's answer over a box,
//! and what it leaves on the record, are every member's
//! ([`crate::k_stats::ask`]). A verdict that is some answer's only trace,
//! once dropped, lets a leaf certify past a turn, so each site that asks a
//! ladder as one question is drawn against its members here.

use crate::Interval;
use crate::k_stats::Bracket;

/// A seeded generator (splitmix).
pub struct Draw(pub u64);

impl Draw {
    /// The next word.
    pub fn word(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    /// One of `of`.
    ///
    /// # Panics
    ///
    /// On an empty list.
    pub fn pick<X: Copy>(&mut self, of: &[X]) -> X {
        let Ok(at) = usize::try_from(self.word() % of.len() as u64) else {
            unreachable!("less than a length")
        };
        of[at]
    }
    /// An offset about `tol`'s band: nothing, inside the zero, in band, past
    /// it, or far, either way.
    pub fn near(&mut self, tol: crate::Tol) -> f64 {
        let eps = tol.eps();
        let sign = self.pick(&[-1.0, 1.0]);
        sign * self.pick(&[0.0, 0.0, 0.3 * eps, 5.0 * eps, 30.0 * eps, 1e-3, 0.7])
    }
}

/// What a run of trials came to.
#[derive(Debug, Default)]
pub struct Tally {
    /// Boxes that answered with no escalation.
    pub answered: usize,
    /// Of those, the ones a member's record parts from.
    pub parted: usize,
    /// Of those, the ones a member answers otherwise.
    pub wrong: usize,
    /// Of those, the ones a member refuses.
    pub refused: usize,
    /// Of the refused, the ones whose middle member, the witness, leaves the
    /// box's record: they certify.
    pub certified_past_a_refusal: usize,
    /// REVIEW: a member answers with an escalation left.
    pub member_escalated: usize,
    /// The first of each, to read.
    pub shown: Vec<String>,
}

impl Tally {
    /// **The site's claim**: of at least `least` boxes that answered, no
    /// member answers otherwise, refuses, or leaves another record.
    ///
    /// # Panics
    ///
    /// Where one does, or where fewer boxes answered.
    #[track_caller]
    pub fn holds(&self, site: &str, least: usize) {
        assert!(self.answered >= least, "{site}: {self:?}");
        assert_eq!(
            (self.wrong, self.refused, self.parted),
            (0, 0, 0),
            "{site}: {:?}",
            self.shown
        );
    }
}

/// **One box against nine of its members**: `over` reads the box
/// `[-half, half]` of the pose's one parameter, and `member` a point of it.
/// Counted where the box answers with no escalation left, which is what a
/// leaf certifies on.
pub fn trial<O: PartialEq + core::fmt::Debug>(
    tally: &mut Tally,
    half: f64,
    over: impl FnOnce(Interval) -> Option<O>,
    member: impl Fn(f64) -> Option<O>,
    what: impl Fn() -> String,
) {
    let bracket = Bracket::open();
    let got = over(Interval::from_bounds(-half, half));
    let log = bracket.finish();
    let (Some(got), true) = (got, log.escalations.is_empty()) else {
        return;
    };
    tally.answered += 1;
    let (mut parted, mut wrong, mut refused, mut first) = (false, false, false, None);
    let mut witnessed = false;
    // REVIEW: DENSE adds the places where a reading c + k p turns: c and the
    // band's edges each from the draw's own set.
    let mut at: Vec<(i32, f64)> = (-4..=4).map(|k| (k, half * f64::from(k) / 4.0)).collect();
    if std::env::var("DENSE").is_ok() {
        let eps = crate::Tol::witness().eps();
        let mut n = 100;
        for c in [0.0, 0.3 * eps, 5.0 * eps, 30.0 * eps, 1e-3] {
            for e in [0.0, 0.5 * eps, 0.999 * eps, 1.001 * eps, 5.0 * eps, 9.99 * eps, 10.01 * eps, 20.0 * eps] {
                for (s, t) in [(1.0, 1.0), (1.0, -1.0), (-1.0, 1.0), (-1.0, -1.0)] {
                    let p: f64 = s * c + t * e;
                    if p.abs() <= half {
                        at.push((n, p));
                        n += 1;
                    }
                }
            }
        }
    }
    let mut esc = false;
    for (k, p) in at {
        let bracket = Bracket::open();
        let one = member(p);
        let own = bracket.finish();
        esc |= one.is_some() && !own.escalations.is_empty();
        witnessed |= k == 0 && one.as_ref() == Some(&got) && own.verdicts == log.verdicts;
        refused |= one.is_none();
        wrong |= one.as_ref().is_some_and(|one| *one != got);
        parted |= one.is_some() && own.verdicts != log.verdicts;
        if (wrong || parted || refused) && first.is_none() {
            first = Some(format!(
                "{} at {k}: {got:?} {:?} / {one:?} {:?}",
                what(),
                log.verdicts,
                own.verdicts
            ));
        }
    }
    tally.member_escalated += usize::from(esc);
    if tally.shown.len() < 3 {
        tally.shown.extend(first);
    }
    tally.parted += usize::from(parted);
    tally.wrong += usize::from(wrong);
    tally.refused += usize::from(refused);
    tally.certified_past_a_refusal += usize::from(refused && witnessed);
}
