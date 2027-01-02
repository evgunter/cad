//! **The count reading on demand against the count reading every place
//! first, over whole bodies**, and boxes against their members: rays
//! passed within a few bands of an L-shaped prism's and a cylinder's
//! vertices and edges, from outside, inside and beside them, at `f64` and
//! over a box of the body's stations.

use super::super::near_parallel_rows::{MIDDLE, Stations, ell, in_ell};
use super::*;
use crate::construction::{MefSite, MevSite};
use crate::side_reader::AIMED_ROWS;
use geom::Curve3;
use geom_brep::EdgeCurveSpec;
use test_utils::fuzz::{self, Rng};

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
        EdgeCurveSpec::arc_of_circle(geom_brep::StatedCurve::new(circle), T::zero(), T::tau())
            .unwrap()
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

/// What one ray came to: the side its reader takes from it, or the fault's
/// kind and its text.
type Came = Result<Strict, (&'static str, String)>;

/// A ray's fault, as its kind and its text.
fn text(f: RayFault<PointInSolidError>) -> (&'static str, String) {
    let kind = match f {
        RayFault::Graze => "graze",
        RayFault::Unread => "unread",
        RayFault::Unsettled => "unsettled",
        RayFault::InBand(_) => "in band",
        RayFault::Blocked(_) => "blocked",
        RayFault::Fatal(_) => "fatal",
    };
    (kind, format!("{f:?}"))
}

/// The count of the ray along `d` from `start` on its line through `q`, every
/// place read before it where `first`.
fn came<T: Decide + crate::props::AtRestPolicy, N: geom_core::decision::Names>(
    body: &Body<T>,
    (q, d, start): ([f64; 3], [f64; 3], f64),
    rows: RayRows<N>,
    first: bool,
    band: Band,
) -> Result<Option<Strict>, (&'static str, String)> {
    let [x, y, z] = q.map(T::from_f64);
    let q = Point3::new(x, y, z);
    let [x, y, z] = d.map(T::from_f64);
    let d = UnitVec3::along(Vec3::new(x, y, z));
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
    let mut crossings = ray_crossings(
        body,
        &RayFaces::every(&geos),
        (ball, d, T::from_f64(start)),
        band,
        rows,
    )
    .map_err(text)?;
    if first {
        crossings
            .read_every_place(|at, place| place.read(at, rows, band))
            .map_err(text)?;
    }
    let along = OnSurfaces::new(body, geom::Line { origin: q, dir: d });
    crossings
        .first_count_as(
            (rows.order(), &along),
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
    let d = UnitVec3::along(Vec3::new(d[0], d[1], d[2]));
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
    let passes = crate::census::line_passes(
        body,
        (&geom::Ray::new(q, d), ball.radius() * 2.0),
        body.edges().map(|(e, _)| e),
    )
    .into_iter()
    .map(|p| (p.faces, p.read))
    .filter(|p| p.1.gap < 100.0 * band.zero())
    .collect::<Vec<_>>();
    match ray_crossings(
        body,
        &RayFaces::every(&geos),
        (ball, d, 0.0),
        band,
        SCHEDULE_ROWS,
    ) {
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
    /// Members that read a side by a ray that says nothing over the box, and
    /// leaves nothing open there.
    unsaid: [usize; 2],
    /// The first refusals, to read.
    shown: Vec<String>,
}

fn kind(c: &Came) -> String {
    match c {
        Ok(side) => format!("Ok({side:?})"),
        Err((kind, _)) => (*kind).to_owned(),
    }
}

/// `body`, or the complement of its material where `without`.
fn posed<T: Decide>(body: Body<T>, without: bool) -> Body<T> {
    if without { body.reverted() } else { body }
}

/// What an aimed ray comes to whose count sums to nothing.
const NOTHING: &str = "nothing said";

/// Reads one ray, every place first or on demand.
///
/// **A count that sums to nothing says what its reader makes of it.** A
/// point's ray then joins its start to infinity, and reads the side there
/// ([`missed_side`]). An aimed one starts beyond the body, so it has said
/// nothing, and is set aside ([`crate::side_reader::side_at_infinity`]).
fn one_way<T: Decide + crate::props::AtRestPolicy>(
    body: &Body<T>,
    ray: ([f64; 3], [f64; 3], f64),
    schedule: bool,
    first: bool,
    band: Band,
) -> Came {
    if !schedule {
        let nothing = || (NOTHING, String::new());
        return came(body, ray, AIMED_ROWS, first, band)?.ok_or_else(nothing);
    }
    came(body, ray, SCHEDULE_ROWS, first, band)?.map_or_else(
        || {
            let sel = SolidFaces::of_body(body).expect("the faces select");
            missed_side(&sel, band, Tol::witness(), &QueryInfinity::new()).map_err(text)
        },
        Ok,
    )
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
                    if (side == Strict::In) != inside {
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

/// The band at the least ε a run admits, which these rows read by at any run's
/// own: a rounding over a slight angle passes the band only near it.
fn least_band() -> Band {
    Band::new(1.37e-12, 1.37e-11).unwrap()
}

/// **A ray along an edge is not counted before the end that it is in band
/// of**: through an edge's line at 5 to 5000 ε to it, 1 to 20 ε short of the
/// end that it runs toward, across the ray: in band of that end, or inside it,
/// where the edge is met and stands for its faces' crossings. The crossings of the edge's faces
/// and the place where the ray passes the edge each move along the ray by a
/// rounding over that angle, which can put a face's crossing first.
///
/// Red where the end waits at the place itself
/// ([`crate::census::RayPass::within`]).
#[test]
fn a_ray_along_an_edge_counts_no_face_before_the_end_it_is_in_band_of() {
    let band = least_band();
    let eps = band.zero();
    let mut rng = fuzz::start("along_an_edge");
    let [w, v, e, d, h] = MIDDLE;
    let body = ell(MIDDLE, LEVEL, Tol::witness());
    let ring = [[0.0, 0.0], [w, 0.0], [w, e], [v, e], [v, d], [0.0, d]];
    let edges = (0..6).flat_map(|k| {
        let ([x, y], [to_x, to_y]) = (ring[k], ring[(k + 1) % 6]);
        [
            ([x, y, 0.0], [to_x, to_y, 0.0]),
            ([x, y, h], [to_x, to_y, h]),
            ([x, y, 0.0], [x, y, h]),
        ]
    });
    let edges: Vec<_> = edges.collect();
    let vector = |p: [f64; 3]| Vec3::new(p[0], p[1], p[2]);
    let (mut answers, mut aside, mut wrong) = (0, 0, 0);
    for _ in 0..fuzz::scaled(6000) {
        let (mut from, mut to) = edges[rng.below(edges.len())];
        if rng.below(2) == 0 {
            core::mem::swap(&mut from, &mut to);
        }
        let along = (vector(to) - vector(from)).normalize();
        let across = along.cross(vector(unit(&mut rng))).normalize();
        let lean = rng.log_uniform(5.0, 5000.0) * eps;
        let ray = (along + across * lean).normalize();
        // The end stands `short` off the ray's line.
        let short = rng.range(1.0, 20.0) * eps;
        let at = vector(to) - along * (short / lean);
        let start = at - ray * rng.log_uniform(1e-2, 1e2);
        let q = [start.x, start.y, start.z];
        // Outside past a face's plane, or by the plate itself.
        let (inside, near) = in_ell(MIDDLE, LEVEL, q);
        let past = [w, d, h]
            .iter()
            .zip(q)
            .any(|(hi, x)| x < -20.0 * eps || x > hi + 20.0 * eps);
        if near < 20.0 * eps && !past {
            continue;
        }
        match one_way(&body, (q, [ray.x, ray.y, ray.z], 0.0), false, false, band) {
            Ok(side) if (side == Strict::In) == inside => answers += 1,
            Ok(side) => {
                wrong += 1;
                println!("WRONG {side:?} from {q:?} along {ray:?}, {lean:e} off the edge");
            }
            Err(_) => aside += 1,
        }
    }
    println!("{answers} answer, {aside} set aside, {wrong} wrong");
    assert!(answers > 0 && aside > 0, "{}", fuzz::replay());
    assert_eq!(wrong, 0, "{}", fuzz::replay());
}

/// Six rays that start outside the L and read `In` where the end waits at the
/// place itself: each is set aside, and its start read outside by the whole
/// door.
#[test]
fn six_rays_along_an_edge_that_a_bare_place_misread_read_no_side_inside() {
    let tol = Tol::witness();
    let band = least_band();
    let body = ell([1.0, 0.4, 0.5, 1.2, 1.0], LEVEL, tol);
    for (q, d) in [
        (
            [
                0.1247297953414321,
                1.2000000007349085,
                3.611970561069537e-10,
            ],
            [-1.0, -5.914713012649607e-9, -2.906997184990663e-9],
        ),
        (
            [
                1.0258872927375338,
                0.5000000000782531,
                9.177641646747574e-11,
            ],
            [-1.0, -1.3026332810282143e-10, -1.5277487897781704e-10],
        ),
        (
            [
                0.39999999996109564,
                -0.42542843092853544,
                1.0000000001255638,
            ],
            [2.4227056018367765e-11, 1.0, -7.819271095253162e-11],
        ),
        (
            [
                1.0000000014300163,
                -4.189195242821804,
                1.8929483089786843e-10,
            ],
            [-3.0633386821330527e-10, 1.0, -4.0550179220137006e-11],
        ),
        (
            [1.000000016274081, -126.9837833062098, 1.3816853412772271e-8],
            [-1.2773171721265217e-10, 1.0, -1.0844547375079176e-10],
        ),
        (
            [2.7366591108369858, 1.1999999994120085, 1.0000000002994336],
            [-1.0, 2.1645994830708557e-10, -1.1023181984977186e-10],
        ),
    ] {
        let read = one_way(&body, (q, d, 0.0), false, false, band);
        assert!(read.is_err(), "from {q:?} along {d:?}: {read:?}");
        let whole = point_in_solid(&body, Point3::new(q[0], q[1], q[2]), band, tol);
        assert_eq!(whole.unwrap(), SolidContainment::Out, "from {q:?}");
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
/// answers with nothing open, in either order of reading; and where it says
/// nothing with nothing open.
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
        if !frame.finish().escalations.is_empty() {
            continue;
        }
        match &boxed {
            Ok(_) => {}
            Err((NOTHING, _)) => {
                let says = |one| one_way(one, ray, schedule, first, band).is_ok();
                t.unsaid[k] += members.iter().filter(|one| says(one)).count();
                continue;
            }
            Err(_) => continue,
        }
        for member in members {
            t.beside[k] += 1;
            match one_way(member, ray, schedule, first, band) {
                Ok(side) => t.otherwise[k] += usize::from(Ok(side) != boxed),
                Err(why) => {
                    t.refused[k] += 1;
                    if t.shown.len() < 4 {
                        t.shown
                            .push(format!("first {first}, {ray:?}, box {boxed:?}: {why:?}"));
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
///
/// Every other pair of bodies is read as the complement of its material, whose
/// side at infinity is `In`. *Breaks if* a count that sums to nothing is taken
/// for `Out`.
#[test]
fn a_side_read_over_a_box_is_every_members() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let eps = band.zero();
    let mut rng = fuzz::start("on_demand_boxes");
    // Members for a ray that says nothing, so that a seed's rays stay.
    let mut aside = fuzz::Rng::from_seed(0xa51d);
    let (mut l, mut c) = (Tally::default(), Tally::default());
    for round in 0..fuzz::scaled(10) {
        let without = round % 2 == 1;
        let half = halves::<5>(&mut rng, eps);
        let turn = match rng.below(2) {
            0 => [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            _ => any_turn(&mut rng),
        };
        boxes(MIDDLE, half, |stations| {
            let body = posed(ell(stations, turn, tol), without);
            for k in 0..12 {
                let schedule = k % 3 != 0;
                let start = if schedule { 0.0 } else { -8.0 };
                let at = member(&mut rng, MIDDLE, half);
                let (at, beside) = on_ell(&mut rng, at, turn);
                let (q, d, _) = aimed(&mut rng, at, beside, eps);
                let from = core::array::from_fn(|k| q[k] + start * d[k]);
                let side = tally(&mut l, &body, (q, d, start), schedule, band);
                if matches!(side, Err((kind, _)) if kind != NOTHING) {
                    continue;
                }
                let drawn = if side.is_ok() { &mut rng } else { &mut aside };
                let members: Vec<_> = (0..4)
                    .map(|_| ell(member(drawn, MIDDLE, half), turn, tol))
                    .map(|one| posed(one, without))
                    .collect();
                read_members(&mut l, &body, &members, ((q, d, start), schedule), band);
                let Ok(side) = side else {
                    continue;
                };
                for _ in 0..12 {
                    let (inside, off) = in_ell(member(&mut rng, MIDDLE, half), turn, from);
                    if off > 20.0 * eps {
                        l.judged += 1;
                        l.wrong += usize::from((side == Strict::In) != (inside != without));
                    }
                }
            }
        });
        let half = halves::<2>(&mut rng, eps);
        let middle = [1.0, 0.9];
        boxes(middle, half, |[r, h]| {
            let body = posed(cylinder(r, h, tol), without);
            for k in 0..12 {
                let schedule = k % 3 != 0;
                let start = if schedule { 0.0 } else { -8.0 };
                let [mr, mh] = member(&mut rng, middle, half);
                let (at, beside) = on_drum(&mut rng, (mr, mh));
                let (q, d, _) = aimed(&mut rng, at, beside, eps);
                let from = core::array::from_fn(|k| q[k] + start * d[k]);
                let side = tally(&mut c, &body, (q, d, start), schedule, band);
                if matches!(side, Err((kind, _)) if kind != NOTHING) {
                    continue;
                }
                let drawn = if side.is_ok() { &mut rng } else { &mut aside };
                let members: Vec<_> = (0..4)
                    .map(|_| member(drawn, middle, half))
                    .map(|[r, h]| posed(cylinder(r, h, tol), without))
                    .collect();
                read_members(&mut c, &body, &members, ((q, d, start), schedule), band);
                let Ok(side) = side else {
                    continue;
                };
                for _ in 0..12 {
                    let [mr, mh] = member(&mut rng, middle, half);
                    let (inside, off) = in_drum((mr, mh), from);
                    if off > 20.0 * eps {
                        c.judged += 1;
                        c.wrong += usize::from((side == Strict::In) != (inside != without));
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
        // beside one may refuse, or answer another side, or any side where the
        // box's ray says nothing.
        assert!(t.beside[0] > 0, "{t:?} {}", fuzz::replay());
        assert_eq!(
            (t.otherwise, t.refused, t.unsaid),
            ([0; 2], [0; 2], [0; 2]),
            "{t:?} {}",
            fuzz::replay()
        );
        let sides = |k: &str| k.matches("Ok(").count();
        assert!(
            !t.kinds.keys().any(|k| sides(k) == 2),
            "two sides: {t:?} {}",
            fuzz::replay()
        );
    }
}

/// **A box orders what its member orders**: a ray that enters a drum a hair
/// inside its wall and leaves by its top, 20 mm either way. Each count turns
/// at the first of the two, over the drum and over its complement.
#[test]
fn a_box_orders_a_shallow_entry_and_a_wide_exit_as_its_member_does() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let q = [
        1.000_060_526_166_151,
        -0.000_174_418_696_686_181_34,
        -0.060_089_653_059_455_07,
    ];
    let d = [
        -0.000_304_442_154_653_577_9,
        0.000_877_312_920_544_579_5,
        0.999_999_568_818_414,
    ];
    let ray = (q, d, 0.0);
    for (without, side) in [(false, Strict::Out), (true, Strict::In)] {
        let member = posed(cylinder(1.0, 0.9, tol), without);
        let counted = came(&member, ray, SCHEDULE_ROWS, false, band);
        assert_eq!(counted, Ok(Some(side)));
        assert_eq!(one_way(&member, ray, true, false, band), Ok(side));
        boxes([1.0, 0.9], [0.0, 0.02], |[r, h]| {
            let over = posed(cylinder(r, h, tol), without);
            let frame = Bracket::open();
            let counted = came(&over, ray, SCHEDULE_ROWS, false, band);
            assert_eq!(counted, Ok(Some(side)));
            assert_eq!(one_way(&over, ray, true, false, band), Ok(side));
            assert!(frame.finish().escalations.is_empty());
        });
    }
}

/// The L as it is stated, not turned.
const LEVEL: Turn = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// An L a few ε thick, 12 to 40, and a box of its stations a few ε wide.
fn thin_plate(rng: &mut Rng, eps: f64) -> (Stations<f64>, Stations<f64>) {
    let mut middles = MIDDLE;
    let tall = [12.0, 14.0, 25.0, 40.0][rng.below(4)];
    middles[4] = tall * eps;
    let mut half = core::array::from_fn(|_| [0.0, 1.0, 4.0, 8.0][rng.below(4)] * eps);
    // Every member's side edges stand past the band.
    half[4] = half[4].min((tall - 11.0) * eps);
    (middles, half)
}

/// A point 0 to 14 ε either way off a corner of the L, and a direction out of
/// it, at a slight angle to a side's normal.
fn past_a_corner(rng: &mut Rng, [w, v, e, d, h]: Stations<f64>, eps: f64) -> [[f64; 3]; 2] {
    let ring = [[0.0, 0.0], [w, 0.0], [w, e], [v, e], [v, d], [0.0, d]];
    let corner = ring[rng.below(6)];
    let quarter = rng.below(4) as f64 * core::f64::consts::FRAC_PI_2;
    let lean = [0.0, 1e-3, 0.17, 0.17][rng.below(4)];
    let about = quarter + lean * rng.range(-1.0, 1.0);
    let up = lean * rng.range(-1.0, 1.0);
    let ray = Vec3::new(about.cos(), about.sin(), up).normalize();
    let mut off = || [2.0, 5.0, 9.0, 14.0][rng.below(4)] * rng.range(-1.0, 1.0) * eps;
    let at = [corner[0] + off(), corner[1] + off(), off()];
    let z = if rng.below(2) == 0 { h } else { 0.0 };
    [[at[0], at[1], at[2] + z], [ray.x, ray.y, ray.z]]
}

/// What `ray`, an aimed one, comes to over the L whose stations lie within
/// `half` of their places in `at`, with whether it leaves something open.
fn over_one(
    at: Stations<f64>,
    half: Stations<f64>,
    ray: ([f64; 3], [f64; 3], f64),
) -> (Came, bool) {
    let tol = Tol::witness();
    boxes(at, half, |stations| {
        let over = ell(stations, LEVEL, tol);
        let frame = Bracket::open();
        let read = one_way(&over, ray, false, false, Band::linear(tol).unwrap());
        (read, !frame.finish().escalations.is_empty())
    })
}

/// The L at `at` read at `f64`, as [`over_one`] reads a box of it.
fn at_one(at: Stations<f64>, ray: ([f64; 3], [f64; 3], f64)) -> Came {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    one_way(&ell(at, LEVEL, tol), ray, false, false, band)
}

/// A ray by the outer corner of a plate 25 ε thick, on whose place in `x` it
/// turns whether the corner stops it: at `2 ε` it does, and at `8 ε` not.
fn by_the_outer_corner(x: f64, eps: f64) -> (Stations<f64>, ([f64; 3], [f64; 3], f64)) {
    let at = [
        1.0 - 4.451_138_1 * eps,
        0.5 + 0.408_892_1 * eps,
        23.283_915_28 * eps,
    ];
    let d = [
        0.000_264_242_701_225_100_3,
        0.999_999_617_635_485_2,
        -0.000_833_609_428_090_835_6,
    ];
    ([1.0 + x * eps, 0.4, 0.5, 1.2, 25.0 * eps], (at, d, -8.0))
}

/// A ray by the inner corner of a plate 14 ε thick: its place off the corner
/// and its direction, the plate's stations' half widths, and a member's place
/// in them, all but the direction in ε.
type ByTheInnerCorner = ([f64; 3], [f64; 3], Stations<f64>, Stations<f64>);

/// **A box is not read past a corner that stops the ray at a member**: the
/// corner is in band of the ray there before the count turns, so the box must
/// not answer with nothing left open. Red where the waiting end leaves out
/// the crossings of its faces; at the second pose, of the second alone.
#[test]
fn a_box_is_not_read_past_a_corner_that_stops_a_member() {
    let eps = Tol::witness().eps();
    let mut poses = Vec::new();
    let inner: [ByTheInnerCorner; 2] = [
        (
            [1.196_832_5, -6.693_567_9, 15.130_964_2],
            [
                0.995_563_136_423_730_8,
                0.024_438_321_567_827_784,
                0.090_866_989_787_773_84,
            ],
            [8.0, 0.0, 1.0, 0.0, 3.0],
            [-3.933_723_6, 0.0, -1.0, 0.0, 3.0],
        ),
        (
            [8.354_954_9, -5.576_819_4, 14.969_328_7],
            [
                0.999_999_938_924_487_4,
                0.000_104_184_992_882_040_9,
                0.000_333_611_313_973_741_04,
            ],
            [4.0, 1.0, 4.0, 8.0, 0.0],
            [4.0, -0.400_731_8, -2.106_323_6, 8.0, 0.0],
        ),
    ];
    for ([x, y, z], d, half, off) in inner {
        let mut middle = MIDDLE;
        middle[4] = 14.0 * eps;
        let ray = ([0.4 + x * eps, 0.5 + y * eps, z * eps], d, -8.0);
        let member = core::array::from_fn(|k| middle[k] + off[k] * eps);
        poses.push((middle, half.map(|h| h * eps), member, ray));
    }
    let (middle, ray) = by_the_outer_corner(2.0, eps);
    let (stops, _) = by_the_outer_corner(0.0, eps);
    poses.push((middle, [2.0 * eps, 0.0, 0.0, 0.0, 0.0], stops, ray));
    for (middle, half, member, ray) in poses {
        let member = at_one(member, ray);
        assert!(member.is_err(), "{member:?} by {ray:?}");
        let (read, open) = over_one(middle, half, ray);
        assert!(read.is_err() || open, "{read:?} by {ray:?}");
    }
}

/// **A box as wide, clear of the same corner, reads as its member does**, with
/// nothing open: it is the member that the last box above holds, and no
/// caution of the walk's own, that keeps that box from answering.
#[test]
fn a_box_clear_of_the_same_corner_leaves_nothing_open() {
    let eps = Tol::witness().eps();
    let (middle, ray) = by_the_outer_corner(8.0, eps);
    let read = over_one(middle, [2.0 * eps, 0.0, 0.0, 0.0, 0.0], ray);
    assert_eq!(read, (at_one(middle, ray), false));
}

/// **One ray by a corner of a thin plate, read over a box, is every
/// member's**: no member beside a box that answers with nothing open
/// refuses, or reads another side.
///
/// Red where an edge's end waits where the ray passes the edge, and not as
/// near as the crossings a member stands the edge for: the box's count then
/// turns before a corner that a member's comes to.
#[test]
fn a_ray_by_a_thin_plates_corner_over_a_box_is_every_members() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let eps = band.zero();
    let mut rng = fuzz::start("on demand, a thin plate's corners");
    let mut t = Tally::default();
    for _ in 0..fuzz::scaled(25) {
        let (middles, half) = thin_plate(&mut rng, eps);
        boxes(middles, half, |stations| {
            let body = ell(stations, LEVEL, tol);
            let members: Vec<_> = (0..5)
                .map(|_| ell(member(&mut rng, middles, half), LEVEL, tol))
                .collect();
            for _ in 0..40 {
                let [at, d] = past_a_corner(&mut rng, middles, eps);
                read_members(&mut t, &body, &members, ((at, d, -8.0), false), band);
            }
        });
    }
    println!("{t:?}");
    assert!(t.beside[0] >= 150, "{t:?} {}", fuzz::replay());
    assert_eq!(
        (t.otherwise, t.refused),
        ([0; 2], [0; 2]),
        "{t:?} {}",
        fuzz::replay()
    );
}

/// **The whole walk by a corner of a thin plate, over a box, is every
/// member's**, the plate turned so that the schedule's first ray passes the
/// corner. A member whose first ray is set aside may still answer by a later
/// one, so this is what a leaf claims, and no row for where an edge's end
/// waits: it is green where the row above is red.
/// A member leaves its box's record too: the walk's holds one side, and
/// nothing of a ray.
#[test]
fn a_point_by_a_thin_plate_over_a_box_is_every_members() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let eps = band.zero();
    let mut rng = fuzz::start("on demand, points by a thin plate");
    let (mut clean, mut refuse, mut other, mut parted) = (0, 0, 0, 0);
    let mut shown = Vec::new();
    for _ in 0..fuzz::scaled(60) {
        let (middles, half) = thin_plate(&mut rng, eps);
        let [at, d] = past_a_corner(&mut rng, middles, eps);
        // `d` goes to the schedule's first direction, `x`.
        let k = Vec3::new(d[0], d[1], d[2]);
        let u = k.cross(Vec3::new(0.0, 0.0, 1.0)).normalize();
        let w = k.cross(u);
        let turn: Turn = [[k.x, k.y, k.z], [u.x, u.y, u.z], [w.x, w.y, w.z]];
        let at = turned(turn, at);
        let q = [at[0] - [1e-3, 0.3, 2.5][rng.below(3)], at[1], at[2]];
        boxes(middles, half, |stations| {
            let (side, log) = asked(&ell(stations, turn, tol), q, band);
            if side.is_err() || !log.escalations.is_empty() {
                return;
            }
            clean += 1;
            for _ in 0..5 {
                let one = ell(member(&mut rng, middles, half), turn, tol);
                let (own, own_log) = asked(&one, q, band);
                parted += usize::from(own == side && own_log.verdicts != log.verdicts);
                refuse += usize::from(own.is_err());
                other += usize::from(own.is_ok() && own != side);
                if own != side && shown.len() < 4 {
                    shown.push(format!("{side:?}, a member {own:?}, {middles:?} {half:?}"));
                }
            }
        });
    }
    println!("{clean} clean, {refuse} refuse, {other} otherwise, {parted} parted {shown:?}");
    assert!(clean >= 10, "{clean} clean {}", fuzz::replay());
    assert_eq!(
        (refuse, other, parted),
        (0, 0, 0),
        "{shown:?} {}",
        fuzz::replay()
    );
}
