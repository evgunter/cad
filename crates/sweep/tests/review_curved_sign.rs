//! **Rays beside curved edges, turned any way**: against the truth, and
//! boxes of them against their members. Where a box's ray answers with
//! nothing undecided on its record, each member answers the same side and
//! leaves nothing undecided, and a member that refuses counts against it. The
//! whole question of a point, asked so that its first ray runs at the aim,
//! holds each member to its side.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::k_stats::Bracket;
use geom_core::{Band, Interval, Point2, Point3, Real, Sign, Tol, Vec3};
use sweep::test_support::{finished, prism, prism_on, revolved_about_y_at, sketch_from_axes};
use topo::Body;

const BODIES: [&str; 15] = [
    "cylinder",
    "rounded block",
    "concave wall",
    "coin 14ε",
    "capped cone",
    "cap of a ball",
    "waisted",
    "half disc",
    "cylinder cut at 70°",
    "cylinder cut at 40°",
    "bore",
    "tube 25ε",
    "tube 12ε",
    "thin lens",
    "lens to a point",
];

/// The body `which`, its height and its radius scaled by `h` and `r`.
fn body<T: topo::AtRestPolicy + geom_core::Bounds>(
    which: usize,
    h: T,
    r: T,
    tol: Tol,
) -> Option<Body<T>>
where
    T::Finished: topo::FinishedBody<Scalar = T>,
{
    let c = T::from_f64;
    let v = |x: T, y: T, b: f64| (Point2::new(x, y), c(b));
    let quarter = (core::f64::consts::PI / 8.0).tan();
    let z = T::zero();
    let full = sweep::Revolution::Full;
    let build = || match which {
        0 => prism(vec![v(r * c(0.5), z, 1.0), v(-r * c(0.5), z, 1.0)], h, tol),
        3 => prism(
            vec![v(r * c(0.5), z, 1.0), v(-r * c(0.5), z, 1.0)],
            h * c(14.0 * tol.eps()),
            tol,
        ),
        7 => prism(vec![v(r * c(0.5), z, 1.0), v(-r * c(0.5), z, 0.0)], h, tol),
        1 => prism(
            vec![
                v(z, z, 0.0),
                v(r, z, 0.0),
                v(r, c(0.8), quarter),
                v(r - c(0.2), c(1.0), 0.0),
                v(z, c(1.0), 0.0),
            ],
            h,
            tol,
        ),
        2 => prism(
            vec![
                v(z, z, 0.0),
                v(r, z, 0.0),
                v(r, c(1.0), -0.4),
                v(z, c(1.0), 0.0),
            ],
            h,
            tol,
        ),
        4 => revolved_about_y_at(
            vec![v(z, z, 0.0), v(r, z, 0.0), v(c(0.3), h, 0.0), v(z, h, 0.0)],
            full,
            tol,
        ),
        8 | 9 => {
            let (sin, cos) = if which == 8 { 70.0f64 } else { 40.0 }
                .to_radians()
                .sin_cos();
            let rod = prism(
                vec![v(r * c(0.5), z, 1.0), v(-r * c(0.5), z, 1.0)],
                h * c(4.0),
                tol,
            );
            let plane = sketch_from_axes(
                Point3::new(z, z, c(2.0)),
                Vec3::new(z, c(1.0), z),
                Vec3::new(-c(cos), z, c(sin)),
                tol,
            );
            let square = [(-6.0, -6.0), (6.0, -6.0), (6.0, 6.0), (-6.0, 6.0)]
                .map(|(x, y)| v(c(x), c(y), 0.0));
            let tool = prism_on(plane, square.to_vec(), c(8.0), tol);
            let (rod, tool) = (
                finished("the rod", rod, tol),
                finished("the tool", tool, tol),
            );
            let cut = topo::subtract(&rod, &tool, tol).expect("the cut");
            topo::FinishedBody::into_body(cut.body().expect("a body").body.clone())
        }
        10 => revolved_about_y_at(
            vec![
                v(c(0.3), z, 0.0),
                v(r, z, 0.0),
                v(r, h, 0.0),
                v(c(0.3), h, 0.0),
            ],
            full,
            tol,
        ),
        11 | 12 => {
            let wall = c(if which == 11 { 25.0 } else { 12.0 } * tol.eps());
            revolved_about_y_at(
                vec![
                    v(r, z, 0.0),
                    v(r + wall, z, 0.0),
                    v(r + wall, h, 0.0),
                    v(r, h, 0.0),
                ],
                full,
                tol,
            )
        }
        13 => prism(vec![v(z, z, 0.02), v(r, z, 0.02)], h, tol),
        14 => prism(vec![v(z, z, 0.5), v(r, z, -0.49)], h, tol),
        5 => revolved_about_y_at(vec![v(z, z, 0.0), v(r, z, 0.3), v(z, h, 0.0)], full, tol),
        _ => revolved_about_y_at(
            vec![
                v(z, z, 0.0),
                v(r, z, 0.0),
                v(c(0.5), h * c(0.5), 0.0),
                v(r, h, 0.0),
                v(z, h, 0.0),
            ],
            full,
            tol,
        ),
    };
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(build)).ok()
}

struct Read {
    side: Option<bool>,
    verdicts: Vec<(geom_core::Predicate, Sign)>,
    open: Vec<String>,
    says: String,
}

/// What the ray through `aim` along `along` reads.
fn read<T: geom_brep::ScalarLanes>(
    body: &Body<T>,
    face: topo::FaceKey,
    aim: Point3<T>,
    along: Vec3<f64>,
    band: Band,
) -> Read {
    let along = [along.x, along.y, along.z].map(T::from_f64);
    let along = Vec3::new(along[0], along[1], along[2]);
    logged(|| topo::test_support::ray_along(body, face, aim, along, band))
}

/// What a ray's report `says`, with what it leaves on the record.
fn logged(says: impl FnOnce() -> String) -> Read {
    let frame = Bracket::open();
    let says = says();
    let log = frame.finish();
    Read {
        side: if says.contains("Side(In)") {
            Some(true)
        } else {
            says.contains("Side(Out)").then_some(false)
        },
        verdicts: log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect(),
        open: log
            .escalations
            .iter()
            .map(|e| format!("{:?}", e.source.predicate))
            .collect(),
        says,
    }
}

/// The whole question about the point [`BACK`] before `aim`
/// ([`topo::point_in_solid`]), read as [`read`] reads one ray.
fn whole<T: geom_brep::ScalarLanes + topo::AtRestPolicy>(
    body: &Body<T>,
    aim: Point3<T>,
    band: Band,
) -> Read {
    let q = aim - Vec3::unit_x() * T::from_f64(BACK);
    let frame = Bracket::open();
    let says = topo::point_in_solid(body, q, band, Tol::witness());
    let log = frame.finish();
    Read {
        side: match says {
            Ok(topo::SolidContainment::In) => Some(true),
            Ok(topo::SolidContainment::Out) => Some(false),
            _ => None,
        },
        verdicts: log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect(),
        open: log
            .escalations
            .iter()
            .map(|e| format!("{:?}", e.source.predicate))
            .collect(),
        says: format!("{says:?}"),
    }
}

/// How far before an aim [`whole`] is asked, along `x`, which a point's walk
/// casts its first ray along: so that ray runs at the aim.
const BACK: f64 = 0.25;

/// How the boxes of a draw are aimed about an edge's frame `f`.
#[derive(Clone, Copy)]
enum Aims {
    /// Up to 18 ε off, at any angle, and boxes as wide.
    Any,
    /// Within ε of the edge, its faces' crossings 8 to 13 ε along the ray
    /// from there: shallow to both.
    Shallow,
    /// Within K·ε of the edge, at a sine of 1e-5 to 1e-1 to it.
    Slight,
    /// Within K·ε of the edge or of the line it goes on by, up to 20 ε before
    /// or past one of its ends, at a sine of 1e-3 to 1.
    End,
}

/// A box of an aim: where, along what, which way the ray runs, and whether
/// the box moves the aim into the face or off it.
struct Aimed {
    at: Point3<f64>,
    span: (f64, f64),
    along: Vec3<f64>,
    ray: Vec3<f64>,
}

fn aimed(
    aims: Aims,
    f: &topo::test_support::EdgeFrame,
    rnd: &mut impl FnMut() -> f64,
    eps: f64,
) -> Aimed {
    let tau = f.normal.cross(f.into);
    let along = if rnd() < 0.5 { f.into } else { f.normal };
    match aims {
        Aims::Any => {
            let mut end = || {
                let e =
                    [0.0, 1.0, 5.0, 10.0, 13.0, 18.0][(rnd() * 6.0) as usize] + (rnd() - 0.5) * 2.0;
                (if rnd() < 0.5 { -e } else { e }) * eps
            };
            let (a, b, fixed) = (end(), end(), end());
            let ray = match (rnd() * 4.0) as usize {
                0 => f.normal,
                1 => Vec3::new(rnd() - 0.5, rnd() - 0.5, rnd() - 0.5),
                2 => f.normal + tau * (4.0 * (rnd() - 0.5)),
                _ => f.into + f.normal * (0.2 * (rnd() - 0.5)) + tau * (rnd() - 0.5),
            };
            Aimed {
                at: f.point + f.normal * (if rnd() < 0.5 { fixed } else { 0.0 }),
                span: (a.min(b), a.max(b)),
                along,
                ray: ray.normalize(),
            }
        }
        Aims::End => {
            let mut off = |most: f64| most * (2.0 * rnd() - 1.0) * eps;
            let (a, b, past, half) = (off(9.0), off(9.0), off(20.0), off(1.0));
            let sine = 10f64.powf(-3.0 * rnd());
            let turn = core::f64::consts::TAU * rnd();
            let square = f.normal * turn.cos() + f.into * turn.sin();
            // The box moves the aim along the edge, as often as off it.
            let along = if rnd() < 0.5 { tau } else { along };
            Aimed {
                at: f.point + f.normal * a + f.into * b + tau * past,
                span: (-half.abs(), half.abs()),
                along,
                ray: (tau * (1.0 - sine * sine).sqrt() + square * sine).normalize(),
            }
        }
        Aims::Slight => {
            let mut off = || (18.0 * rnd() - 9.0) * eps;
            let (a, b) = (off(), off());
            let sine = 10f64.powf(-1.0 - 4.0 * rnd());
            let turn = core::f64::consts::TAU * rnd();
            let half = eps * 10f64.powf(1.0 - 5.0 * rnd());
            Aimed {
                at: f.point + f.normal * a + f.into * b,
                span: (-half, half),
                along,
                ray: (tau + (f.normal * turn.cos() + f.into * turn.sin()) * sine).normalize(),
            }
        }
        Aims::Shallow => {
            let mut sign = |x: f64| if rnd() < 0.5 { -x } else { x };
            let (sa, sb, sc, sd) = (sign(1.0), sign(1.0), sign(1.0), sign(1.0));
            let (a, b) = (
                sa * (0.15 + 0.65 * rnd()) * eps,
                sb * (0.15 + 0.65 * rnd()) * eps,
            );
            let (from, to) = (
                sc * (8.0 + 5.0 * rnd()) * eps,
                sd * (8.0 + 5.0 * rnd()) * eps,
            );
            let half = eps * 10f64.powf(-0.5 - 1.7 * rnd());
            Aimed {
                at: f.point + f.normal * a + f.into * b,
                span: (-half, half),
                along,
                ray: (tau + f.normal * (a / from) + f.into * (b / to)).normalize(),
            }
        }
    }
}

/// A seeded generator of numbers in `[0, 1)`.
fn numbers(seed: u64) -> impl FnMut() -> f64 {
    let mut x = 0x9E37_79B9_7F4A_7C15 ^ seed;
    move || {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        (x >> 11) as f64 / (1u64 << 53) as f64
    }
}

/// `draws` boxes about each body's edges: how many rays answer with nothing
/// open, how many whole questions a leaf would certify, and each member of
/// those that answers another side or refuses, or of one ray leaves something
/// open. One ray's own verdicts are not compared, since no leaf holds them
/// (`review_band_rays`). A whole question's member may leave a reading open that
/// its box decides, on main too, which is counted and printed
/// (`work/attempts/a-certified-points-member-leaves-a-reading-open.md`).
fn boxes_against_members(aims: Aims, draws: usize) -> ([usize; 2], Vec<String>) {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let eps = tol.eps();
    let iv = <Interval as Real>::from_f64;
    let of_body = move |which: usize| {
        let mut rnd = numbers(which as u64 * 7919 + 13);
        let (mut certified, mut parted, mut bad) = ([0; 2], 0, Vec::new());
        let at = body::<f64>(which, 1.0, 1.0, tol).expect("the f64 body");
        let Some(boxed) = body::<Interval>(which, iv(1.0), iv(1.0), tol) else {
            return (certified, bad);
        };
        for _ in 0..draws {
            let near_end = rnd() < 0.4;
            let fraction = match aims {
                Aims::End => f64::from(u8::from(rnd() < 0.5)),
                _ if near_end => 0.03 * rnd() * rnd(),
                _ => rnd(),
            };
            let frames = topo::test_support::edge_frames(&at, &[fraction], band);
            let f = &frames[(rnd() * frames.len() as f64) as usize];
            let Aimed {
                at: q,
                span: (lo, hi),
                along,
                ray,
            } = aimed(aims, f, &mut rnd, eps);
            let k = |v: Vec3<f64>| Vec3::new(iv(v.x), iv(v.y), iv(v.z));
            let aim =
                Point3::new(iv(q.x), iv(q.y), iv(q.z)) + k(along) * Interval::from_bounds(lo, hi);
            let member = |g: f64| q + along * (lo + g * (hi - lo));
            let mut against = |over: Read, asked: usize, one: &dyn Fn(f64) -> Read| {
                if over.side.is_none() || !over.open.is_empty() {
                    return;
                }
                // A leaf certifies where its middle leaves the box's record.
                let middle = one(0.5);
                let certifies = middle.open.is_empty() && middle.verdicts == over.verdicts;
                certified[asked] += usize::from(asked == 0 || certifies);
                let mut leaves = false;
                for g in [0.5, 0.0, 1.0, 0.07, 0.31, 0.77, 0.93] {
                    let m = one(g);
                    leaves |= !m.open.is_empty() || m.verdicts != over.verdicts;
                    if m.side == over.side && (asked == 1 || m.open.is_empty()) {
                        continue;
                    }
                    bad.push(format!(
                        "{} {} [{:.3}, {:.3}] ε at {g}, asked {asked}, along {ray:?} by {along:?} from {q:?}: {:?} for {:?}, open {:?}, {}",
                        BODIES[which], f.label, lo / eps, hi / eps, m.side, over.side, m.open,
                        m.says.chars().take(200).collect::<String>()
                    ));
                }
                parted += usize::from(asked == 1 && certifies && leaves);
            };
            against(read(&boxed, f.face, aim, ray, band), 0, &|g| {
                read(&at, f.face, member(g), ray, band)
            });
            against(whole(&boxed, aim, band), 1, &|g| {
                whole(&at, member(g), band)
            });
        }
        println!(
            "{}: {parted} of {} whole questions part from a member's record",
            BODIES[which], certified[1]
        );
        (certified, bad)
    };
    std::thread::scope(|s| {
        let jobs: Vec<_> = (0..BODIES.len())
            .map(|which| s.spawn(move || of_body(which)))
            .collect();
        jobs.into_iter().map(|j| j.join().unwrap()).fold(
            ([0; 2], Vec::new()),
            |(n, mut all), (m, bad)| {
                all.extend(bad);
                ([n[0] + m[0], n[1] + m[1]], all)
            },
        )
    })
}

#[track_caller]
fn agrees((certified, bad): ([usize; 2], Vec<String>), least: usize) {
    assert!(
        certified.iter().all(|&n| n >= least),
        "{certified:?} certified, one ray and whole"
    );
    assert!(
        bad.is_empty(),
        "{} beside {certified:?}: {:#?}",
        bad.len(),
        &bad[..bad.len().min(4)]
    );
}

/// **A ray's box holds its members, wherever it is aimed about an edge.**
#[test]
fn a_box_of_rays_beside_a_curved_edge_holds_its_members() {
    let draws = test_utils::fuzz::scaled(1200) as usize;
    agrees(boxes_against_members(Aims::Any, draws), 2000);
}

/// **The same where the ray is shallow to both faces and within ε of their
/// edge**, so that its crossings of them lie about K·ε along it. Red where
/// the nearest place is sought by alternating feet, which stop short, and
/// where the box takes its middle's advance alone.
#[test]
fn a_box_of_rays_shallow_to_a_curved_edge_holds_its_members() {
    let draws = test_utils::fuzz::scaled(800) as usize;
    agrees(boxes_against_members(Aims::Shallow, draws), 3000);
}

/// **The same at a sine of 1e-5 to 1e-1 to the edge.** Rounding leaves the
/// place where such a ray passes nearest open by up to thousands of ε. Red
/// where the search asks for that place to a share of ε: members then settle
/// nowhere where their box does.
#[test]
fn a_box_of_rays_at_a_slight_sine_to_a_curved_edge_holds_its_members() {
    let draws = test_utils::fuzz::scaled(1500) as usize;
    agrees(boxes_against_members(Aims::Slight, draws), 500);
}

/// **The same about an edge's ends**, to 20 ε before and past one: past it, a
/// ray in band of the curve that the edge goes on by is not in band of the edge.
#[test]
fn a_box_of_rays_about_an_edges_end_holds_its_members() {
    let draws = test_utils::fuzz::scaled(1500) as usize;
    agrees(boxes_against_members(Aims::End, draws), 500);
}

/// The crossings of the ray from `q` along `ray`, started at advance
/// `start`, each its span and its count: `None` where the ray refuses or
/// meets a place it reads nothing at.
fn counted(
    at: &Body<f64>,
    face: topo::FaceKey,
    (q, ray, start): (Point3<f64>, Vec3<f64>, f64),
    band: Band,
) -> Option<Vec<(f64, f64, i32)>> {
    let ray = geom::Ray::starting(q, geom::stated_direction(ray), start);
    let hits = topo::test_support::ray_counts(at, face, &ray, band, (0, false)).ok()?;
    let mut hits = hits
        .into_iter()
        .map(|(from, to, count, unread)| (!unread).then_some((from, to, count)))
        .collect::<Option<Vec<_>>>()?;
    hits.sort_by(|a, b| a.0.total_cmp(&b.0));
    Some(hits)
}

/// **A ray about a curved edge is outside a solid or inside it, and nothing
/// else, all along**: from far outside, its running count is 0 or −1 at every
/// gap between its crossings and ends at 0; and started within 60 ε of the
/// edge, between where it passes the edge and where it crosses the faces, its
/// count is what the side of its start asks, read by the point's own rays.
///
/// Aims about ε, about K·ε and to 40 ε from the edge both ways, at slopes to
/// its two faces from 1e-6 to 1, a third of them about its ends. The tubes
/// and lenses have a second edge a few bands off, or thin to nothing at one.
/// It says nothing of the ball, whose every ray refuses.
///
/// Red where an edge counts one face's share, and where it is given every
/// crossing of its faces, those that another met edge claims and the farther
/// of two among them. Given every crossing but those, it stays green: beside
/// an edge the mean of the two signs is the count whichever side of it the
/// ray passes.
#[test]
fn a_ray_about_a_curved_edge_counts_as_a_solids_does() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let eps = tol.eps();
    let draws = test_utils::fuzz::scaled(1500);
    let of_body = |which: usize| {
        let mut rnd = numbers(which as u64 * 104_729 + 7);
        let at = body::<f64>(which, 1.0, 1.0, tol).expect("the f64 body");
        let (mut whole, mut begun, mut bad) = (0, 0, Vec::new());
        for _ in 0..draws {
            let fraction = if rnd() < 0.3 { 1e-6 * rnd() } else { rnd() };
            let frames = topo::test_support::edge_frames(&at, &[fraction], band);
            let f = &frames[(rnd() * frames.len() as f64) as usize];
            let mut far = || {
                let k = match (rnd() * 4.0) as usize {
                    0 => 1.0 + 0.4 * (rnd() - 0.5),
                    1 => 10.0 + 2.0 * (rnd() - 0.5),
                    2 => 14.0 * rnd(),
                    _ => 40.0 * rnd(),
                };
                (if rnd() < 0.5 { -k } else { k }) * eps
            };
            let (a, b) = (far(), far());
            let mut slope = || {
                let s = 10f64.powf(-6.0 * rnd());
                if rnd() < 0.5 { -s } else { s }
            };
            let (sa, sb) = (slope(), slope());
            let tau = f.normal.cross(f.into);
            let ray = (tau + f.normal * sa + f.into * sb).normalize();
            let q = f.point + f.normal * a + f.into * b;
            let start = (120.0 * rnd() - 60.0) * eps;
            if let Some(hits) = counted(&at, f.face, (q, ray, -50.0), band) {
                whole += 1;
                let (mut run, mut end, mut solid) = (0, f64::NEG_INFINITY, true);
                for &(from, to, count) in &hits {
                    solid &= from <= end + 10.0 * eps || matches!(run, 0 | -1);
                    run += count;
                    end = end.max(to);
                }
                if !solid || run != 0 {
                    bad.push(format!("{} from {q:?} along {ray:?}: {hits:?}", f.label));
                }
            }
            let side = match topo::point_in_solid(&at, q + ray * start, band, tol) {
                Ok(topo::SolidContainment::In) => 1,
                Ok(topo::SolidContainment::Out) => 0,
                _ => continue,
            };
            if let Some(hits) = counted(&at, f.face, (q, ray, start), band) {
                begun += 1;
                if hits.iter().map(|h| h.2).sum::<i32>() != side {
                    bad.push(format!(
                        "{} from {q:?} along {ray:?}, started {start:e} at side {side}: {hits:?}",
                        f.label
                    ));
                }
            }
        }
        (whole, begun, bad)
    };
    let all: Vec<_> = std::thread::scope(|s| {
        let of_body = &of_body;
        let jobs: Vec<_> = (0..BODIES.len())
            .map(|which| s.spawn(move || of_body(which)))
            .collect();
        jobs.into_iter().map(|j| j.join().unwrap()).collect()
    });
    for ((whole, begun, bad), name) in all.iter().zip(BODIES) {
        assert!(
            bad.is_empty(),
            "{name}, {}: {:#?}",
            bad.len(),
            &bad[..bad.len().min(4)]
        );
        assert!(
            (*whole >= 200 && *begun >= 100) || name == "cap of a ball",
            "{name}: {whole} rays read, {begun} from the stretch"
        );
    }
}

/// **A ray 7° from a cut cylinder's edge reads one side over its box**
/// (`work/attempts/a-ray-beside-a-curved-edge-reads-it-from-a-place-that-depends-on-where-it-started.md`):
/// a member read the edge at two places 10.02 ε apart, and grazed, where the
/// box read them 9.97 ε apart and answered.
#[test]
fn a_shallow_ray_reads_a_cut_cylinders_edge_at_one_place() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let at = body::<f64>(9, 1.0, 1.0, tol).unwrap();
    let q = Point3::new(
        -0.114_225_075_775_570_63,
        0.486_777_805_926_726_65,
        2.095_846_218_264_23,
    );
    // The ray is 10° off this normal, and 7° from the edge.
    let normal = Vec3::new(
        0.714_515_484_265_352_9,
        0.157_635_523_754_524_64,
        -0.681_629_418_669_473_8,
    );
    let into = Vec3::new(
        0.135_778_137_451_614_77,
        -0.984_166_620_491_179_9,
        -0.113_931_385_057_587_99,
    );
    let frames = topo::test_support::edge_frames(&at, &[0.5], band);
    let near = |f: &&topo::test_support::EdgeFrame| {
        f.label.contains("EdgeKey(11v1)") && f.label.contains("[Plane")
    };
    let face = frames.iter().find(near).expect("the cut's edge").face;
    for k in -10..=10 {
        let by = f64::from(k) * 7e-4 * tol.eps();
        let r = logged(|| topo::test_support::ray_at(&at, face, q + into * by, normal, band));
        assert_eq!(
            (r.side, r.open.len()),
            (Some(false), 0),
            "at {k}: {}",
            r.says
        );
    }
}

/// **A point in the stretch of a ray that an edge speaks for is never given
/// a side it is not on**: points about a cylinder's rim, to 60 ε from it both
/// ways, so between where a shallow ray passes the rim and where it crosses
/// the faces. One past ε from the solid is not inside it, and one deeper than
/// ε is not outside.
#[test]
fn a_point_about_a_rim_is_on_the_side_it_is_on() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let eps = tol.eps();
    let at = body::<f64>(0, 1.0, 1.0, tol).unwrap();
    let mut rnd = numbers(77);
    let mut sided = 0;
    for _ in 0..test_utils::fuzz::scaled(4000) {
        let turn = rnd() * core::f64::consts::TAU;
        let mut off = || (120.0 * rnd() - 60.0) * eps;
        let (out, up) = (off(), off());
        let r = 0.5 + out;
        let q = Point3::new(r * turn.cos(), r * turn.sin(), 1.0 + up);
        let deep = out.max(up);
        match topo::point_in_solid(&at, q, band, tol) {
            Ok(topo::SolidContainment::In) => assert!(deep <= eps, "in at {:.2} ε out", deep / eps),
            Ok(topo::SolidContainment::Out) => {
                assert!(deep >= -eps, "out at {:.2} ε deep", -deep / eps)
            }
            _ => continue,
        }
        sided += 1;
    }
    assert!(sided >= 1000, "{sided} given a side");
}

/// **A crossing on an edge's carrier but past the edge's end is searched from
/// where it stands**, and not from the end. One ray passes a thin coin's rims
/// 13 ε short of their corner and the corner by 11.6 ε, and grazed the seam;
/// one passes a cut cylinder's ellipse on its other arc, and settled nowhere
/// on this one.
#[test]
fn a_ray_past_an_edges_end_is_not_read_at_the_end() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let rays = [
        (
            3,
            "EdgeKey(3v1) [Cylinder",
            [
                0.5 - 9.944_487_2 * tol.eps(),
                19.425_582_481 * tol.eps(),
                1.472_837_035 * tol.eps(),
            ],
            [
                -0.605_746_753_869_998_4,
                0.606_892_699_463_978_2,
                0.514_540_689_851_915_6,
            ],
        ),
        (
            8,
            "EdgeKey(11v1) [Cylinder",
            [
                -0.080_062_157_372_274_18,
                0.493_548_432_067_770_8,
                2.219_968_964_901_194_7,
            ],
            [
                0.422_469_808_377_513_6,
                0.905_199_780_563_662_9,
                0.046_180_280_174_154_945,
            ],
        ),
    ];
    for (which, edge, [x, y, z], [dx, dy, dz]) in rays {
        let at = body::<f64>(which, 1.0, 1.0, tol).unwrap();
        let frames = topo::test_support::edge_frames(&at, &[0.5], band);
        let face = frames
            .iter()
            .find(|f| f.label.contains(edge))
            .expect("the edge")
            .face;
        let ray = Vec3::new(dx, dy, dz);
        let r = read(&at, face, Point3::new(x, y, z), ray, band);
        assert_eq!(r.side, Some(false), "{}: {}", BODIES[which], r.says);
    }
}
