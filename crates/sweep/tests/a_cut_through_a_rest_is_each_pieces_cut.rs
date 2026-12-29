//! **A cut of two pieces that rest on each other is each piece's cut**
//! (`docs/DESIGN.md`, `[operations.operators]`): `(p ⊔ q) − t` and
//! `(p ⊔ q) ∩ t` hold what the pieces' own results, assembled, hold: as many
//! solids, the same volume, and the same touches at the same places, each of
//! the rest's citing the rest that the operand has on record. Whatever outline
//! the tool leaves in the rest.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Bounds, Decide, Point2, Point3, Tol, Vec3};
use profile::test_support::bulge_loop;
use sweep::test_support::{extruded, finished, sketch_at, sketch_from_axes};
use topo::{
    AtRestPolicy, Backing, Body, BooleanOp, Cell, Censused, FinishedBody, SweepStrategy,
};

fn tol() -> Tol {
    Tol::witness()
}

/// An outline's corners, each with the bulge of the side leaving it.
type Outline = Vec<(f64, f64, f64)>;

fn rect(x: (f64, f64), y: (f64, f64)) -> Outline {
    vec![
        (x.0, y.0, 0.0),
        (x.1, y.0, 0.0),
        (x.1, y.1, 0.0),
        (x.0, y.1, 0.0),
    ]
}

fn disc((x, y): (f64, f64), r: f64) -> Outline {
    vec![(x - r, y, 1.0), (x + r, y, 1.0)]
}

fn slot() -> Outline {
    vec![
        (-0.4, -0.2, 0.0),
        (0.4, -0.2, 1.0),
        (0.4, 0.2, 0.0),
        (-0.4, 0.2, 1.0),
    ]
}

/// A solid of these rows: outlines, the first the outer one, extruded over a
/// range of heights, and leaned about y through the origin of height 1.
#[derive(Clone)]
struct Prism {
    outlines: Vec<Outline>,
    z: (f64, f64),
    lean: f64,
}

fn up(outline: Outline, z: (f64, f64)) -> Prism {
    Prism {
        outlines: vec![outline],
        z,
        lean: 0.0,
    }
}

impl Prism {
    fn made<T: Decide + AtRestPolicy>(&self) -> T::Finished {
        let at = T::from_f64;
        let loops = (self.outlines.iter())
            .map(|outline| {
                let corners = outline.iter();
                bulge_loop(
                    corners
                        .map(|&(x, y, bulge)| (Point2::new(at(x), at(y)), at(bulge)))
                        .collect(),
                )
            })
            .collect();
        let (lo, hi) = self.z;
        let plane = if self.lean == 0.0 {
            sketch_at(at(lo))
        } else {
            let (sin, cos) = self.lean.sin_cos();
            let down = lo - 1.0;
            sketch_from_axes(
                Point3::new(at(down * sin), at(0.0), at(1.0 + down * cos)),
                Vec3::new(at(cos), at(0.0), at(-sin)),
                Vec3::new(at(0.0), at(1.0), at(0.0)),
                tol(),
            )
        };
        finished("a prism", extruded(plane, loops, at(hi - lo), tol()), tol())
    }
}

fn assembled<T: AtRestPolicy>(pieces: &[T::Finished]) -> Censused<T> {
    let mut all = topo::Assembled::<T>::new();
    for piece in pieces {
        all.graft_finished(piece, None, tol()).unwrap();
    }
    topo::finish_assembled(all, tol()).unwrap()
}

fn mid<T: Bounds>(x: T) -> f64 {
    let ends = x.ends().unwrap();
    f64::midpoint(ends.lo(), ends.hi())
}

fn volume<T: AtRestPolicy + Bounds>(body: &Body<T>) -> f64 {
    let of = topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol()));
    let (lo, hi) = of.unwrap().met().unwrap().volume_bracket().ends().unwrap().pair();
    f64::midpoint(lo, hi)
}

/// A cell by its dimension and its corners, to a millionth.
fn place<T: AtRestPolicy + Bounds>(body: &Body<T>, cell: Cell) -> (u8, Vec<[i64; 3]>) {
    let (dim, corners) = match cell {
        Cell::Vertex(v) => (0, vec![v]),
        Cell::Edge(e) => {
            let (a, b) = body.edge_vertices(e).unwrap();
            (1, vec![a, b])
        }
        Cell::Face(f) => {
            let of = body.vertices().map(|(v, _)| v);
            let on = of.filter(|&v| body.faces_of_vertex(v).unwrap().contains(&f));
            (2, on.collect())
        }
    };
    let mut at: Vec<[i64; 3]> = corners
        .into_iter()
        .map(|v| {
            let p = body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            [p.x, p.y, p.z].map(|c| (mid(c) * 1e6).round() as i64)
        })
        .collect();
    at.sort_unstable();
    (dim, at)
}

type Touch = [(u8, Vec<[i64; 3]>); 2];

fn touches<T: AtRestPolicy + Bounds>(body: &T::Finished) -> Vec<Touch> {
    let mut all: Vec<Touch> = (body.records().rows().iter())
        .map(|row| {
            let mut at = row.cells().map(|cell| place(body, cell));
            at.sort();
            at
        })
        .collect();
    all.sort();
    all
}

fn run<T: AtRestPolicy + Decide + Bounds>(
    op: BooleanOp,
    a: &T::Finished,
    t: &T::Finished,
) -> Result<Option<topo::BooleanBody<T>>, topo::BooleanError> {
    match topo::boolean_op_with(op, a, t, SweepStrategy::Realized, tol())? {
        topo::BooleanResult::Empty => Ok(None),
        topo::BooleanResult::Body(b) => Ok(Some(b)),
    }
}

fn scenes() -> Vec<(&'static str, Vec<Prism>, Prism)> {
    let plate = || up(rect((-2.0, 2.0), (-2.0, 2.0)), (0.0, 1.0));
    let post = || up(rect((-1.0, 1.0), (-1.0, 1.0)), (1.0, 3.0));
    let round = || up(disc((0.0, 0.0), 1.0), (1.0, 3.0));
    let on = || vec![plate(), post()];
    let drill = |at, r| up(disc(at, r), (-1.0, 4.0));
    let ring = Prism {
        outlines: vec![disc((0.0, 0.0), 0.7), disc((0.0, 0.0), 0.3)],
        z: (-1.0, 4.0),
        lean: 0.0,
    };
    let leaned = Prism {
        lean: 0.3,
        ..up(disc((0.0, 0.0), 0.3), (-3.0, 7.0))
    };
    let cap = || up(rect((-1.5, 1.5), (-0.8, 0.8)), (3.0, 4.0));
    let corner = || {
        vec![
            up(rect((-2.0, 0.2), (-2.0, 0.2)), (0.0, 1.0)),
            up(rect((0.0, 2.0), (0.0, 2.0)), (1.0, 2.0)),
        ]
    };
    vec![
        ("a square hole", on(), up(rect((-0.5, 0.5), (-0.5, 0.5)), (-1.0, 4.0))),
        ("a drill", on(), drill((0.0, 0.0), 0.5)),
        ("a drill over the bound", on(), drill((1.0, 0.0), 0.5)),
        ("a drill over a corner", on(), drill((1.0, 1.0), 0.5)),
        ("a drill tangent outside", on(), drill((1.5, 0.0), 0.5)),
        ("a drill tangent inside", on(), drill((0.5, 0.0), 0.5)),
        ("a drill beside", on(), drill((1.5, 0.0), 0.3)),
        ("a ring", on(), ring),
        ("a slot", on(), up(slot(), (-1.0, 4.0))),
        ("a leaned drill", on(), leaned),
        ("a blind drill past it", on(), up(disc((0.0, 0.0), 0.5), (0.5, 4.0))),
        ("a blind drill to it", on(), up(disc((0.0, 0.0), 0.5), (1.0, 4.0))),
        ("a stack of three", vec![plate(), post(), cap()], up(disc((0.0, 0.0), 0.5), (-1.0, 5.0))),
        ("a stack of three off", vec![plate(), post(), cap()], up(disc((1.0, 0.0), 0.5), (-1.0, 5.0))),
        ("round post, round tool", vec![plate(), round()], drill((0.0, 0.0), 0.5)),
        ("round post, round tool across", vec![plate(), round()], drill((1.0, 0.0), 0.5)),
        ("round post, equal tool", vec![plate(), round()], drill((0.0, 0.0), 1.0)),
        ("round post, wide tool", vec![plate(), round()], drill((0.0, 0.0), 1.2)),
        ("round post, flat tool", vec![plate(), round()], up(rect((-0.5, 0.5), (-0.4, 0.4)), (-1.0, 4.0))),
        ("round post, flat tool across", vec![plate(), round()], up(rect((-0.5, 1.5), (-0.4, 0.4)), (-1.0, 4.0))),
        ("the rest gone", corner(), drill((0.1, 0.1), 0.3)),
        ("the rest at a point", corner(), drill((0.1, 0.1), 0.1 * 2f64.sqrt())),
    ]
}

fn probe<T: Decide + AtRestPolicy + Bounds>(only: Option<&str>) {
    for (what, pieces, tool) in scenes() {
        if only.is_some_and(|o| !what.contains(o)) {
            continue;
        }
        let made: Vec<T::Finished> = pieces.iter().map(Prism::made::<T>).collect();
        let t = tool.made::<T>();
        for op in [BooleanOp::Subtract, BooleanOp::Intersect] {
            for flip in [false, true] {
                let from = std::time::Instant::now();
                let mut made = made.clone();
                if flip {
                    made.reverse();
                }
                let label = format!("{what} {op:?} flip={flip}");
                let mut each = Vec::new();
                let mut alone_refused = None;
                for p in &made {
                    match run::<T>(op, p, &t) {
                        Ok(b) => each.extend(b.map(|b| b.body)),
                        Err(e) => alone_refused = Some(e),
                    }
                }
                let whole_op = assembled::<T>(&made);
                if !whole_op.findings.is_empty() {
                    println!("{label}: OPERAND FINDINGS {:?}", whole_op.findings);
                }
                let whole = run::<T>(op, &whole_op.body, &t);
                if let Some(e) = alone_refused {
                    println!("{label}: alone refused {e:.200?} ; whole {}", whole.is_ok());
                    continue;
                }
                let want = assembled::<T>(&each);
                match whole {
                    Err(e) => println!("{label}: REFUSED {:.300}", format!("{e:?}")),
                    Ok(None) => println!("{label}: empty; want solids {}", want.body.solids().count()),
                    Ok(Some(b)) => {
                        let (got, exp) = (touches::<T>(&b.body), touches::<T>(&want.body));
                        let same = got == exp;
                        println!(
                            "{label}: ok solids {}/{} dv {:.1e} records {}/{} same {same} findings {:?} {:?}",
                            b.body.solids().count(),
                            want.body.solids().count(),
                            volume(&b.body) - volume(&want.body),
                            got.len(),
                            exp.len(),
                            want.findings.iter().map(|f| format!("{f:.150?}")).collect::<Vec<_>>(),
                            from.elapsed(),
                        );
                        if !same {
                            println!("   got  {:?}", got.iter().filter(|g| !exp.contains(g)).collect::<Vec<_>>());
                            println!("   want {:?}", exp.iter().filter(|g| !got.contains(g)).collect::<Vec<_>>());
                        }
                        let cites: Vec<Vec<Backing>> = b.body.records().cites().map(|c| c.iter().collect()).collect();
                        println!("   cites {cites:?}");
                    }
                }
            }
        }
    }
}

#[test]
fn probe_f64() {
    probe::<f64>(std::env::var("SCENE").ok().as_deref());
}

#[test]
fn probe_interval() {
    probe::<geom_core::Interval>(std::env::var("SCENE").ok().as_deref());
}
