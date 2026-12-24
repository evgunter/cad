//! **A shared edge and its next drawn in a chart, read as one run through
//! their vertex** ([`straight_run`], [`curve_onward`], [`graph_read`]): each
//! edge a spline row through control points given in the chart, on every
//! chart with a periodic axis. Each cell is asked twice, the next edge
//! shared too ([`OnShared::Both`]) and not ([`OnShared::Read`]). A row here shows what refuses a cell by what is
//! read without it: the same cell and edges with the one thing taken away.

use core::f64::consts::{FRAC_PI_2, FRAC_PI_3};

use super::*;

type P = (f64, f64);
type Cell = (P, P);

/// A chart the rows draw on.
#[derive(Clone, Copy, Debug, PartialEq)]
enum On {
    Cylinder,
    Cone,
    Sphere,
    Torus,
    /// The spindle sheet `R = −½, r = 1`, its apexes at `v = ±π/3`.
    Lemon,
}

impl On {
    fn surface(self) -> Surface<Interval> {
        match self {
            On::Cylinder => cylinder(),
            On::Cone => Surface::Cone {
                frame: geom::Frame::new(origin(), ez(), ex()),
                half_angle: geom::HalfAngle::fixture(iv0(0.5)),
            },
            On::Sphere => unit_sphere(),
            On::Torus => ring(2.0),
            On::Lemon => Surface::Spindle {
                frame: geom::Frame::new(origin(), ez(), ex()),
                sheet: geom::SpindleSheet::fixture(iv0(-0.5), iv0(1.0), geom_core::Tol::witness()),
            },
        }
    }

    fn periodic(self) -> [bool; 2] {
        [true, self == On::Torus]
    }
}

/// How the pair shares a corner's two edges: both, or the read one alone.
const SHARED: [OnShared; 2] = [OnShared::Both, OnShared::Read];

/// Two edges meeting at vertex 1, each its control points in the
/// chart from the vertex outward: the read one (key 10), and the other.
#[derive(Clone, Debug)]
struct Drawn {
    on: On,
    points: [Vec<P>; 2],
    /// Whole turns each row is stored off the vertex's own lift by.
    lifts: [P; 2],
    /// Whether each row is stored from the vertex, or into it.
    from: [bool; 2],
    /// Whether the loop comes into the vertex along the read edge.
    in_on_read: bool,
}

impl Drawn {
    fn new(on: On, read: &[P], other: &[P]) -> Self {
        Self {
            on,
            points: [read.to_vec(), other.to_vec()],
            lifts: [(0.0, 0.0); 2],
            from: [false, true],
            in_on_read: true,
        }
    }

    /// Each control point moved by `f`.
    fn moved(mut self, f: impl Fn(P) -> P) -> Self {
        for p in self.points.iter_mut().flatten() {
            *p = f(*p);
        }
        self
    }

    fn boundary(&self) -> Boundary {
        let s = self.on.surface();
        let point = |(u, v): P| s.point_eval(u, v);
        let far = |i: usize| *self.points[i].last().expect("control points");
        let edges = (0..2)
            .map(|i| {
                let (ku, kv) = self.lifts[i];
                let mut p: Vec<P> = self.points[i]
                    .iter()
                    .map(|&(u, v)| (u + ku * TURN, v + kv * TURN))
                    .collect();
                let mut ends = [1, 2 + i as u64];
                if !self.from[i] {
                    p.reverse();
                    ends.reverse();
                }
                let (row, _) = general_net(&p, (0.0, 1.0));
                // A stand-in carrier: nothing here reads it.
                let mut rim = harmonic_rim(
                    10 + i as u64,
                    ends,
                    harmonic([0.0; 2], 1.0, (0.0, 0.0, 0.0)),
                    (0.0, 1.0),
                );
                rim.uses[0].curve = ChartCurve::of(row, (0.0, 1.0), false);
                rim.uses[0].plus = self.from[i] != ((i == 0) == self.in_on_read);
                rim
            })
            .collect();
        Boundary {
            closes: false,
            unmet: None,
            loops: [None; 2],
            corners: Vec::new(),
            sense: geom_brep::FaceSense::ALONG,
            edges,
            vertices: BTreeMap::from([
                (vertex(1), point(self.points[0][0])),
                (vertex(2), point(far(0))),
                (vertex(3), point(far(1))),
            ]),
            extent: None,
            walk: None,
            facts: None,
        }
        .with_runs()
        .with_vertex_runs(&[vertex(1)])
    }

    fn read(&self, cell: Cell, on: OnShared) -> Result<SeamRead, String> {
        let (s, b) = (self.on.surface(), self.boundary());
        let mut local = Local::of(&b, chart_ball(&s, cell.0, cell.1), band());
        local.edges = vec![0, 1];
        if !local.vertices.contains(&vertex(1)) {
            local.vertices.push(vertex(1));
        }
        let near: &[usize] = if on == OnShared::Both { &[0, 1] } else { &[0] };
        seam_read_on(&about_the_seam(&s, &b, &local, 1, cell), near)
    }

    /// Whether the corner has a run's reading at any depth.
    fn has_a_run(&self, on: OnShared) -> bool {
        matches!(
            seam_corner_on(&self.on.surface(), &self.boundary(), on),
            Some(Reading::Run(_))
        )
    }

    /// Read as a run in `cell`: on the shared cell where both edges are,
    /// past it at the vertex where the read one alone is.
    fn is_run(&self, cell: Cell, what: &str) {
        for on in SHARED {
            let past = (on == OnShared::Read).then(|| vertex(1));
            let got = self.read(cell, on);
            assert!(
                got.as_ref()
                    .is_ok_and(|g| g.run == Some(edge(11)) && g.past == past),
                "{what}, {on:?}: read as one run: {got:?}"
            );
        }
    }

    fn is_unread(&self, cell: Cell, what: &str) {
        for on in SHARED {
            assert!(
                self.has_a_run(on),
                "{what}, {on:?}: the corner has a reading"
            );
            let got = self.read(cell, on);
            assert!(got.is_err(), "{what}, {on:?}: not read here: {got:?}");
        }
    }
}

/// The cell of half-widths `h` about `at`.
fn about(at: P, h: P) -> Cell {
    ((at.0 - h.0, at.0 + h.0), (at.1 - h.1, at.1 + h.1))
}

/// The vertex the rows below draw at, in reach of no pole.
const V: P = (0.0, 0.3);

/// A shape drawn about the origin, its run along the first coordinate, on
/// each chart with a periodic axis at [`V`]: along `u`, and along a torus's
/// `v` too, each with its cell about [`V`].
fn on_each(read: &[P], other: &[P], h: P) -> Vec<(Drawn, Cell)> {
    let along = |on| {
        let drawn = Drawn::new(on, read, other).moved(|(a, b)| (V.0 + a, V.1 + b));
        (drawn, about(V, h))
    };
    let across = Drawn::new(On::Torus, read, other).moved(|(a, b)| (V.0 + b, V.1 + a));
    vec![
        along(On::Cylinder),
        along(On::Sphere),
        along(On::Torus),
        (across, about(V, (h.1, h.0))),
    ]
}

/// The read edge of the rows below, straight back from the vertex.
const BACK: [P; 4] = [(0.0, 0.0), (-0.1, 0.0), (-0.3, 0.0), (-0.5, 0.0)];

/// **A next edge that turns back inside the columns is no run**
/// ([`curve_onward`]'s later pieces): it leaves the vertex onward, folds
/// back and forth over a hundredth, and passes the far end, so three of
/// its points stand in one column. Red if the advance is asked of the
/// first piece alone. The same edge with its fold drawn out is read.
#[test]
fn a_next_edge_folding_inside_the_columns_is_no_run() {
    let next = |fold: f64| {
        [
            (0.0, 0.0),
            (0.004, 0.0),
            (0.008 + fold, 0.001),
            (0.012 - fold, 0.004),
            (0.016, 0.007),
            (0.1, 0.008),
            (0.5, 0.0),
        ]
    };
    for (drawn, cell) in on_each(&BACK, &next(0.0), (0.02, 0.02)) {
        drawn.is_run(cell, &format!("{:?}, drawn out", drawn.on));
    }
    for (drawn, cell) in on_each(&BACK, &next(0.005), (0.02, 0.02)) {
        drawn.is_unread(cell, &format!("{:?}, folded", drawn.on));
    }
}

/// **A corner off straight by a decided amount is no run on a periodic
/// chart** ([`reading_in`]'s lean): the next edge leaves a thousand times
/// ε off the read one's continuation over the half unit they run, to
/// either side. Shared too it has no reading; shared alone it has the
/// curve's own, which a row with no form past the vertex refuses in every
/// cell. A tenth of ε off, it is the run.
#[test]
fn a_corner_off_straight_by_a_decided_amount_is_no_run() {
    let eps = geom_core::Tol::witness().eps();
    for side in [1.0, -1.0] {
        let next = |lean: f64| {
            let slope = side * lean * eps / 0.5;
            [0.0, 0.1, 0.3, 0.5].map(|a| (a, slope * a))
        };
        for (drawn, cell) in on_each(&BACK, &next(0.1), (0.02, 0.02)) {
            drawn.is_run(cell, &format!("{:?}, side {side}, a tenth of ε", drawn.on));
        }
        for (drawn, cell) in on_each(&BACK, &next(1e3), (0.02, 0.02)) {
            for on in SHARED {
                let what = format!("{:?}, {on:?}, side {side}", drawn.on);
                assert!(!drawn.has_a_run(on), "{what}: no run's reading");
                let got = drawn.read(cell, on);
                assert!(got.is_err(), "{what}: not read here: {got:?}");
            }
        }
    }
}

/// **A cell whose columns end at the vertex's holds the next edge's own
/// end** ([`graph_read`]'s `near`): the next edge starts a tenth of ε past
/// the read one's end, on every chart, and a cell that stops at the vertex
/// from the read edge's side is read as the run, its rectangle widened to
/// that start. Red, unread, where the cell is widened to the vertex alone.
///
/// **What bounds the widening** is the vertex's concession
/// ([`on_vertex`]): starting a thousand times ε past it the next edge is
/// not at the vertex, and the cell is unread, though its rectangle would
/// hold that start too. So is the cell about the vertex, which needs no
/// widening.
#[test]
fn a_cell_ending_at_the_vertexs_column_reads_the_run_to_the_next_edges_end() {
    let eps = geom_core::Tol::witness().eps();
    let next = |past: f64| [(past, 0.0), (0.1, 0.0), (0.3, 0.0), (0.5, 0.0)];
    // The cell of half-widths a fiftieth, its columns stopped at `V`'s.
    let stopped = |drawn: &Drawn, over_u: bool| -> Cell {
        let ((u0, u1), (v0, v1)) = about(V, (0.02, 0.02));
        let (at_u, at_v) = (drawn.points[0][0].0, drawn.points[0][0].1);
        if over_u {
            ((u0, at_u), (v0, v1))
        } else {
            ((u0, u1), (v0, at_v))
        }
    };
    for (i, (past, read)) in [(0.1 * eps, true), (1e3 * eps, false)]
        .into_iter()
        .enumerate()
    {
        for (j, (drawn, about)) in on_each(&BACK, &next(past), (0.02, 0.02))
            .into_iter()
            .enumerate()
        {
            // [`on_each`]'s last is the torus's run over `v`.
            for cell in [stopped(&drawn, j < 3), about] {
                let what = format!("{i}: {:?}, {past:e} past, in {cell:?}", drawn.on);
                if read {
                    drawn.is_run(cell, &what);
                } else {
                    drawn.is_unread(cell, &what);
                }
            }
        }
    }
}

/// **A next edge that leaves the columns and comes back into `R` is no
/// run** ([`graph_read`]'s [`apart`] of the next edge's other runs): it
/// goes round and back over the vertex a hundredth above it, its far end
/// out of reach. Red if those runs are not held apart. The same edge
/// coming back clear of `R` is read.
#[test]
fn a_next_edge_coming_back_into_r_is_no_run() {
    let next = |above: f64| {
        [
            (0.0, 0.0),
            (0.1, 0.0),
            (0.3, 0.0),
            (0.3, above),
            (0.1, above),
            (-0.1, above),
            (-0.3, above),
            (-0.3, 0.6),
        ]
    };
    for (drawn, cell) in on_each(&BACK, &next(0.1), (0.02, 0.02)) {
        drawn.is_run(cell, &format!("{:?}, clear of R", drawn.on));
    }
    for (drawn, cell) in on_each(&BACK, &next(0.01), (0.02, 0.02)) {
        drawn.is_unread(cell, &format!("{:?}, back in R", drawn.on));
    }
}

/// **A cusp of two shared edges is no run** ([`curve_onward`]'s first
/// piece): both leave the vertex up one tangent a tenth of a radian off
/// the column, and bend apart, so the next edge starts against the run and
/// comes round past the columns' far end. The lean is undecided, as a
/// straight angle's is, so the corner has a reading. Red if the advance is
/// not asked of the first piece.
#[test]
fn a_cusp_of_two_shared_edges_is_no_run() {
    let arm = |bend: f64| -> Vec<P> {
        (0..8)
            .map(|i| {
                let t = 0.6 * f64::from(i) / 7.0;
                let off = (t - 0.6 / 7.0).max(0.0);
                (0.1 * t + bend * off * off, t)
            })
            .collect()
    };
    for (drawn, cell) in on_each(&arm(3.0), &arm(-3.0), (0.02, 0.02)) {
        drawn.is_unread(cell, &format!("{:?}", drawn.on));
    }
}

/// **A copy of a strand a turn on is held apart too** ([`apart`]'s copies
/// a turn either side, on the axis across the columns): a torus's run
/// climbs three and a half radians across the cell's columns, and the read
/// edge comes round the ring to the same columns, on the copy nearest the
/// cell clear of `R` and on the copy a turn from it inside `R`. Climbing
/// it is the copy a turn up, and descending the copy a turn down. Red with
/// either dropped, over `u` and, the two axes exchanged, over `v`. The run
/// folds on its way up inside the cell, so the other axis reads no graph.
/// The same edge stopped short of the columns is read.
#[test]
fn a_strand_whose_copy_a_turn_on_is_in_r_is_no_run() {
    let read = [
        (0.0, 0.0),
        (-0.03, 0.0),
        (-0.1, -0.7),
        (-0.6, -1.0),
        (-2.0, -2.0),
        (-4.0, -3.0),
        (-5.6, -3.0),
        (-6.25, -3.0),
    ];
    let other = [
        (0.0, 0.0),
        (0.03, 0.0),
        (0.06, 0.08),
        (0.1, -0.04),
        (0.15, 0.7),
        (0.3, 2.1),
        (0.6, 4.2),
        (0.9, 4.4),
    ];
    for flip in [1.0, -1.0] {
        for over_u in [true, false] {
            let place = |(a, b): P| if over_u { (a, flip * b) } else { (flip * b, a) };
            let cell = if over_u {
                ((-0.05, 0.5), (-0.1, 0.1))
            } else {
                ((-0.1, 0.1), (-0.05, 0.5))
            };
            let what = format!("flip {flip}, over u {over_u}");
            let run = |read: &[P]| Drawn::new(On::Torus, read, &other).moved(place);
            run(&read[..6]).is_run(cell, &format!("{what}, stopped short"));
            run(&read).is_unread(cell, &what);
        }
    }
}

/// **`R` as grown is off a collapsed row, not the cell alone**
/// ([`graph_read`]'s [`chart_regular`]): the cell and the read edge stand
/// well below a sphere's pole or a spindle's apex, and the next edge
/// climbs to a billionth of it inside the columns, so `R` grown to its
/// reach is not decided off it. Red if the rectangle is asked before it
/// grows. The same edge climbing half as far is read.
#[test]
fn a_run_grown_to_a_collapsed_row_is_not_read() {
    for (on, top, at) in [(On::Sphere, FRAC_PI_2, 1.2), (On::Lemon, FRAC_PI_3, 0.7)] {
        // A control point `h` up lifts the edge three quarters of `h`.
        let drawn = |climb: f64| {
            let h = climb / 0.75;
            let next = [
                (0.0, 0.0),
                (0.002, 0.0),
                (0.008, 0.0),
                (0.01, h),
                (0.012, 0.0),
                (0.1, 0.0),
                (0.8, 0.0),
                (1.5, 0.0),
            ];
            let back = [(0.0, 0.0), (-0.1, 0.0), (-0.8, 0.0), (-1.5, 0.0)];
            Drawn::new(on, &back, &next).moved(|(a, b)| (a, at + b))
        };
        for down in [1.0, -1.0] {
            let cell = about((0.0, down * at), (0.02, 0.01));
            let flip = |(a, b): P| (a, down * b);
            drawn(0.5 * (top - at))
                .moved(flip)
                .is_run(cell, &format!("{on:?} {down}, half way"));
            drawn(top - at - 1e-9)
                .moved(flip)
                .is_unread(cell, &format!("{on:?} {down}, at the collapsed row"));
        }
    }
}

/// **A spindle's run is read off its apexes alone** ([`chart_regular`]):
/// two edges at a straight angle five thousandths off an apex of the
/// lemon, in a cell off it, up to it, and past the chart's end. Red if a
/// spindle's apexes are not asked.
#[test]
fn a_spindles_run_is_read_off_its_apexes_only() {
    for up in [1.0, -1.0] {
        let at = FRAC_PI_3 - 0.005;
        let line = |to: f64| -> Vec<P> {
            (0..6)
                .map(|i| to * f64::from(i) / 5.0)
                .map(|u| (u, up * (at - 0.004 * u)))
                .collect()
        };
        let drawn = Drawn::new(On::Lemon, &line(-0.5), &line(0.5));
        let cell = |far: f64| {
            let (a, b) = (up * (at - 0.001), up * far);
            ((-0.02, 0.02), (a.min(b), a.max(b)))
        };
        drawn.is_run(cell(at + 0.001), "off the apex");
        drawn.is_unread(cell(FRAC_PI_3), "up to the apex");
        drawn.is_unread(cell(FRAC_PI_3 + 0.01), "past the chart's end");
    }
}

/// A point of the uniform quadratic net through `p` at `t`, as
/// [`general_net`] knots it, by de Boor's steps written out here.
fn on_net(p: &[P], t: f64) -> P {
    #[allow(clippy::cast_precision_loss)]
    let (n, spans) = (p.len(), (p.len() - 2) as f64);
    #[allow(clippy::cast_precision_loss)]
    let knot = |i: usize| (i.clamp(2, n) - 2) as f64 / spans;
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let k = ((t * spans) as usize).min(n - 3);
    let mix = |a: P, b: P, i: usize, width: usize| {
        let f = (t - knot(i)) / (knot(i + width) - knot(i));
        (a.0 + (b.0 - a.0) * f, a.1 + (b.1 - a.1) * f)
    };
    let (a, b) = (
        mix(p[k], p[k + 1], k + 1, 2),
        mix(p[k + 1], p[k + 2], k + 2, 2),
    );
    mix(a, b, k + 2, 1)
}

/// Where the edges as sampled, `lines` running with the loop, cross the
/// column `a` within the heights `rb`, on every copy: whether each
/// crossing has the face above it. `over_u`: the columns are `u`'s.
fn crossings(lines: &[Vec<P>; 2], over_u: bool, turns: [bool; 2], a: f64, rb: P) -> Vec<bool> {
    let split = |p: P| if over_u { p } else { (p.1, p.0) };
    let [by_u, by_v] = turns;
    let (across, along) = if over_u { (by_v, by_u) } else { (by_u, by_v) };
    // The turns that move something in `from` into `to`.
    let ladder = |periodic: bool, from: P, to: P| {
        #[allow(clippy::cast_possible_truncation)]
        let k = |x: f64| (x / TURN) as i32;
        if periodic {
            k(to.0 - from.1) - 1..=k(to.1 - from.0) + 1
        } else {
            0..=0
        }
    };
    let mut out = Vec::new();
    for l in lines {
        let reach = l.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |r, &p| {
            (r.0.min(split(p).0), r.1.max(split(p).0))
        });
        for k in ladder(along, reach, (a, a)) {
            let a = a - f64::from(k) * TURN;
            for w in l.windows(2) {
                let ((x0, y0), (x1, y1)) = (split(w[0]), split(w[1]));
                if (x0 <= a) == (x1 <= a) {
                    continue;
                }
                let y = y0 + (y1 - y0) * (a - x0) / (x1 - x0);
                let met = ladder(across, (y, y), rb)
                    .map(|k| y + f64::from(k) * TURN)
                    .filter(|y| rb.0 <= *y && *y <= rb.1);
                // The face is on the loop's left: above a run along +u, and
                // on the low side of one along +v.
                out.extend(met.map(|_| (x1 > x0) == over_u));
            }
        }
    }
    out
}

/// **The region presented is the face's, on random edges** ([`straight_run`],
/// [`curve_onward`], [`graph_read`]): two edges that leave a vertex at a
/// straight angle, or a cusp, and wander, on a cylinder, a cone, a sphere
/// and a torus, in cells of every size about the vertex, on every lift.
/// Whatever is presented holds the cell, spans no turn and no collapsed
/// row, and holds in each sampled column one point of the boundary, with
/// the face on the side presented. The boundary is sampled off its control
/// points by this file alone.
#[test]
fn a_run_presents_the_faces_part_of_the_cell_on_random_edges() {
    const CASES: usize = 120;
    const CELLS: usize = 6;
    const COLUMNS: u32 = 12;
    let mut rng = test_utils::fuzz::start("a_shared_run");
    let mut presented = 0_usize;
    for case in 0..test_utils::fuzz::scaled(CASES) {
        let on = [On::Cylinder, On::Cone, On::Sphere, On::Torus, On::Torus][rng.below(5)];
        let turns = on.periodic();
        let v = match on {
            On::Sphere => (rng.range(-3.0, 3.0), rng.range(-1.4, 1.4)),
            On::Cone => (rng.range(-3.0, 3.0), rng.range(0.1, 2.0)),
            _ => (rng.range(-3.0, 3.0), rng.range(-3.0, 3.0)),
        };
        // One tangent at the vertex, near an axis as often as not.
        let quarter = f64::from([0_u8, 1, 2, 3][rng.below(4)]) * FRAC_PI_2;
        let tilt = if rng.unit() < 0.5 { 0.2 } else { FRAC_PI_2 };
        let (sin, cos) = (quarter + rng.range(-tilt, tilt)).sin_cos();
        let cusp = rng.unit() < 0.1;
        let mut arm = |way: f64| -> Vec<P> {
            let first = rng.log_uniform(0.02, 1.0);
            // How far each later point strays: from hugging the tangent to
            // turning back over it.
            let stray = rng.log_uniform(0.05, 2.0);
            let mut p = vec![v, (v.0 + way * first * cos, v.1 + way * first * sin)];
            for _ in 0..3 + rng.below(4) {
                let q = p[p.len() - 1];
                let step = way * rng.range(-0.3, 1.0);
                p.push((
                    q.0 + step * cos + stray * rng.range(-1.0, 1.0),
                    q.1 + step * sin + stray * rng.range(-1.0, 1.0),
                ));
            }
            p
        };
        let points = [arm(1.0), arm(if cusp { 1.0 } else { -1.0 })];
        let off = |p: &P| match on {
            On::Sphere => p.1.abs() < 1.55,
            On::Cone => p.1 > 0.02,
            _ => true,
        };
        if !points.iter().flatten().all(off) {
            continue;
        }
        let mut turn = |axis: usize| {
            if turns[axis] {
                rng.range(-1.49, 1.49).round()
            } else {
                0.0
            }
        };
        let (lifts, moved) = ([(turn(0), turn(1)), (turn(0), turn(1))], (turn(0), turn(1)));
        let drawn = Drawn {
            on,
            points,
            lifts,
            from: [rng.unit() < 0.5, rng.unit() < 0.5],
            in_on_read: rng.unit() < 0.5,
        };
        let lines = [0, 1].map(|i| {
            let mut l: Vec<P> = (0..=1000)
                .map(|k| on_net(&drawn.points[i], f64::from(k) / 1000.0))
                .collect();
            if (i == 0) == drawn.in_on_read {
                l.reverse();
            }
            l
        });
        for _ in 0..CELLS {
            let h = (rng.log_uniform(0.003, 3.3), rng.log_uniform(0.003, 3.3));
            let at = (
                v.0 + moved.0 * TURN + rng.range(-0.95, 0.95) * h.0,
                v.1 + moved.1 * TURN + rng.range(-0.95, 0.95) * h.1,
            );
            let mut cell = about(at, h);
            match on {
                On::Sphere => cell.1 = (cell.1.0.max(-FRAC_PI_2), cell.1.1.min(FRAC_PI_2)),
                On::Cone => cell.1.0 = cell.1.0.max(0.0),
                _ => {}
            }
            let on_shared = SHARED[rng.below(2)];
            let Ok(got) = drawn.read(cell, on_shared) else {
                continue;
            };
            presented += 1;
            let said = || {
                format!(
                    "case {case}: {drawn:?}, {on_shared:?}, in {cell:?} read {got:?}; {}",
                    test_utils::fuzz::replay()
                )
            };
            for (r, own, turns) in [(got.x, cell.0, turns[0]), (got.y, cell.1, turns[1])] {
                assert!(
                    r.0 <= own.0 && own.1 <= r.1,
                    "the cell is off R: {}",
                    said()
                );
                assert!(!turns || r.1 - r.0 < TURN, "R a turn wide: {}", said());
            }
            assert!(
                chart_regular(&on.surface(), got.y),
                "a collapsed row in R: {}",
                said()
            );
            let over_u = matches!(got.side, Side::YLo | Side::YHi);
            let above = matches!(got.side, Side::YLo | Side::XLo);
            let ((lo, hi), rb) = if over_u {
                (got.x, got.y)
            } else {
                (got.y, got.x)
            };
            for j in 0..COLUMNS {
                let a = lo + (hi - lo) * (f64::from(j) + 0.437) / f64::from(COLUMNS);
                assert_eq!(
                    crossings(&lines, over_u, turns, a, rb),
                    [above],
                    "the face above each point of the boundary in column {a}: {}",
                    said()
                );
            }
        }
    }
    println!("{presented} cells presented");
}

/// **A second crossing in the cells about the junction is not parted**
/// ([`certify_pair`]): the unit sphere and a rod of radius ½ about a line
/// along `z`, nearly tangent where they are nearest, so their section
/// passes `z = ±g` there. The upper branch is cut in two at its lowest
/// point and both halves are shared; the ball's face outside the rod and
/// the rod's inside the ball meet along them, and cross along the lower
/// branch. About the vertex each is presented by the run through it. In
/// cells clear of the lower branch the pair is certified; in cells that
/// hold it, it is not.
///
/// The same with the rod cut along the ruling below the vertex, so that its
/// face shares one half alone: the ball runs on past the vertex along the
/// other, the rod is read by the shared half up to it, and the cells'
/// columns end there.
///
/// **The graph over the run is read over what the ball's cell holds of the
/// unshared half** ([`curve_onward`], [`NextImage::held`], [`graph_run`]):
/// the ball's cell too ends at the cut, and that half's carrier is fitted a
/// tenth of ε off its chart curve, away from the cell, so the cell's image
/// meets none of it. The pair is certified all the same: red where the
/// parameters the cell holds are dropped anywhere on the way.
#[test]
fn a_second_crossing_beside_the_junction_is_not_parted() {
    const R: f64 = 0.5;
    const G: f64 = 0.05;
    const REACH: f64 = 0.3;
    let c = (1.0 - G * G).sqrt() - R;
    // The section over the rod's azimuth, and its derivative.
    let section = |a: f64| {
        let (sin, cos) = a.sin_cos();
        let z = (1.0 - c * c - R * R - 2.0 * c * R * cos).sqrt();
        (
            Vec3::new(c + R * cos, R * sin, z),
            Vec3::new(-R * sin, R * cos, c * R * sin / z),
        )
    };
    // The section over `[a, b]` as a cubic Hermite spline.
    let spline_off = |(a, b): P, off: Vec3<f64>| {
        const N: u32 = 256;
        let h = (b - a) / f64::from(N);
        let (mut knots, mut points) = (vec![a; 4], Vec::new());
        for i in 0..=N {
            let t = a + h * f64::from(i);
            let (x, d) = section(t);
            let leg = d * (h / 3.0);
            match i {
                0 => points.extend([x, x + leg]),
                N => points.extend([x - leg, x]),
                _ => {
                    points.extend([x - leg, x + leg]);
                    knots.extend([t; 2]);
                }
            }
        }
        knots.extend([b; 4]);
        let n = points.len();
        let net = geom::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(knots, 3).expect("knots"),
            points
                .into_iter()
                .map(|x| Point3::origin() + x + off)
                .collect(),
            vec![1.0; n],
        )
        .expect("a net");
        Curve3::Nurbs(std::sync::Arc::new(net)).fixture_at(geom_core::lift::Embed)
    };
    let spans = [(0.0, REACH), (-REACH, 0.0)];
    let halves = spans.map(|span| spline_off(span, Vec3::new(0.0, 0.0, 0.0)));
    let (ball, rod) = (
        unit_sphere(),
        Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(iv0(c), iv0(0.0), iv0(0.0)), ez(), ex()),
            radius: geom::Radius::fixture(iv0(R), geom_core::Tol::witness()),
        },
    );
    // Both faces lie below the section, on the right of loops along it.
    let boundary = |s: &Surface<Interval>| {
        let [first, second] = [0, 1].map(|i| {
            let (a, b) = spans[i];
            let row = geom_brep::chart_pcurve_over(&halves[i], iv0(a), iv0(b), s, band())
                .expect("the section's row");
            let row = ChartCurve::of(row, spans[i], false).expect("a chart curve");
            ((halves[i].clone(), spans[i]), row)
        });
        let ends = [
            halves[0].eval(iv0(0.0)),
            halves[0].eval(iv0(REACH)),
            halves[1].eval(iv0(-REACH)),
        ];
        let mut b = seam_boundary(false, [first, second], [ends[0], ends[1]]);
        b.edges[1].ends = [vertex(3), vertex(1)];
        b.vertices.insert(vertex(3), ends[2]);
        b.with_runs().with_vertex_runs(&[vertex(1)])
    };
    let (on_ball, on_rod) = (boundary(&ball), boundary(&rod));
    // The rod's face past `u = 0`: the second half's place taken by the
    // ruling down from the vertex.
    let foot = Point3::new(iv0(c + R), iv0(0.0), iv0(-1.0));
    let mut on_half = boundary(&rod);
    on_half.edges[1] = Rim {
        stated: None,
        key: edge(12),
        arc: Some(RunEdge::new(
            Curve3::line(foot, geom_core::UnitVec3::exact_z()),
            (iv0(0.0), iv0(1.0 + G)),
        )),
        ends: [vertex(4), vertex(1)],
        uses: vec![Use {
            plus: false,
            image: Some([
                Point2::new(iv0(0.0), iv0(-1.0)),
                Point2::new(iv0(0.0), iv0(G)),
            ]),
            iso: Some(Iso {
                held: Axis::U,
                at: iv0(0.0),
                full: false,
            }),
            curve: None,
        }],
        ..Rim::bare()
    };
    on_half.vertices.remove(&vertex(3));
    on_half.vertices.insert(vertex(4), foot);
    let on_half = on_half.with_runs().with_vertex_runs(&[vertex(1)]);
    let mut on_ball_off = boundary(&ball);
    let off = Vec3::new(0.0, -0.1 * geom_core::Tol::witness().eps(), 0.0);
    on_ball_off.edges[1].arc = Some(RunEdge::new(
        spline_off(spans[1], off),
        (iv0(spans[1].0), iv0(spans[1].1)),
    ));
    // The two faces in cells `h` about the vertex, reaching `down` below it;
    // with `cut`, the ball's ending at the vertex too, on `on_ball_off`.
    let pair_in = |on: OnShared, h: f64, down: f64, cut: bool| {
        let on_ball = if cut { &on_ball_off } else { &on_ball };
        let both = on == OnShared::Both;
        let on_rod = if both { &on_rod } else { &on_half };
        let near = Near {
            edges: if both {
                vec![(0, 0), (1, 1)]
            } else {
                vec![(0, 0)]
            },
            vertices: vec![vertex(1)],
        };
        let cell = |wide: f64, v: f64| ((-wide * h, 0.9 * wide * h), (v - down, v + 0.8 * h));
        let (mut at_ball, mut at_rod) = (cell(1.0, G.asin()), cell(2.0, G));
        if cut {
            at_ball.0.0 = 0.0;
        }
        if !both {
            at_rod.0.0 = 0.0;
        }
        let local = |s: &Surface<Interval>, b: &Boundary, (u, v): Cell| {
            let reach = Local::of(b, chart_ball(s, u, v), band());
            assert_eq!(reach.vertices, [vertex(1)], "the far ends are out of reach");
            Local {
                edges: vec![0, 1],
                ..reach
            }
        };
        let (l, m) = (local(&ball, on_ball, at_ball), local(&rod, on_rod, at_rod));
        let a = about_the_seam(&ball, on_ball, &l, 1, at_ball);
        let b = about_the_seam(&rod, on_rod, &m, 2, at_rod);
        for (piece, runs, what) in [(&a, true, "the ball"), (&b, both, "the rod")] {
            let got = seam_read_on(piece, &near.side(false));
            let run = runs.then(|| edge(11));
            assert!(
                got.as_ref()
                    .is_ok_and(|g| g.run == run && g.side == Side::YHi),
                "{on:?}, {what}, {down} down: below the run: {got:?}"
            );
        }
        certify_pair(&a, &b, &near, band())
    };
    let pair = |on, h, down| pair_in(on, h, down, false);
    let cut = pair_in(OnShared::Read, 0.03 * G, 0.03 * G, true);
    assert!(
        matches!(cut, Outcome::Certified { .. }),
        "the ball's cell ending at the cut: {cut:?}"
    );
    for on in SHARED {
        let clear = pair(on, 0.03 * G, 0.03 * G);
        assert!(
            matches!(clear, Outcome::Certified { .. }),
            "{on:?}, clear of the lower branch: {clear:?}"
        );
        let crossed = pair(on, 0.4 * G, 2.24 * G);
        assert!(
            !matches!(crossed, Outcome::Certified { .. }),
            "{on:?}, across the lower branch: {crossed:?}"
        );
    }
}

/// **At a straight angle a conic is read alone where the next edge bends
/// onto the face's side within ε, and as the run past it**
/// ([`leaves_curve`] at order two, [`graph_read`]), on a cylinder and on a
/// cone: a shared conic row along `v = ½`, the face above it, and an
/// unshared conic leaving it at a slope known to a bracket about zero and
/// bending up, onto the face. It may stand across the first continued by
/// the bracket's half-width squared over twice its bend, the depth. A tenth
/// of ε, and 0.999 of the band's zero: the shared conic is read alone,
/// continued past the vertex, its zero on the shared cell. So it is where
/// the slope is decided down, off the face, and the bend brings it back
/// within the depth ([`crate::order_two::bends_past`] reads a rate by its
/// size); a slope decided by as much as the depth's limit is a corner at an
/// angle, and no run. At 1.001 of the zero, and at five ε: the two are read
/// as one run, past it. Bending down, away from the face: the run at any
/// depth. A cone's focal row has no second derivative read
/// (`geom_brep::NoSecondRate`), so there the first is the run too.
///
/// Red in the first where a periodic chart reads a straight angle only as
/// the run, in the next where a rate decided against the bend is not read by
/// its depth, and in the third where the depth is not held within ε.
///
/// **The next conic's own start** is a tenth of ε past the vertex in a cell
/// that ends there, whose run is read from it
/// (`a_cell_ending_at_the_vertexs_column_reads_the_run_to_the_next_edges_end`'s
/// widening, where the shared edge has a form past the vertex); and a
/// thousand ε past it in the cell about the vertex, bending onto the face,
/// which is read by neither: red where the reading alone does not hold it to
/// the vertex ([`on_vertex`]).
#[test]
fn a_conic_at_a_straight_angle_is_read_alone_only_within_the_depth() {
    const BEND: f64 = 0.5;
    const LONG: f64 = 0.5;
    let eps = geom_core::Tol::witness().eps();
    let wide = |depth: f64| (2.0 * BEND * depth * eps).sqrt();
    let (within, past) = (wide(0.1), wide(5.0));
    let zero = band().zero() / eps;
    let (just_within, just_past) = (wide(0.999 * zero), wide(1.001 * zero));
    for on in [On::Cylinder, On::Cone] {
        let s = on.surface();
        // In the cell about the vertex, its columns up to `end`; the
        // unshared conic starting `from` it.
        let read_in = |(lo, hi): P, bend: f64, from: f64, end: f64| {
            // `u = from + t`, `v = ½ + slope·sin t + bend·(1 − cos t)`: a
            // cylinder's harmonic row, or a cone's focal row of no
            // eccentricity.
            let conic = |from: f64, slope: P, bend: f64| {
                if on == On::Cone {
                    let second = geom_brep::Channel::Free {
                        c: iv0(0.5 + bend),
                        a: iv0(-bend),
                        b: iv(slope),
                        l: iv0(0.0),
                    };
                    ChartCurve::focal_for_tests(geom_brep::FocalImage {
                        u0: iv0(from),
                        t0: iv0(0.0),
                        second,
                        beta: iv0(0.0),
                        sense: iv0(1.0),
                    })
                    .expect("a focal row")
                } else {
                    let mut h = harmonic([from, 0.5 + bend], 1.0, (-bend, 0.0, 0.0));
                    h.pb[1] = iv(slope);
                    ChartCurve::harmonic_for_tests(h)
                }
            };
            let rim = |n: u64, ends: [u64; 2], row: ChartCurve, t: P| {
                let stand_in = harmonic([0.0; 2], 1.0, (0.0, 0.0, 0.0));
                let mut rim = harmonic_rim(n, ends, stand_in, t);
                rim.uses[0].curve = Some(row);
                rim
            };
            let point = |u: f64| s.point_eval(u, 0.5);
            let b = Boundary {
                closes: false,
                unmet: None,
                loops: [None; 2],
                corners: Vec::new(),
                sense: geom_brep::FaceSense::ALONG,
                edges: vec![
                    rim(10, [2, 1], conic(0.0, (0.0, 0.0), 0.0), (-LONG, 0.0)),
                    rim(11, [1, 3], conic(from, (lo, hi), bend), (0.0, LONG)),
                ],
                vertices: BTreeMap::from([
                    (vertex(1), point(0.0)),
                    (vertex(2), point(-LONG)),
                    (vertex(3), point(LONG)),
                ]),
                extent: None,
                walk: None,
                facts: None,
            }
            .with_runs()
            .with_vertex_runs(&[vertex(1)]);
            assert!(
                matches!(
                    seam_corner_on(&s, &b, OnShared::Read),
                    Some(Reading::Run(_))
                ),
                "{on:?}, slope {lo:e} to {hi:e}, bend {bend}: a straight angle"
            );
            let cell = ((-0.02, end), (0.48, 0.52));
            seam_read_on(&about_the_seam(&s, &b, &both_arcs(), 1, cell), &[0]).map(|got| {
                assert_eq!(got.side, Side::YLo, "{on:?}: above");
                (got.run, got.past)
            })
        };
        let run = Ok((Some(edge(11)), Some(vertex(1))));
        let alone = if on == On::Cone {
            run.clone()
        } else {
            Ok((None, None))
        };
        for (slope, bend, from, end, want, what) in [
            (
                (-within, within),
                BEND,
                0.0,
                0.02,
                alone.clone(),
                "within the depth",
            ),
            (
                (-past, past),
                BEND,
                0.0,
                0.02,
                run.clone(),
                "past the depth",
            ),
            (
                (-within, within),
                -BEND,
                0.0,
                0.02,
                run.clone(),
                "bending off the face",
            ),
            (
                (-eps, -0.9 * eps),
                BEND,
                0.0,
                0.02,
                alone.clone(),
                "leaving off the face and back within the depth",
            ),
            (
                (-just_within, just_within),
                BEND,
                0.0,
                0.02,
                alone,
                "just within the depth",
            ),
            (
                (-just_past, just_past),
                BEND,
                0.0,
                0.02,
                run.clone(),
                "just past the depth",
            ),
            (
                (-within, within),
                -BEND,
                0.1 * eps,
                0.0,
                run,
                "the columns up to the vertex",
            ),
        ] {
            assert_eq!(read_in(slope, bend, from, end), want, "{on:?}, {what}");
        }
        let off = read_in((-within, within), BEND, 1e3 * eps, 0.02);
        assert!(off.is_err(), "{on:?}, starting off the vertex: {off:?}");
    }
}
