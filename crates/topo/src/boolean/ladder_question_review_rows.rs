//! **A box that answers a moved ladder's question leaves the record of
//! every member** (the review of the ladders' door): random poses about
//! the band's edges, each moving with one parameter, read over a box of it
//! at `Interval` and at its members at `f64`. Where the box answers with
//! no escalation, each member gives the same answer, and the same record.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::boolean::DeclarationRead;
use crate::boolean::sectors::{BoolSector, Leaned, NO_CURVATURE, PierceLever, rays_within};
use crate::boolean::vtxfac::{Partner, PierceDatum, partner_side};
use crate::bound_side::{BoundSupport, FaceBend};
use geom_core::k_stats::Bracket;
use geom_core::{Band, Decide, Interval, Mat3, Point3, Tol, Vec3};

/// A seeded generator (splitmix).
pub(in crate::boolean) struct Draw(pub u64);

impl Draw {
    pub(in crate::boolean) fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    pub(in crate::boolean) fn pick<X: Copy>(&mut self, of: &[X]) -> X {
        of[usize::try_from(self.next() % of.len() as u64).unwrap()]
    }
    /// An offset about the band: nothing, inside the zero, in band, past
    /// it, or far, either way.
    pub(in crate::boolean) fn near(&mut self) -> f64 {
        let eps = Tol::witness().eps();
        let sign = self.pick(&[-1.0, 1.0]);
        sign * self.pick(&[0.0, 0.0, 0.3 * eps, 5.0 * eps, 30.0 * eps, 1e-3, 0.7])
    }
}

/// What a run of trials came to.
#[derive(Debug, Default)]
pub(in crate::boolean) struct Tally {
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
    /// The first of each, to read.
    pub shown: Vec<String>,
}

pub(in crate::boolean) fn trial<O: PartialEq + core::fmt::Debug>(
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
    for k in -4..=4 {
        let bracket = Bracket::open();
        let one = member(half * f64::from(k) / 4.0);
        let own = bracket.finish();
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
    if tally.shown.len() < 3 {
        tally.shown.extend(first);
    }
    tally.parted += usize::from(parted);
    tally.wrong += usize::from(wrong);
    tally.refused += usize::from(refused);
    tally.certified_past_a_refusal += usize::from(refused && witnessed);
}

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

fn lift<T: Decide>(v: [f64; 3]) -> Vec3<T> {
    Vec3::new(T::from_f64(v[0]), T::from_f64(v[1]), T::from_f64(v[2]))
}

fn sector<T: Decide>(start: Vec3<T>, end: Vec3<T>, normal: Vec3<T>) -> BoolSector<T> {
    let o = Point3::new(T::zero(), T::zero(), T::zero());
    let one = geom_core::test_support::fixture_lever(T::one());
    BoolSector {
        carried: None,
        he: crate::HalfEdgeKey::default(),
        start,
        end,
        start_reach: BoundSupport::Chord {
            base: o,
            far: o + start,
        },
        end_reach: BoundSupport::Chord {
            base: o,
            far: o + end,
        },
        face: crate::FaceKey::default(),
        at_vertex: crate::star::StarFace::Tangent(geom_brep::OutwardNormal::from_chart(
            normal,
            geom_brep::FaceSense::ALONG,
        )),
        arm: one,
        bend: FaceBend::Plane,
    }
}

/// `rays_within` over two or three corners of one plane, their bounds
/// about the line's direction.
fn rays<T: geom_brep::ScalarLanes>(p: T, bounds: &[[(f64, f64, bool); 2]]) -> Option<(bool, bool)> {
    let z = lift::<T>([0.0, 0.0, 1.0]);
    // A bound along or against the line, or across it, off by `c + k p`.
    let at = |(c, k, across): (f64, f64, bool), along: f64| {
        let off = T::from_f64(c) + T::from_f64(k) * p;
        if across {
            Vec3::new(off, T::from_f64(along), T::zero())
        } else {
            Vec3::new(T::from_f64(along), off, T::zero())
        }
    };
    let sectors: Vec<_> = bounds
        .iter()
        .enumerate()
        .map(|(i, b)| {
            let s = if i % 2 == 0 { 1.0 } else { -1.0 };
            sector(at(b[0], s), at(b[1], if b[1].2 { 1.0 } else { -s }), z)
        })
        .collect();
    let refs: Vec<_> = sectors.iter().collect();
    rays_within(
        Leaned::upright(lift([1.0, 0.0, 0.0])),
        &refs,
        DeclarationRead::Moot,
        band(),
    )
    .ok()
}

#[test]
fn review_rays_within_records_what_every_member_records() {
    let mut draw = Draw(0x1050_1001);
    let mut tally = Tally::default();
    for _ in 0..20_000 {
        let n = draw.pick(&[2usize, 3]);
        let bounds: Vec<[(f64, f64, bool); 2]> = (0..n)
            .map(|_| {
                [(); 2].map(|()| {
                    (
                        draw.near(),
                        draw.pick(&[0.0, 0.0, 1.0, -1.0]),
                        draw.pick(&[true, false]),
                    )
                })
            })
            .collect();
        let half = draw.pick(&[1e-10, 1e-8, 1e-6, 1e-4]);
        trial(
            &mut tally,
            half,
            |p| rays(p, &bounds),
            |p| rays(p, &bounds),
            || format!("{bounds:?} ±{half:e}"),
        );
    }
    eprintln!("rays_within: {tally:?}");
    assert!(tally.answered > 1000, "{tally:?}");
    assert_eq!(
        (tally.wrong, tally.refused, tally.parted),
        (0, 0, 0),
        "{:?}",
        tally.shown
    );
}

/// `partner_side` of a cone of `lifts` rays, each off the face by
/// `c + k p`, from a point `apart` off the touch.
fn side<T: geom_brep::ScalarLanes + Decide<Value = T>>(
    p: T,
    lifts: &[(f64, f64)],
    (bend, flush, apart): (f64, bool, f64),
) -> Option<String> {
    let ray = |k: usize| {
        let a = core::f64::consts::TAU * f64::from(u32::try_from(k).unwrap())
            / f64::from(u32::try_from(lifts.len()).unwrap());
        let (c, m) = lifts[k % lifts.len()];
        Vec3::new(
            T::from_f64(a.cos()),
            T::from_f64(a.sin()),
            T::from_f64(c) + T::from_f64(m) * p,
        )
    };
    let z = lift::<T>([0.0, 0.0, 1.0]);
    let sectors = (0..lifts.len())
        .map(|k| sector(ray((k + 1) % lifts.len()), ray(k), z))
        .collect();
    let partner = Partner {
        vertex: crate::VertexKey::default(),
        at: Point3::new(T::zero(), T::zero(), T::zero()),
        sectors,
    };
    let k = T::from_f64(bend.abs());
    let datum = PierceDatum {
        normal: geom_brep::OutwardNormal::from_chart(z, geom_brep::FaceSense::ALONG),
        bend: if bend == 0.0 {
            FaceBend::Plane
        } else {
            FaceBend::Implicit {
                gradient: z * T::from_f64(bend.signum()),
                hessian: Mat3::from_cols(
                    Vec3::new(k, T::zero(), T::zero()),
                    Vec3::new(T::zero(), k, T::zero()),
                    Vec3::new(T::zero(), T::zero(), k),
                ),
                radius: T::one() / k,
                round: None,
            }
        },
        lever: PierceLever::Everywhere(if bend == 0.0 {
            NO_CURVATURE()
        } else {
            T::one() / k
        }),
    };
    let own = Point3::new(T::from_f64(apart), T::zero(), T::zero());
    partner_side(&partner, own, datum, flush, band())
        .ok()
        .map(|r| format!("{r:?}"))
}

#[test]
fn review_partner_side_records_what_every_member_records() {
    let eps = Tol::witness().eps();
    let mut draw = Draw(0x1050_1002);
    let mut tally = Tally::default();
    let mut said = std::collections::BTreeMap::new();
    for _ in 0..20_000 {
        let n = draw.pick(&[3usize, 4]);
        let lifts: Vec<(f64, f64)> = (0..n)
            .map(|_| (draw.near(), draw.pick(&[0.0, 0.0, 1.0, -1.0])))
            .collect();
        let datum = (
            draw.pick(&[0.0, 0.0, 1.0, -1.0]),
            draw.pick(&[true, false]),
            draw.pick(&[0.0, 0.5 * eps]),
        );
        let half = draw.pick(&[1e-10, 1e-8, 1e-6, 1e-4]);
        trial(
            &mut tally,
            half,
            |p| {
                let got = side(p, &lifts, datum);
                if let Some(s) = &got {
                    *said.entry(s.clone()).or_insert(0) += 1;
                }
                got
            },
            |p| side(p, &lifts, datum),
            || format!("{lifts:?} {datum:?} ±{half:e}"),
        );
    }
    eprintln!("partner_side: {said:?} {tally:?}");
    assert!(tally.answered > 1000, "{tally:?}");
    assert_eq!(
        (tally.wrong, tally.refused, tally.parted),
        (0, 0, 0),
        "{:?}",
        tally.shown
    );
}

/// The corners' ladder, over corners of `z = 0` about one point and the
/// half-turn left of the `x` axis.
fn meets<T: Decide>(p: T, bounds: &[[(f64, f64, usize); 2]]) -> Option<bool> {
    let o = Point3::new(T::zero(), T::zero(), T::zero());
    let bound = |v: Vec3<T>| {
        let reach = geom_brep::EdgeReach::fixture_at(
            geom_brep::LeverBounds::Exact(geom_core::test_support::fixture_lever(T::one())),
            o,
        );
        super::Leaving::halves(
            geom_core::UnitVec3::squared(v),
            Some(lift([0.0; 3])),
            (reach, reach),
            true,
        )
        .0
    };
    let at = |(c, k, turn): (f64, f64, usize)| {
        let off = T::from_f64(c) + T::from_f64(k) * p;
        let (one, zero) = (T::one(), T::zero());
        bound(match turn {
            0 => Vec3::new(one, off, zero),
            1 => Vec3::new(-off, one, zero),
            2 => Vec3::new(-one, -off, zero),
            _ => Vec3::new(off, -one, zero),
        })
    };
    let mine = (bound(lift([1.0, 0.0, 0.0])), bound(lift([-1.0, 0.0, 0.0])));
    super::any_corner_meets(bounds, |b| {
        super::corners_meet(mine, (at(b[0]), at(b[1])), lift([0.0, 0.0, 1.0]), band())
    })
    .ok()
}

#[test]
fn review_any_corner_meets_records_what_every_member_records() {
    let mut draw = Draw(0x1050_1003);
    let mut tally = Tally::default();
    for _ in 0..20_000 {
        let n = draw.pick(&[2usize, 3]);
        let bounds: Vec<[(f64, f64, usize); 2]> = (0..n)
            .map(|_| {
                let first = draw.pick(&[0usize, 1, 2, 3]);
                let on = draw.pick(&[1usize, 2]);
                [first, (first + on) % 4]
                    .map(|t| (draw.near(), draw.pick(&[0.0, 0.0, 1.0, -1.0]), t))
            })
            .collect();
        let half = draw.pick(&[1e-10, 1e-8, 1e-6, 1e-4]);
        trial(
            &mut tally,
            half,
            |p| meets(p, &bounds),
            |p| meets(p, &bounds),
            || format!("{bounds:?} ±{half:e}"),
        );
    }
    eprintln!("any_corner_meets: {tally:?}");
    assert!(tally.answered > 1000, "{tally:?}");
    assert_eq!(
        (tally.wrong, tally.refused, tally.parted),
        (0, 0, 0),
        "{:?}",
        tally.shown
    );
}

/// **A bound that comes to lie on the face is a turn of the record**
/// ([`geom_core::k_stats::Answer`]'s second duty: two answers that are a
/// change of the thing read differ by the sign under one name): the first
/// verdicts that differ between the two reads are one name's two signs. A
/// record that parts instead is a kernel defect to the drive, or, where
/// the second read refuses, a failure it bisects to its budget.
#[test]
fn review_a_partners_bound_coming_onto_the_face_is_a_turn() {
    let record = |lift: f64, bend: f64, flush: bool| {
        let bracket = Bracket::open();
        let got = side(
            0.0,
            &[(lift, 0.0), (1.0, 0.0), (1.0, 0.0)],
            (bend, flush, 0.0),
        )
        .unwrap();
        let said: Vec<_> = bracket
            .finish()
            .verdicts
            .iter()
            .map(|v| (v.predicate, v.sign))
            .collect();
        (got, said)
    };
    let mut parted = Vec::new();
    // `0.1` stands for whatever the caller decides next.
    for (bend, flush) in [(0.0, false), (0.0, true), (-1.0, false)] {
        let ((a, off), (b, on)) = (record(0.1, bend, flush), record(0.0, bend, flush));
        assert_ne!(a, b);
        let first = off.iter().zip(&on).find(|(x, y)| x != y);
        eprintln!("{a} -> {b}: {off:?} / {on:?}");
        if !first.is_some_and(|(x, y)| x.0 == y.0 && x.1 != y.1) {
            parted.push(format!("{a} -> {b}"));
        }
    }
    assert!(parted.is_empty(), "no verdict turned: {parted:?}");
}

/// **A question is worded where a reading it stands for was**: a flip
/// report words the decision that turned
/// (`editor_core::resolve`'s `FlipSubject`), which is the question now, so
/// a question with no words reads "the margin of an unnamed decision".
#[test]
fn review_each_question_has_the_words_its_readings_had() {
    use crate::boolean::decision_words;
    let pairs = [
        (
            crate::ApexSectorRead::RayWithin.erased(),
            crate::ApexSectorRead::Within.erased(),
        ),
        (
            super::OverlapRead::CornerMeets.erased(),
            crate::rows::FateRead::Corner.erased(),
        ),
        (
            crate::boolean::vtxfac::VertexGlueRead::PartnerSide.erased(),
            crate::bound_side::BoundSideRead::ChordSide.erased(),
        ),
    ];
    let mute: Vec<_> = pairs
        .into_iter()
        .filter(|&(question, reading)| {
            eprintln!(
                "{question}: {:?}; {reading}: {:?}",
                decision_words(question),
                decision_words(reading)
            );
            decision_words(reading).is_some() && decision_words(question).is_none()
        })
        .collect();
    assert!(
        mute.is_empty(),
        "worded as a reading, unworded as a question: {mute:?}"
    );
}
