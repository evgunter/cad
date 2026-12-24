//! **An extruded conic imports as the cylinder it sweeps, and an elliptic
//! cylinder exports as one**: the wall of a `SURFACE_OF_LINEAR_EXTRUSION`
//! of an ellipse or a circle, square to its plane or leaned, wound either
//! way, on a solid whose volume and area are closed forms; and the
//! extrusions that are refused.
//!
//! The solid is a right cylinder over the ellipse of semi-axes `a` and `b`,
//! its foot square to its axis and its top cut by a leaned plane, its wall
//! in two halves, stated in a frame of thirds.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use core::fmt::Write as _;

use geom::Surface;
use geom_core::{Tol, Vec3};
use step_import::{ImportOptions, StepImport, StepImportError, import_step};
use topo::AtRestBody;

/// The solid's numbers: the section's semi-axes, the height of the top's
/// middle, and how far it rises at `u = 0`.
#[derive(Clone, Copy)]
struct Post {
    a: f64,
    b: f64,
    h: f64,
    rise: f64,
}

/// How the file states the wall's swept curve.
#[derive(Clone, Copy, Debug)]
enum Swept {
    /// The section square to the axis.
    Section,
    /// The same ellipse wound the other way, so the file's normal is the
    /// chart's reversed.
    Backward,
    /// The leaned top's own edge.
    Top,
    /// A segment across the section.
    Chord,
}

/// The rotation over thirds the file is stated in.
fn turned(v: [f64; 3]) -> Vec3<f64> {
    let third = |x: f64, y: f64, z: f64| Vec3::new(x / 3.0, y / 3.0, z / 3.0);
    third(1.0, -2.0, 2.0) * v[0] + third(2.0, 2.0, 1.0) * v[2] + third(-2.0, 1.0, 2.0) * -v[1]
}

struct File {
    records: String,
    next: u64,
}

impl File {
    fn emit(&mut self, record: &str) -> u64 {
        self.next += 1;
        writeln!(self.records, "#{} = {record};", self.next).unwrap();
        self.next
    }

    fn triple(v: Vec3<f64>) -> String {
        format!("({:?}, {:?}, {:?})", v.x, v.y, v.z)
    }

    fn point(&mut self, p: [f64; 3]) -> u64 {
        let at = Self::triple(turned(p) + Vec3::new(0.25, -1.5, 0.75));
        self.emit(&format!("CARTESIAN_POINT('', {at})"))
    }

    fn direction(&mut self, v: [f64; 3]) -> u64 {
        let v = Self::triple(turned(v));
        self.emit(&format!("DIRECTION('', {v})"))
    }

    fn placement(&mut self, at: [f64; 3], axis: [f64; 3], reference: [f64; 3]) -> u64 {
        let (p, z, x) = (
            self.point(at),
            self.direction(axis),
            self.direction(reference),
        );
        self.emit(&format!("AXIS2_PLACEMENT_3D('', #{p}, #{z}, #{x})"))
    }

    fn vector(&mut self, v: [f64; 3]) -> u64 {
        let d = self.direction(v);
        self.emit(&format!("VECTOR('', #{d}, 25.4)"))
    }

    fn edge(&mut self, from: u64, to: u64, curve: u64) -> u64 {
        self.emit(&format!("EDGE_CURVE('', #{from}, #{to}, #{curve}, .T.)"))
    }

    fn face(&mut self, uses: &[(u64, bool)], surface: u64, sense: bool) -> u64 {
        let flag = |b: bool| if b { ".T." } else { ".F." };
        let uses: Vec<String> = uses
            .iter()
            .map(|&(e, along)| {
                let id = self.emit(&format!("ORIENTED_EDGE('', *, *, #{e}, {})", flag(along)));
                format!("#{id}")
            })
            .collect();
        let ring = self.emit(&format!("EDGE_LOOP('', ({}))", uses.join(", ")));
        let bound = self.emit(&format!("FACE_OUTER_BOUND('', #{ring}, .T.)"));
        self.emit(&format!(
            "ADVANCED_FACE('', (#{bound}), #{surface}, {})",
            flag(sense)
        ))
    }
}

impl Post {
    fn step(self, swept: Swept) -> String {
        let Self { a, b, h, rise } = self;
        let mut f = File {
            records: String::new(),
            next: 0,
        };
        let vertex = |f: &mut File, p| {
            let p = f.point(p);
            f.emit(&format!("VERTEX_POINT('', #{p})"))
        };
        let [b0, b1, t0, t1] = [
            [a, 0.0, 0.0],
            [-a, 0.0, 0.0],
            [a, 0.0, h + rise],
            [-a, 0.0, h - rise],
        ]
        .map(|p| vertex(&mut f, p));
        // The top's normal, and the semi-axis up the lean.
        let (up, normal) = ([a, 0.0, rise], [-rise, 0.0, a]);
        let foot_at = f.placement([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
        let foot = f.emit(&format!("ELLIPSE('', #{foot_at}, {a:?}, {b:?})"));
        let top_at = f.placement([0.0, 0.0, h], normal, up);
        let long = a.hypot(rise);
        let top = if (long - b).abs() < 1e-14 {
            f.emit(&format!("CIRCLE('', #{top_at}, {b:?})"))
        } else {
            f.emit(&format!("ELLIPSE('', #{top_at}, {long:?}, {b:?})"))
        };
        let line = |f: &mut File, p| {
            let (p, v) = (f.point(p), f.vector([0.0, 0.0, 1.0]));
            f.emit(&format!("LINE('', #{p}, #{v})"))
        };
        let (l0, l1) = (line(&mut f, [a, 0.0, 0.0]), line(&mut f, [-a, 0.0, 0.0]));
        let (e0, e1) = (f.edge(b0, b1, foot), f.edge(b1, b0, foot));
        let (c0, c1) = (f.edge(t0, t1, top), f.edge(t1, t0, top));
        let (r0, r1) = (f.edge(b0, t0, l0), f.edge(b1, t1, l1));
        let (curve, sense) = match swept {
            Swept::Section => (foot, true),
            Swept::Top => (top, true),
            Swept::Backward => {
                let at = f.placement([0.0; 3], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]);
                (f.emit(&format!("ELLIPSE('', #{at}, {b:?}, {a:?})")), false)
            }
            Swept::Chord => {
                let (p, v) = (f.point([0.0; 3]), f.vector([1.0, 0.0, 0.0]));
                (f.emit(&format!("LINE('', #{p}, #{v})")), true)
            }
        };
        let along = f.vector([0.0, 0.0, 1.0]);
        let wall = f.emit(&format!(
            "SURFACE_OF_LINEAR_EXTRUSION('', #{curve}, #{along})"
        ));
        let floor_at = f.placement([0.0; 3], [0.0, 0.0, -1.0], [1.0, 0.0, 0.0]);
        let floor = f.emit(&format!("PLANE('', #{floor_at})"));
        let roof = f.emit(&format!("PLANE('', #{top_at})"));
        let faces = [
            f.face(
                &[(e0, true), (r1, true), (c0, false), (r0, false)],
                wall,
                sense,
            ),
            f.face(
                &[(e1, true), (r0, true), (c1, false), (r1, false)],
                wall,
                sense,
            ),
            f.face(&[(e1, false), (e0, false)], floor, true),
            f.face(&[(c0, true), (c1, true)], roof, true),
        ]
        .map(|id| format!("#{id}"));
        let shell = f.emit(&format!("CLOSED_SHELL('', ({}))", faces.join(", ")));
        let solid = f.emit(&format!("MANIFOLD_SOLID_BREP('', #{shell})"));
        let length = f.emit("( LENGTH_UNIT() NAMED_UNIT(*) SI_UNIT($, .METRE.) )");
        let angle = f.emit("( NAMED_UNIT(*) PLANE_ANGLE_UNIT() SI_UNIT($, .RADIAN.) )");
        let ball = f.emit("( NAMED_UNIT(*) SI_UNIT($, .STERADIAN.) SOLID_ANGLE_UNIT() )");
        let near = f.emit(&format!(
            "UNCERTAINTY_MEASURE_WITH_UNIT(LENGTH_MEASURE({:?}), #{length}, 'accuracy', '')",
            Tol::witness().eps()
        ));
        let context = f.emit(&format!(
            "( GEOMETRIC_REPRESENTATION_CONTEXT(3) \
             GLOBAL_UNCERTAINTY_ASSIGNED_CONTEXT((#{near})) \
             GLOBAL_UNIT_ASSIGNED_CONTEXT((#{length}, #{angle}, #{ball})) \
             REPRESENTATION_CONTEXT('', '') )"
        ));
        let origin = f.placement([0.0; 3], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]);
        f.emit(&format!(
            "ADVANCED_BREP_SHAPE_REPRESENTATION('', (#{origin}, #{solid}), #{context})"
        ));
        format!(
            "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''), '2;1');\n\
             FILE_NAME('', '', (''), (''), '', '', '');\n\
             FILE_SCHEMA(('AUTOMOTIVE_DESIGN {{ 1 0 10303 214 1 1 1 1 }}'));\nENDSEC;\n\
             DATA;\n{}ENDSEC;\nEND-ISO-10303-21;\n",
            f.records
        )
    }
}

fn import(text: &str) -> Result<AtRestBody<f64>, StepImportError> {
    match import_step(text, &ImportOptions::default(), Tol::witness())? {
        StepImport::Solid { body, .. } => Ok(body),
        StepImport::Wireframe { .. } => panic!("the file states a solid"),
    }
}

/// The walls' surfaces, by their semi-axes, the longer first.
fn walls(body: &AtRestBody<f64>) -> Vec<(f64, f64)> {
    body.faces()
        .filter_map(|(_, f)| match body.get_surface(f.surface).ok()? {
            Surface::EllipticCylinder { section, .. } => {
                Some((section.greatest(), section.least()))
            }
            Surface::Cylinder { radius, .. } => Some((radius.get(), radius.get())),
            _ => None,
        })
        .collect()
}

fn settled(body: &AtRestBody<f64>, what: &str) -> topo::MassProperties<f64> {
    topo::mass_properties(
        body,
        Tol::witness(),
        topo::test_support::pinned_resolution(Tol::witness()),
    )
    .expect(what)
    .enclosure
}

/// The body's volume and area are the post's: `πabh`, and its two caps and
/// the section's perimeter by the mean height.
fn measures(body: &AtRestBody<f64>, post: Post, what: &str) {
    let Post { a, b, h, rise } = post;
    let got = settled(body, what);
    let volume = PI * a * b * h;
    assert!((got.volume / volume - 1.0).abs() < 1e-9, "{what}: {got:?}");
    let caps = PI * a * b + PI * a.hypot(rise) * b;
    let area = caps + geom::EllipseArc::new(a, b).perimeter() * h;
    assert!(
        (got.surface_area / area - 1.0).abs() < 1e-9,
        "{what}: {got:?}"
    );
}

const POST: Post = Post {
    a: 1.25,
    b: 2.0,
    h: 3.0,
    rise: 0.75,
};

/// A post whose leaned top is a circle of radius `b`: the wall of a slanted
/// round extrusion.
fn round_top() -> Post {
    let lean = 0.5_f64;
    Post {
        a: 2.0 * lean.cos(),
        b: 2.0,
        h: 3.0,
        rise: 2.0 * lean.sin(),
    }
}

#[test]
fn an_extruded_conic_imports_as_the_wall_it_sweeps() {
    for (post, swept) in [
        (POST, Swept::Section),
        (POST, Swept::Backward),
        (POST, Swept::Top),
        (round_top(), Swept::Section),
        (round_top(), Swept::Top),
    ] {
        let what = format!("{swept:?} of {} by {}", post.a, post.b);
        let body = import(&post.step(swept)).unwrap_or_else(|e| panic!("{what}: {e}"));
        let walls = walls(&body);
        assert_eq!(walls.len(), 2, "{what}");
        for (long, short) in walls {
            assert!((long - post.b).abs() < 1e-14, "{what}: {long}");
            assert!((short - post.a).abs() < 1e-14, "{what}: {short}");
        }
        measures(&body, post, &what);
    }
}

/// An ellipse within ε of round sweeps a circular cylinder, and one past
/// the band an elliptic one; neither refuses.
#[test]
fn an_extruded_ellipse_takes_its_form_by_the_kernels_reading() {
    let eps = Tol::witness().eps();
    for (gap, round) in [(0.5, true), (50.0, false)] {
        let post = Post {
            a: 2.0,
            b: 2.0 + gap * eps,
            ..POST
        };
        let body = import(&post.step(Swept::Section)).expect("a nearly round post");
        let circular = body
            .faces()
            .filter(|(_, f)| matches!(body.get_surface(f.surface), Ok(Surface::Cylinder { .. })))
            .count();
        assert_eq!(circular, if round { 2 } else { 0 }, "{gap}ε from round");
        measures(&body, post, "a nearly round post");
    }
}

/// The export states the section ellipse and the axis, and reads back as
/// the same wall.
#[test]
fn an_elliptic_wall_round_trips() {
    let body = import(&POST.step(Swept::Section)).expect("a post");
    let text =
        step_export::step_string(&body, &step_export::StepOptions::default(), Tol::witness())
            .expect("the post exports");
    assert_eq!(text.matches("SURFACE_OF_LINEAR_EXTRUSION(").count(), 1);
    let back = import(&text).expect("the export imports");
    assert_eq!(walls(&back), walls(&body));
    measures(&back, POST, "the round trip");
}

/// A swept curve that is no conic, and an extrusion along the conic's own
/// plane, refuse by name.
#[test]
fn an_extrusion_that_sweeps_no_cylinder_refuses() {
    let line = import(&POST.step(Swept::Chord)).unwrap_err().to_string();
    assert!(
        line.contains("SURFACE_OF_LINEAR_EXTRUSION of a line"),
        "{line}"
    );
    // Sweeping the section along its own long axis.
    let text = POST.step(Swept::Section);
    let along = File::triple(turned([0.0, 0.0, 1.0]));
    let flat = File::triple(turned([0.0, 1.0, 0.0]));
    let at = text.find("SURFACE_OF_LINEAR_EXTRUSION").unwrap();
    let from = text[..at].rfind(&along).unwrap();
    let text = format!("{}{flat}{}", &text[..from], &text[from + along.len()..]);
    let flat = import(&text).unwrap_err().to_string();
    assert!(flat.contains("the extrusion runs along"), "{flat}");
}
