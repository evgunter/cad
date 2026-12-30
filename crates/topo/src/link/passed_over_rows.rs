//! **What a cone's reading leaves open beside its answer**: a reference that
//! no member of the box could answer by ([`Cone::reads_tied`]), and a wedge's
//! ray that a point is out of by the other ([`Sector::place`]). Each leaves
//! nothing, and each stands where the answer needs it.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::{Cone, ConeReading, Dir, Fan, LinkRead, Material, Place, Sector, Unsettled};
use geom_core::k_stats::Bracket;
use geom_core::test_support::fixture;
use geom_core::test_support::members::{Tally, trial};
use geom_core::{Band, Decide, Interval, ParamSymbol, Point3, Sign, Sym, SymBudget, Tol, Vec3};
use test_utils::fuzz::{self, Rng};

type P = [f64; 3];

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// `read`, and how many escalations it leaves.
fn left<R>(read: impl FnOnce() -> R) -> (R, usize) {
    let bracket = Bracket::open();
    let got = read();
    (got, bracket.finish().escalations.len())
}

/// `read` over the box `± half`, in the scalar of a leaf.
fn over<R>(half: f64, read: impl FnOnce(Sym<Interval>) -> R) -> R {
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    let x = Interval::from_bounds(-half, half);
    let symbol = ParamSymbol::new(test_utils::symbol_id("passed_over"));
    let read = || read(Sym::param_over(symbol, x, -half, half));
    geom_core::sym::with_session(budget, read).0
}

/// The quarter wedge between `+x` and `+y`, its outward `+z`, and a point of
/// its plane.
fn quarter<T: Decide>([x, y]: [T; 2]) -> (Sector<T, Dir<T>>, Dir<T>) {
    let c = fixture::<T>;
    let row = |x, y| Dir::row(Vec3::new(x, y, c(0.0)));
    let wedges = vec![(row(c(1.0), c(0.0)), row(c(0.0), c(1.0)))];
    let quarter = Sector {
        outward: Vec3::new(c(0.0), c(0.0), c(1.0)),
        apex: Point3::origin(),
        wedges,
        closed: false,
    };
    (quarter, row(x, y))
}

/// **A point that one ray decides out of a wedge leaves nothing of the other
/// ray, and one that needs the other ray leaves it.** The point stands in band
/// of the line of `+y`, behind the wedge at `y = −1` and along its ray at
/// `y = 1`; and the mirror of that across the wedge. The box moves how far along
/// it stands.
///
/// Red where a wedge's two rays both stay on the record, or the one that says
/// the point is out does and not that it is; and, at `y = 1`, where the one the
/// answer needs is dropped too.
#[test]
fn a_ray_that_the_answer_needs_not_leaves_nothing() {
    /// Whether `out`, what is left open, and whether the record holds one
    /// verdict, `name`'s that the point is out.
    fn said(name: LinkRead, read: impl FnOnce() -> bool) -> (bool, usize, bool) {
        let bracket = Bracket::open();
        let out = read();
        let log = bracket.finish();
        let says: Vec<_> = log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect();
        let once = says == [(name.erased(), Sign::Negative)];
        (out, log.escalations.len(), once)
    }
    fn read<T: Decide>(t: T, along: f64, swapped: bool) -> [(bool, usize, bool); 2] {
        let c = fixture::<T>;
        let off = c(5.0 * band().zero());
        let point = [off, c(along) + t];
        let at = if swapped { [point[1], point[0]] } else { point };
        let (quarter, x) = quarter(at);
        let (o, rd) = (Point3::origin(), ConeReading::ByApexes(band()));
        [
            said(LinkRead::InSector, || {
                matches!(quarter.place(o, x, rd), Ok(Place::Outside))
            }),
            said(LinkRead::Wedge, || quarter.misses(o, (x, x), rd)),
        ]
    }
    for swapped in [false, true] {
        for (along, out) in [(-1.0, true), (1.0, false)] {
            let point = read(0.0_f64, along, swapped);
            for got in [point, over(0.1, |t| read(t, along, swapped))].concat() {
                assert_eq!(got.0, out, "{along}, {swapped}");
                assert_eq!(got.1 == 0, out, "{along}, {swapped}: {} open", got.1);
                assert!(!out || got.2, "{along}, {swapped}: it says so, once");
            }
        }
    }
}

/// **A place refused beside a ray that may decide is not final.** The point is
/// in band of both rays of the quarter wedge: 5 ε off the first throughout, and
/// off the second by as much, or about the band's edge, where some members
/// decide it out.
///
/// Red where the refusal has the finality of the ray that it names, the first.
#[test]
fn a_place_refused_beside_a_ray_that_may_decide_is_not_final() {
    let (zero, escalate) = (band().zero(), band().escalate());
    let last = |off: f64| {
        over(2.0 * zero, |t| {
            let c = fixture::<Sym<Interval>>;
            let (quarter, x) = quarter([c(off) + t, c(5.0 * zero)]);
            let got = quarter.place(Point3::origin(), x, ConeReading::ByApexes(band()));
            match got {
                Err(Unsettled::InBand(why)) => why.terminal_sliver,
                got => panic!("{off:e}: {got:?}"),
            }
        })
    };
    assert!(last(5.0 * zero), "in band of both at every member");
    assert!(!last(escalate), "a member may be decided out");
}

/// The cone of `corners` at the origin, each its three rays in turn.
fn cone<T: Decide>(corners: &[[P; 3]], (i, j, by): (usize, usize, P), t: T) -> Cone<T, Dir<T>> {
    let (c, o) = (fixture::<T>, Point3::origin());
    let mut fans = Vec::new();
    for (k, corner) in corners.iter().enumerate() {
        let mut far = corner.map(|p| Vec3::new(c(p[0]), c(p[1]), c(p[2])));
        if k == i {
            far[j] = far[j] + Vec3::new(c(by[0]), c(by[1]), c(by[2])) * t;
        }
        for (a, b) in [(0, 1), (1, 2), (2, 0)] {
            fans.push(Fan {
                outward: far[b].cross(far[a]).normalize(),
                apex: o,
                rays: vec![Dir::row(far[b]), Dir::row(far[a])],
            });
        }
    }
    Cone::gathered(o, fans, Vec::new()).unwrap()
}

fn reads<T: Decide>(cone: &Cone<T, Dir<T>>, [x, y, z]: P) -> Option<Material> {
    let c = fixture::<T>;
    let q = Dir::row(Vec3::new(c(x), c(y), c(z)));
    cone.reads_tied(q, &[], band()).ok()
}

/// [`reads`], without a debug build's check that the cone closes.
fn unchecked<T: Decide>(cone: &Cone<T, Dir<T>>, [x, y, z]: P) -> Option<Material> {
    let c = fixture::<T>;
    let q = Dir::row(Vec3::new(c(x), c(y), c(z)));
    let rd = ConeReading::ByApexes(band());
    cone.reads_with(q, &[], (&[], &[]), rd, Cone::end_on_sheets)
        .ok()
}

/// **A reference that no member could answer by leaves nothing beside the
/// answer of the next.** The first corner is 20 ε high, its bounds past the band
/// of its sheets and each reference on it in band of another. The second is
/// plain, and answers.
///
/// - Where the box moves the second corner alone, every member is refused the
///   first's references, and nothing is left open.
/// - Where it moves the first's height, a member may read one of them, and it
///   stays open.
/// - Where the first corner is alone, no reference answers, and the refusal
///   rests on them all.
///
/// Red where every refused reference stays open, where every one is dropped,
/// and where one is dropped though none answers.
#[test]
fn a_reference_that_no_member_could_answer_by_leaves_nothing() {
    let zero = band().zero();
    let high = 20.0 * zero;
    let thin = convex([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.6, 0.6, high]]);
    let plain = convex([[-1.0, -0.2, -0.3], [-0.2, -1.0, -0.3], [-0.7, -0.7, -1.0]]);
    let q = [0.1, -0.2, 1.0];
    let both = [thin, plain];
    let along = (1, 0, [-1.0, -0.2, -0.3]);
    let up = (0, 2, [0.0, 0.0, 1.0]);
    let (got, open) = left(|| reads(&cone(&both, along, 0.0_f64), q));
    assert_eq!((got, open), (Some(Material::Out), 0), "at a point");
    let (got, open) = left(|| over(high, |t| reads(&cone(&both, along, t), q)));
    assert_eq!((got, open), (Some(Material::Out), 0), "at every member");
    let closes = |t| cone(&both, up, t).closes(ConeReading::ByApexes(band()));
    let (_, elsewhere) = left(|| over(1.5 * zero, closes));
    assert_eq!(elsewhere, 0, "what is open is a reference's");
    let (got, open) = left(|| over(1.5 * zero, |t| reads(&cone(&both, up, t), q)));
    assert_eq!(got, Some(Material::Out), "a box of the height");
    assert!(open > 0, "a member may read one");
    let (got, open) = left(|| reads(&cone(&[thin], up, 0.0_f64), q));
    assert_eq!(got, None, "none answers");
    assert!(open > 0, "the refusal rests on them");
}

fn unit(rng: &mut Rng) -> P {
    loop {
        let v = [0; 3].map(|_| rng.range(-1.0, 1.0));
        let n = v.iter().map(|x| x * x).sum::<f64>().sqrt();
        if n > 0.1 && n < 1.0 {
            return v.map(|x| x / n);
        }
    }
}

/// `corner`, its rays in the turn that has its material inside.
fn convex([a, b, c]: [P; 3]) -> [P; 3] {
    let [u, v, w] = [a, b, c].map(|p| Vec3::new(p[0], p[1], p[2]));
    if u.cross(v).dot(w) > 0.0 {
        [a, b, c]
    } else {
        [b, a, c]
    }
}

/// A family of cones, each with the probe it is read at.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Family {
    /// One corner about as thin as the band, with a plain one beside it or not.
    Thin,
    /// Two that stand apart, or share less than the band.
    Apart,
    /// Two that share material to any depth, whose references read two classes.
    Sharing,
    /// Two that share material beside a needle face some 20 to 45 ε across, the
    /// arc to the first reference passing behind it.
    Needle,
    /// Two of which the first has a reference along an edge of the second, some
    /// ε off its face there. The box turns that edge in its face, so some members
    /// have the reference on the face and some off it.
    Edge,
}

fn normal(p: P) -> P {
    let long = p.iter().map(|x| x * x).sum::<f64>().sqrt();
    p.map(|x| x / long)
}

/// Two corners about `+x` that share material, a needle face up `z`, `wide` ε
/// across, its third ray to `side`, and the probe whose arc to the first
/// corner's reference passes `aside` ε beside the needle's first ray run back.
fn behind_a_needle(wide: f64, side: f64, aside: f64) -> (Vec<[P; 3]>, P) {
    let eps = Tol::witness().eps();
    let first = convex([[1.0, 0.5, 0.1], [1.0, -0.2, 0.8], [1.0, 0.1, -0.7]].map(normal));
    let second = convex([[1.0, 0.6, 0.5], [1.0, -0.2, 0.3], [1.0, 0.2, 1.1]].map(normal));
    let needle = convex([[0.0, 0.0, 1.0], [0.0, wide * eps, 1.0], [side, 0.0, 0.8]]);
    let w = normal([0, 1, 2].map(|i| first[0][i] + first[1][i]));
    let q = normal([-0.8 * w[0], aside * eps - 0.8 * w[1], -1.0 - 0.8 * w[2]]);
    (vec![first, second, needle], q)
}

fn cross(a: P, b: P) -> P {
    [0, 1, 2].map(|i| {
        let (j, k) = ((i + 1) % 3, (i + 2) % 3);
        a[j] * b[k] - a[k] * b[j]
    })
}

/// The pose of [`Family::Edge`]: the edge is 0.05 to 1 long, so the reference's
/// side of the face reads at that length where it is on the face, and out at its
/// own where it is off.
fn along_an_edge(rng: &mut Rng) -> (Vec<[P; 3]>, P, (usize, usize, P), f64) {
    let eps = Tol::witness().eps();
    let short = [0.05, 0.1, 0.3, 1.0][rng.below(4)];
    let w = normal([1.0, 0.0, rng.range(-12.0, 12.0) * eps / short]);
    let u = normal(cross(w, unit(rng)));
    let ends = [0.5, -0.5].map(|s| [0, 1, 2].map(|i| w[i] + s * u[i]));
    let [a, b] = ends.map(|p| normal(p).map(|x| 3.0 * x));
    let first = convex([a, b, unit(rng).map(|x| 2.0 * x)]);
    let edge = [short, 0.0, 0.0];
    let side = [1.0, -1.0][rng.below(2)] * rng.range(0.4, 1.2);
    let beside = [short * rng.range(-0.5, 0.8), short * side, 0.0];
    let second = convex([edge, beside, unit(rng)]);
    let turned = second.iter().position(|&p| p == edge).expect("the edge");
    let half = [1e-3 * eps, eps, 1e3 * eps, 1e-3, 1e-2][rng.below(5)] * rng.range(0.5, 1.5);
    let q = unit(rng);
    (vec![first, second], q, (1, turned, [0.0, 1.0, 0.0]), half)
}

/// A cone of `family`, its probe, the ray that the box moves and which way, and
/// how far.
fn posed(rng: &mut Rng, family: Family) -> (Vec<[P; 3]>, P, (usize, usize, P), f64) {
    let eps = Tol::witness().eps();
    if family == Family::Needle {
        let side = [0.7, -0.7][rng.below(2)] * rng.range(0.8, 1.2);
        let (corners, q) = behind_a_needle(rng.range(20.0, 45.0), side, rng.range(-20.0, 0.0));
        let half = [1.0, 4.0, 8.0][rng.below(3)] * eps;
        return (corners, q, (0, 0, [0.0, 1.0, 0.0]), half);
    }
    if family == Family::Edge {
        return along_an_edge(rng);
    }
    let corners = drawn(rng, family);
    let (i, j) = (rng.below(corners.len()), rng.below(3));
    // Along its own ray, or any way.
    let by = if rng.below(2) == 0 {
        corners[i][j]
    } else {
        unit(rng)
    };
    let long = [0.3, 1.0, 10.0][rng.below(3)];
    let q = unit(rng).map(|x| x * long);
    let half = [1e-3 * eps, eps, 1e-6, 1e-3, 0.03][rng.below(5)];
    (corners, q, (i, j, by), half)
}

/// The corners of a [`Family`] but the last two.
fn drawn(rng: &mut Rng, family: Family) -> Vec<[P; 3]> {
    let zero = band().zero();
    let hair = [0.3, 0.9, 1.5, 3.0, 6.0, 12.0, 40.0][rng.below(7)] * rng.range(0.7, 1.4) * zero;
    let len = |rng: &mut Rng| [0.05, 0.3, 1.0, 3.0][rng.below(4)];
    let mut corners = if family == Family::Thin {
        let (a, b, up) = (unit(rng), unit(rng), unit(rng));
        let (u, v) = (rng.range(0.1, 1.2), rng.range(0.1, 1.2));
        let c = [0, 1, 2].map(|i| u * a[i] + v * b[i] + hair * up[i]);
        let mut corners = vec![convex([a, b, c])];
        if rng.below(2) == 0 {
            let d = [0, 1, 2].map(|i| -(a[i] + b[i]));
            let s = [0, 1, 2].map(|i| d[i] + 0.2 * up[i]);
            let r = [0, 1, 2].map(|i| d[i] - 0.2 * up[i] + 0.1 * a[i]);
            corners.push(convex([d, s, r]));
        }
        corners
    } else {
        let past = if family == Family::Sharing {
            [0.01, 0.2, 0.8][rng.below(3)] * rng.range(0.5, 1.5)
        } else if rng.below(2) == 0 {
            -hair
        } else {
            0.95 * zero * rng.unit()
        };
        let l = [0; 3].map(|_| len(rng));
        let first = [[l[0], 0.0, 0.0], [0.0, l[1], 0.0], [0.0, 0.0, l[2]]];
        let (y, z, lean) = (
            rng.range(0.1, 0.9),
            rng.range(0.1, 0.9),
            rng.range(-0.6, 0.6),
        );
        let m = len(rng);
        let second = [
            [past, m, y * m],
            [-l[0], lean, rng.range(-0.3, 0.3)],
            [past, z * m, m],
        ];
        vec![convex(first), convex(second)]
    };
    for corner in &mut corners {
        corner.rotate_left(rng.below(3));
    }
    if rng.below(2) == 0 {
        corners.reverse();
    }
    corners
}

/// **A box that answers with nothing open answers as every member does**, in the
/// scalar of a leaf: no member reads another class, none refuses, and each
/// leaves the box's verdicts. Where corners share material
/// their references read two classes, so a reference that goes off the record
/// and that a member answers by shows here.
///
/// Red where every refused reference goes, and where one goes by the reading
/// that its refusal names, though another of its run may be decided.
#[test]
fn a_box_with_nothing_open_reads_as_every_member() {
    let tol = Tol::witness();
    let mut rng = fuzz::start("references passed over");
    for family in [
        Family::Thin,
        Family::Apart,
        Family::Sharing,
        Family::Needle,
        Family::Edge,
    ] {
        let mut tally = Tally::default();
        for _ in 0..fuzz::scaled(80) {
            let (corners, q, by, half) = posed(&mut rng, family);
            trial(
                &mut tally,
                (half, tol),
                |_| over(half, |x| unchecked(&cone(&corners, by, x), q)),
                |t| unchecked(&cone(&corners, by, t), q),
                || format!("{family:?}: {corners:?}, {by:?} ± {half:e}, {q:?}"),
            );
        }
        println!("{family:?}: {tally:?}");
        tally.holds(&fuzz::replay(), 5);
    }
}

/// **A reference that a member could answer by stays open, where the first of a
/// wedge's two rays is in band throughout and the second only straddles the
/// band's edge.** Two corners about `+x` share material, and their references
/// read two classes. The arc to the first passes behind a needle face, in band
/// of one ray's line and about 10 ε off the other's: a member that decides the
/// other is out of the wedge by it and answers by that reference, and the rest
/// go on to a later one. The box moves the first corner alone.
///
/// Red where the refusal names the first ray's reading and is taken for every
/// member's.
#[test]
fn a_reference_that_a_wedges_other_ray_may_settle_stays_open() {
    let eps = Tol::witness().eps();
    for (wide, aside) in [(28.0, -5.0), (33.0, -10.0), (38.0, -15.0)] {
        for side in [0.7, -0.7] {
            let (corners, q) = behind_a_needle(wide, side, aside);
            let along = (0, 0, [0.0, 1.0, 0.0]);
            let half = 4.0 * eps;
            let (got, open) = left(|| over(half, |t| reads(&cone(&corners, along, t), q)));
            let member = |k: i32| {
                let t = half * f64::from(k) / 12.0;
                reads(&cone(&corners, along, t), q)
            };
            let other = (-12..=12).map(member).find(|&one| one != got);
            assert!(other.is_some(), "{wide}, {side}: the pose parts");
            assert!(open > 0, "{wide}, {side}: {got:?} clean over {other:?}");
        }
    }
}

/// **A reference that some members have off a face stays open.** The first
/// corner's first reference runs along an edge of the second, 0.3 long, and
/// 5 ε off its face there. The box turns that edge in its face by 1e-3, so
/// about half of its members have the reference off the face, read its side of
/// it over the reference's own length, decide it, and answer by it; the rest
/// have it on the face, in band there, and go on. The corners share material,
/// and the two answers are two classes.
///
/// Red where the side read over the least length, in band throughout, is taken
/// for the reading of every member, whatever it is over the greatest.
///
/// Read by [`Cone::reads_with`], since what a debug build's check that the cone
/// closes leaves open would stand on the record here, and a release build has none.
#[test]
fn a_reference_that_some_members_have_off_a_face_stays_open() {
    let rise = 2.0 * 5.0 * Tol::witness().eps() / 0.3;
    let corners = [
        [
            [2.0, -1.0, rise - 1.0],
            [2.0, 1.0, rise + 1.0],
            [0.5, -2.0, 1.0],
        ],
        [[0.0, -0.3, 0.0], [0.3, 0.0, 0.0], [0.3, 0.2, 1.0]],
    ];
    let (half, turned, q) = (1e-3, (1, 1, [0.0, 1.0, 0.0]), [-0.3, 0.65, -0.7]);
    let at = |t| unchecked(&cone(&corners, turned, t), q);
    let (got, open) = left(|| over(half, |t| unchecked(&cone(&corners, turned, t), q)));
    let (off, on) = (at(-0.5 * half), at(0.5 * half));
    assert_eq!((off, on), (Some(Material::Out), Some(Material::In)));
    assert!(open > 0, "{got:?} clean over {off:?} and {on:?}");
}

/// **A length that only some members of a box have settles nothing for the
/// rest.** The first corner's first reference runs along an edge of the second,
/// 0.05 long, about 5 ε off its face there, and the box turns that edge in its
/// face: the members that have the reference on the face read the arc to it out
/// at the edge's length, and the others at the reference's own, 2.7. At the
/// lesser the arc does not miss a sector, by a ray in band throughout, and at the
/// members between it does. All answer alike, and by two records.
///
/// Red where that stretch is taken for every member's: the box is then clean,
/// beside a witness of another record, so the leaf is refused and never split.
///
/// At its own band, since the pose is one that a draw found at it.
#[test]
fn a_length_that_some_members_have_settles_nothing_for_the_rest() {
    let band = Band::new(1e-9, 1e-8).unwrap();
    let corners = [
        [
            [2.683281579953253, 0.4030124355755034, -1.2796800144782579],
            [2.6832815660462415, -0.4030125281692288, 1.2796800144782579],
            [1.5158811893820177, -1.3045054140955872, 0.01923133570660821],
        ],
        [
            [0.03763276028694168, 0.05814704127787047, 0.0],
            [0.05, 0.0, 0.0],
            [
                -0.7766139880925088,
                0.6138013506776484,
                -0.14184010506673814,
            ],
        ],
    ];
    let half = 1.3050393848286466e-9;
    let q = Vec3::new(
        0.9444435942655363,
        -0.30360534748069234,
        0.12589714147637868,
    );
    fn read<T: Decide>(corners: &[[P; 3]], t: T, q: Vec3<f64>, band: Band) -> Option<Material> {
        let cone = cone(corners, (1, 1, [0.0, 1.0, 0.0]), t);
        let q = Dir::row(q.map(fixture::<T>));
        let rd = ConeReading::ByApexes(band);
        cone.reads_with(q, &[], (&[], &[]), rd, Cone::end_on_sheets)
            .ok()
    }
    let member = |k: f64| {
        let bracket = Bracket::open();
        let got = read(&corners, k * half, q, band);
        let log = bracket.finish();
        let says: Vec<_> = log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect();
        (got, says)
    };
    let members = [-1.0, -0.5, 0.0, 0.5, 1.0].map(member);
    assert!(
        members
            .iter()
            .all(|one| one.0 == members[0].0 && one.0.is_some())
    );
    assert!(
        members.iter().any(|one| one.1 != members[0].1),
        "the pose parts"
    );
    let bracket = Bracket::open();
    let got = over(half, |t| read(&corners, t, q, band));
    let log = bracket.finish();
    assert!(
        log.left_open().any(),
        "{got:?} clean over members of two records"
    );
}
