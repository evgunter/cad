//! **A box against its members**: whether a question's answer over a box,
//! and what it leaves on the record, are every member's
//! ([`crate::k_stats::ask`]). A verdict that is some answer's only trace,
//! once dropped, lets a leaf certify past a turn, so each site that asks a
//! ladder as one question draws poses of it and reads them through
//! [`trial`], in rows beside the site.

use super::fixture;
use crate::k_stats::Bracket;
use crate::{Band, Decide, Interval, Tol};

/// A place that moves with a box's one parameter: `at + c + k p`.
pub type Off = (f64, f64, f64);

/// Where `place` stands at the parameter `p`.
pub fn off<T: Decide>(p: T, (at, c, k): Off) -> T {
    fixture::<T>(at) + fixture::<T>(c) + fixture::<T>(k) * p
}

/// The band of a length at `tol`.
///
/// # Panics
///
/// Where `tol` forms none.
#[must_use]
pub fn band(tol: Tol) -> Band {
    match Band::linear(tol) {
        Ok(band) => band,
        Err(e) => unreachable!("a run's tolerance forms a band: {e:?}"),
    }
}

/// How far off its place [`Draw::near`] puts one, in multiples of the
/// tolerance, and then two that are far at any.
const NEAR: [f64; 4] = [0.0, 0.3, 5.0, 30.0];
const FAR: [f64; 2] = [1e-3, 0.7];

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
        let [on, inside, in_band, past] = NEAR.map(|n| n * eps);
        let [apart, far] = FAR;
        sign * self.pick(&[on, on, inside, in_band, past, apart, far])
    }

    /// `at`, moved about `tol`'s band, still or with the parameter.
    pub fn moved(&mut self, at: f64, tol: Tol) -> Off {
        (at, self.near(tol), self.pick(&[0.0, 0.0, 1.0, -1.0]))
    }

    /// `at` outright, as often as [`Self::moved`].
    pub fn held_or_moved(&mut self, at: f64, tol: Tol) -> Off {
        if self.pick(&[true, false]) {
            (at, 0.0, 0.0)
        } else {
            self.moved(at, tol)
        }
    }

    /// `at`, moved about the edges of the band, a place on either side of each,
    /// or `far`: still, or with the parameter.
    pub fn beside(&mut self, at: f64, far: f64, tol: Tol) -> Off {
        let by = [0.0, 0.3, 0.97, 1.03, 5.0, 9.95, 10.05, 30.0].map(|n| n * tol.eps());
        let near = self.pick(&by);
        let by = self.pick(&[near, near, near, far]);
        (
            at,
            self.pick(&[-1.0, 1.0]) * by,
            self.pick(&[0.0, 1.0, -1.0]),
        )
    }

    /// A box's half width, a multiple of the tolerance: narrower than the
    /// band's zero, about as wide as the band, and far wider.
    pub fn half(&mut self, tol: Tol) -> f64 {
        self.pick(&[0.1, 0.6, 3.0, 10.0, 1e3, 1e5]) * tol.eps()
    }
}

/// What a run of trials came to.
#[derive(Debug, Default)]
pub struct Tally {
    /// Boxes that answered with no escalation: what a leaf certifies on.
    pub answered: usize,
    /// Boxes that answered beside an escalation, which no leaf certifies
    /// on, and which are read no further.
    pub open: usize,
    /// Of the answered, the ones a member that answers leaves other verdicts
    /// than.
    pub parted: usize,
    /// Of the answered, the ones a member that answers leaves an escalation
    /// beside its answer in.
    pub beside: usize,
    /// Of the answered, the ones a member answers otherwise.
    pub wrong: usize,
    /// Of the answered, the ones a member refuses.
    pub refused: usize,
    /// Of the wrong and the refused, the ones whose middle member, the
    /// witness, answers as the box does and leaves its verdicts: they
    /// certify, falsely.
    pub certified: usize,
    /// The first of each, to read.
    pub shown: Vec<String>,
}

impl Tally {
    /// **The site's claim**: of at least `least` boxes that answered, no
    /// member answers otherwise, refuses, or leaves another record, in its
    /// verdicts or in an escalation the box has not.
    ///
    /// # Panics
    ///
    /// Where one does, or where fewer boxes answered.
    #[track_caller]
    pub fn holds(&self, site: &str, least: usize) {
        assert_eq!(self.beside, 0, "{site}: {:?}", self.shown);
        self.agrees(site, least);
    }

    /// **[`Self::holds`], of a site some of whose members leave an
    /// escalation beside their answer**, by a reading caught and carried on
    /// (`work/attempts/a-caught-logged-undecided-reading-stays-on-the-node-where-its-question-was-answered.md`).
    /// The box is no less right for having none: a leaf claims that every
    /// member answers as it does, with its verdicts, and that is what is
    /// compared here. An escalation beside an answer withholds the
    /// certificate of the node it is on, and says nothing against
    /// another's.
    ///
    /// # Panics
    ///
    /// As [`Self::holds`], but for the escalations.
    #[track_caller]
    pub fn holds_beside(&self, site: &str, least: usize) {
        self.agrees(site, least);
    }

    /// **The claim of a site whose verdicts are its readings' own**, which no
    /// question asks yet: of at least `least` boxes that answered, no member
    /// answers otherwise or refuses, whatever else it leaves on the record.
    ///
    /// # Panics
    ///
    /// Where one does, or where fewer boxes answered.
    #[track_caller]
    pub fn answers_alike(&self, site: &str, least: usize) {
        assert!(self.answered >= least, "{site}: {self:?}");
        assert_eq!(
            (self.wrong, self.refused, self.certified),
            (0, 0, 0),
            "{site}: {:?}",
            self.shown
        );
    }

    #[track_caller]
    fn agrees(&self, site: &str, least: usize) {
        assert!(self.answered >= least, "{site}: {self:?}");
        assert_eq!(
            (self.wrong, self.refused, self.parted),
            (0, 0, 0),
            "{site}: {:?}",
            self.shown
        );
    }
}

/// Up to eight members of a box `half` wide at which a place `c + p` off its own
/// stands at an edge of the band, `c` one of [`Draw::near`]'s or just by an
/// edge, the one kind that turns in a box a small part of the band's zero wide.
/// They are from the `n`-th on of all of them, so that a run's boxes take them in
/// turn.
fn turns(n: usize, half: f64, tol: Tol) -> Vec<f64> {
    let (eps, k) = (tol.eps(), tol.k());
    let edges = [0.999, 1.001, 0.999 * k, 1.001 * k].map(|e| e * eps);
    let by = [0.97, 1.03, 0.995 * k, 1.005 * k];
    let stand = NEAR.into_iter().chain(by).map(|n| n * eps);
    let stand = stand.chain([FAR[0]]);
    let all: Vec<f64> = stand
        .flat_map(|c| edges.map(move |e| (c, e)))
        .flat_map(|(c, e)| [c + e, c - e, e - c, -c - e])
        .filter(|p| p.abs() <= half)
        .collect();
    let take = all.len().min(8);
    let from = n % all.len().max(1);
    all.into_iter().cycle().skip(from).take(take).collect()
}

/// **`count` poses of a site, each read over a box against its members**
/// ([`trial`]), what the boxes said printed beside the tally: `half` draws a
/// pose's half width, `over` reads it over the box and `point` at a member.
pub fn draws<P: core::fmt::Debug, O: PartialEq + core::fmt::Debug>(
    (site, seed, count): (&str, u64, usize),
    half: impl Fn(&mut Draw) -> f64,
    mut pose: impl FnMut(&mut Draw) -> P,
    over: impl Fn(Interval, &P) -> Option<O>,
    point: impl Fn(f64, &P) -> Option<O>,
) -> Tally {
    let tol = Tol::witness();
    let mut draw = Draw(seed);
    let mut said = std::collections::BTreeMap::new();
    let mut tally = Tally::default();
    for _ in 0..count {
        let pose = pose(&mut draw);
        let half = half(&mut draw);
        trial(
            &mut tally,
            (half, tol),
            |p| {
                let got = over(p, &pose);
                *said.entry(format!("{got:?}")).or_insert(0_usize) += 1;
                got
            },
            |p| point(p, &pose),
            || format!("{pose:?} ±{half:e}"),
        );
    }
    std::eprintln!("{site}: {said:?} {tally:?}");
    tally
}

/// **One box against members of it**: `over` reads the box
/// `[-half, half]` of the pose's one parameter, and `member` a point of it.
/// Counted where the box answers and its record leaves nothing open
/// ([`left_open`](crate::k_stats::Recorded::left_open)), which is what a leaf
/// certifies on. The members are nine even ones, the middle one the
/// witness, and some of those at which a reading of a [`Draw::moved`] place
/// turns ([`turns`]).
pub fn trial<O: PartialEq + core::fmt::Debug>(
    tally: &mut Tally,
    (half, tol): (f64, Tol),
    over: impl FnOnce(Interval) -> Option<O>,
    member: impl Fn(f64) -> Option<O>,
    what: impl Fn() -> String,
) {
    let bracket = Bracket::open();
    let got = over(Interval::from_bounds(-half, half));
    let log = bracket.finish();
    let Some(got) = got else {
        return;
    };
    if log.left_open().any() {
        tally.open += 1;
        return;
    }
    tally.answered += 1;
    let (mut parted, mut wrong, mut refused, mut first) = (false, false, false, None);
    let mut beside = false;
    let mut witnessed = false;
    let even = (-4..=4).map(|k| half * f64::from(k) / 4.0);
    for p in even.chain(turns(tally.answered, half, tol)) {
        let bracket = Bracket::open();
        let one = member(p);
        let own = bracket.finish();
        witnessed |= p == 0.0 && one.as_ref() == Some(&got) && own.verdicts == log.verdicts;
        refused |= one.is_none();
        wrong |= one.as_ref().is_some_and(|one| *one != got);
        parted |= one.is_some() && own.verdicts != log.verdicts;
        beside |= one.is_some() && !own.escalations.is_empty();
        if (wrong || parted || refused || beside) && first.is_none() {
            first = Some(format!(
                "{} at {p:e}: {got:?} {:?} / {one:?} {:?} and open {:?}",
                what(),
                log.verdicts,
                own.verdicts,
                own.escalations
            ));
        }
    }
    if tally.shown.len() < 3 {
        tally.shown.extend(first);
    }
    tally.parted += usize::from(parted);
    tally.beside += usize::from(beside);
    tally.wrong += usize::from(wrong);
    tally.refused += usize::from(refused);
    tally.certified += usize::from((refused || wrong) && witnessed);
}
