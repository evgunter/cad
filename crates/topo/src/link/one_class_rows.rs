//! **What a direction's side of a cone leaves on the record**
//! ([`Cone::side_tied`]): the side alone, whichever reference read it, and by
//! name each reference gone past that is not shown to read the same class.

#![allow(clippy::expect_used, clippy::panic)]

use super::{Cone, ConeReading, Dir, Fan, LinkRead, Premise, REFERENCES_PASSED};
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::{Band, Decide, Interval, ParamSymbol, Point3, Sign, Sym, SymBudget, Tol};
use test_utils::fuzz::Rng;

// Gated to the reading, the reference's run, and the door that records it.
test_utils::gated_to![
    "crates/topo/src/link.rs",
    "crates/topo/src/link/dir.rs",
    "crates/topo/src/link/picture.rs",
    "crates/topo/src/link/shared_run.rs",
    "crates/geom-core/src/k_stats.rs",
];

type P = [f64; 3];

/// Corners about the origin, each of its rays in turn, its material on the
/// left of the turn; one ray moves by `lean` for a unit of the parameter; and
/// a direction to read, out to its own length.
#[derive(Clone, Debug)]
struct Pose {
    corners: Vec<Vec<P>>,
    moved: (usize, usize),
    lean: P,
    q: P,
}

fn band() -> Band {
    Band::linear(Tol::witness()).expect("the witness band")
}

fn point<T: Decide>([x, y, z]: P) -> Point3<T> {
    let c = geom_core::test_support::fixture::<T>;
    Point3::new(c(x), c(y), c(z))
}

impl Pose {
    fn cone<T: Decide>(&self, t: T) -> (Cone<T, Dir<T>>, Dir<T>) {
        let p = Point3::origin();
        let ray = |q| super::point_ray(p, q);
        let fans: Vec<_> = (self.corners.iter().enumerate())
            .flat_map(|(i, rays)| {
                let rays: Vec<Point3<T>> = (rays.iter().enumerate())
                    .map(|(j, &r)| {
                        let by = point::<T>(self.lean) - p;
                        let far = point::<T>(r);
                        if (i, j) == self.moved {
                            far + by * t
                        } else {
                            far
                        }
                    })
                    .collect();
                (0..rays.len())
                    .map(|j| {
                        let (a, b) = (rays[j], rays[(j + 1) % rays.len()]);
                        Fan {
                            outward: (b - p).cross(a - p).normalize(),
                            apex: p,
                            rays: vec![ray(b), ray(a)],
                        }
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
        let cone = Cone::gathered(p, fans, Vec::new()).expect("a cone of faces");
        (cone, ray(point(self.q)))
    }

    /// The side, and what reading it left.
    fn side<T: Decide>(&self, t: T) -> (Option<Sign>, Recorded) {
        let (cone, q) = self.cone(t);
        logged(|| cone.side_tied(q, &[], band()).ok())
    }

    /// The same by the reader that leaves each step.
    fn by_steps<T: Decide>(&self, t: T) -> Recorded {
        let (cone, q) = self.cone(t);
        let how = (Cone::end_on_sheets, Premise::Taken);
        let rd = ConeReading::ByApexes(band());
        logged(|| cone.reads_with(q, &[], (&[], &[]), rd, how).ok()).1
    }
}

fn logged<R>(read: impl FnOnce() -> R) -> (R, Recorded) {
    let bracket = Bracket::open();
    let read = read();
    (read, bracket.finish())
}

/// `read` at the parameter over `±half`.
fn over<R>(half: f64, read: impl FnOnce(Sym<Interval>) -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let symbol = ParamSymbol::new(test_utils::symbol_id("one_class"));
    let boxed = Interval::from_bounds(-half, half);
    geom_core::sym::with_session(budget, || read(Sym::param_over(symbol, boxed, -half, half))).0
}

/// Whether a leaf that left `leaf` certifies against a witness's `witness`:
/// one record, and nothing left open.
fn certifies(leaf: &Recorded, witness: &Recorded) -> bool {
    let of = |r: &Recorded| {
        let verdicts: Vec<_> = r.verdicts.iter().map(|v| (v.predicate, v.sign)).collect();
        let marks: Vec<_> = r.marks.iter().map(|m| (m.site, m.item)).collect();
        (verdicts, marks)
    };
    !leaf.left_open().any() && !witness.left_open().any() && of(leaf) == of(witness)
}

/// The names of the references left on the record.
fn passed(log: &Recorded) -> usize {
    let named = |m: &&geom_core::k_stats::Mark| {
        m.candidate().is_some() && m.site == REFERENCES_PASSED.site()
    };
    log.marks.iter().filter(named).count()
}

/// What a draw of boxes against members came to.
#[derive(Clone, Copy, Debug, Default)]
struct Tally {
    /// Boxes drawn.
    drawn: usize,
    /// Of these, certified by the reader that leaves each step.
    by_steps: usize,
    /// Of these, with a member of another class or of none.
    by_steps_wrong: usize,
    /// Certified by [`Cone::side_tied`].
    certified: usize,
    /// Of these, not by the reader that leaves each step.
    gained: usize,
    /// Of these, with a member of another class.
    another: usize,
    /// Of these, with a member that reads none.
    unread: usize,
    /// Boxes that answer as their witness, with a member of another class or
    /// of none, whatever they leave by name: what the names are for.
    if_unnamed: usize,
}

/// Draws a pose of `family`: 0, one corner of three to six rays about an
/// axis; 1, two corners either side of one plane, the second past it by
/// `depth` of the band's zero at its rays' reach; 2, two corners that share
/// material by any depth; 3, [`aimed`]; 4, [`uneven`].
fn draw(rng: &mut Rng, family: usize, depth: f64) -> Pose {
    if family == 3 {
        let q = [
            rng.range(0.1, 1.1),
            rng.range(-1.0, 1.0),
            rng.range(-1.1, -0.1),
        ];
        return aimed(q, depth);
    }
    if family == 4 {
        return uneven(rng, depth);
    }
    let mut s = || rng.range(-1.0, 1.0);
    let mut lean = [s(), s(), s()];
    let mut q = [s(), s(), s()];
    let mut corners = match family {
        0 => {
            let n = 3 + rng.below(4);
            let turn = std::f64::consts::TAU / f64::from(u32::try_from(n).expect("few"));
            vec![
                (0..n)
                    .map(|k| {
                        let k = f64::from(u32::try_from(k).expect("few"));
                        let a = turn * (k + rng.range(-0.3, 0.3));
                        [a.cos(), a.sin(), rng.range(-0.8, 1.5)]
                    })
                    .collect(),
            ]
        }
        1 => {
            let past = depth * band().zero();
            vec![
                vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                vec![
                    [past, 1.0, 0.25],
                    [-1.0, rng.range(-0.6, 0.6), 0.0],
                    [past, 0.25, 1.0],
                ],
            ]
        }
        _ => (0..2)
            .map(|_| {
                let mut rays: Vec<P> = (0..3)
                    .map(|_| [0, 1, 2].map(|_| rng.range(-1.0, 1.0)))
                    .collect();
                let [a, b, c] = [rays[0], rays[1], rays[2]];
                let turn = a[0] * (b[1] * c[2] - b[2] * c[1])
                    + a[1] * (b[2] * c[0] - b[0] * c[2])
                    + a[2] * (b[0] * c[1] - b[1] * c[0]);
                if turn < 0.0 {
                    rays.swap(0, 1);
                }
                rays
            })
            .collect(),
    };
    for corner in &mut corners {
        let by = rng.below(corner.len());
        corner.rotate_left(by);
    }
    if corners.len() == 2 && rng.below(2) == 0 {
        corners.swap(0, 1);
    }
    let moved = rng.below(corners.len());
    let moved = (moved, rng.below(corners[moved].len()));
    // In the shared plane of family 1 a ray keeps to it.
    if family == 1 && corners[moved.0][moved.1][0].abs() < 0.5 {
        lean[0] = 0.0;
    }
    let long = [1.0, 1.0, 10.0, 1000.0][rng.below(4)];
    q = q.map(|x| x * long);
    Pose {
        corners,
        moved,
        lean,
        q,
    }
}

/// Two corners as family 1's, the second past the plane by `depth`, and a
/// ray of the first that stands where the first reference's arc meets that
/// corner's face. The arc is placed on no side of the ray there, and is on
/// either side of it: so the witness goes past the reference, its box loses
/// it, and the members read by it. Where it lies in the first corner's
/// material it reads another class than the others.
fn aimed(q: P, depth: f64) -> Pose {
    let past = depth * band().zero();
    let unit = |[x, y, z]: P| {
        let n = (x * x + y * y + z * z).sqrt();
        [x / n, y / n, z / n]
    };
    let (from, to) = (unit(q), unit([past, 0.625, 0.625]));
    let s = from[2] / (from[2] - to[2]);
    let [x, y] = [0, 1].map(|k| from[k] + s * (to[k] - from[k]));
    let at = unit([x, y, 0.0]);
    Pose {
        corners: vec![
            vec![[past, 0.25, 1.0], [past, 1.0, 0.25], [-1.0, 0.0, 0.0]],
            vec![at, [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        ],
        moved: (1, 0),
        lean: [-at[1], at[0], 0.0],
        q,
    }
}

/// Two corners as family 1's, the second past the plane by `depth`, whose
/// rays run to lengths of their own, twentyfold apart and more.
fn uneven(rng: &mut Rng, depth: f64) -> Pose {
    let past = depth * band().zero();
    let l = [0; 4].map(|_| [0.05, 0.3, 1.0, 1.0, 3.0][rng.below(5)]);
    let (y, z) = (rng.range(0.1, 0.9), rng.range(0.1, 0.9));
    let far = [-l[0], rng.range(-0.6, 0.6), rng.range(-0.3, 0.3)];
    let mut corners = vec![
        vec![[l[0], 0.0, 0.0], [0.0, l[1], 0.0], [0.0, 0.0, l[2]]],
        vec![[past, l[3], y * l[3]], far, [past, z * l[3], l[3]]],
    ];
    for corner in &mut corners {
        corner.rotate_left(rng.below(3));
    }
    if rng.below(2) == 0 {
        corners.reverse();
    }
    let long = [0.3, 1.0, 10.0][rng.below(3)];
    Pose {
        corners,
        moved: (rng.below(2), rng.below(3)),
        lean: [0; 3].map(|_| rng.range(-1.0, 1.0)),
        q: [0; 3].map(|_| long * rng.range(-1.0, 1.0)),
    }
}

fn tally(rng: &mut Rng, family: usize, depth: f64, boxes: usize) -> Tally {
    let mut sum = Tally::default();
    for _ in 0..boxes {
        let pose = draw(rng, family, depth);
        let half = [1e-6, 1e-3, 0.02, 0.1, 0.3, 0.6][rng.below(6)];
        let (witness, said) = pose.side(0.0_f64);
        let (boxed, leaf) = over(half, |t| pose.side(t));
        sum.drawn += 1;
        let steps = over(half, |t| pose.by_steps(t));
        let by_steps = witness.is_some() && certifies(&steps, &pose.by_steps(0.0));
        // An arc between two references leaves a name, and no margin.
        assert_eq!(
            leaf.escalations.len(),
            steps
                .escalations
                .len()
                .min(if boxed.is_none() { 1 } else { usize::MAX }),
            "{pose:?} ±{half}"
        );
        sum.by_steps += usize::from(by_steps);
        if witness.is_none() || boxed != witness || !leaf.escalations.is_empty() {
            continue;
        }
        let ends = [-half, half].into_iter();
        let members: Vec<_> = ends
            .chain((0..14).map(|_| rng.range(-half, half)))
            .map(|t| pose.side(t).0)
            .collect();
        let another = members.iter().any(|m| m.is_some() && *m != witness);
        let unread = members.iter().any(Option::is_none);
        sum.if_unnamed += usize::from(another || unread);
        sum.by_steps_wrong += usize::from(by_steps && (another || unread));
        if certifies(&leaf, &said) {
            sum.certified += 1;
            sum.gained += usize::from(!by_steps);
            sum.another += usize::from(another);
            sum.unread += usize::from(unread);
            assert!(!another, "{pose:?} ±{half}: {witness:?}, {members:?}");
        }
    }
    sum
}

/// **No leaf certifies over a member of another class or of none**, in
/// corners that share material past the band as in corners that share none.
/// The aimed poses are what the names are for: a side recorded with none
/// would certify over some of them.
#[test]
fn a_box_of_one_side_holds_no_member_of_another() {
    let boxes = std::env::var("ONE_CLASS_BOXES").map_or_else(
        |_| test_utils::fuzz::scaled(12),
        |n| n.parse().expect("a count"),
    );
    let mut rng = test_utils::fuzz::start("a_box_of_one_side_holds_no_member_of_another");
    let depths = [-3.0, 0.0, 0.95, 3.0, 30.0, 1e3, 1e6, 1e8];
    let families = [(0, 0.0), (2, 0.0)].into_iter();
    for (family, depth) in
        families.chain([1, 3, 4].into_iter().flat_map(|f| depths.map(|d| (f, d))))
    {
        let sum = tally(&mut rng, family, depth, boxes);
        println!("family {family} depth {depth}: {sum:?}");
        assert_eq!((sum.another, sum.unread), (0, 0), "family {family}");
    }
}

/// **A leaf reads by another reference than its member, and records what it
/// does.** One edge of a corner leans with the box: over the box the first
/// arcs are placed nowhere, where the member's are, so the steps part and the
/// side does not. Red where the side's reader leaves its steps.
#[test]
fn a_side_is_recorded_alone_whichever_reference_reads_it() {
    let pose = Pose {
        corners: vec![
            vec![[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            vec![[0.0, 0.25, 1.0], [0.0, 1.0, 0.25], [-1.0, 0.33, 0.0]],
        ],
        moved: (0, 2),
        lean: [0.0, -0.69, 0.49],
        q: [-0.02, 0.9, -0.77],
    };
    let (member, said) = pose.side(0.0_f64);
    let (boxed, leaf) = over(0.3, |t| pose.side(t));
    let steps = over(0.3, |t| pose.by_steps(t));
    assert!(
        !certifies(&steps, &pose.by_steps(0.0)),
        "the premise: the steps part"
    );
    assert_eq!((boxed, member), (Some(Sign::Positive), boxed));
    assert!(certifies(&leaf, &said), "{leaf:?}");
    let verdicts: Vec<_> = leaf.verdicts.iter().map(|v| v.predicate).collect();
    assert_eq!(verdicts, [LinkRead::Material.erased()]);
    assert_eq!(passed(&leaf), 0);
}

/// **A reference that would read another class is left by name.** Two corners
/// share material past the band ([`aimed`]). The witness and its box go past
/// the first reference and read one side; a member reads by it, and reads the
/// other. Nothing in band says so. Red where the reference goes unasked, or
/// where one that disagrees is taken for clear.
#[test]
fn a_reference_that_would_read_another_class_is_named() {
    let pose = aimed([0.34, 0.33, -0.88], 30.0);
    let (witness, said) = pose.side(0.0_f64);
    let (boxed, leaf) = over(0.1, |t| pose.side(t));
    let (member, _) = pose.side(0.05_f64);
    assert_eq!(
        (witness, boxed, member),
        (
            Some(Sign::Positive),
            Some(Sign::Positive),
            Some(Sign::Negative)
        )
    );
    assert!(leaf.escalations.is_empty(), "{:?}", leaf.escalations);
    assert!(passed(&leaf) > 0, "{leaf:?}");
    assert!(!certifies(&leaf, &said));
}
