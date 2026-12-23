//! **A blade over a floor**, as a hand-emitted file: a block with a slot
//! that closes at the origin, where the blade's spline edge leaves along the
//! middle of the floor. No edge of the floor runs along it, so nothing is
//! tied there: it is an edge and a face at a vertex.
//!
//! The emitter is `an_edge_back_within_the_band_of_a_face_it_left`'s, whose
//! file is on `embedgate/pinned-two-face-pair`: fold the two when both have
//! landed.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeMap;

use geom_core::Tol;
use step_import::{ImportOptions, StepImportError, import_step};

type P = (f64, f64, f64);

struct W(Vec<String>);

impl W {
    fn emit(&mut self, body: String) -> u64 {
        let id = self.0.len() as u64 + 1;
        self.0.push(format!("#{id} = {body}"));
        id
    }
    fn pt(&mut self, p: P) -> u64 {
        self.emit(format!(
            "CARTESIAN_POINT('', ({}, {}, {}));",
            f(p.0),
            f(p.1),
            f(p.2)
        ))
    }
    fn dir(&mut self, d: P) -> u64 {
        self.emit(format!(
            "DIRECTION('', ({}, {}, {}));",
            f(d.0),
            f(d.1),
            f(d.2)
        ))
    }
    fn vert(&mut self, p: P) -> u64 {
        let c = self.pt(p);
        self.emit(format!("VERTEX_POINT('', #{c});"))
    }
    fn edge(&mut self, v1: u64, p1: P, v2: u64, p2: P) -> u64 {
        let d = (p2.0 - p1.0, p2.1 - p1.1, p2.2 - p1.2);
        let n = (d.0 * d.0 + d.1 * d.1 + d.2 * d.2).sqrt();
        let c = self.pt(p1);
        let dir = self.dir((d.0 / n, d.1 / n, d.2 / n));
        let vec = self.emit(format!("VECTOR('', #{dir}, 1.0);"));
        let line = self.emit(format!("LINE('', #{c}, #{vec});"));
        self.emit(format!("EDGE_CURVE('', #{v1}, #{v2}, #{line}, .T.);"))
    }
    fn spline(&mut self, v1: u64, v2: u64, c: &Edge, y: f64) -> u64 {
        let ids: Vec<String> = c
            .placed(y)
            .into_iter()
            .map(|c| format!("#{}", self.pt(c)))
            .collect();
        let (degree, ends) = (c.degree, c.knots());
        let curve = self.emit(format!(
            "B_SPLINE_CURVE_WITH_KNOTS('', {degree}, ({}), .UNSPECIFIED., .F., .F., {ends}, .UNSPECIFIED.);",
            ids.join(", ")
        ));
        self.emit(format!("EDGE_CURVE('', #{v1}, #{v2}, #{curve}, .T.);"))
    }
    /// The surface ruled between two places of one edge.
    fn ruled(&mut self, c: &Edge, a: f64, b: f64) -> u64 {
        let rows: Vec<String> = c
            .placed(a)
            .into_iter()
            .zip(c.placed(b))
            .map(|(p, q)| format!("(#{}, #{})", self.pt(p), self.pt(q)))
            .collect();
        let (degree, mults, knots) = (c.degree, c.mults(), c.breaks());
        self.emit(format!(
            "B_SPLINE_SURFACE_WITH_KNOTS('', {degree}, 1, ({}), .UNSPECIFIED., .F., .F., .F., {mults}, (2, 2), {knots}, (0.0, 1.0), .UNSPECIFIED.);",
            rows.join(", ")
        ))
    }
    /// A face of `loops`, the outer one first.
    fn face(&mut self, surf: u64, sense: &str, loops: &[Vec<(u64, bool)>]) -> u64 {
        let mut bounds = Vec::new();
        for (i, uses) in loops.iter().enumerate() {
            let oes: Vec<String> = uses
                .iter()
                .map(|&(ec, fwd)| {
                    let s = if fwd { ".T." } else { ".F." };
                    format!(
                        "#{}",
                        self.emit(format!("ORIENTED_EDGE('', *, *, #{ec}, {s});"))
                    )
                })
                .collect();
            let lp = self.emit(format!("EDGE_LOOP('', ({}));", oes.join(", ")));
            let kind = if i == 0 {
                "FACE_OUTER_BOUND"
            } else {
                "FACE_BOUND"
            };
            bounds.push(format!(
                "#{}",
                self.emit(format!("{kind}('', #{lp}, .T.);"))
            ));
        }
        self.emit(format!(
            "ADVANCED_FACE('', ({}), #{surf}, {sense});",
            bounds.join(", ")
        ))
    }
    fn placement(&mut self, at: P, n: P, r: P) -> u64 {
        let c = self.pt(at);
        let z = self.dir(n);
        let xr = self.dir(r);
        self.emit(format!("AXIS2_PLACEMENT_3D('', #{c}, #{z}, #{xr});"))
    }
    fn plane(&mut self, at: P, n: P, r: P) -> u64 {
        let ax = self.placement(at, n, r);
        self.emit(format!("PLANE('', #{ax});"))
    }
}

fn f(x: f64) -> String {
    format!("{x:.17e}")
}

/// How fast the face on the edge rises along `y`.
const RISE: f64 = 0.5;

/// A spline edge from the origin to `x = 4` in the plane `y = 0`, clamped
/// over `[0, 1]`, its interior knots in order, each as often as it repeats,
/// and `x` linear in the parameter: the heights of its control points.
struct Edge {
    degree: usize,
    interior: Vec<f64>,
    heights: Vec<f64>,
}

impl Edge {
    /// The control points of the edge moved to `y` and up by the rise.
    fn placed(&self, y: f64) -> Vec<P> {
        let (n, up) = (self.degree, RISE * y.abs());
        let mut knots = vec![0.0; n + 1];
        knots.extend(&self.interior);
        knots.extend(vec![1.0; n + 1]);
        assert_eq!(self.heights.len(), n + 1 + self.interior.len());
        #[allow(clippy::cast_precision_loss)]
        let x = |i: usize| 4.0 * knots[i + 1..=i + n].iter().sum::<f64>() / n as f64;
        let heights = self.heights.iter().enumerate();
        heights.map(|(i, &z)| (x(i), y, z + up)).collect()
    }
    fn ends(&self, y: f64) -> [P; 2] {
        let placed = self.placed(y);
        [placed[0], placed[placed.len() - 1]]
    }
    /// Each interior knot once, with how often it repeats.
    fn inner(&self) -> impl Iterator<Item = &[f64]> {
        self.interior.chunk_by(|a, b| a.total_cmp(b).is_eq())
    }
    fn mults(&self) -> String {
        let end = self.degree + 1;
        let inner: String = self.inner().map(|k| format!(", {}", k.len())).collect();
        format!("({end}{inner}, {end})")
    }
    fn breaks(&self) -> String {
        let inner: String = self.inner().map(|k| format!(", {}", f(k[0]))).collect();
        format!("(0.0{inner}, 1.0)")
    }
    fn knots(&self) -> String {
        format!("{}, {}", self.mults(), self.breaks())
    }
}

/// The quartic `z = x²(x − 3)²/10 + dip·x²/9`.
fn quartic(dip: f64) -> Edge {
    let c2 = 16.0 * (0.9 + dip / 9.0);
    let (c3, c4) = (-38.4, 25.6);
    Edge {
        degree: 4,
        interior: Vec::new(),
        heights: vec![0.0, 0.0, c2 / 6.0, c2 / 2.0 + c3 / 4.0, c2 + c3 + c4],
    }
}

/// The quartic `z = x⁴/100`, flat to third order at the origin.
fn flat_at_the_vertex() -> Edge {
    Edge {
        degree: 4,
        interior: Vec::new(),
        heights: vec![0.0, 0.0, 0.0, 0.0, 2.56],
    }
}

/// The parabola `z = −x²/40`.
fn falling() -> Edge {
    Edge {
        degree: 2,
        interior: Vec::new(),
        heights: vec![0.0, 0.0, -0.4],
    }
}

/// The parabola through the origin and `(end, at_end)`, with
/// `(x − end)²/10` added past `x = end`: a hug of the floor `end` long that
/// bends one way throughout.
fn hugging(end: f64, at_end: f64) -> Edge {
    let t = end / 4.0;
    // Each control height is the parabola's blossom at its four knots.
    let height = |k: [f64; 4]| {
        let pairs = |from: f64| {
            let d = k.map(|x| (x - from).max(0.0));
            let (sum, squares) = d.iter().fold((0.0, 0.0), |(s, q), x| (s + x, q + x * x));
            16.0 * (sum * sum - squares) / 12.0
        };
        at_end / (end * end) * pairs(0.0) + 0.1 * pairs(t)
    };
    Edge {
        degree: 4,
        interior: vec![t; 3],
        heights: vec![
            0.0,
            0.0,
            height([0.0, 0.0, t, t]),
            height([0.0, t, t, t]),
            height([t, t, t, 1.0]),
            height([t, t, 1.0, 1.0]),
            height([t, 1.0, 1.0, 1.0]),
            height([1.0; 4]),
        ],
    }
}

/// The edge of height `c[0]·u + c[1]·u² + c[2]·u³ + c[3]·u⁴` at `x = 4u`.
fn polynomial(c: [f64; 4]) -> Edge {
    // Each control height is the polynomial's blossom at `i` ones.
    let height = |i: usize| {
        let ways = |n: usize, k: usize| (0..k).map(|j| (n - j) as f64 / (j + 1) as f64).product();
        (1..=4)
            .filter(|&k| k <= i)
            .map(|k| {
                let (at, all): (f64, f64) = (ways(i, k), ways(4, k));
                c[k - 1] * at / all
            })
            .sum()
    };
    Edge {
        degree: 4,
        interior: Vec::new(),
        heights: (0..=4).map(height).collect(),
    }
}

/// The bump `16·h·x²(end − x)²/end⁴` up to `x = end`, at most `h` high, then
/// `(x − end)²/10`: an edge that bends off the floor at the origin, comes
/// back to it, and clears it past `end`.
fn bump(end: f64, h: f64) -> Edge {
    let t = end / 4.0;
    // The blossoms at four knots of `u²`, `u³` and `u⁴`.
    let blossoms = |k: [f64; 4]| {
        let e = |n: u32| -> f64 {
            (0..16u32)
                .filter(|m| m.count_ones() == n)
                .map(|m| {
                    (0..4)
                        .filter(|i| m >> i & 1 == 1)
                        .map(|i| k[i])
                        .product::<f64>()
                })
                .sum()
        };
        [e(2) / 6.0, e(3) / 4.0, e(4)]
    };
    let first = |k| {
        let [b2, b3, b4] = blossoms(k);
        16.0 * h * (b2 / t.powi(2) - 2.0 * b3 / t.powi(3) + b4 / t.powi(4))
    };
    let second = |k: [f64; 4]| 1.6 * blossoms(k.map(|u| u - t))[0];
    Edge {
        degree: 4,
        interior: vec![t; 3],
        heights: vec![
            first([0.0; 4]),
            first([0.0, 0.0, 0.0, t]),
            first([0.0, 0.0, t, t]),
            first([0.0, t, t, t]),
            second([t, t, t, 1.0]),
            second([t, t, 1.0, 1.0]),
            second([t, 1.0, 1.0, 1.0]),
            second([1.0; 4]),
        ],
    }
}

/// The quartic that touches the floor at the origin and once more, and
/// stands at most `2·h` off it over its whole length: the fourth Chebyshev
/// polynomial, raised onto the floor, from its first low point on.
fn never_clear(h: f64) -> Edge {
    let a = 0.5f64.sqrt();
    let b = 1.0 + a;
    let k = 8.0 * h * b * b;
    polynomial([0.0, 4.0 * a * a * k, -4.0 * a * b * k, b * b * k])
}

/// The arch `4h·u(1 − u)` from the origin to `x = 4`, `h` high.
fn arch(h: f64) -> Edge {
    polynomial([4.0 * h, -4.0 * h, 0.0, 0.0])
}

/// An edge at most `h` high from the origin to `x = 4` but for one rise,
/// near 0.4 m high and `width` of its length wide, just past its middle.
fn one_narrow_rise(h: f64, width: f64) -> Edge {
    let at = 0.5333;
    Edge {
        degree: 2,
        interior: [0.0, 1.0, 2.0, 3.0].map(|k| at + width * k / 3.0).to_vec(),
        heights: vec![0.0, h, h, 0.5, h, h, 0.0],
    }
}

/// Two arches `h` high end to end, `16h·u(1 − u)(1 − 2u)²`: no circle fits
/// them within ε, as one fits a single low arch.
fn two_arches(h: f64) -> Edge {
    polynomial([1.0, -5.0, 8.0, -4.0].map(|c| 16.0 * h * c))
}

/// A file's faces, each a loop of named points run counterclockwise from
/// outside the solid.
struct Solid<'a> {
    points: Vec<(&'a str, P)>,
    edge: Edge,
    /// The places of the spline edge, each from its end at `x = 0`, by `y`.
    splines: Vec<(&'a str, &'a str, f64)>,
    /// The plane faces: a loop, any further ones each after a [`RING`], and
    /// the outward normal.
    planes: Vec<(Vec<&'a str>, P)>,
    /// The ruled faces: a loop, the two edges by index, and whether
    /// the chart's normal is outward.
    ruled: Vec<(Vec<&'a str>, [usize; 2], bool)>,
}

impl Solid<'_> {
    /// The solid's `MANIFOLD_SOLID_BREP`.
    fn brep(&self, w: &mut W) -> u64 {
        let at: BTreeMap<&str, P> = self.points.iter().copied().collect();
        let vert: BTreeMap<&str, u64> = self.points.iter().map(|&(n, p)| (n, w.vert(p))).collect();
        let mut edges: BTreeMap<(&str, &str), u64> = BTreeMap::new();
        for (a, b, y) in &self.splines {
            let e = w.spline(vert[a], vert[b], &self.edge, *y);
            edges.insert((*a, *b), e);
        }
        let mut faces = Vec::new();
        let loops = self.planes.iter().map(|(lp, n)| (lp, Err(*n)));
        let ruled = self.ruled.iter().map(|(lp, q, up)| (lp, Ok((*q, *up))));
        for (lp, kind) in loops.chain(ruled) {
            let mut loops = Vec::new();
            for ring in lp.split(|n| *n == RING) {
                let mut uses = Vec::new();
                for (i, &a) in ring.iter().enumerate() {
                    let b = ring[(i + 1) % ring.len()];
                    if let Some(&e) = edges.get(&(b, a)) {
                        uses.push((e, false));
                    } else {
                        let e = *edges
                            .entry((a, b))
                            .or_insert_with(|| w.edge(vert[a], at[a], vert[b], at[b]));
                        uses.push((e, true));
                    }
                }
                loops.push(uses);
            }
            let (surface, sense) = match kind {
                Err(n) => {
                    let r = if n.0 == 0.0 {
                        (1.0, 0.0, 0.0)
                    } else {
                        (0.0, 1.0, 0.0)
                    };
                    (w.plane(at[lp[0]], n, r), ".T.")
                }
                Ok(([a, b], up)) => {
                    let s = w.ruled(&self.edge, self.splines[a].2, self.splines[b].2);
                    (s, if up { ".T." } else { ".F." })
                }
            };
            faces.push(w.face(surface, sense, &loops));
        }
        let fl: Vec<String> = faces.iter().map(|k| format!("#{k}")).collect();
        let shell = w.emit(format!("CLOSED_SHELL('', ({}));", fl.join(", ")));
        w.emit(format!("MANIFOLD_SOLID_BREP('dip', #{shell});"))
    }

    fn step(&self, eps: f64) -> String {
        file(&[self], eps)
    }
}

/// The file of one part of `solids`.
fn file(solids: &[&Solid<'_>], eps: f64) -> String {
    let mut w = W(Vec::new());
    let breps: Vec<String> = solids
        .iter()
        .map(|s| format!("#{}", s.brep(&mut w)))
        .collect();
    let ax = w.placement((0.0, 0.0, 0.0), (0.0, 0.0, 1.0), (1.0, 0.0, 0.0));
    let lu = w.emit("( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT($, .METRE.) );".into());
    let au = w.emit("( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($, .RADIAN.) );".into());
    let su = w.emit("( NAMED_UNIT(*) SI_UNIT($, .STERADIAN.) SOLID_ANGLE_UNIT() );".into());
    let um = w.emit(format!("UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE({eps:e}), #{lu}, 'distance_accuracy_value', '');"));
    let ctx = w.emit(format!("( GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#{um})) GLOBAL_UNIT_ASSIGNED_CONTEXT((#{lu}, #{au}, #{su})) REPRESENTATION_CONTEXT('Context #1', '3D') );"));
    let rep = w.emit(format!(
        "ADVANCED_BREP_SHAPE_REPRESENTATION('', (#{ax}, {}), #{ctx});",
        breps.join(", ")
    ));
    let app = w.emit(
        "APPLICATION_CONTEXT('core data for automotive mechanical design processes');".into(),
    );
    w.emit(format!("APPLICATION_PROTOCOL_DEFINITION('international standard', 'automotive_design', 2000, #{app});"));
    let pc = w.emit(format!("PRODUCT_CONTEXT('', #{app}, 'mechanical');"));
    let prod = w.emit(format!("PRODUCT('dip', 'dip', '', (#{pc}));"));
    let pdf = w.emit(format!("PRODUCT_DEFINITION_FORMATION('', '', #{prod});"));
    let pdc = w.emit(format!(
        "PRODUCT_DEFINITION_CONTEXT('part definition', #{app}, 'design');"
    ));
    let pd = w.emit(format!("PRODUCT_DEFINITION('design', '', #{pdf}, #{pdc});"));
    let pds = w.emit(format!("PRODUCT_DEFINITION_SHAPE('', '', #{pd});"));
    w.emit(format!("SHAPE_DEFINITION_REPRESENTATION(#{pds}, #{rep});"));
    format!(
        "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''), '2;1');\nFILE_NAME('dip.step', '1970-01-01T00:00:00', (''), (''), 'probe', '', '');\nFILE_SCHEMA(('AUTOMOTIVE_DESIGN {{ 1 0 10303 214 1 1 1 1 }}'));\nENDSEC;\nDATA;\n{}\nENDSEC;\nEND-ISO-10303-21;\n",
        w.0.join("\n")
    )
}

/// Between two loops of one face in a [`Solid`]'s plane.
const RING: &str = "ring";

const X: P = (1.0, 0.0, 0.0);
const Y: P = (0.0, 1.0, 0.0);
const Z: P = (0.0, 0.0, 1.0);

fn minus(p: P) -> P {
    (-p.0, -p.1, -p.2)
}

/// **A blade over a floor, one block with a slot between them.** The
/// blade's edge is the quartic, over the middle of the floor, and the slot
/// closes on it at the origin. No edge of the floor leaves the origin along
/// it, so nothing is tied there.
fn blade(edge: Edge) -> Solid<'static> {
    let (low, mid, high) = (edge.ends(-2.0), edge.ends(0.0), edge.ends(2.0));
    Solid {
        points: vec![
            ("a0", (-1.0, -2.0, -1.0)),
            ("a1", (-1.0, 2.0, -1.0)),
            ("a2", (-1.0, 2.0, 4.0)),
            ("a3", (-1.0, -2.0, 4.0)),
            ("b0", (4.0, -2.0, -1.0)),
            ("b1", (4.0, 2.0, -1.0)),
            ("b2", (4.0, 2.0, 4.0)),
            ("b3", (4.0, -2.0, 4.0)),
            ("c0", (4.0, -2.0, 0.0)),
            ("c1", (4.0, 2.0, 0.0)),
            ("d0", low[1]),
            ("dm", mid[1]),
            ("d1", high[1]),
            ("e0", (0.0, -2.0, 0.0)),
            ("e1", (0.0, 2.0, 0.0)),
            ("g0", low[0]),
            ("g1", high[0]),
            ("o", mid[0]),
        ],
        edge,
        splines: vec![("g0", "d0", -2.0), ("o", "dm", 0.0), ("g1", "d1", 2.0)],
        planes: vec![
            (vec!["a0", "a3", "a2", "a1"], minus(X)),
            (vec!["a0", "a1", "b1", "b0"], minus(Z)),
            (vec!["a3", "b3", "b2", "a2"], Z),
            (
                vec!["a0", "b0", "c0", "e0", "g0", "d0", "b3", "a3"],
                minus(Y),
            ),
            (vec!["a1", "a2", "b2", "d1", "g1", "e1", "c1", "b1"], Y),
            (vec!["b0", "b1", "c1", "c0"], X),
            (vec!["d0", "dm", "d1", "b2", "b3"], X),
            (vec!["e0", "o", "g0"], X),
            (vec!["o", "e1", "g1"], X),
            (vec!["o", "e0", "c0", "c1", "e1"], Z),
        ],
        ruled: vec![
            (vec!["g0", "o", "dm", "d0"], [0, 1], false),
            (vec!["o", "g1", "d1", "dm"], [1, 2], false),
        ],
    }
}

/// **[`blade`] with its slot closed at both ends of the edge**: a hole
/// through the block, walled at `x = 4` as at the origin, where the edge
/// ends at a vertex of the floor.
fn closed(edge: Edge) -> Solid<'static> {
    let mut solid = blade(edge);
    for (name, at) in &mut solid.points {
        if name.starts_with('b') {
            at.0 = 5.0;
        }
        if *name == "dm" {
            *name = "cm";
        }
    }
    solid.splines[1].1 = "cm";
    solid.planes = vec![
        (vec!["a0", "a3", "a2", "a1"], minus(X)),
        (vec!["a0", "a1", "b1", "b0"], minus(Z)),
        (vec!["a3", "b3", "b2", "a2"], Z),
        (
            vec!["a0", "b0", "b3", "a3", RING, "c0", "e0", "g0", "d0"],
            minus(Y),
        ),
        (
            vec!["a1", "a2", "b2", "b1", RING, "d1", "g1", "e1", "c1"],
            Y,
        ),
        (vec!["b0", "b1", "b2", "b3"], X),
        (vec!["e0", "o", "g0"], X),
        (vec!["o", "e1", "g1"], X),
        (vec!["c0", "d0", "cm"], minus(X)),
        (vec!["cm", "d1", "c1"], minus(X)),
        (vec!["o", "e0", "c0", "cm", "c1", "e1"], Z),
    ];
    solid.ruled = vec![
        (vec!["g0", "o", "cm", "d0"], [0, 1], false),
        (vec!["o", "g1", "d1", "cm"], [1, 2], false),
    ];
    solid
}

/// A unit cube at `x = 20`, clear of every blade.
fn apart() -> Solid<'static> {
    let corner = |x: f64, y: f64, z: f64| (20.0 + x, y, z);
    Solid {
        points: vec![
            ("p0", corner(0.0, 0.0, 0.0)),
            ("p1", corner(1.0, 0.0, 0.0)),
            ("p2", corner(1.0, 1.0, 0.0)),
            ("p3", corner(0.0, 1.0, 0.0)),
            ("q0", corner(0.0, 0.0, 1.0)),
            ("q1", corner(1.0, 0.0, 1.0)),
            ("q2", corner(1.0, 1.0, 1.0)),
            ("q3", corner(0.0, 1.0, 1.0)),
        ],
        edge: flat_at_the_vertex(),
        splines: Vec::new(),
        planes: vec![
            (vec!["p0", "p3", "p2", "p1"], minus(Z)),
            (vec!["q0", "q1", "q2", "q3"], Z),
            (vec!["p0", "p1", "q1", "q0"], minus(Y)),
            (vec!["p2", "p3", "q3", "q2"], Y),
            (vec!["p1", "p2", "q2", "q1"], X),
            (vec!["p3", "p0", "q0", "q3"], minus(X)),
        ],
        ruled: Vec::new(),
    }
}

/// What the import of `solid` refuses at rest.
fn findings(solid: &Solid<'_>) -> Vec<topo::ValidationError> {
    let tol = Tol::witness();
    match import_step(&solid.step(tol.eps()), &ImportOptions::default(), tol) {
        Err(StepImportError::TierInvalid { errors, .. }) => errors,
        other => panic!("refuses at rest: {other:?}"),
    }
}

/// What the import of `edge`'s blade refuses at rest.
fn refused(edge: Edge) -> Vec<topo::ValidationError> {
    findings(&blade(edge))
}

/// Whether `errors` is the question's one refusal of an edge that leaves a
/// vertex along a face with nothing it can read of how the two part.
fn unread_tangency(errors: &[topo::ValidationError]) -> bool {
    matches!(
        errors,
        [topo::ValidationError::EmbeddingUncertified {
            refusal: topo::clearance::EngineRefusal::TangencyUnread { .. },
            ..
        }]
    )
}

/// Whether `e` refuses the blade's edge along the floor at the origin, by
/// the keys the import gives the three, for a cause `is` takes.
fn at_the_origin(e: &topo::ValidationError, is: impl Fn(topo::AlongRefused) -> bool) -> bool {
    let topo::ValidationError::EdgeAlongFaceUnread {
        vertex,
        edge,
        face,
        cause,
    } = e
    else {
        return false;
    };
    let keys = [
        format!("{vertex:?}"),
        format!("{edge:?}"),
        format!("{face:?}"),
    ];
    keys == ["VertexKey(15v1)", "EdgeKey(17v1)", "FaceKey(8v1)"] && is(*cause)
}

/// **A blade whose edge hugs the floor is refused by tier 3, naming the
/// vertex, the edge and the floor.** The edge bends one way throughout and
/// stands at most `1e-4` ε, and at most 0.3 ε, off the floor for 3 m, so its
/// bend off it makes a sagitta within the band over its whole reach. Red if
/// tier 3 keeps the bend on its sign, or does not read an edge against a
/// face.
#[test]
fn a_blade_whose_edge_hugs_the_floor_is_refused_by_tier_3() {
    for bands in [1e-4, 0.3] {
        let errors = refused(hugging(3.0, bands * Tol::witness().eps()));
        assert!(
            matches!(&errors[..], [e] if at_the_origin(e, |c| c == topo::AlongRefused::Flat)),
            "{bands} ε: {errors:?}"
        );
    }
}

/// **A blade whose edge bends clear of the floor at the vertex is a finished
/// body**: the quartic, of curvature 1.8 there and more with its dip, 0.2 over
/// the floor 3 m on. Tier 3 keeps the side it goes to, and the question reads
/// it. Red if tier 3 refuses a decided bend, or the question does not read
/// the side.
#[test]
fn a_blade_whose_edge_bends_clear_of_the_floor_builds() {
    let tol = Tol::witness();
    let read = import_step(
        &blade(quartic(0.2)).step(tol.eps()),
        &ImportOptions::default(),
        tol,
    );
    assert!(read.is_ok(), "{:?}", read.err());
}

/// **A blade whose edge parts from the floor only past second order is
/// refused by tier 3**: `z = x⁴/100`, whose bend at the vertex is zero and
/// which stands 2.56 m clear at its end. The proof reads orders one and two
/// (`docs/DESIGN.md` `[topology.tiers]`), so the side is not decided there.
/// Red if tier 3 passes an edge along a face with no fact of it.
#[test]
fn a_blade_that_parts_past_second_order_is_refused_by_tier_3() {
    let errors = refused(flat_at_the_vertex());
    assert!(
        matches!(&errors[..], [e] if at_the_origin(e, |c| c == topo::AlongRefused::Flat)),
        "{errors:?}"
    );
}

/// **A bend at the vertex is no side where the edge never clears the floor
/// there.** Each edge's curvature at the origin makes a sagitta past the
/// band over the floor's 2 m, and none has a point past the band on the side
/// it bends to: a bump 0.7 ε high that lands at 2 m, one 0.7 ε deep that
/// comes up through the floor and clears it above, and a quartic at most
/// 2 ε off the floor for its whole 4 m. Red if the side is kept on the
/// vertex's curvature alone.
#[test]
fn a_blade_that_bends_off_the_floor_and_never_clears_it_is_refused_by_tier_3() {
    let eps = Tol::witness().eps();
    for (what, edge) in [
        ("a bump of 2 m", bump(2.0, 0.7 * eps)),
        ("a bump below", bump(1.0, -0.7 * eps)),
        ("a quartic within 2 ε", never_clear(eps)),
    ] {
        let errors = refused(edge);
        assert!(
            matches!(&errors[..], [e] if at_the_origin(e, |c| c == topo::AlongRefused::NeverClear)),
            "{what}: {errors:?}"
        );
    }
}

/// **A bump that clears the floor further on keeps its side, and the
/// question refuses it**: 0.7 ε, and 0.3 ε, high for a metre, then up. A
/// point of the edge within the floor's 2 m is clear above it, so tier 3
/// says which side it goes to, and that says nothing of the metre it hugs.
/// The question is given the side, and refuses the metre by its own reading
/// of it: not for want of a fact at the vertex. Red when nothing refuses the
/// bump, or the side is not read.
#[test]
fn a_blade_that_hugs_the_floor_and_then_clears_it_is_the_questions_to_refuse() {
    let eps = Tol::witness().eps();
    for bands in [0.7, 0.3] {
        let errors = refused(bump(1.0, bands * eps));
        assert!(
            matches!(
                errors.as_slice(),
                [topo::ValidationError::EmbeddingUncertified { .. }]
            ) && !unread_tangency(&errors),
            "{bands} ε: {errors:?}"
        );
    }
}

/// **A lune between the edge and the floor narrower than the band is refused
/// at both its ends.** The edge runs from the origin to a vertex of the
/// floor's far side in two arches 8 ε high, and leaves each end at an angle
/// decided over its 4 m, so it is along the floor at neither. Red if an edge off the
/// face at its vertex is read no further.
#[test]
fn a_lune_between_an_edge_and_a_face_within_the_band_is_refused_by_tier_3() {
    let errors = findings(&closed(two_arches(8.0 * Tol::witness().eps())));
    let lunes = errors.iter().filter(|e| {
        matches!(
            e,
            topo::ValidationError::EdgeAlongFaceUnread {
                cause: topo::AlongRefused::NeverClear,
                ..
            }
        )
    });
    assert_eq!((lunes.count(), errors.len()), (2, 2), "{errors:?}");
}

/// **An edge whose only clear stretch is short is no lune.** It runs 4 ε
/// over the floor between two vertices of it but for a rise 6 cm wide,
/// which no sixteenth of its 4 m falls in. The rise parts it from the floor,
/// so tier 3 passes it, and what it does within the band is the question's.
/// Red if the edge is read at a few fixed points.
#[test]
fn an_edge_that_clears_the_floor_over_a_short_stretch_is_no_lune() {
    let errors = findings(&closed(one_narrow_rise(4.0 * Tol::witness().eps(), 0.015)));
    assert!(
        !errors.is_empty()
            && !errors
                .iter()
                .any(|e| matches!(e, topo::ValidationError::EdgeAlongFaceUnread { .. })),
        "{errors:?}"
    );
}

/// **A clear stretch narrower than the steps the edge is read in is not
/// found, and the edge refuses by name at both ends**: the same rise 1.2 mm
/// wide, under a thousandth of the 4 m, between two of the 1024 points. Its
/// words ask for the edge or the face to be moved. A valid lune that thin is
/// refused with it; red if it is passed unread.
#[test]
fn a_clear_stretch_past_the_finest_step_is_refused_by_name() {
    let errors = findings(&closed(one_narrow_rise(4.0 * Tol::witness().eps(), 3e-4)));
    let never = errors.iter().filter(|e| {
        matches!(
            e,
            topo::ValidationError::EdgeAlongFaceUnread {
                cause: topo::AlongRefused::NeverClear,
                ..
            }
        ) && e.to_string().contains("clearly curves away")
    });
    assert_eq!((never.count(), errors.len()), (2, 2), "{errors:?}");
}

/// **An edge lying on the floor is refused by name where no record states
/// it.** The edge runs from the origin to a vertex of the floor's far side,
/// on the floor and at most 0.3 ε over it: a coincidence, which tier 3 hands
/// on and the solid's own finish refuses as an unrecorded overlap of that
/// edge and that face. The file holds a second solid, so each is finished
/// alone. Red if the edge is dropped without a trace.
///
/// A file of the one solid is finished as a `⊔` alone, which drops what
/// tier 3 found, and there the question refuses the body at the vertex, for
/// a tangency it has not read and not for the overlap
/// (`work/embedgate/a-joins-finish-drops-an-edge-tier-3-found-lying-on-a-face.md`).
#[test]
fn a_blade_whose_edge_lies_on_the_floor_is_refused_as_an_unrecorded_overlap() {
    let tol = Tol::witness();
    for bands in [0.0, 0.3] {
        let solid = closed(arch(bands * tol.eps()));
        let two = file(&[&solid, &apart()], tol.eps());
        let errors = match import_step(&two, &ImportOptions::default(), tol) {
            Err(StepImportError::TierInvalid {
                solid: Some(_),
                errors,
                ..
            }) => errors,
            other => panic!("{bands} ε: the blade refuses alone: {other:?}"),
        };
        assert!(
            matches!(
                errors.as_slice(),
                [topo::ValidationError::UnrecordedContact {
                    contact: topo::CensusContact::EdgeFaceOverlap { .. },
                    ..
                }]
            ),
            "{bands} ε: {errors:?}"
        );
        let errors = findings(&solid);
        assert!(
            unread_tangency(&errors),
            "{bands} ε, alone in its file: {errors:?}"
        );
    }
}

/// **A blade whose edge bends down through the floor is not a finding of
/// tier 3**: the bend is decided, so tier 3 keeps its side, and does not
/// read that the blade's material faces the floor's. The embedding question
/// refuses the body. Red if nothing does, or if tier 3 comes to report the
/// wrong-way bend itself, when this row takes that finding.
#[test]
fn a_blade_that_bends_through_the_floor_is_refused_by_the_question() {
    let errors = refused(falling());
    assert!(
        matches!(
            errors.as_slice(),
            [topo::ValidationError::BoundaryMeetsItself { .. }]
        ),
        "{errors:?}"
    );
}
