//! **The count reading on demand against the count reading every place
//! first, over whole bodies**, and boxes against their members: rays
//! passed within a few bands of an L-shaped prism's and a cylinder's
//! vertices and edges, from outside, inside and beside them, at `f64` and
//! over a box of the body's stations.

use super::*;
use crate::construction::{MefSite, MevSite};
use crate::side_reader::AIMED_ROWS;
use crate::test_support_fixtures::prism_z;
use geom::Curve3;
use geom_brep::EdgeCurveSpec;
use test_utils::fuzz::{self, Rng};

/// The L's stations: its two widths, its two depths and its height.
type Stations<T> = [T; 5];

/// The middle of the stations' boxes.
const MIDDLE: Stations<f64> = [1.0, 0.4, 0.5, 1.2, 0.9];

/// The L-shaped prism `[0, w] × [0, d]` less `[v, w] × [e, d]`, `h` tall,
/// turned: every plane's normal is the middle member's own.
fn ell<T: Decide + crate::props::AtRestPolicy>(
    [w, v, e, d, h]: Stations<T>,
    turn: Turn,
    tol: Tol,
) -> Body<T> {
    let profile = [
        (0.0, 0.0),
        (3.0, 0.0),
        (3.0, 1.0),
        (1.0, 1.0),
        (1.0, 2.0),
        (0.0, 2.0),
    ];
    let x_at = |x: f64| {
        if x == 3.0 {
            w
        } else if x == 1.0 {
            v
        } else {
            T::zero()
        }
    };
    let y_at = |y: f64| {
        if y == 2.0 {
            d
        } else if y == 1.0 {
            e
        } else {
            T::zero()
        }
    };
    let vector = |v: Vec3<f64>| {
        let [x, y, z] = turned(turn, [v.x, v.y, v.z]).map(T::from_f64);
        Vec3::new(x, y, z)
    };
    let twin = prism_z::<f64>(&profile, 0.0, 1.0, tol).body;
    let mut body = Body::<T>::new();
    prism_ops(
        &mut body,
        &profile,
        (0.0, 1.0),
        |x, y, z| {
            let at = [x_at(x), y_at(y), if z == 1.0 { h } else { T::zero() }];
            let [x, y, z] = core::array::from_fn(|k| {
                let [a, b, c] = turn[k].map(T::from_f64);
                a * at[0] + b * at[1] + c * at[2]
            });
            Point3::new(x, y, z)
        },
        FaceGeometry::Declined,
        tol,
    );
    for (face, _) in twin.faces() {
        let Surface::Plane { frame, .. } = *twin.proven_face(face).expect_described() else {
            panic!("a prism's face is planar");
        };
        let corner = body.proven_face(face).edges()[0].ends[0];
        let origin = *body
            .get_vertex(corner)
            .and_then(|v| body.get_point(v.point))
            .expect("the turned prism shares the twin's keys");
        let frame = geom::Frame::new(origin, vector(frame.axis()), vector(frame.u_ref()));
        body.set_face_surface(
            face,
            FaceSurface::New {
                surface: Surface::Plane { frame },
                sense: geom_brep::FaceSense::ALONG,
            },
        )
        .expect("the face takes its plane");
    }
    body
}

/// The cylinder of `radius` about `z` over `[0, top]`, its wall seamed.
fn cylinder<T: Decide + crate::props::AtRestPolicy>(radius: T, top: T, tol: Tol) -> Body<T> {
    let (zero, one) = (T::zero(), T::one());
    let (x, z) = (Vec3::new(one, zero, zero), Vec3::new(zero, zero, one));
    let mut body = Body::<T>::new();
    let along = geom_brep::FaceSense::ALONG;
    let seed = body.mvfs(Point3::new(radius, zero, zero), along).unwrap();
    body.set_face_surface(
        seed.face,
        FaceSurface::New {
            surface: Surface::Cylinder {
                frame: geom::Frame::new(Point3::origin(), z, x),
                radius: geom::Radius::fixture(radius, tol),
            },
            sense: along,
        },
    )
    .unwrap();
    let rim = |at: T, axis: Vec3<T>| {
        let circle = Curve3::circle(
            Point3::new(zero, zero, at),
            axis,
            geom_core::Size::fixture(radius),
            x,
        );
        EdgeCurveSpec::arc_of_circle(circle, T::zero(), T::tau()).unwrap()
    };
    let cap = |at: T, normal: Vec3<T>| FaceSurface::New {
        surface: Surface::Plane {
            frame: geom::Frame::new(Point3::new(zero, zero, at), normal, x),
        },
        sense: along,
    };
    let bottom = body
        .mef(
            MefSite::Lone {
                r#loop: seed.r#loop,
            },
            rim(zero, z),
            cap(zero, z * -one),
            tol,
        )
        .unwrap();
    let seam = body
        .mev_line(
            MevSite::Fan {
                he1: bottom.he_plus,
                he2: bottom.he_plus,
            },
            Point3::new(radius, zero, top),
            tol,
        )
        .unwrap();
    body.mef(
        MefSite::Chords {
            he1: seam.he_minus,
            he2: seam.he_minus,
        },
        rim(top, z * -one),
        cap(top, z),
        tol,
    )
    .unwrap();
    body
}

/// What one ray came to: its side, or the fault's kind and its text.
type Came = Result<Option<Strict>, (&'static str, String)>;

/// The ray along `d` from `start` on its line through `q`, every place
/// read before the count where `first`.
fn came<T: Decide + crate::props::AtRestPolicy, N: geom_core::decision::Names>(
    body: &Body<T>,
    (q, d, start): ([f64; 3], [f64; 3], f64),
    rows: RayRows<N>,
    first: bool,
    band: Band,
) -> Came {
    let [x, y, z] = q.map(T::from_f64);
    let q = Point3::new(x, y, z);
    let [x, y, z] = d.map(T::from_f64);
    let d = UnitVec3::squared(Vec3::new(x, y, z));
    let sel = SolidFaces::of_body(body).expect("the faces select");
    let text = |f: RayFault<PointInSolidError>| {
        let kind = match f {
            RayFault::Graze => "graze",
            RayFault::Unread => "unread",
            RayFault::Unsettled => "unsettled",
            RayFault::InBand(_) => "in band",
            RayFault::Blocked(_) => "blocked",
            RayFault::Fatal(_) => "fatal",
        };
        (kind, format!("{f:?}"))
    };
    let geos: Vec<_> = sel
        .faces()
        .iter()
        .map(|&f| {
            (
                f,
                face_geo(body, f, &sel.charts, band).expect("a face the ray reads"),
            )
        })
        .collect();
    let ball = selection_ball(body, sel.faces(), q, band).expect("a ball");
    let mut crossings =
        ray_crossings(body, &geos, (ball, d, T::from_f64(start)), band, rows).map_err(text)?;
    if first {
        crossings
            .read_every_place(|at, place| place.read(at, rows, band))
            .map_err(text)?;
    }
    crossings
        .first_count_as(
            rows.order(),
            band,
            RayHit::count,
            |at, place| place.read(at, rows, band),
            |a, b| {
                a.pair_as(body, b, rows.order(), band).map_err(|f| {
                    f.map(|(face, diag, _)| PointInSolidError::Escalated { face, diag })
                })
            },
            |hits| {
                RayHit::unread(hits, |_, f, diag| PointInSolidError::Escalated {
                    face: f[1],
                    diag,
                })
            },
        )
        .map(|side| side.map(side_before))
        .map_err(text)
}

/// Every crossing and mark of a ray, and every place that waits on it.
fn explain(body: &Body<f64>, (q, d): ([f64; 3], [f64; 3]), band: Band) -> String {
    let q = Point3::new(q[0], q[1], q[2]);
    let d = UnitVec3::squared(Vec3::new(d[0], d[1], d[2]));
    let sel = SolidFaces::of_body(body).expect("the faces select");
    let geos: Vec<_> = sel
        .faces()
        .iter()
        .map(|&f| {
            (
                f,
                face_geo(body, f, &sel.charts, band).expect("a face the ray reads"),
            )
        })
        .collect();
    let ball = selection_ball(body, sel.faces(), q, band).expect("a ball");
    let whole = point_in_solid_faces(&sel, q, band, Tol::witness());
    let passes = crate::census::line_passes(body, (q, d, ball.radius() * 2.0), |_, _, _| true)
        .into_iter()
        .map(|p| (p.faces, p.gap, p.along, p.reach))
        .filter(|p| p.1[0] < 100.0 * band.zero())
        .collect::<Vec<_>>();
    match ray_crossings(body, &geos, (ball, d, 0.0), band, SCHEDULE_ROWS) {
        Ok(mut c) => {
            let before = format!("{:#?}", c.all());
            let _ = c.read_every_place(|at, place| place.read(at, SCHEDULE_ROWS, band));
            format!(
                "whole {whole:?}\n{before}\nevery place read: {:#?}\n{passes:#?}",
                c.all()
            )
        }
        Err(f) => format!("whole {whole:?}\n{f:?}\n{passes:#?}"),
    }
}

fn unit(rng: &mut Rng) -> [f64; 3] {
    loop {
        let v = [0; 3].map(|_| rng.range(-1.0, 1.0));
        let n = v.iter().map(|x| x * x).sum::<f64>().sqrt();
        if (0.1..=1.0).contains(&n) {
            return v.map(|x| x / n);
        }
    }
}

fn any_turn(rng: &mut Rng) -> Turn {
    let [a, b] = [unit(rng), unit(rng)];
    let k = Vec3::new(a[0], a[1], a[2]);
    let u = k.cross(Vec3::new(b[0], b[1], b[2])).normalize();
    let w = k.cross(u);
    [[k.x, u.x, w.x], [k.y, u.y, w.y], [k.z, u.z, w.z]]
}

/// A ray through a point some bands or a stretch off `at`, itself a point
/// of the body's boundary: along a drawn direction, or nearly along
/// `beside`, from a drawn distance before it.
fn aimed(rng: &mut Rng, at: [f64; 3], beside: [f64; 3], eps: f64) -> ([f64; 3], [f64; 3], f64) {
    let off = [0.0, 0.7, 5.0, 14.0, 60.0, 0.03 / eps][rng.below(6)] * eps;
    let (side, d) = (unit(rng), unit(rng));
    let lean = [1e-1, 1e-3, 1e-5][rng.below(3)];
    let d = if rng.below(4) == 0 {
        core::array::from_fn(|k| beside[k] + lean * d[k])
    } else {
        d
    };
    let n = d.iter().map(|x| x * x).sum::<f64>().sqrt();
    let d = d.map(|x| x / n);
    let back = [30.0 * eps, 1e-3, 0.3, 0.9, 3.0][rng.below(5)] * rng.range(0.5, 1.5);
    (
        core::array::from_fn(|k| at[k] + off * side[k] - back * d[k]),
        d,
        back,
    )
}

/// `q` against the L: inside, and how far from the nearest face's plane.
fn in_ell([w, v, e, d, h]: Stations<f64>, turn: Turn, q: [f64; 3]) -> (bool, f64) {
    let p: [f64; 3] =
        core::array::from_fn(|k| turn[0][k] * q[0] + turn[1][k] * q[1] + turn[2][k] * q[2]);
    let inside = p[2] > 0.0
        && p[2] < h
        && p[0] > 0.0
        && p[1] > 0.0
        && ((p[0] < w && p[1] < e) || (p[0] < v && p[1] < d));
    let off = [
        p[0],
        p[0] - w,
        p[0] - v,
        p[1],
        p[1] - e,
        p[1] - d,
        p[2],
        p[2] - h,
    ];
    (
        inside,
        off.into_iter().fold(f64::INFINITY, |m, x| m.min(x.abs())),
    )
}

fn in_drum((r, h): (f64, f64), q: [f64; 3]) -> (bool, f64) {
    let rho = q[0].hypot(q[1]);
    (
        rho < r && q[2] > 0.0 && q[2] < h,
        (rho - r).abs().min(q[2].abs()).min((q[2] - h).abs()),
    )
}

/// A point of the L's vertices or edges, and its edge's direction.
fn on_ell(rng: &mut Rng, [w, v, e, d, h]: Stations<f64>, turn: Turn) -> ([f64; 3], [f64; 3]) {
    let ring = [[0.0, 0.0], [w, 0.0], [w, e], [v, e], [v, d], [0.0, d]];
    let k = rng.below(6);
    let (a, b) = (ring[k], ring[(k + 1) % 6]);
    let x = if rng.below(2) == 0 { 0.0 } else { rng.unit() };
    let z = if rng.below(2) == 0 { h } else { 0.0 };
    let (p, t) = if rng.below(3) == 0 {
        ([a[0], a[1], x * h], [0.0, 0.0, 1.0])
    } else {
        (
            [a[0] + x * (b[0] - a[0]), a[1] + x * (b[1] - a[1]), z],
            [b[0] - a[0], b[1] - a[1], 0.0],
        )
    };
    (turned(turn, p), turned(turn, t))
}

/// A point of the cylinder's rims or seam, and the tangent there.
fn on_drum(rng: &mut Rng, (r, h): (f64, f64)) -> ([f64; 3], [f64; 3]) {
    let u = [0.0, 0.0, rng.range(0.0, core::f64::consts::TAU)][rng.below(3)];
    let (s, c) = u.sin_cos();
    match rng.below(4) {
        0 => ([r, 0.0, rng.unit() * h], [0.0, 0.0, 1.0]),
        k => ([r * c, r * s, if k == 1 { 0.0 } else { h }], [-s, c, 0.0]),
    }
}

#[derive(Debug, Default)]
struct Tally {
    rays: usize,
    answers: usize,
    apart: usize,
    kinds: std::collections::BTreeMap<String, usize>,
    texts: usize,
    wrong: usize,
    judged: usize,
    /// Members read by the same ray where the box answers and leaves
    /// nothing open: on demand, and with every place read first.
    beside: [usize; 2],
    /// Of those, the ones that answer another side.
    otherwise: [usize; 2],
    /// Of those, the ones that refuse.
    refused: [usize; 2],
    /// The first refusals, to read.
    shown: Vec<String>,
}

fn kind(c: &Came) -> String {
    match c {
        Ok(side) => format!("{side:?}"),
        Err((kind, _)) => (*kind).to_owned(),
    }
}

/// Reads one ray, every place first or on demand.
fn one_way<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    ray: ([f64; 3], [f64; 3], f64),
    schedule: bool,
    first: bool,
    band: Band,
) -> Came {
    if schedule {
        came(body, ray, SCHEDULE_ROWS, first, band)
    } else {
        came(body, ray, AIMED_ROWS, first, band)
    }
}

/// Reads one ray both ways, tallied against the truth.
fn tally<T: Decide + crate::props::AtRestPolicy>(
    t: &mut Tally,
    body: &Body<T>,
    ray: ([f64; 3], [f64; 3], f64),
    schedule: bool,
    band: Band,
) -> Came {
    let read = |first| one_way(body, ray, schedule, first, band);
    let (demand, first) = (read(false), read(true));
    t.rays += 1;
    t.answers += usize::from(demand.is_ok());
    if kind(&demand) != kind(&first) {
        t.apart += 1;
        *t.kinds
            .entry(format!("first {} / demand {}", kind(&first), kind(&demand)))
            .or_default() += 1;
    } else if demand != first {
        t.texts += 1;
    }
    demand
}

/// **At `f64` a count reading on demand comes to what the count reading
/// every place first comes to**, answer or fault, and no answer is wrong.
#[test]
fn a_bodys_rays_read_on_demand_what_they_read_first() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let eps = band.zero();
    let mut rng = fuzz::start("on_demand_bodies");
    let (mut l, mut c) = (Tally::default(), Tally::default());
    for _ in 0..fuzz::scaled(60) {
        let turn = any_turn(&mut rng);
        let stations = MIDDLE.map(|x| x + rng.range(-0.05, 0.05));
        let body = ell(stations, turn, tol);
        let drum = (rng.range(0.5, 1.5), rng.range(0.5, 1.5));
        let round = cylinder(drum.0, drum.1, tol);
        for k in 0..60 {
            let schedule = k % 3 != 0;
            for (t, body, truth, (at, beside)) in [
                (&mut l, &body, true, on_ell(&mut rng, stations, turn)),
                (&mut c, &round, false, on_drum(&mut rng, drum)),
            ] {
                let (q, d, _) = aimed(&mut rng, at, beside, eps);
                let start = if schedule { 0.0 } else { -8.0 };
                let from = core::array::from_fn(|k| q[k] + start * d[k]);
                let (inside, off) = if truth {
                    in_ell(stations, turn, from)
                } else {
                    in_drum(drum, from)
                };
                if off < 20.0 * eps {
                    continue;
                }
                let got = tally(t, body, (q, d, start), schedule, band);
                if let Ok(side) = got {
                    t.judged += 1;
                    if (side == Some(Strict::In)) != inside {
                        t.wrong += 1;
                        let places = if truth {
                            format!("{stations:?} {turn:?}")
                        } else {
                            format!("{drum:?}")
                        };
                        println!("WRONG {side:?} from {q:?} along {d:?} start {start}: {places}");
                        if schedule {
                            println!("{}", explain(body, (q, d), band));
                        }
                    }
                }
            }
        }
    }
    println!("L {l:?}\ncylinder {c:?}");
    for t in [l, c] {
        assert!(t.answers * 4 > t.rays, "{t:?} {}", fuzz::replay());
        assert_eq!((t.apart, t.wrong), (0, 0), "{t:?} {}", fuzz::replay());
    }
}

/// Runs `read` with a box over each of `middles`, `half` either way.
fn boxes<const N: usize, R>(
    middles: [f64; N],
    half: [f64; N],
    read: impl FnOnce([Boxed; N]) -> R,
) -> R {
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    geom_core::sym::with_session_rules(budget, SymRules::shipped(), || {
        read(core::array::from_fn(|k| {
            let (lo, hi) = (middles[k] - half[k], middles[k] + half[k]);
            if half[k] == 0.0 {
                return Boxed::from_f64(middles[k]);
            }
            let symbol = ParamSymbol::new(test_utils::symbol_id(["a", "b", "c", "d", "e"][k]));
            Sym::param_over(symbol, Interval::from_bounds(lo, hi), lo, hi)
        }))
    })
    .0
}

fn member<const N: usize>(rng: &mut Rng, middles: [f64; N], half: [f64; N]) -> [f64; N] {
    core::array::from_fn(|k| middles[k] + half[k] * [-1.0, 1.0, rng.range(-1.0, 1.0)][rng.below(3)])
}

fn halves<const N: usize>(rng: &mut Rng, eps: f64) -> [f64; N] {
    core::array::from_fn(|_| [0.0, 0.0, 3.0 * eps, 40.0 * eps, 1e-3, 0.02, 0.08][rng.below(7)])
}

/// Reads `ray` at `member`, at `f64`, where the count over the box `over`
/// answers with nothing open, in either order of reading.
fn read_members<T: Decide + crate::props::AtRestPolicy>(
    t: &mut Tally,
    over: &Body<T>,
    members: &[Body<f64>],
    (ray, schedule): (([f64; 3], [f64; 3], f64), bool),
    band: Band,
) {
    for (k, first) in [false, true].into_iter().enumerate() {
        let frame = Bracket::open();
        let boxed = one_way(over, ray, schedule, first, band);
        if boxed.is_err() || !frame.finish().escalations.is_empty() {
            continue;
        }
        for member in members {
            t.beside[k] += 1;
            match one_way(member, ray, schedule, first, band) {
                Ok(side) => t.otherwise[k] += usize::from(Ok(side) != boxed),
                Err(why) => {
                    t.refused[k] += 1;
                    if t.shown.len() < 4 {
                        t.shown
                            .push(format!("first {first}, box {boxed:?}: {why:?}"));
                    }
                }
            }
        }
    }
}

/// **A side read over a box is every member's**, a ray passed by a vertex
/// or an edge at some member included; and it is the side the count
/// reading every place first reads, where that reads one.
/// Members are held to the body's exact side, and beside a box that leaves
/// nothing open to their own reading by the same ray, a refusal counted.
#[test]
fn a_side_read_over_a_box_is_every_members() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let eps = band.zero();
    let mut rng = fuzz::start("on_demand_boxes");
    let (mut l, mut c) = (Tally::default(), Tally::default());
    for _ in 0..fuzz::scaled(10) {
        let half = halves::<5>(&mut rng, eps);
        let turn = match rng.below(2) {
            0 => [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            _ => any_turn(&mut rng),
        };
        boxes(MIDDLE, half, |stations| {
            let body = ell(stations, turn, tol);
            for k in 0..12 {
                let schedule = k % 3 != 0;
                let start = if schedule { 0.0 } else { -8.0 };
                let at = member(&mut rng, MIDDLE, half);
                let (at, beside) = on_ell(&mut rng, at, turn);
                let (q, d, _) = aimed(&mut rng, at, beside, eps);
                let from = core::array::from_fn(|k| q[k] + start * d[k]);
                let Ok(side) = tally(&mut l, &body, (q, d, start), schedule, band) else {
                    continue;
                };
                let members: Vec<_> = (0..4)
                    .map(|_| ell(member(&mut rng, MIDDLE, half), turn, tol))
                    .collect();
                read_members(&mut l, &body, &members, ((q, d, start), schedule), band);
                for _ in 0..12 {
                    let (inside, off) = in_ell(member(&mut rng, MIDDLE, half), turn, from);
                    if off > 20.0 * eps {
                        l.judged += 1;
                        l.wrong += usize::from((side == Some(Strict::In)) != inside);
                    }
                }
            }
        });
        let half = halves::<2>(&mut rng, eps);
        let middle = [1.0, 0.9];
        boxes(middle, half, |[r, h]| {
            let body = cylinder(r, h, tol);
            for k in 0..12 {
                let schedule = k % 3 != 0;
                let start = if schedule { 0.0 } else { -8.0 };
                let [mr, mh] = member(&mut rng, middle, half);
                let (at, beside) = on_drum(&mut rng, (mr, mh));
                let (q, d, _) = aimed(&mut rng, at, beside, eps);
                let from = core::array::from_fn(|k| q[k] + start * d[k]);
                let Ok(side) = tally(&mut c, &body, (q, d, start), schedule, band) else {
                    continue;
                };
                let members: Vec<_> = (0..4)
                    .map(|_| member(&mut rng, middle, half))
                    .map(|[r, h]| cylinder(r, h, tol))
                    .collect();
                read_members(&mut c, &body, &members, ((q, d, start), schedule), band);
                for _ in 0..12 {
                    let [mr, mh] = member(&mut rng, middle, half);
                    let (inside, off) = in_drum((mr, mh), from);
                    if off > 20.0 * eps {
                        c.judged += 1;
                        c.wrong += usize::from((side == Some(Strict::In)) != inside);
                    }
                }
            }
        });
    }
    println!("L {l:?}\ncylinder {c:?}");
    for t in [l, c] {
        assert!(t.judged > 0, "{t:?} {}", fuzz::replay());
        assert_eq!(t.wrong, 0, "{t:?} {}", fuzz::replay());
        // A leaf certifies on a box that leaves nothing open, so no member
        // beside one may refuse, or answer another side.
        assert!(t.beside[0] > 0, "{t:?} {}", fuzz::replay());
        assert_eq!(
            (t.otherwise, t.refused),
            ([0; 2], [0; 2]),
            "{t:?} {}",
            fuzz::replay()
        );
        let sides = |k: &str| k.matches("Some(").count() + k.matches("None").count();
        assert!(
            !t.kinds.keys().any(|k| sides(k) == 2),
            "two sides: {t:?} {}",
            fuzz::replay()
        );
    }
}
