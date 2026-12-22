//! **An edge that leaves a vertex along a face and comes back within the
//! band of that face, far from the vertex.** The edge is the quartic
//! `z = x²(x − 3)²/10 + dip·x²/9` in the plane `y = 0`, tangent at the
//! origin to a face in `z = 0` and `dip` over it at `x = 3`. The face on it
//! rises from it along `y`, so it shares the origin alone with the face in
//! `z = 0`. No distance between faces that meet asks about the rest of an
//! edge that meets what they share, so what answers here is the walk.
//! A second edge never comes back: it hugs the floor for 3 m and lifts off.
//! Two bodies hold each edge, each a hand-emitted file: a loft's segments
//! are lines and arcs, and no arc tangent to a line comes back to it.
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

/// **A slab under a roof whose near edge is the quartic.** The slab's side
/// in `y = 0` closes to a horn at the origin, between the quartic and the
/// floor's edge along `x`: the two edges are tied there.
fn horn(edge: Edge) -> Solid<'static> {
    let (near, far) = (edge.ends(0.0), edge.ends(2.0));
    Solid {
        points: vec![
            ("o", near[0]),
            ("a", (4.0, 0.0, 0.0)),
            ("b", (4.0, 2.0, 0.0)),
            ("c", (0.0, 2.0, 0.0)),
            ("ra", near[1]),
            ("rb", far[1]),
            ("rc", far[0]),
        ],
        edge,
        splines: vec![("o", "ra", 0.0), ("rc", "rb", 2.0)],
        planes: vec![
            (vec!["o", "c", "b", "a"], minus(Z)),
            (vec!["o", "a", "ra"], minus(Y)),
            (vec!["a", "b", "rb", "ra"], X),
            (vec!["b", "c", "rc", "rb"], Y),
            (vec!["o", "rc", "c"], minus(X)),
        ],
        ruled: vec![(vec!["o", "ra", "rb", "rc"], [0, 1], true)],
    }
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

/// **An edge that comes back within the band of the face it left refuses,
/// tied at the vertex or not.** At 0.3 ε and at 3 ε each body refuses the
/// embedding question by exhausting the walk: at the depth floor, or at
/// the pair budget. Red if a body certifies: a reading that parts the two
/// faces beside the origin does not answer for the dip.
#[test]
#[ignore = "20 s, and 5 min at 1e-6: \
            cargo nextest run -p step-import --test all --run-ignored all --ignore-default-filter -E 'test(an_edge_back_within)'"]
fn an_edge_back_within_the_band_of_the_face_it_left_is_not_certified() {
    use topo::ValidationError::EmbeddingUncertified;
    use topo::clearance::{CellBudget, CertificateArm, EngineRefusal, SharedCell};
    let tol = Tol::witness();
    for (name, body) in [
        ("horn", horn as fn(Edge) -> Solid<'static>),
        ("blade", blade),
    ] {
        for bands in [0.3, 3.0] {
            let file = body(quartic(bands * tol.eps())).step(tol.eps());
            let out = import_step(&file, &ImportOptions::default(), tol);
            let Err(StepImportError::TierInvalid { errors, .. }) = &out else {
                panic!("{name}, {bands} ε: refuses at rest: {out:?}");
            };
            assert!(
                matches!(
                    errors.as_slice(),
                    [EmbeddingUncertified {
                        refusal: EngineRefusal::Uncertified {
                            shared: SharedCell::Vertex(_),
                            arm: CertificateArm::Departure,
                            ..
                        } | EngineRefusal::Budget {
                            stop: CellBudget::Pairs { .. },
                            ..
                        },
                        ..
                    }]
                ),
                "{name}, {bands} ε: the walk is exhausted: {errors:?}"
            );
        }
    }
}

/// **The blade with its dip clear of the band builds**, from 30 ε to 0.2 m:
/// what the row above refuses is the dip, not the slot closing at the
/// origin. Refused today at the origin, where no reading parts the blade's
/// faces from the floor
/// (`work/embedgate/the-pinned-joints-two-face-pair-at-its-moving-slab-spends-the-pair-budget.md`).
#[test]
#[ignore = "red until order two is read at a vertex two faces share alone: \
            cargo nextest run -p step-import --test all --run-ignored all --ignore-default-filter -E 'test(an_edge_back_within)'"]
fn a_blade_whose_dip_is_clear_of_the_band_builds() {
    let tol = Tol::witness();
    for dip in [30.0 * tol.eps(), 1e3 * tol.eps(), 0.2] {
        let out = import_step(
            &blade(quartic(dip)).step(tol.eps()),
            &ImportOptions::default(),
            tol,
        );
        assert!(out.is_ok(), "{dip:e}: {:?}", out.err());
    }
}

/// **An edge that hugs the face it left is not certified, tied at the vertex
/// or not.** The edge bends one way throughout and stands at most `1e-4` ε,
/// and at most 0.3 ε, off the floor for 3 m, so its contact at the origin is
/// of order two with nothing conceded, and one cell can hold all of the
/// hug. On the horn tier 3 refuses the tie's bend; on the blade no edge is
/// tied, and the embedding question refuses. Red if a sign of the bend
/// certifies whatever its size.
#[test]
#[ignore = "70 s, the walk run to its pair budget: \
            cargo nextest run -p step-import --test all --run-ignored all --ignore-default-filter -E 'test(an_edge_back_within)'"]
fn an_edge_that_hugs_the_face_it_left_is_not_certified() {
    use topo::ValidationError::{EmbeddingUncertified, TiedVertexUnread};
    let tol = Tol::witness();
    for bands in [1e-4, 0.3] {
        let refused = |solid: Solid<'_>| {
            let out = import_step(&solid.step(tol.eps()), &ImportOptions::default(), tol);
            match out {
                Err(StepImportError::TierInvalid { errors, .. }) => errors,
                other => panic!("{bands} ε: refuses at rest: {other:?}"),
            }
        };
        let tied = refused(horn(hugging(3.0, bands * tol.eps())));
        assert!(
            matches!(tied.as_slice(), [TiedVertexUnread { .. }]),
            "the horn, {bands} ε: {tied:?}"
        );
        let untied = refused(blade(hugging(3.0, bands * tol.eps())));
        assert!(
            matches!(untied.as_slice(), [EmbeddingUncertified { .. }]),
            "the blade, {bands} ε: {untied:?}"
        );
    }
}
