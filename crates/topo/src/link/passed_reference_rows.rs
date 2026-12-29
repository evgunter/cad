//! **What a reading of a cone leaves of the references it went past**
//! ([`Cone::reads_with`]): an escalation, or a name where the box lost it with
//! none, so such a box is split, and none certifies over a member that reads by
//! the reference. One that every member is refused leaves nothing.

#![allow(clippy::expect_used, clippy::panic)]

use super::{Cone, ConeReading, Dir, Fan, Material, Picture, REFERENCES_PASSED, Unsettled};
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::{Band, Decide, Interval, ParamSymbol, Point3, Sym, SymBudget, Tol};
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
/// left of the turn; one ray moves by `lean` for a unit of the parameter; the
/// outward normals of faces that hold the origin inside; and a direction to
/// read, out to its own length, which moves by `slides`.
#[derive(Clone, Debug, Default)]
struct Pose {
    corners: Vec<Vec<P>>,
    moved: (usize, usize),
    lean: P,
    discs: Vec<P>,
    q: P,
    slides: P,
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
        let discs = self.discs.iter().map(|&m| point::<T>(m) - p);
        let cone = Cone::gathered(p, fans, discs).expect("a cone of faces");
        let q = point::<T>(self.q) + (point::<T>(self.slides) - p) * t;
        (cone, ray(q))
    }

    /// The class, and what reading it left: [`Cone::reads_tied`]'s reading,
    /// without a debug build's check that the cone closes, whose own readings
    /// would stand on the record.
    fn class<T: Decide>(&self, t: T) -> (Option<Material>, Recorded) {
        let (cone, q) = self.cone(t);
        let rd = ConeReading::ByApexes(band());
        logged(|| {
            cone.reads_with(q, &[], (&[], &[]), rd, Cone::end_on_sheets)
                .ok()
        })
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
    let symbol = ParamSymbol::new(test_utils::symbol_id("passed_reference"));
    let boxed = Interval::from_bounds(-half, half);
    geom_core::sym::with_session(budget, || read(Sym::param_over(symbol, boxed, -half, half))).0
}

/// Whether two readings left one record.
fn alike(a: &Recorded, b: &Recorded) -> bool {
    let of = |r: &Recorded| {
        let verdicts: Vec<_> = r.verdicts.iter().map(|v| (v.predicate, v.sign)).collect();
        let marks: Vec<_> = r.marks.iter().map(|m| (m.site, m.item)).collect();
        (verdicts, marks)
    };
    of(a) == of(b)
}

/// Whether a leaf that left `leaf` certifies against a witness's `witness`:
/// one record, and nothing left open.
fn certifies(leaf: &Recorded, witness: &Recorded) -> bool {
    !leaf.left_open().any() && !witness.left_open().any() && alike(leaf, witness)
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
    /// Boxes drawn whose witness reads a class.
    drawn: usize,
    /// Of these, certified.
    certified: usize,
    /// Boxes that answer as their witness on another record.
    differ: usize,
    /// Of these, those that only a name leaves open: without it the leaf would
    /// be refused and not split.
    by_name: usize,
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
        ..Pose::default()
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
        ..Pose::default()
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
        ..Pose::default()
    }
}

fn tally(rng: &mut Rng, family: usize, depth: f64, boxes: usize) -> Tally {
    let mut sum = Tally::default();
    for _ in 0..boxes {
        let pose = draw(rng, family, depth);
        let half = [1e-6, 1e-3, 0.02, 0.1, 0.3, 0.6][rng.below(6)];
        let (witness, said) = pose.class(0.0_f64);
        if witness.is_none() {
            continue;
        }
        let (boxed, leaf) = over(half, |t| pose.class(t));
        sum.drawn += 1;
        if boxed == witness && !alike(&leaf, &said) {
            let open = leaf.left_open();
            sum.differ += 1;
            sum.by_name += usize::from(leaf.escalations.is_empty());
            assert!(open.any(), "{pose:?} ±{half}: {leaf:?} against {said:?}");
        }
        if certifies(&leaf, &said) {
            let ends = [-half, half].into_iter();
            let drawn = (0..14).map(|_| rng.range(-half, half));
            let members: Vec<_> = ends.chain(drawn).map(|t| pose.class(t).0).collect();
            let wrong = members.iter().any(|m| *m != witness);
            sum.certified += 1;
            assert!(!wrong, "{pose:?} ±{half}: {witness:?}, {members:?}");
        }
    }
    sum
}

/// **A box whose record is not its witness's leaves something open, and none
/// certifies over a member of another class or of none**, in corners that
/// share material past the band as in corners that share none. A box that
/// answers over a member that refuses counts as one of another class. Red where
/// a reference that the box lost is gone past without a word.
#[test]
fn a_box_that_lost_a_reference_is_split_and_none_certifies_over_another_class() {
    let boxes = test_utils::fuzz::scaled(12);
    let mut rng = test_utils::fuzz::start("a_box_that_lost_a_reference_is_split");
    let depths = [-3.0, 0.0, 0.95, 3.0, 30.0, 1e3, 1e6, 1e8];
    let families = [(0, 0.0), (2, 0.0)].into_iter();
    let (mut read, mut aimed) = (Tally::default(), Tally::default());
    for (family, depth) in
        families.chain([1, 3, 4].into_iter().flat_map(|f| depths.map(|d| (f, d))))
    {
        let sum = tally(&mut rng, family, depth, boxes);
        println!("family {family} depth {depth}: {sum:?}");
        let of = if family == 3 { &mut aimed } else { &mut read };
        of.drawn += sum.drawn;
        of.certified += sum.certified;
        of.differ += sum.differ;
    }
    // The aimed boxes lose their first reference, and none is one to certify.
    assert!(aimed.differ * 3 > aimed.drawn, "{aimed:?}");
    assert!(read.certified * 3 > read.drawn, "{read:?}");
    assert!(read.differ * 10 > read.drawn, "{read:?}");
}

/// **A box that loses its witness's reference says so, and a narrower one
/// certifies.** One edge of a corner leans with the box, whose first arcs are
/// placed nowhere, where the member's are, and with no margin. Red where the
/// reference is gone past without a word.
#[test]
fn a_reference_lost_by_the_boxs_width_is_named_and_a_narrower_box_certifies() {
    let pose = Pose {
        corners: vec![
            vec![[0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]],
            vec![[0.0, 0.25, 1.0], [0.0, 1.0, 0.25], [-1.0, 0.33, 0.0]],
        ],
        moved: (0, 2),
        lean: [0.0, -0.69, 0.49],
        q: [-0.02, 0.9, -0.77],
        ..Pose::default()
    };
    let (member, said) = pose.class(0.0_f64);
    let (boxed, leaf) = over(0.3, |t| pose.class(t));
    assert_eq!((boxed, member), (Some(Material::Out), boxed));
    assert!(leaf.escalations.is_empty(), "{:?}", leaf.escalations);
    assert!(passed(&leaf) > 0, "{leaf:?}");
    assert_eq!(passed(&said), 0);
    let (_, narrow) = over(1e-6, |t| pose.class(t));
    assert!(certifies(&narrow, &said), "{narrow:?} against {said:?}");
}

/// **A reference that a member reads another class by is named.** Two corners
/// share material past the band ([`aimed`]). The witness and its box go past
/// the first reference and read one class; a member reads by it, and reads the
/// other. Nothing in band says so.
#[test]
fn a_reference_that_reads_another_class_at_a_member_is_named() {
    let pose = aimed([0.34, 0.33, -0.88], 30.0);
    let (witness, said) = pose.class(0.0_f64);
    let (boxed, leaf) = over(0.1, |t| pose.class(t));
    let (member, _) = pose.class(0.05_f64);
    assert_eq!(
        (witness, boxed, member),
        (Some(Material::Out), Some(Material::Out), Some(Material::In))
    );
    assert!(leaf.escalations.is_empty(), "{:?}", leaf.escalations);
    assert!(passed(&leaf) > 0, "{leaf:?}");
    assert!(!certifies(&leaf, &said));
}

/// **A reference that every member is refused holds no box open.** A face holds
/// the origin inside, and the first reference stands on its plane: no arc
/// misses a whole plane, so none is placed. The box and its witness go past it
/// and certify in one leaf. Red where such a reference is named, and where the
/// box says that its width lost it.
#[test]
fn a_reference_on_a_whole_plane_holds_no_box_open() {
    let pose = Pose {
        corners: vec![
            vec![
                [0.2212076207562483, -0.9752267369793344, 0.0],
                [-0.9899828012876847, 0.14118800641197746, 0.0],
                [-0.016832590246053103, 0.05051641022247422, -1.0],
            ],
            vec![
                [-0.6852394213328447, 0.7283178807714583, -0.2245682721184986],
                [0.14207485689913069, 0.017468775290040817, -1.0],
                [-0.713466539847542, -0.7006893009872319, -0.2245682721184986],
            ],
        ],
        discs: vec![[0.0, 0.0, -1.0]],
        q: [0.01417750045040152, -0.9977154798835854, 0.2414439169318089],
        slides: [0.0, 0.0, 1.0],
        ..Pose::default()
    };
    let (witness, said) = pose.class(0.0_f64);
    let (boxed, leaf) = over(7.243317507954267e-2, |t| pose.class(t));
    assert_eq!((boxed, witness), (Some(Material::Out), boxed));
    assert!(certifies(&leaf, &said), "{leaf:?} against {said:?}");
}

/// A corner of a face whose point stands off the cone's by `at`,
/// and by `drift` more for a unit of the parameter; and a direction to read,
/// from the cone's point.
#[derive(Debug)]
struct Apart {
    at: P,
    drift: P,
    q: P,
}

impl Apart {
    /// Whether the slack between the two points is why the direction reads
    /// nothing: of its side of a face's plane, and of its side of that face's
    /// first ray.
    fn slack<T: Decide>(&self, t: T) -> [bool; 2] {
        let p = Point3::origin();
        let ray = |r| super::point_ray(p, point::<T>(r));
        let fan = Fan {
            outward: point::<T>([0.0, 0.0, 1.0]) - p,
            apex: point::<T>(self.at) + (point::<T>(self.drift) - p) * t,
            rays: vec![ray([1.0, 0.0, 0.0]), ray([0.0, 1.0, 0.0])],
        };
        let cone = Cone::gathered(p, [fan], Vec::new()).expect("a cone of one face");
        let (s, q, rd) = (&cone.sectors[0], ray(self.q), ConeReading::ByApexes(band()));
        let read = [
            cone.settle_side(s, q, rd),
            Picture::turn(s.wedges[0].0, p, s.outward, q, rd),
        ];
        read.map(|r| matches!(r, Err(Unsettled::Slack)))
    }
}

/// **What the slack takes from a box it takes from every member**, so a
/// reference lost to it needs no name. A corner's point stands off the cone's
/// by a distance that the box moves, and a direction stands off the corner's
/// face, and off its ray, by about that distance: past the band as it reads,
/// and within its zero once the slack is off. In every other box the distance
/// moves by more than the band is wide, so that some members decide past it
/// and the box escalates. Red where such a box is told as one that the slack
/// decided.
#[test]
fn a_boxs_slack_is_every_members() {
    let mut rng = test_utils::fuzz::start("a_boxs_slack_is_every_members");
    let (band, half) = (band(), 1e-3);
    let (zero, past) = (band.zero(), band.escalate());
    let mut met = 0;
    for n in 0..test_utils::fuzz::scaled(60) {
        let slack = rng.range(2.0, 4.0) * past;
        let moved = if n % 2 == 0 {
            rng.range(0.0, 0.8) * zero
        } else {
            rng.range(1.2, 1.8) * past
        };
        let mut off = || slack + rng.range(-1.2, 1.2) * zero;
        let pose = Apart {
            at: [0.0, slack, 0.0],
            drift: [0.0, moved / half, 0.0],
            q: [1.0, off(), off()],
        };
        let boxed = over(half, |t| pose.slack(t));
        met += boxed.iter().filter(|&&slack| slack).count();
        for by in [-1.0, -0.6, -0.2, 0.0, 0.3, 0.7, 1.0] {
            let member = pose.slack(half * by);
            let decided = (0..2).any(|k| boxed[k] && !member[k]);
            assert!(!decided, "{pose:?} at {by}: {member:?} in {boxed:?}");
        }
    }
    println!("{met} readings of a box lost to its slack");
    assert!(met * 10 > 3 * test_utils::fuzz::scaled(60), "{met}");
}
