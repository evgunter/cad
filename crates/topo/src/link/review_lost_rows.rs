//! Review draws: a cone whose corners' points are known to a box, so what a
//! decision charges between two of them is wide, against members whose points
//! coincide within the band.

#![allow(missing_docs, unreachable_pub, clippy::print_stdout, clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use super::{Cone, ConeReading, Dir, Fan, Material, NOTES};
use geom_core::k_stats::{Bracket, Recorded};
use geom_core::Real;
use geom_core::{Band, Decide, Interval, ParamSymbol, Point3, Sign, Sym, SymBudget, Tol};
use std::collections::BTreeMap;

pub struct Rng(u64);
impl Rng {
    fn word(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    fn unit(&mut self) -> f64 {
        (self.word() >> 11) as f64 / (1u64 << 53) as f64
    }
    fn range(&mut self, a: f64, b: f64) -> f64 {
        a + (b - a) * self.unit()
    }
    fn log_uniform(&mut self, a: f64, b: f64) -> f64 {
        (self.range(a.ln(), b.ln())).exp()
    }
    fn below(&mut self, n: usize) -> usize {
        (self.word() % n as u64) as usize
    }
}
fn start(name: &str) -> Rng {
    let seed = (std::env::var("REVIEW_SEED").ok()).and_then(|n| n.parse().ok()).unwrap_or(12205);
    println!("{name}: REVIEW_SEED={seed}");
    Rng(seed)
}

type P = [f64; 3];

fn band() -> Band {
    Band::linear(Tol::witness()).expect("the witness band")
}

fn point<T: Decide>([x, y, z]: P) -> Point3<T> {
    let c = T::from_f64;
    Point3::new(c(x), c(y), c(z))
}

#[derive(Clone, Debug)]
struct Case {
    corners: Vec<Vec<P>>,
    /// Which corner leaves the cone's point, and which way.
    off: (usize, P),
    /// A ray between two of a face's: corner, face, how far across.
    split: Option<(usize, usize, f64)>,
    moved: (usize, usize),
    lean: P,
    q: P,
    given: Vec<(usize, Sign)>,
    /// Each corner's point off the cone's, the same at every member.
    ties: Vec<P>,
    band: Band,
    /// Whole planes about the cone's point, and how the probe moves.
    discs: Vec<P>,
    slides: P,
}

impl Case {
    fn cone<T: Decide>(&self, t: T, gap: T) -> (Cone<T, Dir<T>>, Dir<T>) {
        let p = Point3::origin();
        let ray = |q: Point3<T>| {
            let v = q - p;
            let l = geom_core::Lever::of_consumed_extent(v.norm());
            Dir::at(geom_core::UnitVec3::along(v), geom_brep::LeverBounds::Exact(l))
        };
        let mut fans = Vec::new();
        for (i, rays) in self.corners.iter().enumerate() {
            let rays: Vec<Point3<T>> = (rays.iter().enumerate())
                .map(|(j, &r)| {
                    let far = point::<T>(r);
                    if (i, j) == self.moved {
                        far + (point::<T>(self.lean) - p) * t
                    } else {
                        far
                    }
                })
                .collect();
            let mut apex = p;
            if self.off.0 == i {
                apex = p + (point::<T>(self.off.1) - p) * gap;
            }
            if let Some(&tie) = self.ties.get(i) {
                apex = point(tie);
            }
            for j in 0..rays.len() {
                let (a, b) = (rays[j], rays[(j + 1) % rays.len()]);
                let mut held = vec![ray(b)];
                if let Some((c, f, x)) = self.split
                    && (c, f) == (i, j)
                {
                    held.push(ray(b + (a - b) * T::from_f64(x)));
                }
                held.push(ray(a));
                fans.push(Fan {
                    outward: (b - p).cross(a - p).normalize(),
                    apex,
                    rays: held,
                });
            }
        }
        let discs: Vec<_> = self.discs.iter().map(|&n| point::<T>(n) - p).collect();
        let q = point::<T>(self.q) + (point::<T>(self.slides) - p) * t;
        (Cone::gathered(p, fans, discs).expect("faces"), ray(q))
    }

    fn class<T: Decide>(&self, t: T, gap: T) -> (Option<Material>, Recorded, Vec<&'static str>) {
        let (cone, q) = self.cone(t, gap);
        let rd = ConeReading::ByApexes(self.band);
        NOTES.with(|n| n.borrow_mut().clear());
        let bracket = Bracket::open();
        let got = cone
            .reads_with(q, &self.given, (&[], &[]), rd, Cone::end_on_sheets)
            .ok();
        let log = bracket.finish();
        (got, log, NOTES.with(|n| n.borrow().iter().copied().collect()))
    }
}

fn over<R>(half: f64, gap: f64, read: impl FnOnce(Sym<Interval>, Sym<Interval>) -> R) -> R {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let of = |name: &str, h: f64| {
        Sym::param_over(
            ParamSymbol::new(name.bytes().fold(7u64, |h, b| h.wrapping_mul(131).wrapping_add(u64::from(b)))),
            Interval::from_bounds(-h, h),
            -h,
            h,
        )
    };
    geom_core::sym::with_session(budget, || read(of("review_t", half), of("review_gap", gap))).0
}

fn alike(a: &Recorded, b: &Recorded) -> bool {
    let of = |r: &Recorded| {
        let v: Vec<_> = r.verdicts.iter().map(|v| (v.predicate, v.sign)).collect();
        let m: Vec<_> = r.marks.iter().map(|m| (m.site, m.item)).collect();
        (v, m)
    };
    of(a) == of(b)
}

#[derive(Default, Debug)]
struct Seen {
    boxes: usize,
    /// Answers as the witness on another record, nothing open: `Parted`.
    parted: usize,
    /// Answers with nothing open, and a member reads otherwise or refuses:
    /// wrong wherever only the answer is recorded (the reader door).
    door_wrong: usize,
    /// And certifies step by step.
    certified_wrong: usize,
    /// Refuses with nothing open where the witness answers.
    silent_refusal: usize,
    first: Option<String>,
    wrong: Option<String>,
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

fn turned(mut rays: Vec<P>) -> Vec<P> {
    let [a, b, c] = [rays[0], rays[1], rays[2]];
    let turn = a[0] * (b[1] * c[2] - b[2] * c[1])
        + a[1] * (b[2] * c[0] - b[0] * c[2])
        + a[2] * (b[0] * c[1] - b[1] * c[0]);
    if turn < 0.0 {
        rays.swap(0, 1);
    }
    rays
}

fn draw(rng: &mut Rng, share: bool, given: bool) -> Case {
    let zero = band().zero();
    let mut corners = if share {
        (0..2)
            .map(|_| turned((0..3).map(|_| unit(rng)).collect()))
            .collect()
    } else {
        // Either side of the plane x = 0.
        let (y, z) = (rng.range(0.1, 0.9), rng.range(0.1, 0.9));
        vec![
            vec![[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            vec![[-0.3, 1.0, y], [-1.0, rng.range(-0.6, 0.6), 0.0], [-0.3, z, 1.0]],
        ]
    };
    for corner in &mut corners {
        corner.rotate_left(rng.below(3));
    }
    if rng.below(2) == 0 {
        corners.swap(0, 1);
    }
    let split = (rng.below(2) == 0).then(|| {
        let x = [0.5, 0.2, 0.7 * zero, 5.0 * zero, 1.0 - 0.7 * zero][rng.below(5)];
        (rng.below(2), rng.below(3), x)
    });
    let long = [0.3, 1.0, 10.0][rng.below(3)];
    let mut q = unit(rng).map(|x| x * long);
    let mut sides = Vec::new();
    if given {
        // On one face's plane, and that face's side given as a curved face's
        // own reading gives it; or off it, as the plane reads it.
        let (i, j) = (rng.below(2), rng.below(3));
        let (a, b) = (corners[i][j], corners[i][(j + 1) % 3]);
        let (u, v) = (rng.range(-0.3, 1.0), rng.range(-0.3, 1.0));
        q = [0, 1, 2].map(|k| long * (u * a[k] + v * b[k]));
        let side = [Sign::Positive, Sign::Negative][rng.below(2)];
        sides.push((3 * i + j, side));
    }
    Case {
        off: (rng.below(2), unit(rng)),
        split,
        moved: (rng.below(2), rng.below(3)),
        lean: unit(rng),
        q,
        given: sides,
        ties: Vec::new(),
        band: band(),
        discs: Vec::new(),
        slides: [0.0; 3],
        corners,
    }
}

/// What the four roads by which a reading is lost to the slack leave.
pub fn review_boxes_over_a_wide_gap() {
    let n = std::env::var("REVIEW_N").ok().and_then(|n| n.parse().ok()).unwrap_or(3000);
    let mut rng = start("review_boxes_over_a_wide_gap");
    for (share, given) in [(false, false), (true, false), (false, true), (true, true)] {
        let mut seen: BTreeMap<String, Seen> = BTreeMap::new();
        for _ in 0..n {
            let case = draw(&mut rng, share, given);
            let gap = [1e-6, 1e-2, 0.1, 0.3, 1.0][rng.below(5)];
            let half = [0.0, 1e-6][rng.below(2)];
            let (witness, said, _) = case.class(0.0, 0.0);
            let Some(answer) = witness else { continue };
            let (boxed, leaf, notes) = over(half, gap, |t, g| case.class(t, g));
            let s = seen.entry(notes.join(" ")).or_default();
            s.boxes += 1;
            if leaf.left_open().any() {
                continue;
            }
            let e = 0.9 * band().zero();
            let members = [(0.0, e), (0.0, -e), (half, e), (-half, -e), (half, 0.0)]
                .map(|(t, g)| case.class(t, g).0);
            let tell = || format!("{case:?} ±{half} gap {gap}: {witness:?} box {boxed:?} {members:?}");
            if boxed.is_none() {
                s.silent_refusal += 1;
                continue;
            }
            if boxed == witness && !alike(&leaf, &said) {
                s.parted += 1;
                s.first.get_or_insert_with(tell);
            }
            if boxed != Some(answer) || members.iter().any(|m| *m != boxed) {
                s.door_wrong += 1;
                s.wrong.get_or_insert_with(tell);
                s.certified_wrong += usize::from(boxed == witness && alike(&leaf, &said));
            }
        }
        println!("== share {share}, given {given}");
        for (notes, s) in &seen {
            println!(
                "[{notes}] boxes {} parted {} door_wrong {} certified_wrong {} silent_refusal {}",
                s.boxes, s.parted, s.door_wrong, s.certified_wrong, s.silent_refusal
            );
            for (what, tell) in [("parted", &s.first), ("wrong", &s.wrong)] {
                if let Some(tell) = tell {
                    println!("    {what}: {tell}");
                }
            }
        }
    }
}

/// The record without the names of passed references.
fn unnamed(r: &Recorded) -> Recorded {
    let site = super::REFERENCES_PASSED.site();
    let mut r = r.clone();
    r.marks.retain(|m| m.site != site);
    r
}

#[derive(Default, Debug)]
struct Tally {
    boxes: usize,
    named: usize,
    /// Certified with the names left out (main), and with them.
    main: usize,
    here: usize,
    /// Named at the witness itself, a plain number, which reads a class.
    named_at_witness: usize,
    /// Certified on main and named here at this width.
    lost: usize,
    /// How many leaves, and how much of the width uncertified, a bisection to
    /// depth 6 makes of each of these.
    leaves: Vec<(usize, f64)>,
    /// The box answers as its witness, on another record, with nothing open:
    /// under main's rule and under this one.
    parted: [usize; 2],
    /// The box answers with nothing open, and a member reads otherwise or
    /// refuses: under main's rule and under this one.
    wrong: [usize; 2],
    /// Of the wrong and the parted under main's rule, those lost to a slack
    /// alone.
    by_slack: usize,
    says: Vec<String>,
}

fn leaves(case: &Case, said: &Recorded, witness: Option<Material>, (lo, hi): (f64, f64), depth: u32) -> (usize, f64) {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let x = Interval::from_bounds(lo, hi);
    let (got, leaf, _) = geom_core::sym::with_session(budget, || {
        case.class(Sym::param_over(ParamSymbol::new(5), x, lo, hi), Sym::from_f64(0.0))
    })
    .0;
    if got == witness && !leaf.left_open().any() && alike(&leaf, said) {
        return (1, 0.0);
    }
    if depth == 6 {
        return (1, hi - lo);
    }
    let mid = 0.5 * (lo + hi);
    let a = leaves(case, said, witness, (lo, mid), depth + 1);
    let b = leaves(case, said, witness, (mid, hi), depth + 1);
    (a.0 + b.0, a.1 + b.1)
}

fn take(tally: &mut Tally, case: &Case, half: f64, inside: usize, rng: &mut Rng) {
    let (witness, said, at) = case.class(0.0_f64, 0.0);
    if witness.is_none() {
        return;
    }
    let (boxed, leaf, notes) = over(half, 0.0, |t, g| case.class(t, g));
    tally.boxes += 1;
    let named = notes.iter().any(|n| n.starts_with("0:"));
    let slack = notes.iter().any(|n| n.contains("slack")) && !notes.contains(&"0:named-spread");
    tally.named += usize::from(named);
    let tell = |what: &str, members: &[Option<Material>]| {
        format!("{what}: {case:?} ±{half:e}: {witness:?} box {boxed:?} {notes:?} {members:?}")
    };
    if at.iter().any(|n| n.starts_with("0:")) {
        tally.named_at_witness += 1;
        if tally.named_at_witness <= 2 {
            tally.says.push(tell("NAMED AT WITNESS", &[]));
        }
    }
    let main = |r: &Recorded| !unnamed(r).left_open().any();
    let certified = boxed == witness
        && main(&leaf)
        && main(&said)
        && alike(&unnamed(&leaf), &unnamed(&said));
    let here = boxed == witness
        && !leaf.left_open().any()
        && !said.left_open().any()
        && alike(&leaf, &said);
    tally.main += usize::from(certified);
    tally.here += usize::from(here);
    if certified && !here {
        tally.lost += 1;
        tally.leaves.push(leaves(case, &said, witness, (-half, half), 0));
        if tally.lost <= 2 {
            tally.says.push(tell("LOST", &[]));
        }
    }
    if boxed.is_none() || !main(&leaf) {
        return;
    }
    let open = leaf.left_open().any();
    let parted = boxed == witness && !alike(&unnamed(&leaf), &unnamed(&said));
    if parted {
        tally.parted[0] += 1;
        tally.by_slack += usize::from(slack);
        if !open {
            tally.parted[1] += 1;
            if tally.parted[1] <= 2 {
                tally.says.push(tell("PARTED", &[]));
            }
        }
    }
    let members: Vec<_> = (0..=inside)
        .map(|k| half * (2.0 * f64::from(u32::try_from(k).unwrap()) / f64::from(u32::try_from(inside).unwrap()) - 1.0))
        .chain((0..inside).map(|_| rng.range(-half, half)))
        .map(|t| case.class(t, 0.0).0)
        .collect();
    if members.iter().any(|m| *m != boxed) {
        tally.wrong[0] += 1;
        tally.by_slack += usize::from(slack);
        if !open {
            tally.wrong[1] += 1;
            if tally.wrong[1] <= 2 {
                tally.says.push(tell("WRONG", &members));
            }
        }
    }
}

fn n(or: usize) -> usize {
    std::env::var("REVIEW_N").ok().and_then(|n| n.parse().ok()).unwrap_or(or)
}

/// Corners a tie off the cone's point either way, short probes and edges, at
/// ambiguity multipliers from just past the floor up.
pub fn review_ties_at_a_small_multiplier() {
    let mut rng = start("review_ties_at_a_small_multiplier");
    let zero = band().zero();
    for k in [2.1, 2.5, 4.0, 10.0] {
        for half in [0.0, 1e-3 * zero, 0.3 * zero, 3.0 * zero, 1e-3] {
            let mut tally = Tally::default();
            for _ in 0..n(150) {
                let share = rng.below(2) == 0;
                let mut case = draw(&mut rng, share, false);
                case.band = Band::new(zero, k * zero).unwrap();
                let u = unit(&mut rng);
                case.ties = vec![u.map(|x| 0.95 * zero * x), u.map(|x| -0.95 * zero * x)];
                let short = rng.log_uniform(2.0 * zero, 60.0 * zero);
                let l = case.q.iter().map(|x| x * x).sum::<f64>().sqrt();
                case.q = case.q.map(|x| x / l * short);
                if rng.below(2) == 0 {
                    let i = rng.below(2);
                    let r = rng.log_uniform(5.0 * zero, 100.0 * zero);
                    case.corners[i] = case.corners[i].iter().map(|p| p.map(|x| x * r)).collect();
                }
                take(&mut tally, &case, half, 6, &mut rng);
            }
            println!("K {k} half {half:e}: {tally:#?}");
        }
    }
}

/// The face of `two_faces`' pose: a probe a few bands long before two faces
/// whose points stand 1.9 bands apart, its nearest reference lost to that.
pub fn review_a_slack_that_every_member_has() {
    let zero = band().zero();
    let g = 0.95 * zero;
    let (c, s) = (30f64.to_radians().cos(), 30f64.to_radians().sin());
    let mut rng = start("review_a_slack_that_every_member_has");
    let mut tally = Tally::default();
    for _ in 0..n(400) {
        let turn = rng.range(-1.0, 1.0);
        // Two octant-like corners: one on z = 0's under side, one leaning.
        let l = rng.log_uniform(3.0 * zero, 12.0 * zero);
        let case = Case {
            corners: vec![
                turned(vec![[1.0, -0.4, 0.0], [1.0, 0.4, 0.0], [0.3, 0.0, -1.0]]),
                turned(vec![[-c, 0.4, s], [-c, -0.4, s], [-0.9, 0.0, -0.4]]),
            ],
            off: (9, [0.0; 3]),
            split: None,
            moved: (rng.below(2), rng.below(3)),
            lean: unit(&mut rng),
            q: [0.6 * l, 0.1 * turn * l, 0.8 * l],
            given: Vec::new(),
            ties: vec![[0.0, g, 0.0], [0.0, -g, 0.0]],
            band: Band::new(zero, 2.1 * zero).unwrap(),
            discs: Vec::new(),
            slides: [0.0; 3],
        };
        let half = [0.0, 1e-6 * zero, 1e-3 * zero][rng.below(3)];
        take(&mut tally, &case, half, 4, &mut rng);
    }
    println!("{tally:#?}");
}

/// A needle set by the first reference's arc: a corner whose face's two rays
/// stand some 5 to 45 bands apart about the place where the arc comes to that
/// face, so the box straddles one ray, the other, or both.
pub fn review_needles_by_the_first_arc() {
    let mut rng = start("review_needles_by_the_first_arc");
    let zero = band().zero();
    let norm = |p: P| p.map(|x| x / p.iter().map(|x| x * x).sum::<f64>().sqrt());
    for moves in ["needle", "first", "wide"] {
        let mut tally = Tally::default();
        for _ in 0..n(1500) {
            // Two corners that share material about +x, or stand apart.
            let share = rng.below(3) > 0;
            let mut corners = draw(&mut rng, share, false).corners;
            let q = unit(&mut rng);
            // The first sector is the first corner's face of rays 0 and 1.
            let (a, b) = (norm(corners[0][0]), norm(corners[0][1]));
            let w = norm([0, 1, 2].map(|i| corners[0][0][i] + corners[0][1][i]));
            let _ = (a, b);
            let f = rng.range(0.15, 0.85);
            let at = norm([0, 1, 2].map(|i| q[i] * (1.0 - f) + w[i] * f));
            // Across the arc: along its normal the needle's rays part.
            let across = norm([
                q[1] * w[2] - q[2] * w[1],
                q[2] * w[0] - q[0] * w[2],
                q[0] * w[1] - q[1] * w[0],
            ]);
            let tilt = unit(&mut rng);
            let up = norm([0, 1, 2].map(|i| across[i] + 0.6 * tilt[i]));
            let wide = rng.range(5.0, 45.0) * zero;
            let from = rng.range(-1.2, 0.2) * wide;
            let ray = |d: f64| [0, 1, 2].map(|i| at[i] + d * up[i]);
            let third = unit(&mut rng);
            let needle = turned(vec![ray(from), ray(from + wide), third]);
            corners.push(needle);
            if rng.below(3) == 0 {
                corners.swap(1, 2);
            }
            let moved = match moves {
                "first" => (0, rng.below(3)),
                _ => (corners.iter().position(|c| c.contains(&third)).unwrap(), rng.below(3)),
            };
            let half = match moves {
                "wide" => rng.log_uniform(20.0 * zero, 0.3),
                _ => rng.log_uniform(0.5 * zero, 30.0 * zero),
            };
            let case = Case {
                corners,
                off: (9, [0.0; 3]),
                split: None,
                moved,
                lean: if rng.below(2) == 0 { up } else { unit(&mut rng) },
                q: q.map(|x| x * [0.3, 1.0, 10.0][rng.below(3)]),
                given: Vec::new(),
                ties: Vec::new(),
                band: band(),
        discs: Vec::new(),
        slides: [0.0; 3],
            };
            take(&mut tally, &case, half, 24, &mut rng);
        }
        println!("moves {moves}: {tally:#?}");
    }
}

/// A probe that comes to a plane which a face of the cone lies in: with a whole
/// plane there (`disc`), or another corner's face coplanar with it. The box
/// moves the probe over a share of its height.
pub fn review_a_probe_comes_to_a_shared_plane() {
    let mut rng = start("review_a_probe_comes_to_a_shared_plane");
    for disc in [true, false] {
        for share in [0.02, 0.3, 0.6, 0.9] {
            let mut tally = Tally::default();
            for _ in 0..n(400) {
                let r = |rng: &mut Rng| rng.range(0.0, core::f64::consts::TAU);
                // A corner under (or over) z = 0 with a face on it, and another
                // clear of it or, with no disc, on it too.
                let corner = |rng: &mut Rng, flat: bool| {
                    let a = r(rng);
                    let wide = rng.range(0.4, 2.4);
                    let lift = if flat { 0.0 } else { rng.range(-0.6, -0.1) };
                    turned(vec![
                        [a.cos(), a.sin(), lift],
                        [(a + wide).cos(), (a + wide).sin(), lift],
                        [rng.range(-0.3, 0.3), rng.range(-0.3, 0.3), -1.0],
                    ])
                };
                let mut corners = vec![corner(&mut rng, true), corner(&mut rng, !disc)];
                if rng.below(2) == 0 {
                    corners.reverse();
                }
                for c in &mut corners {
                    c.rotate_left(rng.below(3));
                }
                let u = unit(&mut rng);
                let z = rng.range(0.05, 1.0) * [1.0, -1.0][rng.below(2)];
                let case = Case {
                    corners,
                    off: (9, [0.0; 3]),
                    split: None,
                    moved: (9, 0),
                    lean: [0.0; 3],
                    q: [u[0], u[1], z],
                    given: Vec::new(),
                    ties: Vec::new(),
                    band: band(),
                    discs: if disc { vec![[0.0, 0.0, [1.0, -1.0][rng.below(2)]]] } else { Vec::new() },
                    slides: [0.0, 0.0, 1.0],
                };
                take(&mut tally, &case, share * z.abs(), 8, &mut rng);
            }
            println!("disc {disc} share {share}: {tally:#?}");
        }
    }
}
