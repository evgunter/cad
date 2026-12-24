//! **A solid written as a STEP file by hand**, for the bodies no sketch
//! gives: named points, the curves between them that are not lines, and
//! faces, each a loop of names.
#![allow(clippy::panic)]

use std::collections::BTreeMap;

use step_import::{ImportOptions, StepImportError, import_step};

use geom_core::Tol;

pub(crate) type P = (f64, f64, f64);

pub(crate) const X: P = (1.0, 0.0, 0.0);
pub(crate) const Y: P = (0.0, 1.0, 0.0);
pub(crate) const Z: P = (0.0, 0.0, 1.0);

pub(crate) fn minus(p: P) -> P {
    (-p.0, -p.1, -p.2)
}

/// A clamped spline's knots: its degree, and each interior value with its
/// multiplicity, over `[0, 1]`.
#[derive(Clone)]
pub(crate) struct Knots {
    pub(crate) degree: usize,
    pub(crate) interior: Vec<(f64, usize)>,
}

impl Knots {
    fn mults(&self) -> String {
        let end = self.degree + 1;
        let inner: String = self.interior.iter().map(|k| format!("{}, ", k.1)).collect();
        format!("({end}, {inner}{end})")
    }
    fn breaks(&self) -> String {
        let inner: String = self
            .interior
            .iter()
            .map(|k| format!("{}, ", f(k.0)))
            .collect();
        format!("(0.0, {inner}1.0)")
    }
}

/// A curve between two named points that is not a line. An ellipse runs
/// counterclockwise about `axis` from its first point to its second, its
/// first semi-axis along `major`; a circle is one with equal radii.
pub(crate) enum Curve {
    Ellipse {
        centre: P,
        axis: P,
        major: P,
        radii: (f64, f64),
    },
    Spline(Knots, Vec<P>),
}

/// What a face lies on. A plane is given by its outward normal; the others
/// with whether their own normal is outward. A ruled face runs between two
/// rows of control points, the second axis linear between them.
pub(crate) enum Carrier {
    Plane(P),
    Cylinder {
        at: P,
        axis: P,
        zero: P,
        radius: f64,
        outward: bool,
    },
    Sphere {
        centre: P,
        axis: P,
        zero: P,
        radius: f64,
        outward: bool,
    },
    /// A ring torus: the radius of its spine about the centre, then of its
    /// tube.
    Torus {
        centre: P,
        axis: P,
        zero: P,
        radii: (f64, f64),
        outward: bool,
    },
    /// The nappe that opens from `apex` along `axis` at `half_angle` to it.
    Cone {
        apex: P,
        axis: P,
        zero: P,
        half_angle: f64,
        outward: bool,
    },
    Ruled {
        knots: Knots,
        rows: [Vec<P>; 2],
        outward: bool,
    },
}

/// A solid's points, its curves that are not lines, and its faces, each a
/// loop of named points run counterclockwise from outside.
pub(crate) struct Solid<'a> {
    pub(crate) points: Vec<(&'a str, P)>,
    pub(crate) curves: Vec<(&'a str, &'a str, Curve)>,
    pub(crate) faces: Vec<(Vec<&'a str>, Carrier)>,
}

struct W(Vec<String>);

impl W {
    fn emit(&mut self, body: String) -> u64 {
        let id = self.0.len() as u64 + 1;
        self.0.push(format!("#{id} = {body}"));
        id
    }
    fn triple(&mut self, kind: &str, p: P) -> u64 {
        self.emit(format!("{kind}('', ({}, {}, {}));", f(p.0), f(p.1), f(p.2)))
    }
    fn pt(&mut self, p: P) -> u64 {
        self.triple("CARTESIAN_POINT", p)
    }
    fn dir(&mut self, d: P) -> u64 {
        self.triple("DIRECTION", d)
    }
    fn vert(&mut self, p: P) -> u64 {
        let c = self.pt(p);
        self.emit(format!("VERTEX_POINT('', #{c});"))
    }
    fn placement(&mut self, at: P, n: P, r: P) -> u64 {
        let c = self.pt(at);
        let z = self.dir(n);
        let xr = self.dir(r);
        self.emit(format!("AXIS2_PLACEMENT_3D('', #{c}, #{z}, #{xr});"))
    }
    fn line(&mut self, p1: P, p2: P) -> u64 {
        let d = (p2.0 - p1.0, p2.1 - p1.1, p2.2 - p1.2);
        let n = (d.0 * d.0 + d.1 * d.1 + d.2 * d.2).sqrt();
        let c = self.pt(p1);
        let dir = self.dir((d.0 / n, d.1 / n, d.2 / n));
        let vec = self.emit(format!("VECTOR('', #{dir}, 1.0);"));
        self.emit(format!("LINE('', #{c}, #{vec});"))
    }
    fn curve(&mut self, c: &Curve) -> u64 {
        match c {
            Curve::Ellipse {
                centre,
                axis,
                major,
                radii: (a, b),
            } => {
                let ax = self.placement(*centre, *axis, *major);
                if (a - b).abs() == 0.0 {
                    self.emit(format!("CIRCLE('', #{ax}, {});", f(*a)))
                } else {
                    self.emit(format!("ELLIPSE('', #{ax}, {}, {});", f(*a), f(*b)))
                }
            }
            Curve::Spline(knots, points) => {
                let ids: Vec<String> = points.iter().map(|&c| format!("#{}", self.pt(c))).collect();
                self.emit(format!(
                    "B_SPLINE_CURVE_WITH_KNOTS('', {}, ({}), .UNSPECIFIED., .F., .F., {}, {}, .UNSPECIFIED.);",
                    knots.degree,
                    ids.join(", "),
                    knots.mults(),
                    knots.breaks()
                ))
            }
        }
    }
    /// The surface, and whether its own normal is outward.
    fn surface(&mut self, c: &Carrier, on: P) -> (u64, bool) {
        match c {
            Carrier::Plane(n) => {
                let r = if n.2.abs() > 0.5 { X } else { Z };
                let ax = self.placement(on, *n, r);
                (self.emit(format!("PLANE('', #{ax});")), true)
            }
            Carrier::Cylinder {
                at,
                axis,
                zero,
                radius,
                outward,
            } => {
                let ax = self.placement(*at, *axis, *zero);
                let s = self.emit(format!("CYLINDRICAL_SURFACE('', #{ax}, {});", f(*radius)));
                (s, *outward)
            }
            Carrier::Sphere {
                centre,
                axis,
                zero,
                radius,
                outward,
            } => {
                let ax = self.placement(*centre, *axis, *zero);
                let s = self.emit(format!("SPHERICAL_SURFACE('', #{ax}, {});", f(*radius)));
                (s, *outward)
            }
            Carrier::Torus {
                centre,
                axis,
                zero,
                radii: (spine, tube),
                outward,
            } => {
                let ax = self.placement(*centre, *axis, *zero);
                let s = self.emit(format!(
                    "TOROIDAL_SURFACE('', #{ax}, {}, {});",
                    f(*spine),
                    f(*tube)
                ));
                (s, *outward)
            }
            Carrier::Cone {
                apex,
                axis,
                zero,
                half_angle,
                outward,
            } => {
                // Placed a metre along its axis, where it has a radius.
                let at = (apex.0 + axis.0, apex.1 + axis.1, apex.2 + axis.2);
                let ax = self.placement(at, *axis, *zero);
                let s = self.emit(format!(
                    "CONICAL_SURFACE('', #{ax}, {}, {});",
                    f(half_angle.tan()),
                    f(*half_angle)
                ));
                (s, *outward)
            }
            Carrier::Ruled {
                knots,
                rows: [first, second],
                outward,
            } => {
                let rows: Vec<String> = first
                    .iter()
                    .zip(second)
                    .map(|(&p, &q)| format!("(#{}, #{})", self.pt(p), self.pt(q)))
                    .collect();
                let s = self.emit(format!(
                    "B_SPLINE_SURFACE_WITH_KNOTS('', {}, 1, ({}), .UNSPECIFIED., .F., .F., .F., {}, (2, 2), {}, (0.0, 1.0), .UNSPECIFIED.);",
                    knots.degree,
                    rows.join(", "),
                    knots.mults(),
                    knots.breaks()
                ));
                (s, *outward)
            }
        }
    }
    fn face(&mut self, surf: u64, outward: bool, uses: &[(u64, bool)]) -> u64 {
        let flag = |b: bool| if b { ".T." } else { ".F." };
        let oes: Vec<String> = uses
            .iter()
            .map(|&(ec, fwd)| {
                let id = self.emit(format!("ORIENTED_EDGE('', *, *, #{ec}, {});", flag(fwd)));
                format!("#{id}")
            })
            .collect();
        let lp = self.emit(format!("EDGE_LOOP('', ({}));", oes.join(", ")));
        let b = self.emit(format!("FACE_OUTER_BOUND('', #{lp}, .T.);"));
        self.emit(format!(
            "ADVANCED_FACE('', (#{b}), #{surf}, {});",
            flag(outward)
        ))
    }
}

fn f(x: f64) -> String {
    format!("{x:.17e}")
}

impl Solid<'_> {
    pub(crate) fn step(&self, eps: f64) -> String {
        let mut w = W(Vec::new());
        let at: BTreeMap<&str, P> = self.points.iter().copied().collect();
        let vert: BTreeMap<&str, u64> = self.points.iter().map(|&(n, p)| (n, w.vert(p))).collect();
        let mut edges: BTreeMap<(&str, &str), u64> = BTreeMap::new();
        for (a, b, c) in &self.curves {
            let c = w.curve(c);
            let e = w.emit(format!(
                "EDGE_CURVE('', #{}, #{}, #{c}, .T.);",
                vert[a], vert[b]
            ));
            edges.insert((*a, *b), e);
        }
        let mut faces = Vec::new();
        for (lp, carrier) in &self.faces {
            let mut uses = Vec::new();
            for (i, &a) in lp.iter().enumerate() {
                let b = lp[(i + 1) % lp.len()];
                if let Some(&e) = edges.get(&(b, a)) {
                    uses.push((e, false));
                } else {
                    let e = *edges.entry((a, b)).or_insert_with(|| {
                        let c = w.line(at[a], at[b]);
                        w.emit(format!(
                            "EDGE_CURVE('', #{}, #{}, #{c}, .T.);",
                            vert[a], vert[b]
                        ))
                    });
                    uses.push((e, true));
                }
            }
            let (surface, outward) = w.surface(carrier, at[lp[0]]);
            faces.push(w.face(surface, outward, &uses));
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

/// What the import of `solid` refuses at rest; empty where it certifies.
pub(crate) fn at_rest(solid: &Solid<'_>, tol: Tol) -> Vec<topo::ValidationError> {
    match import_step(&solid.step(tol.eps()), &ImportOptions::default(), tol) {
        Ok(_) => Vec::new(),
        Err(StepImportError::TierInvalid { errors, .. }) => errors,
        Err(other) => panic!("a body, or refused at rest: {other:?}"),
    }
}

/// Whether `errors` is the embedding question's one refusal of a pair at the
/// vertex it shares, the walk of its cells run out: at the depth floor, where
/// no separator parts it, or at the pair budget. Not a refusal at once, for a
/// tangency with no fact.
pub(crate) fn walked_out(errors: &[topo::ValidationError]) -> bool {
    use topo::clearance::{CellBudget, CertificateArm, EngineRefusal, SharedCell};
    matches!(
        errors,
        [topo::ValidationError::EmbeddingUncertified {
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
    )
}
