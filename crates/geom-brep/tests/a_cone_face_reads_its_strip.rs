//! **A cone face is its cone inside the feet of its boundary, and the strip
//! that joins the two** (`[geom-brep.face-anchored.strip]`). A face whose
//! stored edges stand off its record reads one real: the flux and the vector
//! area of the wall out to each boundary point's nearest point on the cone,
//! with the strip between them, and the area of the wall alone.
//!
//! The records are a band between two whole rims and one whose lower rim is a
//! tenth of a millimetre about the apex, walls under a quarter of their circle
//! and over half of it, a wall with a hole, a metre of a wall 250 m in radius,
//! a sector down to the apex, and walls and a sector that an oblique plane
//! cuts, one of them most of the way back to the apex, each on a cone steeper
//! than 45° and on a flatter one. Every rim is off the axis, tipped, and at a
//! radius of its own, every ruling and every ellipse leans and stands off the
//! cone, and every vertex stands off its edges, each by up to `3e-7`. Each
//! stands at home and turned 1.3 rad about `(1, 2, 3)` and moved 600 m, its
//! cone stored at its apex, by a circle at the face, and by circles 10 km and
//! 200 km up the axis. The references are 50-digit quadratures of the
//! definition over the stored records (`scripts/oracles/cone_strip_mpmath.py`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::point::{p3, v3};
use crate::shared::topo::edge;
use core::f64::consts::{PI, TAU};
use geom::{Cone, ConeSlope, Curve3, Surface};
use geom_brep::FaceSense;
use geom_brep::props::{
    FaceContribution, LoopEdge, curved_face_loops, planar_face, state_vertex_points,
};
use geom_core::scalar_map::Reads as _;
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Interval, Point3, Tol, Vec3};

/// The band the faces are read in, pinned to how far their records stand
/// off rather than to the run's ε.
fn band() -> Band {
    Band::linear_at(Tol::witness(), 1e-6).unwrap()
}

/// Rodrigues: `p` turned by `angle` about the unit `n`.
fn turn(p: Vec3<f64>, n: Vec3<f64>, angle: f64) -> Vec3<f64> {
    let (s, c) = angle.sin_cos();
    p * c + n.cross(p) * s + n * (n.dot(p) * (1.0 - c))
}

/// Where a cone stands: its apex at `apex` and its axis along `z`, or the
/// whole turned and moved.
#[derive(Clone, Copy)]
struct Pose {
    alpha: f64,
    apex: [f64; 3],
    placed: bool,
}

/// Where a cone is stored: at its apex, or by the circle this far up its axis
/// from there.
#[derive(Clone, Copy)]
enum Hold {
    Apex,
    Circle(f64),
}

impl Pose {
    /// A cone at home with its apex on the world origin.
    fn home(alpha: f64) -> Self {
        Self {
            alpha,
            apex: [0.0; 3],
            placed: false,
        }
    }

    fn dir(self, v: Vec3<f64>) -> Vec3<f64> {
        if self.placed {
            let n = v3(1.0, 2.0, 3.0);
            turn(v, n / n.norm(), 1.3)
        } else {
            v
        }
    }

    /// The point `(x, y, z)` off the apex.
    fn at(self, x: f64, y: f64, z: f64) -> Point3<f64> {
        let far = if self.placed { 600.0 } else { 0.0 };
        let [a, b, c] = self.apex;
        p3(far, 0.0, 0.0) + self.dir(v3(a + x, b + y, c + z))
    }

    /// The point at the slant `v` and azimuth `u`, standing `w` off the cone.
    fn on(self, v: f64, u: f64, w: f64) -> Vec3<f64> {
        let (s, c) = self.alpha.sin_cos();
        let rho = v * s + w * c;
        v3(rho * u.cos(), rho * u.sin(), v * c - w * s)
    }

    fn cone(self, hold: Hold) -> Surface<f64> {
        let up = match hold {
            Hold::Apex => 0.0,
            Hold::Circle(up) => up,
        };
        let frame = geom::Frame::new(
            self.at(0.0, 0.0, up),
            self.dir(v3(0.0, 0.0, 1.0)),
            self.dir(v3(1.0, 0.0, 0.0)),
        );
        let slope = ConeSlope::fixture_half_angle(self.alpha);
        Surface::Cone(match hold {
            Hold::Apex => Cone::at_apex(frame, slope),
            Hold::Circle(up) => {
                let radius = geom::Radius::new(up * slope.get(), band()).unwrap();
                Cone::at_circle(frame, radius, slope)
            }
        })
    }
}

/// How far an edge stands off its cone, in units of `1e-7`.
type Off = [f64; 6];

/// A carrier and the parameters its edge runs between.
type Bare = (Curve3<f64>, f64, f64);

/// The rim at the slant `v` from the azimuth `u0` to `u1`: `off` is its
/// centre's miss, its axis' tip over its radius along `x` and `y`, and its
/// radius' excess.
fn rim(pose: Pose, v: f64, (u0, u1): (f64, f64), off: Off) -> Bare {
    let [dx, dy, dz, tx, ty, dr] = off.map(|x| x * 1e-7);
    let (s, c) = pose.alpha.sin_cos();
    let r = v * s;
    let n = v3(tx / r, ty / r, 1.0);
    let n = n / n.norm();
    let u = v3(1.0, 0.0, 0.0) - n * n.x;
    let carrier = Curve3::circle(
        pose.at(dx, dy, v * c + dz),
        pose.dir(n),
        geom_core::Size::fixture(r + dr),
        pose.dir(u / u.norm()),
    );
    (carrier, u0, u1)
}

/// The line from `a` to `b` off the apex, each moved by three of `off`.
fn line(pose: Pose, a: Vec3<f64>, b: Vec3<f64>, off: Off) -> Bare {
    let [ax, ay, az, bx, by, bz] = off.map(|x| x * 1e-7);
    let (a, b) = (a + v3(ax, ay, az), b + v3(bx, by, bz));
    let (a, b) = (pose.at(a.x, a.y, a.z), pose.at(b.x, b.y, b.z));
    let d = b - a;
    let carrier = Curve3::line(a, geom::stated_direction(d / d.norm()));
    (carrier, 0.0, d.norm())
}

/// The ruling at the azimuth `u` from the slant `v0` to `v1`.
fn ruling(pose: Pose, u: f64, (v0, v1): (f64, f64), off: Off) -> Bare {
    line(pose, pose.on(v0, u, 0.0), pose.on(v1, u, 0.0), off)
}

/// The section of the cone by the plane through the point at the slant `v`
/// and azimuth 0 that rises by `steep` of what the generator there does, from
/// its parameter `t0` to `t1`, and its ends off the apex. `off` is its
/// centre's miss, its axis' tip about the section's short axis, and its two
/// semi-axes' excesses.
fn section(
    pose: Pose,
    (v, steep): (f64, f64),
    (t0, t1): (f64, f64),
    off: Off,
) -> (Bare, [Vec3<f64>; 2]) {
    let [dx, dy, dz, tip, da, db] = off.map(|x| x * 1e-7);
    let (s, c) = pose.alpha.sin_cos();
    let (r, slope) = (v * s, steep * c / s);
    let flat = 1.0 - steep * steep;
    let radius = r * (1.0 - steep);
    let (along, across) = (radius / flat, radius / flat.sqrt());
    let centre = steep * along;
    let middle = v3(centre, 0.0, v * c + slope * (centre - r));
    let lean = (1.0 + slope * slope).sqrt();
    let end = |t: f64| middle + v3(along * t.cos(), across * t.sin(), slope * along * t.cos());
    let y = v3(0.0, 1.0, 0.0);
    let tipped = |x: Vec3<f64>| pose.dir(turn(x / lean, y, tip / (along * lean)));
    let at = middle + v3(dx, dy, dz);
    let carrier = Curve3::ellipse(
        pose.at(at.x, at.y, at.z),
        tipped(v3(-slope, 0.0, 1.0)),
        geom_core::Size::fixture(along * lean + da),
        geom_core::Size::fixture(across + db),
        tipped(v3(1.0, 0.0, slope)),
    )
    .unwrap();
    ((carrier, t0, t1), [end(t0), end(t1)])
}

/// A loop through `edges`, each vertex off the end of the edge before it by
/// one of `off` along each of `x`, `y` and `z`.
fn closed(edges: Vec<Bare>, off: f64) -> Vec<LoopEdge<f64>> {
    let n = edges.len() as u32;
    let miss = off * 1e-7;
    let mut points: Vec<Point3<f64>> = edges
        .iter()
        .map(|(c, _, end)| c.eval(*end) + v3(miss, -miss, miss))
        .collect();
    points.rotate_right(1);
    let edges = edges
        .into_iter()
        .zip(0..)
        .map(|((c, from, to), i)| edge(c, from, to, i, (i + 1) % n))
        .collect();
    state_vertex_points(edges, points).unwrap()
}

/// The wall `u0..u1` between the slants `v0..v1`, its boundary
/// counterclockwise from outside.
fn walled(pose: Pose, (u0, u1): (f64, f64), (v0, v1): (f64, f64)) -> Vec<Bare> {
    vec![
        rim(pose, v0, (u0, u1), [2.0, -1.0, 1.0, 2.0, -3.0, 2.0]),
        ruling(pose, u1, (v0, v1), [1.0, -2.0, 1.0, -2.0, 1.5, -1.0]),
        rim(pose, v1, (u1, u0), [-1.0, 2.0, -2.0, -1.0, -2.0, -3.0]),
        ruling(pose, u0, (v1, v0), [2.0, 1.0, -1.0, 1.0, 2.5, 2.0]),
    ]
}

/// The wall from the slant `v0`, or from the apex where it is zero, out to
/// the section `cut` over its parameters `-t..t`.
fn cut_wall(pose: Pose, v0: f64, cut: (f64, f64), t: f64) -> Vec<Bare> {
    let (top, [far, near]) = section(pose, cut, (t, -t), [1.0, -2.0, 1.5, 2.0, -1.0, 2.0]);
    let (right, left) = (far.y.atan2(far.x), near.y.atan2(near.x));
    let mut edges = vec![
        line(
            pose,
            pose.on(v0, right, 0.0),
            far,
            [1.0, -1.0, 1.0, -2.0, 1.0, -1.0],
        ),
        top,
        line(
            pose,
            near,
            pose.on(v0, left, 0.0),
            [2.0, 1.0, -1.0, 1.0, 1.5, 2.0],
        ),
    ];
    if v0 > 0.0 {
        let foot = [-2.0, 1.0, 1.0, -1.0, 2.0, 1.0];
        edges.push(rim(pose, v0, (left, right), foot));
    }
    edges
}

struct Face {
    name: String,
    surface: Surface<f64>,
    loops: Vec<Vec<LoopEdge<f64>>>,
    /// What its `f64` reading may miss by, and how wide its interval reading
    /// may be, over its area: each about twice the worst as measured.
    miss: f64,
    width: f64,
}

impl Face {
    fn read(&self) -> FaceContribution<f64> {
        read(&self.surface, &self.loops)
    }

    fn interval(&self) -> FaceContribution<Interval> {
        let loops: Vec<Vec<LoopEdge<Interval>>> = self
            .loops
            .iter()
            .map(|l| l.iter().map(|e| e.read_brackets()).collect())
            .collect();
        let loops: Vec<&[LoopEdge<Interval>]> = loops.iter().map(Vec::as_slice).collect();
        let surface = self.surface.read_brackets();
        curved_face_loops(&surface, &loops, FaceSense::ALONG, band()).unwrap()
    }
}

/// A face's flux about the world origin and its area.
fn read(surface: &Surface<f64>, loops: &[Vec<LoopEdge<f64>>]) -> FaceContribution<f64> {
    let loops: Vec<&[LoopEdge<f64>]> = loops.iter().map(Vec::as_slice).collect();
    curved_face_loops(surface, &loops, FaceSense::ALONG, band()).unwrap()
}

/// Half angles either side of 45°.
const STEEP: f64 = 0.4;
const FLAT: f64 = 1.2;

fn faces() -> Vec<Face> {
    let mut out = Vec::new();
    for (alpha, placed) in [(STEEP, false), (FLAT, false), (STEEP, true), (FLAT, true)] {
        let pose = Pose {
            alpha,
            apex: [0.3, -0.2, 0.4],
            placed,
        };
        let up = [1.0, 2.0, -1.0, 3.0, -1.0, 2.0];
        let down = [-2.0, 1.0, 2.0, -1.0, 2.5, -3.0];
        let whole = |v0: f64| {
            vec![
                closed(vec![rim(pose, v0, (0.0, TAU), up)], 1.0),
                closed(vec![rim(pose, 2.0, (2.0 + TAU, 2.0), down)], -1.5),
            ]
        };
        // The hole's own wall, walked the other way round.
        let mut hole = walled(pose, (0.1, 0.6), (1.3, 1.8));
        hole.reverse();
        let hole = hole.into_iter().map(|(c, a, b)| (c, b, a)).collect();
        let quarter = walled(pose, (-0.4, 1.1), (1.0, 2.0));
        let wide = 250.0 / alpha.sin();
        let mut sector = walled(pose, (-0.7, 0.9), (0.0, 1.5));
        sector.remove(0);
        let kinds = [
            ("band", whole(1.0)),
            ("band about the apex", whole(1e-4 / alpha.sin())),
            ("under a quarter", vec![closed(quarter.clone(), 2.0)]),
            (
                "over half",
                vec![closed(walled(pose, (-2.0, 2.0), (1.0, 1.3)), -1.0)],
            ),
            ("holed", vec![closed(quarter, 1.0), closed(hole, -2.0)]),
            (
                "a metre at 250 m",
                vec![closed(
                    walled(pose, (-0.002, 0.002), (wide, wide + 1.0)),
                    1.0,
                )],
            ),
            ("sector", vec![closed(sector, 1.0)]),
            (
                "cut aslant",
                vec![closed(cut_wall(pose, 1.0, (2.0, 0.3), 0.6), 1.0)],
            ),
            (
                "sector cut aslant",
                vec![closed(cut_wall(pose, 0.0, (2.0, 0.3), 0.6), -1.0)],
            ),
            (
                "cut most of the way to the apex",
                vec![closed(cut_wall(pose, 0.1, (2.0, 0.8), 2.6), 1.0)],
            ),
        ];
        for (kind, loops) in kinds {
            // What the second order leaves in an enclosure: most at the apex,
            // where a ruling's end has no azimuth, and at the lever of the
            // world origin, 250 m.
            let spread = if kind == "a metre at 250 m" {
                4e-7
            } else if kind.starts_with("sector") {
                5e-8
            } else {
                4e-9
            };
            // The apex of a cone stored 200 km off is an ulp of that off.
            for (far, hold, miss, width) in [
                ("at its apex", Hold::Apex, 4e-11, spread),
                ("at the face", Hold::Circle(1.5), 4e-11, spread),
                ("10 km off", Hold::Circle(1e4), 4e-11, spread),
                ("200 km off", Hold::Circle(2e5), 2e-10, 2.0 * spread + 1e-8),
            ] {
                let place = if placed { "turned, 600 m out" } else { "home" };
                out.push(Face {
                    name: format!("{kind}, half angle {alpha}, {place}, stored {far}"),
                    surface: pose.cone(hold),
                    loops: loops.clone(),
                    miss,
                    width,
                });
            }
        }
    }
    out
}

/// The 50-digit flux about the world origin of each record and its area, in
/// [`faces`]' order, the four of a name as their cones are stored in turn.
#[rustfmt::skip]
const REFERENCES: [[f64; 2]; 160] = [
    // band, half angle 0.4, home
    [-0.5716892583522434, 3.670181774671143],
    [-0.5716892583522428, 3.670181774671143],
    [-0.5716892583491702, 3.6701817746727583],
    [-0.5716892582601266, 3.67018177471956],
    // band about the apex, half angle 0.4, home
    [-0.7622549167873992, 4.8935754625768055],
    [-0.7622549167873985, 4.893575462576806],
    [-0.7622549167833016, 4.893575462580036],
    [-0.7622549166645769, 4.893575462673628],
    // under a quarter, half angle 0.4, home
    [0.019917729760394857, 0.8761907910956136],
    [0.019917729760394968, 0.8761907910956137],
    [0.019917729761128527, 0.8761907910959993],
    [0.019917729782386085, 0.8761907911071724],
    // over half, half angle 0.4, home
    [-0.01619541199892237, 0.5373965599403658],
    [-0.0161954119989223, 0.5373965599403658],
    [-0.016195411998472384, 0.5373965599406743],
    [-0.016195411985434425, 0.5373965599496128],
    // holed, half angle 0.4, home
    [0.014093712802135509, 0.7252913546387039],
    [0.014093712802135604, 0.725291354638704],
    [0.014093712802742825, 0.7252913546390253],
    [0.014093712820339362, 0.7252913546483362],
    // a metre at 250 m, half angle 0.4, home
    [0.12111863329958016, 1.0007783245641255],
    [0.12111863329958028, 1.0007783245641255],
    [0.12111863330041815, 1.0007783245641266],
    [0.12111863332469837, 1.0007783245641564],
    // sector, half angle 0.4, home
    [0.05206541184653797, 0.700952490782177],
    [0.05206541184653806, 0.7009524907821771],
    [0.052065411847124904, 0.700952490782794],
    [0.052065411864130946, 0.7009524908006708],
    // cut aslant, half angle 0.4, home
    [0.056160204230252996, 0.5026423472998062],
    [0.056160204230253065, 0.5026423472998062],
    [0.05616020423067388, 0.5026423473000293],
    [0.056160204242868654, 0.5026423473064969],
    // sector cut aslant, half angle 0.4, home
    [0.07553750458829711, 0.6764851763879419],
    [0.07553750458829721, 0.6764851763879419],
    [0.07553750458886356, 0.6764851763883947],
    [0.075537504605276, 0.6764851764015126],
    // cut most of the way to the apex, half angle 0.4, home
    [0.07152795040218653, 0.8621264469042522],
    [0.07152795040218664, 0.8621264469042523],
    [0.07152795040290842, 0.8621264469050534],
    [0.07152795042382476, 0.8621264469282646],
    // band, half angle 1.2, home
    [-3.27489945211746, 8.784258130468068],
    [-3.274899452117455, 8.784258130468068],
    [-3.27489945210832, 8.784258130468858],
    [-3.274899452109378, 8.784258130468766],
    // band about the apex, half angle 1.2, home
    [-4.36653786690185, 11.712346121433884],
    [-4.366537866901844, 11.712346121433885],
    [-4.366537866889664, 11.712346121435463],
    [-4.366537866891074, 11.71234612143528],
    // under a quarter, half angle 1.2, home
    [-0.6345608974059946, 2.097086408156834],
    [-0.6345608974059935, 2.097086408156834],
    [-0.6345608974038127, 2.0970864081570224],
    [-0.6345608974040653, 2.0970864081570006],
    // over half, half angle 1.2, home
    [-0.415949967392122, 1.2862110812152985],
    [-0.41594996739212126, 1.2862110812152985],
    [-0.4159499673907837, 1.2862110812154492],
    [-0.4159499673909386, 1.2862110812154317],
    // holed, half angle 1.2, home
    [-0.5275294340229245, 1.7359218064320285],
    [-0.5275294340229235, 1.7359218064320285],
    [-0.5275294340211183, 1.7359218064321855],
    [-0.5275294340213273, 1.7359218064321673],
    // a metre at 250 m, half angle 1.2, home
    [-0.26452247149017427, 1.0018631308163042],
    [-0.2645224714901737, 1.0018631308163042],
    [-0.2645224714891319, 1.0018631308163046],
    [-0.2645224714892525, 1.0018631308163046],
    // sector, half angle 1.2, home
    [-0.47362758434272, 1.677669195030226],
    [-0.4736275843427191, 1.6776691950302263],
    [-0.47362758434097446, 1.6776691950305276],
    [-0.47362758434117647, 1.6776691950304927],
    // cut aslant, half angle 1.2, home
    [-0.3219056006806038, 1.2030313031481938],
    [-0.32190560068060314, 1.2030313031481938],
    [-0.32190560067935214, 1.203031303148303],
    [-0.321905600679497, 1.2030313031482904],
    // sector cut aslant, half angle 1.2, home
    [-0.43328239179733213, 1.619109146656415],
    [-0.43328239179733125, 1.619109146656415],
    [-0.43328239179564754, 1.6191091466566363],
    [-0.43328239179584244, 1.6191091466566105],
    // cut most of the way to the apex, half angle 1.2, home
    [-0.5754772893954544, 2.063424636582461],
    [-0.5754772893954532, 2.063424636582461],
    [-0.5754772893933074, 2.063424636582852],
    [-0.5754772893935559, 2.063424636582807],
    // band, half angle 0.4, turned, 600 m out
    [-576.8453321453825, 3.670181774671251],
    [-576.8453321453825, 3.6701817746712804],
    [-576.8453321453796, 3.6701817746727703],
    [-576.8453321452482, 3.670181774741809],
    // band about the apex, half angle 0.4, turned, 600 m out
    [-769.1278163824002, 4.893575462576859],
    [-769.1278163824002, 4.893575462576918],
    [-769.1278163823964, 4.893575462579898],
    [-769.1278163822212, 4.8935754627179575],
    // under a quarter, half angle 0.4, turned, 600 m out
    [-106.13307411995872, 0.8761907910955655],
    [-106.1330741199587, 0.876190791095571],
    [-106.13307411995889, 0.8761907910954769],
    [-106.133074119935, 0.8761907911080311],
    // over half, half angle 0.4, turned, 600 m out
    [-41.21195540112172, 0.5373965599404845],
    [-41.21195540112171, 0.5373965599404873],
    [-41.21195540112133, 0.5373965599407523],
    [-41.2119554011026, 0.5373965599535925],
    // holed, half angle 0.4, turned, 600 m out
    [-88.33790812637993, 0.725291354638644],
    [-88.33790812637992, 0.7252913546386486],
    [-88.33790812638006, 0.7252913546385769],
    [-88.33790812636018, 0.7252913546490969],
    // a metre at 250 m, half angle 0.4, turned, 600 m out
    [19.86568709857667, 1.000778324564225],
    [19.86568709857667, 1.000778324564225],
    [19.865687098577325, 1.0007783245642257],
    [19.86568709861108, 1.0007783245642672],
    // sector, half angle 0.4, turned, 600 m out
    [-22.634121925413545, 0.7009524907821525],
    [-22.63412192541354, 0.7009524907821548],
    [-22.63412192541325, 0.7009524907824615],
    [-22.634121925390815, 0.7009524908060446],
    // cut aslant, half angle 0.4, turned, 600 m out
    [7.136883228846578, 0.5026423472998434],
    [7.136883228846577, 0.502642347299843],
    [7.136883228846909, 0.5026423473000188],
    [7.136883228863895, 0.5026423473090277],
    // sector cut aslant, half angle 0.4, turned, 600 m out
    [9.575555656327165, 0.6764851763879697],
    [9.575555656327163, 0.6764851763879689],
    [9.575555656327609, 0.6764851763883254],
    [9.57555565635047, 0.6764851764065981],
    // cut most of the way to the apex, half angle 0.4, turned, 600 m out
    [-3.645155469235517, 0.8621264469043273],
    [-3.6451554692355166, 0.8621264469043294],
    [-3.645155469234938, 0.8621264469049827],
    [-3.6451554692056187, 0.862126446937714],
    // band, half angle 1.2, turned, 600 m out
    [-3304.4208562760855, 8.78425813046807],
    [-3304.420856276085, 8.784258130468096],
    [-3304.4208562760773, 8.784258130468768],
    [-3304.420856275836, 8.784258130489615],
    // band about the apex, half angle 1.2, turned, 600 m out
    [-4405.896183702887, 11.712346121433907],
    [-4405.896183702887, 11.712346121433963],
    [-4405.896183702876, 11.712346121435306],
    [-4405.896183702555, 11.712346121476997],
    // under a quarter, half angle 1.2, turned, 600 m out
    [-759.1378965543137, 2.097086408156638],
    [-759.1378965543136, 2.0970864081566445],
    [-759.1378965543125, 2.097086408156735],
    [-759.1378965542619, 2.097086408161104],
    // over half, half angle 1.2, turned, 600 m out
    [-443.1158990050117, 1.2862110812154213],
    [-443.11589900501167, 1.2862110812154262],
    [-443.11589900501053, 1.2862110812155514],
    [-443.1158990049757, 1.2862110812194794],
    // holed, half angle 1.2, turned, 600 m out
    [-628.8526587374995, 1.7359218064318134],
    [-628.8526587374994, 1.7359218064318187],
    [-628.8526587374985, 1.7359218064318953],
    [-628.8526587374565, 1.735921806435545],
    // a metre at 250 m, half angle 1.2, turned, 600 m out
    [-307.1041379046365, 1.0018631308162358],
    [-307.10413790463645, 1.0018631308162358],
    [-307.1041379046356, 1.0018631308162362],
    [-307.10413790460893, 1.0018631308162491],
    // sector, half angle 1.2, turned, 600 m out
    [-548.6746475458605, 1.677669195030155],
    [-548.6746475458605, 1.6776691950301643],
    [-548.6746475458592, 1.6776691950303801],
    [-548.6746475458156, 1.6776691950379117],
    // cut aslant, half angle 1.2, turned, 600 m out
    [-371.4434491281319, 1.2030313031481348],
    [-371.4434491281319, 1.203031303148138],
    [-371.44344912813085, 1.203031303148226],
    [-371.44344912809873, 1.2030313031510247],
    // sector cut aslant, half angle 1.2, turned, 600 m out
    [-499.9379544968821, 1.6191091466563987],
    [-499.93795449688207, 1.6191091466564054],
    [-499.9379544968807, 1.619109146656584],
    [-499.9379544968375, 1.6191091466622602],
    // cut most of the way to the apex, half angle 1.2, turned, 600 m out
    [-652.0537959000771, 2.0634246365824644],
    [-652.0537959000771, 2.0634246365824764],
    [-652.0537959000753, 2.063424636582796],
    [-652.0537959000202, 2.063424636592902],
];

/// **Every record reads its strip**, at `f64` within what the second order
/// leaves and a rounding, and at the interval scalar enclosed, however far
/// off its cone is stored. Read with no strip the fluxes miss by about
/// `3e-7` of the area.
#[test]
fn every_cone_face_reads_its_strip() {
    let faces = faces();
    assert_eq!(faces.len(), REFERENCES.len());
    let mut wrong = Vec::new();
    for (face, [flux, area]) in faces.iter().zip(REFERENCES) {
        let (name, got, held) = (&face.name, face.read(), face.interval());
        for (what, got, held, want) in [
            ("flux", got.flux, held.flux, flux),
            ("area", got.area, held.area, area),
        ] {
            let miss = (got - want).abs() / area;
            if miss.is_nan() || miss > face.miss {
                wrong.push(format!(
                    "{name}: the {what} reads {got:e} against {want:e}, off by {miss:e} of the area"
                ));
            }
            let (lo, hi) = (held.lo(), held.hi());
            if !(lo <= want && want <= hi && hi - lo <= face.width * area) {
                wrong.push(format!(
                    "{name}: the {what} [{lo:e}, {hi:e}] must hold {want:e}, {:e} of the area wide",
                    (hi - lo) / area
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// **A cut edge reads as the whole one**: each edge of each face of
/// [`faces`] is cut at a point of its own span, on its carrier, and no
/// reading moves by more than the second order leaves.
#[test]
fn a_vertex_added_on_an_edge_moves_nothing() {
    for face in faces() {
        let whole = face.read();
        for (i, j) in
            (0..face.loops.len()).flat_map(|i| (0..face.loops[i].len()).map(move |j| (i, j)))
        {
            let mut loops = face.loops.clone();
            loops[i] = cut(&loops[i], j);
            let read = read(&face.surface, &loops);
            for (what, read, was) in [
                ("flux", read.flux, whole.flux),
                ("area", read.area, whole.area),
            ] {
                assert!(
                    (read - was).abs() <= face.miss * whole.area,
                    "{}: edge {j} of loop {i} cut moves the {what} from {was:e} to {read:e}",
                    face.name
                );
            }
        }
    }
}

/// The loop with its edge `j` cut three tenths along, at a vertex on its
/// carrier.
fn cut(lp: &[LoopEdge<f64>], j: usize) -> Vec<LoopEdge<f64>> {
    let tag = lp.len() as u32;
    let mut points = vec![p3(0.0, 0.0, 0.0); lp.len()];
    for e in lp {
        points[e.start as usize] = e.vertex_points().unwrap().0;
    }
    let e = &lp[j];
    let (from, to) = if e.forward {
        (e.t0, e.t1)
    } else {
        (e.t1, e.t0)
    };
    let at = from + 0.3 * (to - from);
    points.push(e.carrier.eval(at));
    let mut edges: Vec<LoopEdge<f64>> = lp
        .iter()
        .map(|e| LoopEdge {
            vertices: None,
            ..e.clone()
        })
        .collect();
    let (start, end) = (e.start, e.end);
    edges[j] = edge(e.carrier.clone(), from, at, start, tag);
    edges.insert(j + 1, edge(e.carrier.clone(), at, to, tag, end));
    state_vertex_points(edges, points).unwrap()
}

/// **A band whose top rim stands `δ` off its cone reads its strip, wherever
/// its anchor stands**: the cone has no flux about its apex, and the strip's
/// is `−2π·δ·v·(v·sin α + ½δ·cos α)` from a rim whose feet are at the slant
/// `v`; its area is the cone's out to there. Cutting the top rim into arcs
/// draws the anchor toward it and round it.
#[test]
fn a_band_whose_top_rim_stands_off_reads_its_strip() {
    let (low, high) = (1.0, 2.0);
    for alpha in [0.05, STEEP, 0.78, 0.79, FLAT, 1.5] {
        let pose = Pose::home(alpha);
        let (s, c) = alpha.sin_cos();
        let area = PI * s * (high * high - low * low);
        for delta in [0.0, 1e-9, -3e-7, 5e-7] {
            let want = -TAU * delta * high * (high * s + 0.5 * delta * c);
            let off = [0.0, 0.0, -delta * s * 1e7, 0.0, 0.0, delta * c * 1e7];
            for arcs in [1u32, 2, 3, 7] {
                let step = TAU / f64::from(arcs);
                let top = (0..arcs)
                    .rev()
                    .map(|i| {
                        let from = f64::from(i) * step;
                        rim(pose, high, (from + step, from), off)
                    })
                    .collect();
                let foot = closed(vec![rim(pose, low, (0.0, TAU), [0.0; 6])], 0.0);
                let got = read(&pose.cone(Hold::Apex), &[foot, closed(top, 0.0)]);
                for (what, got, want) in [("flux", got.flux, want), ("area", got.area, area)] {
                    assert!(
                        (got - want).abs() <= 32.0 * f64::EPSILON * area,
                        "half angle {alpha}, top rim {delta:e} off in {arcs}: the {what} \
                         reads {got:e} against {want:e}"
                    );
                }
            }
        }
    }
}

/// **Sliding a boundary along the cone's normal moves the strip's term
/// alone**: a ruling of a wall slid out by `δ` leaves the area and moves the
/// flux about the world origin by the slid strip's own, which faces along
/// `−e′`, square to the ruling's azimuth, over its length of 1.
#[test]
fn a_ruling_slid_along_the_normal_moves_the_strip_alone() {
    let delta = 3e-7;
    for alpha in [0.05, STEEP, FLAT, 1.5] {
        let pose = Pose {
            apex: [0.4, -0.3, 0.2],
            ..Pose::home(alpha)
        };
        let (u0, u1) = (0.3, 1.4);
        let none = [0.0; 6];
        let slid = |delta: f64| {
            let edges = vec![
                rim(pose, 1.0, (u0, u1), none),
                line(pose, pose.on(1.0, u1, delta), pose.on(2.0, u1, delta), none),
                rim(pose, 2.0, (u1, u0), none),
                ruling(pose, u0, (2.0, 1.0), none),
            ];
            read(&pose.cone(Hold::Apex), &[closed(edges, 0.0)])
        };
        let (flat, slid) = (slid(0.0), slid(delta));
        let want = delta * (0.4 * u1.sin() + 0.3 * u1.cos());
        assert!(
            (slid.area - flat.area).abs() <= 1e-12,
            "half angle {alpha}: area {} to {}",
            flat.area,
            slid.area
        );
        assert!(
            (slid.flux - flat.flux - want).abs() <= 1e-12,
            "half angle {alpha}: flux moved by {:e} against {want:e}",
            slid.flux - flat.flux
        );
    }
}

/// **A frustum whose top rim is stored wide reads the solid its surfaces
/// bound**, to the second order in how wide: the rim stands `δ` over the top
/// plane and `δ` out from the cone's circle there.
#[test]
fn a_frustum_whose_top_rim_is_stored_wide_reads_the_solid_its_surfaces_bound() {
    let delta = 4e-7;
    let up = v3(0.0, 0.0, 1.0);
    let off = [0.0, 0.0, delta * 1e7, 0.0, 0.0, delta * 1e7];
    for alpha in [STEEP, FLAT] {
        for apex in [[0.0, 0.0, -1.0], [0.6, -2.0, 0.7]] {
            let pose = Pose {
                apex,
                ..Pose::home(alpha)
            };
            let (s, c) = alpha.sin_cos();
            let foot = |from, to| closed(vec![rim(pose, 1.0, (from, to), [0.0; 6])], 0.0);
            let head = |from, to| closed(vec![rim(pose, 2.0, (from, to), off)], 0.0);
            let wall = read(&pose.cone(Hold::Apex), &[foot(0.0, TAU), head(TAU, 0.0)]);
            let caps = [(1.0, foot(TAU, 0.0)), (2.0, head(0.0, TAU))].map(|(v, lp)| {
                planar_face(pose.at(0.0, 0.0, v * c), up, &[lp])
                    .unwrap()
                    .flux
            });
            let volume = (wall.flux + caps[0] + caps[1]) / 3.0;
            let want = PI / 3.0 * (8.0 - 1.0) * s * s * c;
            assert!(
                (volume - want).abs() <= 1e-11,
                "half angle {alpha}, apex {apex:?}: {volume}, off by {:e}",
                volume - want
            );
        }
    }
}

/// **The records' stored values, for `scripts/oracles/cone_strip_mpmath.py`**:
/// one `CONESTRIP` JSON line per record.
#[test]
#[ignore = "an oracle dump: cargo nextest run -p geom-brep --run-ignored only -E 'test(dump_for_the_cone_strip_oracle)' --no-capture"]
#[allow(clippy::disallowed_methods)]
fn dump_for_the_cone_strip_oracle() {
    let p = |p: Point3<f64>| format!("[{:?},{:?},{:?}]", p.x, p.y, p.z);
    let v = |v: Vec3<f64>| format!("[{:?},{:?},{:?}]", v.x, v.y, v.z);
    for face in faces() {
        let Surface::Cone(cone) = &face.surface else {
            unreachable!("every face here is a cone's")
        };
        let carrier = |c: &Curve3<f64>| match c {
            Curve3::Line(l) => format!("{{\"line\":{},\"dir\":{}}}", p(l.origin), v(l.dir.get())),
            Curve3::Circle(_) | Curve3::Ellipse(_) => {
                let k = c.conic().unwrap();
                let (a, b) = k.semi_axes();
                format!(
                    "{{\"centre\":{},\"axis\":{},\"u\":{},\"semi\":[{a:?},{b:?}]}}",
                    p(k.frame().origin()),
                    v(k.axis()),
                    v(k.frame().u_ref())
                )
            }
            _ => unreachable!("no other carrier here"),
        };
        let loops: Vec<String> = face
            .loops
            .iter()
            .map(|l| {
                let edges: Vec<String> = l
                    .iter()
                    .map(|e| {
                        let (a, b) = e.vertex_points().unwrap();
                        format!(
                            "{{\"on\":{},\"t0\":{:?},\"t1\":{:?},\"forward\":{},\"ends\":[{},{}]}}",
                            carrier(&e.carrier),
                            e.t0,
                            e.t1,
                            e.forward,
                            p(a),
                            p(b)
                        )
                    })
                    .collect();
                format!("[{}]", edges.join(","))
            })
            .collect();
        let (f, i) = (face.read(), face.interval());
        println!(
            "CONESTRIP {{\"name\":{:?},\"held\":{},\"axis\":{},\"radius\":{:?},\"slope\":{:?},\"loops\":[{}],\"flux\":{:?},\"area\":{:?},\"iflux\":[{:?},{:?}],\"iarea\":[{:?},{:?}]}}",
            face.name,
            p(cone.held_point()),
            v(cone.axis()),
            cone.radius(),
            cone.slope().get(),
            loops.join(","),
            f.flux,
            f.area,
            i.flux.lo(),
            i.flux.hi(),
            i.area.lo(),
            i.area.hi()
        );
    }
}
