//! **What a box's census answer says of its members**: the edge-face
//! crossing and the collinear overlap, each read over a box and held to
//! the truth at points drawn from it, at `Interval` and at
//! `Sym<Interval>`.
//!
//! A decided answer is wrong where any member's truth stands clearly on
//! the other side. A refusal is never wrong. Each box is drawn about a
//! feature, so many hold a member that touches it exactly, and those are
//! solved for and read beside the random ones.
use super::*;

type Boxed = geom_core::Sym<Interval>;

/// The box scalars, each with how it takes a parameter over a bracket and
/// gives one back.
trait Over: Decide + crate::props::AtRestPolicy {
    const LANE: &'static str;
    fn over(name: &str, lo: f64, hi: f64) -> Self;
    fn bracket(self) -> (f64, f64);
}

impl Over for Interval {
    const LANE: &'static str = "Interval";
    fn over(_: &str, lo: f64, hi: f64) -> Self {
        Interval::from_bounds(lo, hi)
    }
    fn bracket(self) -> (f64, f64) {
        (
            geom_core::test_support::RawEnds::lo(self),
            geom_core::test_support::RawEnds::hi(self),
        )
    }
}

impl Over for Boxed {
    const LANE: &'static str = "Sym<Interval>";
    fn over(name: &str, lo: f64, hi: f64) -> Self {
        let symbol = geom_core::ParamSymbol::new(test_utils::symbol_id(name));
        Boxed::param_over(symbol, Interval::from_bounds(lo, hi), lo, hi)
    }
    fn bracket(self) -> (f64, f64) {
        (
            geom_core::test_support::RawEnds::lo(self),
            geom_core::test_support::RawEnds::hi(self),
        )
    }
}

fn session<R>(read: impl FnOnce() -> R) -> R {
    let budget = geom_core::SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    geom_core::sym::with_session(budget, read).0
}

/// An edge grazing the cap `z = 1`: its middle at `x`, slid by `slide`,
/// its ends `off·(1 + turn)` over the plane and `off·(1 − turn)` under.
#[derive(Clone, Copy, Debug)]
struct Grazing {
    x: f64,
    off: f64,
    reach: f64,
    far: f64,
}

impl Grazing {
    fn ends<T: Real>(&self, slide: T, turn: T) -> [Point3<T>; 2] {
        let f = T::from_f64;
        let (one, y) = (T::one(), f(0.45));
        [
            Point3::new(
                f(self.x) + slide - f(self.reach),
                y,
                one + f(self.off) * (one + turn),
            ),
            Point3::new(
                f(self.x) + slide + f(self.reach),
                y,
                one - f(self.off) * (one - turn),
            ),
        ]
    }

    /// Where the member crosses `z = 1`, exactly placed.
    fn crossing(&self, slide: f64, turn: f64) -> f64 {
        let o = Point3::new(self.far, self.far, 1.0);
        exact_crossing(o, Vec3::unit_z(), self.ends(slide, turn))
            .expect("a crossing")
            .x
    }
}

/// The cap's part on the line `y = 0.45` as `[from, to]` runs.
fn inside(runs: &[(f64, f64)], x: f64) -> f64 {
    let near = |&(a, b): &(f64, f64)| (x - a).abs().min((x - b).abs());
    let d = runs.iter().map(near).fold(f64::INFINITY, f64::min);
    if runs.iter().any(|&(a, b)| a < x && x < b) {
        d
    } else {
        -d
    }
}

fn read_box<T: Over>(profile: &[(f64, f64)], g: &Grazing, h: (f64, f64), band: Band) -> Found {
    let mut prism = crate::test_support_fixtures::prism_z::<T>(profile, 0.0, 1.0, Tol::witness());
    let face = prism.top_face;
    let far = Point3::new(g.far, g.far, 1.0).map(T::from_f64);
    move_origin(&mut prism.body, face, far);
    let (slide, turn) = (T::over("slide", -h.0, h.0), T::over("turn", -h.1, h.1));
    found(&Pair::new(&prism.body, face, g.ends(slide, turn)).read(band))
}

/// **No box's decided crossing is any member's miss.**
#[test]
fn a_boxs_crossing_answer_is_every_members() {
    let mut r = test_utils::fuzz::start("pierce_box_fuzz::crossing");
    let mut bad = Vec::new();
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    for _ in 0..test_utils::fuzz::scaled(60) {
        let eps = EPS[r.below(3)];
        let band = Band::new(eps, K * eps).unwrap();
        let w = r.log_uniform((30.0 * eps).max(1e-7), 0.2);
        let (profile, runs) = match r.below(3) {
            0 => (
                vec![(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
                vec![(0.0, 1.0)],
            ),
            1 => (
                vec![
                    (0.5 - w, 0.0),
                    (0.5 + w, 0.0),
                    (0.5 + w, 1.0),
                    (0.5 - w, 1.0),
                ],
                vec![(0.5 - w, 0.5 + w)],
            ),
            _ => (
                vec![
                    (0.0, 0.0),
                    (0.5 - w, 0.0),
                    (0.5 - w, 0.9),
                    (0.5 + w, 0.9),
                    (0.5 + w, 0.0),
                    (1.0, 0.0),
                    (1.0, 1.0),
                    (0.0, 1.0),
                ],
                vec![(0.0, 0.5 - w), (0.5 + w, 1.0)],
            ),
        };
        let (a, b) = runs[r.below(runs.len())];
        let side = if r.below(2) == 0 { a } else { b };
        let sign = if r.below(2) == 0 { 1.0 } else { -1.0 };
        let g = Grazing {
            x: side + sign * r.log_uniform(eps, 0.3),
            off: r.log_uniform(1.5 * K * eps, 0.4),
            reach: r.log_uniform(1e-2, 1.0),
            far: if r.below(3) == 0 {
                0.5
            } else {
                r.log_uniform(1.0, 1e3)
            },
        };
        let h = (r.log_uniform(1e-14, 1e-2), r.log_uniform(1e-14, 1e-2));
        let mut members = vec![(0.0, 0.0)];
        for s in [-1.0, 1.0] {
            members.extend([(s * h.0, h.1), (s * h.0, -h.1)]);
        }
        members.extend((0..4).map(|_| (r.range(-h.0, h.0), r.range(-h.1, h.1))));
        // The member that puts the crossing on each side, where one does.
        for x in runs.iter().flat_map(|&(a, b)| [a, b]) {
            for t in [0.0, h.1, -h.1] {
                let s = x - g.crossing(0.0, t);
                if s.abs() <= h.0 {
                    members.push((s, t));
                }
            }
        }
        let depths: Vec<f64> = members
            .iter()
            .map(|&(s, t)| inside(&runs, g.crossing(s, t)))
            .collect();
        let past = 2.0 * K * eps;
        let (min, max) = depths
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), &d| {
                (a.min(d), b.max(d))
            });
        let touches = depths.iter().any(|d| d.abs() <= eps / 2.0);
        for (name, got) in [
            (Interval::LANE, read_box::<Interval>(&profile, &g, h, band)),
            (
                Boxed::LANE,
                session(|| read_box::<Boxed>(&profile, &g, h, band)),
            ),
        ] {
            *tally
                .entry(format!("{name} {got:?} touch={touches}"))
                .or_default() += 1;
            let wrong = match got {
                Found::Refused => false,
                Found::Pierce => min < -past || touches,
                Found::Nothing => max > past || (touches && min < -past),
            };
            if wrong {
                bad.push(format!("{name} {got:?} ε {eps:e} w {w:e} {g:?} ± {h:?}: depths [{min:e}, {max:e}], touches {touches}"));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} wrong; {}:\n{}",
        bad.len(),
        test_utils::fuzz::replay(),
        bad[..bad.len().min(8)].join("\n")
    );
    for name in [Interval::LANE, Boxed::LANE] {
        for got in ["Pierce", "Nothing"] {
            assert!(
                tally.contains_key(&format!("{name} {got} touch=false")),
                "no {name} box read {got}: {tally:?}"
            );
        }
    }
}

/// A span from `from` over `length` of a line at `place`, its direction
/// given ([`span_along`]) and its coordinates read from its start, and a
/// side starting `g.0` past the span's start and ending `g.1` past its
/// end.
#[derive(Clone, Copy, Debug)]
struct Lap {
    place: f64,
    from: f64,
    length: f64,
    g: (f64, f64),
    turned: bool,
}

type Read = Option<Option<((f64, f64), (f64, f64))>>;

fn read_lap<T: Over>(l: &Lap, h: [f64; 4], band: Band) -> Read {
    let v = |name: &str, at: f64, h: f64| T::over(name, at - h, at + h);
    let (from, length) = (
        v("from", l.from, h[0]),
        v("length", l.length, h[1].min(l.length)),
    );
    let (g0, g1) = (v("g0", l.g.0, h[2]), v("g1", l.g.1, h[3]));
    lap(l, from, length, (g0, g1), band).map(|o| o.map(|(lo, hi)| (lo.bracket(), hi.bracket())))
}

fn lap<T: Decide>(l: &Lap, from: T, length: T, g: (T, T), band: Band) -> Option<Option<(T, T)>> {
    let f = T::from_f64;
    let at = |s: T| Point3::new(f(l.place) + s, f(0.0), f(0.0));
    let unit = UnitVec3::squared(Vec3::new(f(1.0), f(0.0), f(0.0)));
    let s = span_along(at(from), unit, length);
    let (b0, b1) = (at(from + g.0), at(from + length + g.1));
    let side = segment(if l.turned { (b1, b0) } else { (b0, b1) });
    let read = collinear_run(&s.span(), &side.span(), band).ok()?;
    Some(read.answered().value.map(|(span, _)| span))
}

fn draw_lap(r: &mut test_utils::fuzz::Rng, eps: f64) -> Lap {
    let near = |r: &mut test_utils::fuzz::Rng| {
        let by = [
            0.0,
            0.4 * eps,
            0.99 * eps,
            3.0 * eps,
            9.0 * eps,
            30.0 * eps,
            1e-3,
            0.1,
        ][r.below(8)];
        if r.below(2) == 0 { by } else { -by }
    };
    let length = [
        0.0,
        5e-15,
        0.5 * eps,
        1.5 * eps,
        5.0 * eps,
        11.0 * eps,
        30.0 * eps,
        1e-3,
        0.3,
    ][r.below(9)];
    Lap {
        place: [0.0, 0.3, 99.3][r.below(3)],
        from: r.range(0.1, 0.5),
        length,
        g: (near(r), near(r)),
        turned: r.below(2) == 0,
    }
}

/// **A box's overlap is every member's**: read by where a side starts and
/// ends against a span, equal ends, whole of either and of both, spans
/// of no length and sides run backwards among them.
#[test]
fn a_boxs_overlap_answer_is_every_members() {
    let mut r = test_utils::fuzz::start("pierce_box_fuzz::overlap");
    let eps = 1e-9;
    let band = Band::new(eps, K * eps).unwrap();
    let mut bad = Vec::new();
    let mut tally = std::collections::BTreeMap::<String, usize>::new();
    for _ in 0..test_utils::fuzz::scaled(1500) {
        let l = draw_lap(&mut r, eps);
        let h: [f64; 4] = core::array::from_fn(|_| {
            if r.below(3) == 0 {
                0.0
            } else {
                r.log_uniform(1e-13, 1e-4)
            }
        });
        if l.length + l.g.1 - l.g.0 < 4.0 * (h[1] + h[2] + h[3]) + 20.0 * eps {
            continue;
        }
        let half = h[1].min(l.length);
        let mut laps = Vec::new();
        for k in 0..12 {
            let mut at = |c: f64, h: f64, bit: u32| {
                if k < 8 {
                    c + if k >> bit & 1 == 0 { h } else { -h }
                } else {
                    r.range(c - h, c + h)
                }
            };
            let (len, g0, g1) = (
                at(l.length, half, 0),
                at(l.g.0, h[2], 1),
                at(l.g.1, h[3], 2),
            );
            laps.push((len + g1.min(0.0) - g0.max(0.0)).max(0.0));
        }
        let (min, max) = laps
            .iter()
            .fold((f64::INFINITY, 0.0_f64), |(a, b), &d| (a.min(d), b.max(d)));
        for (name, got) in [
            (Interval::LANE, read_lap::<Interval>(&l, h, band)),
            (Boxed::LANE, session(|| read_lap::<Boxed>(&l, h, band))),
        ] {
            let what = match got {
                None => "refused",
                Some(None) => "none",
                Some(Some(_)) => "overlap",
            };
            *tally.entry(format!("{name} {what}")).or_default() += 1;
            // Each end is told to ε, so a run read past `Kε` is past
            // `(K − 2)ε`, and one read at most ε at most `3ε`.
            let wrong = match got {
                None => false,
                Some(None) => max > 3.01 * eps,
                Some(Some(((a, b), (c, d)))) => {
                    let (lo, hi) = (l.g.0.max(0.0), l.length + l.g.1.min(0.0));
                    min < (K - 2.01) * eps
                        || lo < a - 1.01 * eps
                        || lo > b + 1.01 * eps
                        || hi < c - 1.01 * eps
                        || hi > d + 1.01 * eps
                }
            };
            if wrong {
                bad.push(format!(
                    "{name} {got:?} {l:?} ± {h:?}: overlaps [{min:e}, {max:e}]"
                ));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} wrong; {}:\n{}",
        bad.len(),
        test_utils::fuzz::replay(),
        bad[..bad.len().min(8)].join("\n")
    );
    assert_eq!(
        tally.len(),
        6,
        "every answer is met at both scalars: {tally:?}"
    );
}
