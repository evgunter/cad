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

/// An extruded ellipse sweeps an elliptic cylinder however nearly round it
/// is, and none refuses: the file's edges, which a circular stand-in would
/// have to hold, are not read with the surface. One of equal semi-axes is a
/// circle, and sweeps a circular cylinder.
#[test]
fn an_extruded_ellipse_stays_elliptic_however_nearly_round() {
    let eps = Tol::witness().eps();
    for gap in [0.0, 0.4, 1.0, 50.0] {
        let post = Post {
            a: 2.0,
            b: 2.0 + gap * eps,
            ..POST
        };
        let body = import(&post.step(Swept::Section)).expect("a nearly round post");
        let elliptic = body
            .faces()
            .filter(|(_, f)| {
                matches!(
                    body.get_surface(f.surface),
                    Ok(Surface::EllipticCylinder { .. })
                )
            })
            .count();
        let want = if gap == 0.0 { 0 } else { 2 };
        assert_eq!(elliptic, want, "{gap}ε from round");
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
        line.contains("SURFACE_OF_LINEAR_EXTRUSION of a LINE"),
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

/// The file's frame's point at `(x, y, z)` of the post's own.
fn placed(p: [f64; 3]) -> geom_core::Point3<f64> {
    geom_core::Point3::origin() + turned(p) + Vec3::new(0.25, -1.5, 0.75)
}

/// **A point is told inside the wall from outside it by the wall's own
/// form**, on a lattice through the post and beyond, at a lattice of
/// wall points and just either side of them, and a wall point is placed on
/// the half of the wall it is on, off the other, by its azimuth and
/// height.
#[test]
fn a_point_is_told_by_the_walls_own_form() {
    told_by_the_walls_own_form(POST);
}

/// The same on a section far from round, where the wall and the round
/// image that its region is walked on stand far apart.
///
/// Mutant: the region's query left off the round image.
#[test]
fn a_point_is_told_by_a_flat_walls_own_form() {
    told_by_the_walls_own_form(Post {
        a: 3.0,
        b: 0.4,
        ..POST
    });
}

fn told_by_the_walls_own_form(post: Post) {
    use topo::{FaceContainment, SolidContainment};
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).unwrap();
    let Post { a, b, h, rise } = post;
    {
        let body = import(&post.step(Swept::Section)).expect("a post");
        let side = |p: [f64; 3]| topo::point_in_solid(&*body, placed(p), band, tol).expect("told");
        let top = |x: f64| h + rise * x / a;
        for i in 0..4 {
            for j in 0..4 {
                for k in 0..2 {
                    let at = |n: i32, reach: f64| (f64::from(n) / 1.5 - 1.0) * 1.07 * reach;
                    let (x, y) = (at(i, a), at(j, b));
                    let z = f64::from(k) * 3.07 + 0.3;
                    let inside = (x / a).hypot(y / b) < 1.0 && z > 0.0 && z < top(x);
                    let want = if inside {
                        SolidContainment::In
                    } else {
                        SolidContainment::Out
                    };
                    assert_eq!(side([x, y, z]), want, "({x}, {y}, {z}) of {a} by {b}");
                }
            }
        }
        let walls: Vec<_> = body
            .faces()
            .filter(|(_, f)| {
                matches!(
                    body.get_surface(f.surface),
                    Ok(Surface::EllipticCylinder { .. })
                )
            })
            .map(|(k, _)| k)
            .collect();
        for i in 0..4 {
            let u = 0.1 + f64::from(i) * 1.6;
            let (s, c) = u.sin_cos();
            let (x, y) = (a * c, b * s);
            // The outward normal, for a step off the wall.
            let n = (b * c, a * s);
            let n = (n.0 / n.0.hypot(n.1), n.1 / n.0.hypot(n.1));
            let at = |d: f64, z: f64| [x + n.0 * d, y + n.1 * d, z];
            assert_eq!(side(at(0.0, 1.0)), SolidContainment::OnBoundary, "at {u}");
            let step = 1e-3 * a.min(b);
            assert_eq!(side(at(-step, 1.0)), SolidContainment::In, "inside {u}");
            assert_eq!(side(at(step, 1.0)), SolidContainment::Out, "outside {u}");
            for (z, on) in [(1.0, true), (-0.2, false), (top(x) + 0.2, false)] {
                let mut held = 0;
                for &wall in &walls {
                    let p = placed(at(0.0, z));
                    match topo::curved_face_containment(&*body, wall, p, band) {
                        Ok(Some(FaceContainment::In)) => held += 1,
                        Ok(Some(FaceContainment::Out)) => {}
                        got => panic!("at {u}, {z}: {got:?}"),
                    }
                }
                assert_eq!(held, usize::from(on), "at {u}, {z}");
            }
        }
    }
}

/// **The post meshes closed, within the target of its wall, on its
/// rims' points**: every point of every wall triangle is
/// within δ of the ellipse, the mesh's volume and area come to the post's
/// as δ falls, and a wall lays two triangles for each chord round it.
#[test]
fn the_post_meshes_within_its_target() {
    let tol = Tol::witness();
    for post in [
        POST,
        Post {
            a: 3.0,
            b: 0.4,
            ..POST
        },
    ] {
        let Post { a, b, h, .. } = post;
        let body = import(&post.step(Swept::Section)).expect("a post");
        let mut off = f64::INFINITY;
        for delta in [1e-1, 1e-2, 1e-3] {
            let mesh = mesh::tessellate(&body, delta, tol).expect("the post meshes");
            mesh::validate::check_mesh(&mesh).expect("the mesh is closed");
            let volume = mesh::validate::signed_volume(&mesh);
            let miss = (volume - PI * a * b * h).abs();
            assert!(miss < off && miss < 40.0 * delta, "{volume} at {delta}");
            off = miss;
            let mut walls = 0;
            for patch in &mesh.patches {
                let wall = matches!(
                    body.face_surface(patch.face),
                    Ok(Surface::EllipticCylinder { .. })
                );
                if !wall {
                    continue;
                }
                walls += patch.triangles.len();
                for t in &patch.triangles {
                    let [p, q, r] = t.map(|i| mesh.positions[i as usize]);
                    // Scaled distance bounds the true one by the longer
                    // semi-axis; at a side's middle it is the sagitta.
                    let mid = p + (q - p) * 0.4 + (r - p) * 0.3;
                    let rel = mid - placed([0.0; 3]);
                    let (x, y) = (
                        rel.dot(turned([1.0, 0.0, 0.0])),
                        rel.dot(turned([0.0, 1.0, 0.0])),
                    );
                    let s = (x / a).hypot(y / b);
                    assert!((1.0 - s) * a.min(b) <= delta, "{s} at {delta}");
                }
            }
            let rims: usize = mesh.boundaries.iter().map(|e| e.points.len()).sum();
            assert!(walls < 2 * rims, "{walls} triangles at {delta} on {rims}");
        }
    }
}

/// **A Boolean cuts the wall, and joins a body clear of it**: the body that
/// it finishes reads the wall's two seams smooth along their whole length.
/// What a block and the post share is in the union once, and in the post
/// less the block not at all.
#[test]
fn a_boolean_cuts_an_elliptic_wall_and_joins_a_body_clear_of_it() {
    let tol = Tol::witness();
    let post = import(&POST.step(Swept::Section)).expect("a post");
    let block = |lo: f64| {
        let side = (lo, lo + 1.0);
        let brick = topo::test_support::brick::<f64>(side, side, (0.5, 1.5), tol);
        topo::test_support::finished("a block", brick, tol)
    };
    let volume = |what: &str, made: Result<_, topo::BooleanError>| {
        let made = made.unwrap_or_else(|e| panic!("{what}: {e}"));
        let topo::BooleanResult::Body(made) = made else {
            panic!("{what}: nothing")
        };
        settled(&made.body, what).volume
    };
    let whole = PI * POST.a * POST.b * POST.h;
    let pair = volume("the pair", topo::union(&post, &block(7.0), tol));
    assert!((pair - 1.0 - whole).abs() < 1e-9, "{pair} against {whole}");
    let across = block(0.0);
    let shared = volume("the meet", topo::intersect(&post, &across, tol));
    assert!(
        shared > 0.01 && shared < 0.99,
        "the block is not across: {shared}"
    );
    let cut = volume("the cut", topo::subtract(&post, &across, tol));
    let joined = volume("the union", topo::union(&post, &across, tol));
    assert!((cut + shared - whole).abs() < 1e-9, "{cut} and {shared}");
    assert!(
        (joined + shared - whole - 1.0).abs() < 1e-9,
        "{joined} and {shared}"
    );
}

/// **A flat wall across an elliptic one is not drafted yet**: the pull runs
/// across the post, and its square foot is the wall. Its new edge is found, and
/// no clearance reading takes the elliptic face, so the draft refuses by that
/// (`work/lathe/an-elliptic-cylinder-face-is-not-read-by-the-embedding-or-clearance.md`).
#[test]
fn a_flat_end_of_an_elliptic_post_is_not_drafted() {
    let post = import(&POST.step(Swept::Section)).expect("a post");
    let down = turned([0.0, 0.0, -1.0]);
    let foot = (post.faces().map(|(f, _)| f))
        .find(|&f| {
            // The top leans, and the foot is square to the axis.
            matches!(post.face_surface(f), Ok(Surface::Plane { frame })
                if frame.axis().cross(down).norm() < 1e-9)
        })
        .expect("the foot is flat");
    let across = geom_core::UnitVec3::along(turned([1.0, 0.0, 0.0]));
    for angle in [2.0_f64, -2.0, 20.0] {
        let draft = topo::Draft {
            pull: across,
            neutral: topo::NeutralPlane {
                origin: geom_core::Point3::new(0.25, -1.5, 0.75),
                normal: across,
            },
            angle: geom_core::Angle::radians(angle.to_radians()),
        };
        let error = topo::draft_faces(&post, &[foot], draft, Tol::witness())
            .map(|_| ())
            .expect_err("nothing reads the two faces clear of each other");
        assert!(
            matches!(error, topo::DraftError::InterferenceUncertified { wall, .. } if wall == foot)
                && error.to_string().contains("an elliptic cylinder face"),
            "{angle}: {error}"
        );
    }
}

/// **A point within the tolerance of a wall's edge is on that edge, however
/// far from round the section**, and one past the band is in the face or
/// out of it: beside each seam and, where the leaned top runs steepest,
/// beside its rim. On the round image the section is stretched to, half an
/// ε beside either is five.
///
/// Mutants: the boundary read on the image, its point or its edge.
#[test]
fn a_point_beside_a_walls_edge_is_read_on_the_wall() {
    use topo::FaceContainment as At;
    let (eps, band) = (
        Tol::witness().eps(),
        geom_core::Band::linear(Tol::witness()).expect("a band"),
    );
    // The seams stand at the ends of `a` and the top is steepest at the
    // ends of `b`: each is where the other section moves ten times slower
    // than its image.
    for (a, b, u) in [(2.0, 0.2, 0.0), (0.2, 2.0, 0.5 * PI)] {
        let post = Post {
            a,
            b,
            h: 3.0,
            rise: 1.5,
        };
        let body = import(&post.step(Swept::Section)).expect("a post");
        let seam = u == 0.0;
        let place = |along: f64| {
            // The section moves at `min(a, b)` there.
            let v = u + along / a.min(b);
            let height = if seam { 1.0 } else { post.h };
            let at = turned([a * v.cos(), b * v.sin(), height]);
            geom_core::Point3::new(at.x + 0.25, at.y - 1.5, at.z + 0.75)
        };
        let read = |along: f64| -> Vec<At> {
            body.faces()
                .filter(|(_, f)| {
                    matches!(
                        body.get_surface(f.surface),
                        Ok(Surface::EllipticCylinder { .. })
                    )
                })
                .filter_map(|(f, _)| {
                    topo::test_support::face_holds(&body, f, place(along), band)
                        .unwrap_or_else(|e| panic!("({a}, {b}) at {along:e}: {e:?}"))
                })
                .collect()
        };
        let edges = |at: &[At]| at.iter().filter(|x| matches!(x, At::OnEdge(_))).count();
        let inside = |at: &[At]| at.iter().filter(|x| matches!(x, At::In)).count();
        for along in [0.0, 0.5 * eps, -0.5 * eps] {
            let got = read(along);
            assert_eq!(
                edges(&got),
                if seam { 2 } else { 1 },
                "({a}, {b}) at {along:e}: {got:?}"
            );
        }
        let (one, other) = (read(1e3 * eps), read(-1e3 * eps));
        assert_eq!(edges(&one) + edges(&other), 0);
        assert_eq!(
            inside(&one) + inside(&other),
            if seam { 2 } else { 1 },
            "({a}, {b}): {one:?}, {other:?}"
        );
    }
}

/// **Two posts on one elliptic wall whose stretches of it overlap are
/// refused**, as two on one round wall are: the wall's faces are one
/// carrier facing one way, and nothing else of the two bodies meets.
#[test]
fn two_posts_sharing_a_stretch_of_wall_are_refused() {
    let tol = Tol::witness();
    for b in [1.25, 2.0] {
        let tall = Post {
            b,
            h: 5.0,
            rise: 0.0,
            ..POST
        };
        let body = import(&tall.step(Swept::Section)).expect("a post");
        let along = |d: f64| turned([0.0, 0.0, d]);
        for (d, clear) in [(2.0, false), (7.0, true)] {
            let motion = geom_core::RigidMotion::translation(along(d)).expect("a shift");
            let other = topo::transform_rigid(&body, &motion).expect("a moved post");
            let mut pair: topo::Body<f64> = (*body).clone();
            topo::graft_disjoint(&mut pair, &other).expect("two arenas");
            let got = topo::validate_pseudomanifold(&pair, &topo::ContactRecords::default(), tol);
            assert_eq!(got.is_ok(), clear, "b = {b}, {d} along: {got:?}");
        }
    }
}

/// **A wall stated inside out is refused**, elliptic as round: its two
/// faces' senses turned against their loops.
#[test]
fn a_wall_stated_inside_out_is_refused() {
    for b in [1.25, 2.0] {
        let text = Post { b, ..POST }.step(Swept::Section);
        let wall = text
            .lines()
            .find(|l| l.contains("SURFACE_OF_LINEAR_EXTRUSION("))
            .and_then(|l| l.split(" =").next())
            .expect("a wall")
            .to_owned();
        let turned = text.replace(&format!("{wall}, .T.)"), &format!("{wall}, .F.)"));
        assert_ne!(turned, text, "the wall's faces state their sense");
        assert!(import(&text).is_ok(), "b = {b}");
        assert!(
            import(&turned).is_err(),
            "b = {b}: an inside-out wall imports"
        );
    }
}
