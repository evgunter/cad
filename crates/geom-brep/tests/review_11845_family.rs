//! Review probes of PR 11845 (never merged): one drawn family of walls and
//! edges, whole records, through the public doors, so the file also runs on
//! main.
#![allow(clippy::unwrap_used, clippy::panic, clippy::too_many_lines)]

use std::collections::BTreeMap;
use std::sync::Arc;

use geom::{Curve3, NurbsCurve3, NurbsSurface, Surface};
use geom_core::k_stats::{Bracket, Verdict};
use geom_core::spline::{KnotVector, Knots};
use geom_core::sym::with_session_rules;
use geom_core::{
    Band, Certifies, Decide, Interval, ParamSymbol, Point3, Sym, SymBudget, SymRules, Vec3,
};

use geom_brep::FittedLane;

fn band() -> Band {
    Band::new(1e-9, 1e-8).unwrap()
}

#[derive(Debug, Clone, PartialEq)]
struct Record {
    verdicts: Vec<Verdict>,
    open: Vec<String>,
    marks: usize,
}

impl Record {
    fn of<R>(run: impl FnOnce() -> R) -> (R, Self) {
        let bracket = Bracket::open();
        let out = run();
        let log = bracket.finish();
        let open = log
            .escalations
            .iter()
            .map(|e| format!("{:?}", e.predicate()))
            .collect();
        (
            out,
            Self {
                verdicts: log.verdicts,
                open,
                marks: log.marks.len(),
            },
        )
    }

    fn count(&self) -> BTreeMap<String, usize> {
        let mut n = BTreeMap::new();
        for v in &self.verdicts {
            *n.entry(format!("{:?}/{:?}", v.predicate, v.sign)).or_insert(0) += 1;
        }
        for p in &self.open {
            *n.entry(format!("OPEN {p}")).or_insert(0) += 1;
        }
        n
    }

    fn hash(&self) -> u64 {
        use std::hash::{Hash, Hasher};
        let mut h = std::collections::hash_map::DefaultHasher::new();
        format!("{self:?}").hash(&mut h);
        h.finish()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Shape {
    /// Bilinear, open.
    Flat,
    /// Quadratic across, open.
    Bent,
    /// Four quadratic arcs round, closed in `u`.
    Tube,
    /// The tube with its two sides apart at the top by the pose's length,
    /// and its edge the ruling along the first side.
    Seam,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Moves {
    Width,
    Turn,
    /// The gap between the tube's sides at the top.
    Gap,
}

#[derive(Clone, Copy, Debug)]
struct Pose {
    shape: Shape,
    moves: Moves,
    /// The height of the edge.
    v: f64,
    /// How far the edge stands off the wall.
    off: f64,
    /// The first arc of the tube that the edge runs over, and how many.
    arcs: (usize, usize),
    /// The half width of the box.
    w: f64,
}

const S: f64 = std::f64::consts::FRAC_1_SQRT_2;

/// The ring's nine control points: four parabolic arcs, C⁰ at the joins.
fn ring() -> Vec<(f64, f64)> {
    vec![
        (1.0, 0.0),
        (1.1, 0.6),
        (S, S),
        (0.2, 1.3),
        (-1.0, 0.1),
        (-1.0, -0.6),
        (-S, -S),
        (0.4, -1.2),
        (1.0, 0.0),
    ]
}

fn section(shape: Shape) -> (usize, Vec<f64>, Vec<(f64, f64)>) {
    match shape {
        Shape::Flat => (1, vec![0., 0., 1., 1.], vec![(-1., -1.), (1., -1.)]),
        Shape::Bent => (
            2,
            vec![0., 0., 0., 1., 1., 1.],
            vec![(-1., -1.), (0.1, -1.7), (1., -1.)],
        ),
        Shape::Tube | Shape::Seam => (
            2,
            vec![0., 0., 0., 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1., 1., 1.],
            ring(),
        ),
    }
}

fn knots<T: Decide<Value = T>>(k: Vec<f64>, p: usize) -> Knots<T> {
    Knots::from(KnotVector::clamped(k, p).unwrap()).fixture_at(T::from_f64)
}

/// The wall, and the edge along it at the pose's height.
fn wall_and_edge<T: Decide<Value = T>>(x: T, p: Pose) -> (NurbsSurface<T>, Curve3<T>) {
    let at = T::from_f64;
    let (h, turn) = match p.moves {
        Moves::Width => (x, at(0.3)),
        Moves::Turn => (at(0.6), x),
        Moves::Gap => (at(0.6), at(0.3)),
    };
    let (sin, cos) = turn.sin_cos();
    let (deg, ku, low) = section(p.shape);
    let pairs: Vec<(Point3<T>, Point3<T>)> = low
        .iter()
        .map(|&(a, b)| {
            let (a, b) = (at(a), at(b));
            (
                Point3::new(a, b, T::zero()),
                Point3::new(h * (a * cos - b * sin), h * (a * sin + b * cos), T::one()),
            )
        })
        .collect();
    let mut net: Vec<_> = pairs.iter().flat_map(|&(l, u)| [l, u]).collect();
    if p.moves == Moves::Gap
        && let Some(last) = net.last_mut()
    {
        *last = *last + Vec3::new(x, T::zero(), T::zero());
    }
    let n = net.len();
    let wall = NurbsSurface::new(
        knots(ku.clone(), deg),
        knots(vec![0., 0., 1., 1.], 1),
        net,
        vec![T::one(); n],
    )
    .unwrap();
    let off = Vec3::new(T::zero(), at(-p.off), T::zero());
    let row: Vec<Point3<T>> = pairs
        .iter()
        .map(|&(l, u)| l + (u - l) * at(p.v) + off)
        .collect();
    let edge = if p.shape == Shape::Seam {
        let (l, u) = pairs[0];
        let ends = vec![l + off, u + off];
        NurbsCurve3::new(knots(vec![0., 0., 1., 1.], 1), ends, vec![T::one(); 2]).unwrap()
    } else if p.shape == Shape::Tube {
        let (first, count) = p.arcs;
        let pts: Vec<_> = (0..=2 * count).map(|i| row[(2 * first + i) % 8]).collect();
        let mut k = vec![0.0; 3];
        for i in 1..count {
            #[allow(clippy::cast_precision_loss)]
            k.extend([i as f64 / count as f64; 2]);
        }
        k.extend([1.0; 3]);
        let n = pts.len();
        NurbsCurve3::new(knots(k, 2), pts, vec![T::one(); n]).unwrap()
    } else {
        let n = row.len();
        NurbsCurve3::new(knots(ku, deg), row, vec![T::one(); n]).unwrap()
    };
    (wall, Curve3::Nurbs(Arc::new(edge)))
}

/// What a door answered: its word, and the image's chart points where it
/// hands one out.
type Answer = (Result<(), String>, Vec<(f64, f64)>);

fn word(e: &impl core::fmt::Debug) -> String {
    let s = format!("{e:?}");
    s.split(|c: char| !(c.is_alphanumeric() || c == '_'))
        .filter(|w| w.starts_with(char::is_uppercase))
        .take(3)
        .collect::<Vec<_>>()
        .join(".")
}

fn mint<T: Decide<Value = T> + Certifies + geom_core::Bounds + geom_core::CertifiedEnclosure>(x: T, p: Pose) -> (Answer, Record) {
    let (wall, edge) = wall_and_edge(x, p);
    let wall = Surface::Nurbs(Arc::new(wall));
    let (got, record) = Record::of(|| {
        FittedLane::<T>::certified().general_image(&edge, (T::zero(), T::one()), &wall, band())
    });
    let points = got.as_ref().map_or(Vec::new(), |c| {
        (0..=8)
            .map(|i| c.pcurve().eval(T::from_f64(f64::from(i) / 8.0)))
            .map(|q| {
                (
                    q.x.middle().unwrap_or(f64::NAN),
                    q.y.middle().unwrap_or(f64::NAN),
                )
            })
            .collect()
    });
    ((got.map(drop).map_err(|e| word(&e)), points), record)
}

fn rest<T: Decide<Value = T> + Certifies + geom_core::Bounds + geom_core::CertifiedEnclosure>(
    x: T,
    p: Pose,
) -> (Answer, Record) {
    let (wall, edge) = wall_and_edge(x, p);
    let wall = Surface::Nurbs(Arc::new(wall));
    let plane = Surface::Plane {
        frame: if p.shape == Shape::Seam {
            // The plane through the ruling and `ŷ`.
            let along = 0.6 * 0.3f64.cos() - 1.0;
            let n = along.hypot(1.0);
            geom::Frame::new(
                Point3::new(T::one(), T::zero(), T::zero()),
                Vec3::new(T::from_f64(-1.0 / n), T::zero(), T::from_f64(along / n)),
                Vec3::unit_y(),
            )
        } else {
            geom::Frame::new(
                Point3::new(T::zero(), T::zero(), T::from_f64(p.v)),
                Vec3::unit_z(),
                Vec3::unit_x(),
            )
        },
    };
    let (got, record) = Record::of(|| {
        geom_brep::plane_nurbs_incidence(&edge, (T::zero(), T::one()), &plane, &wall, None, band())
    });
    ((got.map(drop).map_err(|e| word(&e)), Vec::new()), record)
}

fn poses() -> Vec<Pose> {
    let mut out = Vec::new();
    let tube = [(0, 1), (3, 2), (2, 2), (3, 3), (2, 3), (3, 1)];
    for shape in [Shape::Flat, Shape::Bent, Shape::Tube] {
        let arcs: &[(usize, usize)] = if shape == Shape::Tube { &tube } else { &[(0, 1)] };
        for moves in [Moves::Width, Moves::Turn] {
            for v in [0.0, 0.4, 1.0] {
                for off in [0.0, 5e-10, 9.9e-10, 1.01e-9, 3e-9, 2e-8] {
                    for &arcs in arcs {
                        out.push(Pose {
                            shape,
                            moves,
                            v,
                            off,
                            arcs,
                            w: 0.0,
                        });
                    }
                }
            }
        }
    }
    for gap in 0..GAPS.len() {
        for off in [0.0, 5e-10, 3e-9] {
            out.push(Pose {
                shape: Shape::Seam,
                moves: Moves::Gap,
                v: 0.0,
                off,
                arcs: (gap, 0),
                w: 0.0,
            });
        }
    }
    out
}

/// The seam's gaps at the top, about the band `[1e-9, 1e-8]`.
const GAPS: [f64; 6] = [0.0, 5e-10, 1.2e-9, 1.8e-9, 3e-9, 1e-3];

fn centre(p: Pose) -> f64 {
    match p.moves {
        Moves::Width => 0.6,
        Moves::Turn => 0.3,
        Moves::Gap => GAPS[p.arcs.0],
    }
}

/// At `f64`: a line a pose, for a diff of one tree against another.
#[test]
#[ignore = "probe: cargo test -p geom-brep --lib review_11845 -- --ignored --nocapture"]
fn records_at_one_wall() {
    for (i, p) in poses().into_iter().enumerate() {
        let x = centre(p);
        for (door, (answer, record)) in [("mint", mint(x, p)), ("rest", rest(x, p))] {
            println!(
                "F64 {i} {door} {p:?} {:?} {:016x} v{} o{} {:?}",
                answer.0,
                record.hash(),
                record.verdicts.len(),
                record.open.len(),
                record.count()
            );
        }
    }
}

/// The box against three of its members, whole records.
fn against(name: &str, p: Pose, boxed: (Answer, Record), member: impl Fn(f64) -> (Answer, Record)) {
    let x = centre(p);
    let mut line = format!(
        "BOX {name} {p:?} {:?} {:016x} v{} o{}",
        boxed.0.0,
        boxed.1.hash(),
        boxed.1.verdicts.len(),
        boxed.1.open.len()
    );
    for y in [x - 0.9 * p.w, x, x + 0.7 * p.w] {
        let m = member(y);
        let same = m.1 == boxed.1;
        let apart = m
            .0
            .1
            .iter()
            .zip(&boxed.0.1)
            .map(|(a, b)| (a.0 - b.0).abs().max((a.1 - b.1).abs()))
            .fold(0.0, f64::max);
        line += &format!(
            " | {}{} same={same} apart={apart:.1e}",
            m.0.0.as_ref().map_or_else(|e| e.clone(), |()| "Ok".into()),
            if same && m.0.0.is_ok() != boxed.0.0.is_ok() {
                " UNSOUND"
            } else {
                ""
            },
        );
        if boxed.0.0.is_ok() && m.0.0.is_ok() && !same {
            line += &format!(" PARTED {:?} vs {:?}", boxed.1.count(), m.1.count());
        }
    }
    println!("{line}");
}

const WIDTHS: [f64; 5] = [1e-14, 1e-12, 3e-11, 1e-8, 1e-5];

fn boxes(widths: &[f64], symbolic: bool, shapes: &[Shape]) {
    // `REVIEW_SHARD=i/n` reads every `n`th pose from the `i`th.
    let shard = std::env::var("REVIEW_SHARD").unwrap_or_else(|_| "0/1".into());
    let (i, n) = shard.split_once('/').unwrap();
    let (i, n): (usize, usize) = (i.parse().unwrap(), n.parse().unwrap());
    for (k, p) in poses().into_iter().enumerate() {
        if !shapes.contains(&p.shape) || k % n != i {
            continue;
        }
        for &w in widths {
            let p = Pose { w, ..p };
            let x = centre(p);
            let (lo, hi) = (x - w, x + w);
            let over = Interval::from_bounds(lo, hi);
            if symbolic {
                let budget = SymBudget {
                    max_terms: 4096,
                    max_degree: 128,
                };
                let run = |rest_door: bool| {
                    with_session_rules(budget, SymRules::shipped(), || {
                        let x = Sym::param_over(ParamSymbol::new(1), over, lo, hi);
                        if rest_door { rest(x, p) } else { mint(x, p) }
                    })
                    .0
                };
                against("sym-mint", p, run(false), |y| mint(y, p));
                against("sym-rest", p, run(true), |y| rest(y, p));
            } else {
                against("mint", p, mint(over, p), |y| mint(y, p));
                against("rest", p, rest(over, p), |y| rest(y, p));
            }
        }
    }
}

macro_rules! box_rows {
    ($($name:ident $w:expr, $sym:expr, $shape:expr;)*) => {$(
        #[test]
        #[ignore = "probe"]
        fn $name() { boxes($w, $sym, &$shape); }
    )*};
}
box_rows! {
    box_flat &WIDTHS, false, [Shape::Flat];
    box_bent &WIDTHS, false, [Shape::Bent];
    box_tube &[1e-13, 3e-11, 1e-5], false, [Shape::Tube];
    box_seam &[1e-14, 3e-10, 9e-10], false, [Shape::Seam];
    sym_flat &[1e-13, 1e-4], true, [Shape::Flat];
    sym_bent &[1e-13], true, [Shape::Bent];
}
