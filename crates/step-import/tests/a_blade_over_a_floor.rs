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
    fn face(&mut self, surf: u64, sense: &str, uses: &[(u64, bool)]) -> u64 {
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
        let b = self.emit(format!("FACE_OUTER_BOUND('', #{lp}, .T.);"));
        self.emit(format!("ADVANCED_FACE('', (#{b}), #{surf}, {sense});"))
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
/// over `[0, 1]`, its interior knots one value repeated and `x` linear in the
/// parameter: the heights of its control points.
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
    fn mults(&self) -> String {
        let end = self.degree + 1;
        let inner = match self.interior.len() {
            0 => String::new(),
            n => format!(", {n}"),
        };
        format!("({end}{inner}, {end})")
    }
    fn breaks(&self) -> String {
        let inner = self.interior.first().map(|k| format!(", {}", f(*k)));
        format!("(0.0{}, 1.0)", inner.unwrap_or_default())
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

/// A file's faces, each a loop of named points run counterclockwise from
/// outside the solid.
struct Solid<'a> {
    points: Vec<(&'a str, P)>,
    edge: Edge,
    /// The places of the spline edge, each from its end at `x = 0`, by `y`.
    splines: Vec<(&'a str, &'a str, f64)>,
    /// The plane faces: a loop and the outward normal.
    planes: Vec<(Vec<&'a str>, P)>,
    /// The ruled faces: a loop, the two edges by index, and whether
    /// the chart's normal is outward.
    ruled: Vec<(Vec<&'a str>, [usize; 2], bool)>,
}

impl Solid<'_> {
    fn step(&self, eps: f64) -> String {
        let mut w = W(Vec::new());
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
            let mut uses = Vec::new();
            for (i, &a) in lp.iter().enumerate() {
                let b = lp[(i + 1) % lp.len()];
                if let Some(&e) = edges.get(&(b, a)) {
                    uses.push((e, false));
                } else {
                    let e = *edges
                        .entry((a, b))
                        .or_insert_with(|| w.edge(vert[a], at[a], vert[b], at[b]));
                    uses.push((e, true));
                }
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
            faces.push(w.face(surface, sense, &uses));
        }
        let fl: Vec<String> = faces.iter().map(|k| format!("#{k}")).collect();
        let shell = w.emit(format!("CLOSED_SHELL('', ({}));", fl.join(", ")));
        let brep = w.emit(format!("MANIFOLD_SOLID_BREP('dip', #{shell});"));
        let ax = w.placement((0.0, 0.0, 0.0), (0.0, 0.0, 1.0), (1.0, 0.0, 0.0));
        let lu = w.emit("( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT($, .METRE.) );".into());
        let au = w.emit("( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($, .RADIAN.) );".into());
        let su = w.emit("( NAMED_UNIT(*) SI_UNIT($, .STERADIAN.) SOLID_ANGLE_UNIT() );".into());
        let um = w.emit(format!("UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE({eps:e}), #{lu}, 'distance_accuracy_value', '');"));
        let ctx = w.emit(format!("( GEOMETRIC_REPRESENTATION_CONTEXT(3) GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#{um})) GLOBAL_UNIT_ASSIGNED_CONTEXT((#{lu}, #{au}, #{su})) REPRESENTATION_CONTEXT('Context #1', '3D') );"));
        let rep = w.emit(format!(
            "ADVANCED_BREP_SHAPE_REPRESENTATION('', (#{ax}, #{brep}), #{ctx});"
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
}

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

/// What the import of `edge`'s blade refuses at rest.
fn refused(edge: Edge) -> Vec<topo::ValidationError> {
    let tol = Tol::witness();
    match import_step(&blade(edge).step(tol.eps()), &ImportOptions::default(), tol) {
        Err(StepImportError::TierInvalid { errors, .. }) => errors,
        other => panic!("refuses at rest: {other:?}"),
    }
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
            !errors.is_empty()
                && errors.iter().all(|e| matches!(
                    e,
                    topo::ValidationError::EdgeAlongFaceUnread {
                        cause: topo::TieRefused::Narrow(topo::TieGap::Zero)
                            | topo::TieRefused::InBand(_),
                        ..
                    }
                )),
            "{bands} ε: {errors:?}"
        );
    }
}

/// **A blade whose edge bends clear of the floor at the vertex passes
/// tier 3**: the quartic, of curvature 1.8 there and more with its dip. What
/// its dip does 3 m on is the embedding question's, which refuses it today
/// for want of a reading at the vertex. Red if tier 3 refuses a decided
/// bend.
#[test]
fn a_blade_whose_edge_bends_clear_of_the_floor_passes_tier_3() {
    let errors = refused(quartic(0.2));
    assert!(
        matches!(
            errors.as_slice(),
            [topo::ValidationError::EmbeddingUncertified { .. }]
        ),
        "{errors:?}"
    );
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
        matches!(
            errors.as_slice(),
            [topo::ValidationError::EdgeAlongFaceUnread {
                cause: topo::TieRefused::Narrow(topo::TieGap::Zero),
                ..
            }]
        ),
        "{errors:?}"
    );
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
