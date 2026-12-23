//! The swept-band rows. Every line printed starts `PROBE`, so a run on the
//! head and one on a mutant are compared by `diff`.

use std::collections::{BTreeMap, BTreeSet};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::time::Instant;

use geom_core::{Band, Interval, Point2, Point3, Real as _, RigidMotion, Tol, UnitVec3, Vec3};
use profile::{Open, Profile, ProfileLoop, RawLoop as _, SketchPlane, Start};
use sweep::{Extrusion, extrude};
use topo::clearance::{Budgets, Embedding, EngineRefusal, embedded};
use topo::{AtRestBody, FaceKey, FinishedBody as _, Isometry, Reflection, VertexKey};

const MAX_CELL_PAIRS: usize = 65_536;

/// The distances asked, in bands: past the band's edge, then inside it.
/// No deeper than 0.99: at half a band a slab's pair asked alone takes two
/// minutes to read `sliver` (measured on the head, `q = 0.5`).
const QS: [f64; 12] = [
    2.0, 1.1, 1.01, 1.001, 1.0001, 1.00001, 1.000001, 0.999999, 0.99999, 0.9999, 0.999, 0.99,
];

/// At or under this many bands a pair is inside the band whatever a body's
/// rounding (1e-8 relative at these sizes), and `Embedded` is wrong.
const INSIDE: f64 = 0.999_999;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Pose {
    AsBuilt,
    ExtrudedTurned,
    Turned,
    Far,
    OffGrid,
    Mirrored,
}

const POSES: [Pose; 6] = [
    Pose::AsBuilt,
    Pose::ExtrudedTurned,
    Pose::Turned,
    Pose::Far,
    Pose::OffGrid,
    Pose::Mirrored,
];

fn tag(v: &Embedding) -> String {
    match v {
        Embedding::Embedded => "EMBEDDED".into(),
        Embedding::Crosses(_) => "CROSSES".into(),
        Embedding::Refused(EngineRefusal::Sliver { .. }) => "sliver".into(),
        Embedding::Refused(EngineRefusal::BandGap {
            separation, near, ..
        }) => format!(
            "bandgap({:.9e},{:.9e}){}",
            separation.0,
            separation.1,
            if near.is_some() { "part" } else { "faces" }
        ),
        Embedding::Refused(EngineRefusal::BracketBudget { separation, .. }) => {
            format!("bracketbudget({:.9e},{:.9e})", separation.0, separation.1)
        }
        Embedding::Refused(EngineRefusal::Budget { stop, .. }) => format!("budget({stop:?})"),
        Embedding::Refused(other) => {
            let s = format!("{other:?}");
            format!("refused:{}", &s[..s.len().min(40)])
        }
    }
}

/// A body in a placement: the profile `$loop_of(frame)` extruded by `$along`
/// (in the frame), finished, and moved where the pose moves it.
macro_rules! posed {
    ($t:ty, $c:expr, $pose:expr, $loops:expr, $along:expr) => {{
        let tol = Tol::witness();
        let band = Band::linear(tol).expect("the witness band");
        let c = $c;
        let v3 = |x: f64, y: f64, z: f64| Vec3::new(c(x), c(y), c(z));
        let axis = UnitVec3::new(v3(1.0, 2.0, 3.0), "a placement", band).expect("an axis");
        let turn = RigidMotion::<$t>::rotation(axis, c(0.7)).expect("a turn");
        let shift = |v| RigidMotion::<$t>::translation(v).expect("a shift");
        let pose: Pose = $pose;
        let frame = match pose {
            Pose::AsBuilt | Pose::Turned | Pose::Mirrored => RigidMotion::identity(),
            Pose::ExtrudedTurned => turn,
            Pose::Far => shift(v3(100.0, -100.0, 100.0)),
            Pose::OffGrid => shift(v3(1.0 / 3.0, 0.13, -0.7)),
        };
        let loops: Vec<ProfileLoop<$t>> = $loops;
        let along: (f64, f64, f64) = $along;
        catch_unwind(AssertUnwindSafe(|| -> Result<AtRestBody<$t>, String> {
            let profile = Profile::new(SketchPlane::from_frame(frame), loops)
                .validate(tol)
                .map_err(|e| format!("profile:{e:?}"))?;
            let along = frame.transform_vec(v3(along.0, along.1, along.2));
            let built = extrude(&profile, Extrusion::Vector(along), tol)
                .map_err(|e| format!("extrude:{e:?}"))?;
            let body = topo::test_support::finished("the probe body", built.body, tol);
            Ok(match pose {
                Pose::Turned => body
                    .moved_by(&Isometry::Proper(turn), tol)
                    .map_err(|e| format!("turn:{e:?}"))?,
                Pose::Mirrored => {
                    let through = Point3::new(c(0.1), c(-0.2), c(0.3));
                    let mirror = Reflection::across(through, v3(1.0, 2.0, 3.0), tol);
                    body.mirrored(&mirror.expect("a mirror"), tol)
                        .map_err(|e| format!("mirror:{e:?}"))?
                }
                _ => body,
            })
        }))
        .unwrap_or_else(|_| Err("door-panic".into()))
    }};
}

/// `$faces` of `$body` asked at each distance of [`QS`], `$d` metres being
/// one band at `q = 1`. Prints each verdict, and returns the wrong ones.
macro_rules! swept {
    ($what:expr, $body:expr, $faces:expr, $d:expr) => {{
        let tol = Tol::witness();
        let d: f64 = $d;
        eprintln!("PROBE-CASE {}", $what);
        let mut wrong: Vec<String> = Vec::new();
        // `PROBE_OWN_ONLY`: the slant pairs at the run's own band alone, for
        // a build whose cuts are too many to sweep.
        let own_only = std::env::var_os("PROBE_OWN_ONLY").is_some();
        let what_now: String = format!("{}", $what);
        for q in QS {
            if own_only {
                break;
            }
            let band = Band::linear_at(tol, d / (tol.k() * q)).expect("a band");
            let budgets = Budgets {
                max_cell_pairs: MAX_CELL_PAIRS,
                ..Budgets::MIN_SEPARATION
            };
            let faces: Vec<FaceKey> = $faces;
            let started = Instant::now();
            let verdict = embedded(&$body.geometric(), faces, band, budgets).verdict;
            let ms = started.elapsed().as_millis();
            let line = format!("{} q={q} d={d:.9e} => {}", $what, tag(&verdict));
            println!("PROBE {line} #ms={ms}");
            let inside = q <= INSIDE;
            if matches!(verdict, Embedding::Crosses(_))
                || (inside && matches!(verdict, Embedding::Embedded))
            {
                wrong.push(line);
            }
        }
        // And at the run's own band, where the body was built valid.
        let own = Band::linear(tol).expect("the witness band");
        let budgets = Budgets {
            max_cell_pairs: MAX_CELL_PAIRS,
            ..Budgets::MIN_SEPARATION
        };
        if !own_only || what_now.contains("slant") {
            let faces: Vec<FaceKey> = $faces;
            let started = Instant::now();
            let verdict = embedded(&$body.geometric(), faces, own, budgets).verdict;
            println!(
                "PROBE {} OWN-BAND bands={:.6} => {} #ms={}",
                $what,
                d / (tol.k() * tol.eps()),
                tag(&verdict),
                started.elapsed().as_millis()
            );
        }
        wrong
    }};
}

// ---------------------------------------------------------------- the slab

/// `(width in Kε, height in Kε, lean in ε)`.
const SLABS: [(f64, f64, f64); 5] = [
    (1.002, 1.0, 0.9),
    (1.5, 1.0, 0.9),
    (1.5, 1.0, 0.3),
    (1.5, 1.1, 0.9),
    (3.0, 1.0, 0.9),
];

macro_rules! slab {
    ($t:ty, $c:expr, $slab:expr, $pose:expr) => {{
        let tol = Tol::witness();
        let c = $c;
        let (f, h, lean): (f64, f64, f64) = $slab;
        let edge = tol.k() * tol.eps();
        let w = f * edge;
        posed!(
            $t,
            c,
            $pose,
            vec![ProfileLoop::polygon([
                Point2::new(c(0.0), c(0.0)),
                Point2::new(c(2.0), c(0.0)),
                Point2::new(c(2.0), c(w)),
                Point2::new(c(0.0), c(w)),
            ])],
            (lean * tol.eps(), 0.0, h * edge)
        )
    }};
}

/// A slab's pairs asked alone, each with its distance in closed form:
/// a cap and an end wall, `√((hK)² + lean²)·ε` where the wall's far edge
/// overhangs the cap and `h·Kε` where its feet are on it; and the top cap
/// and the front wall, `h·Kε`.
fn slab_pairs(slab: (f64, f64, f64)) -> Vec<(String, [FaceKey; 2], f64)> {
    let tol = Tol::witness();
    let (_, h, lean) = slab;
    let body = slab!(f64, |x: f64| x, slab, Pose::AsBuilt).expect("the slab builds as built");
    let links: BTreeMap<VertexKey, BTreeSet<FaceKey>> = body
        .vertex_points()
        .map(|(v, _)| (v, body.faces_of_vertex(v).unwrap().into_iter().collect()))
        .collect();
    let corners = |face: FaceKey| -> Vec<Point3<f64>> {
        body.vertex_points()
            .filter(|(v, _)| links[v].contains(&face))
            .map(|(_, p)| p)
            .collect()
    };
    let edge = tol.k() * tol.eps();
    let mid = 0.5 * h * edge;
    let all = |at: &dyn Fn(&Point3<f64>) -> bool| -> FaceKey {
        let mut found = body
            .faces()
            .map(|(key, _)| key)
            .filter(|&key| corners(key).iter().all(at));
        let face = found.next().expect("a face stands there");
        assert!(found.next().is_none(), "one face stands there");
        face
    };
    let caps = [("top", all(&|p| p.z > mid)), ("bottom", all(&|p| p.z < mid))];
    let front = all(&|p| p.y < 0.5 * edge);
    let ends = [("near", all(&|p| p.x < 1.0)), ("far", all(&|p| p.x > 1.0))];
    let mut out = Vec::new();
    for (cap_name, cap) in caps {
        for (end_name, end) in ends {
            let (cap_at, wall) = (corners(cap), corners(end));
            let (least, most) = cap_at
                .iter()
                .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), q| {
                    (a.min(q.x), b.max(q.x))
                });
            let overhangs = wall
                .iter()
                .filter(|p| cap_at.iter().all(|q| q.z != p.z))
                .all(|p| p.x < least || p.x > most);
            let d = if overhangs {
                ((h * tol.k()).powi(2) + lean.powi(2)).sqrt() * tol.eps()
            } else {
                h * edge
            };
            let kind = if overhangs { "slant" } else { "feet-on" };
            out.push((format!("{cap_name}-{end_name}-{kind}"), [cap, end], d));
        }
    }
    out.push(("top-front".into(), [caps[0].1, front], h * edge));
    out
}

macro_rules! slab_row {
    ($name:ident, $t:ty, $c:expr, $pose:expr) => {
        #[test]
        fn $name() {
            let tol = Tol::witness();
            let mut wrong = Vec::new();
            for slab in SLABS {
                let what = format!("slab{slab:?} {} {:?}", stringify!($t), $pose);
                let body = match slab!($t, $c, slab, $pose) {
                    Ok(body) => body,
                    Err(door) => {
                        println!("PROBE {what} DOOR {}", &door[..door.len().min(60)]);
                        continue;
                    }
                };
                for (pair_name, pair, d) in slab_pairs(slab) {
                    wrong.extend(swept!(format!("{what} {pair_name}"), body, pair.to_vec(), d));
                }
                let (f, h, _) = slab;
                let whole = f.min(h) * tol.k() * tol.eps();
                wrong.extend(swept!(
                    format!("{what} whole"),
                    body,
                    body.faces().map(|(key, _)| key).collect(),
                    whole
                ));
            }
            assert!(wrong.is_empty(), "wrong verdicts:\n{}", wrong.join("\n"));
        }
    };
}

slab_row!(slab_f64_as_built, f64, |x: f64| x, Pose::AsBuilt);
slab_row!(slab_f64_extruded_turned, f64, |x: f64| x, Pose::ExtrudedTurned);
slab_row!(slab_f64_turned, f64, |x: f64| x, Pose::Turned);
slab_row!(slab_f64_far, f64, |x: f64| x, Pose::Far);
slab_row!(slab_f64_off_grid, f64, |x: f64| x, Pose::OffGrid);
slab_row!(slab_f64_mirrored, f64, |x: f64| x, Pose::Mirrored);
slab_row!(slab_interval_as_built, Interval, Interval::from_f64, Pose::AsBuilt);
slab_row!(
    slab_interval_extruded_turned,
    Interval,
    Interval::from_f64,
    Pose::ExtrudedTurned
);
slab_row!(slab_interval_turned, Interval, Interval::from_f64, Pose::Turned);
slab_row!(slab_interval_far, Interval, Interval::from_f64, Pose::Far);
slab_row!(slab_interval_off_grid, Interval, Interval::from_f64, Pose::OffGrid);
slab_row!(slab_interval_mirrored, Interval, Interval::from_f64, Pose::Mirrored);

// --------------------------------------------------------------- the prism

/// The tracker row's prism: `(0,0) (2,0) (2+δε, Kε) (2+δε, 1) (0,1)`, a unit
/// long. Its wall at `x = 2 + δε` stands `√(K² + δ²)·ε` from the wall on
/// `y = 0`, and nothing else of it is nearer than that but what shares.
macro_rules! prism_row {
    ($name:ident, $t:ty, $c:expr, $pose:expr) => {
        #[test]
        fn $name() {
            let tol = Tol::witness();
            let c = $c;
            let mut wrong = Vec::new();
            for delta in [0.9, 0.5] {
                let what = format!("prism(delta={delta}) {} {:?}", stringify!($t), $pose);
                let (x, y) = (2.0 + delta * tol.eps(), tol.k() * tol.eps());
                let body = posed!(
                    $t,
                    c,
                    $pose,
                    vec![ProfileLoop::polygon([
                        Point2::new(c(0.0), c(0.0)),
                        Point2::new(c(2.0), c(0.0)),
                        Point2::new(c(x), c(y)),
                        Point2::new(c(x), c(1.0)),
                        Point2::new(c(0.0), c(1.0)),
                    ])],
                    (0.0, 0.0, 1.0)
                );
                let body = match body {
                    Ok(body) => body,
                    Err(door) => {
                        println!("PROBE {what} DOOR {}", &door[..door.len().min(60)]);
                        continue;
                    }
                };
                let d = (tol.k().powi(2) + delta * delta).sqrt() * tol.eps();
                wrong.extend(swept!(
                    format!("{what} whole"),
                    body,
                    body.faces().map(|(key, _)| key).collect(),
                    d
                ));
            }
            assert!(wrong.is_empty(), "wrong verdicts:\n{}", wrong.join("\n"));
        }
    };
}

prism_row!(prism_f64_as_built, f64, |x: f64| x, Pose::AsBuilt);
prism_row!(prism_f64_extruded_turned, f64, |x: f64| x, Pose::ExtrudedTurned);
prism_row!(prism_f64_turned, f64, |x: f64| x, Pose::Turned);
prism_row!(prism_f64_mirrored, f64, |x: f64| x, Pose::Mirrored);
prism_row!(prism_interval_as_built, Interval, Interval::from_f64, Pose::AsBuilt);
prism_row!(prism_interval_turned, Interval, Interval::from_f64, Pose::Turned);

// ---------------------------------------------------------------- the lobe

/// **A curved edge beside a plane face.** A bar with a post and a lobe over
/// it, the lobe's underside an arc of radius `√½` whose lowest point stands
/// `g` over the bar's top wall, a unit long. The arcs of the two caps lie in
/// planes square to that wall and bulge toward it, with their nearest
/// points' feet on its trim: a chord of one stands farther from the wall
/// than the arc does.
fn lobe(g: f64) -> Vec<ProfileLoop<f64>> {
    use core::f64::consts::{FRAC_PI_2, FRAC_PI_4};
    let tol = Tol::witness();
    let r = 0.5f64.sqrt();
    let yd = g + r;
    let path = Open
        .at(Point2::new(0.0, -1.0))
        .angle(0.0, tol)
        .unwrap()
        .line(3.0, tol)
        .unwrap()
        .turn(FRAC_PI_2, tol)
        .unwrap()
        .line(3.0, tol)
        .unwrap()
        .turn(FRAC_PI_2, tol)
        .unwrap()
        .line(2.5, tol)
        .unwrap()
        .turn(FRAC_PI_2, tol)
        .unwrap()
        .line(2.0 - yd, tol)
        .unwrap()
        .turn(FRAC_PI_4, tol)
        .unwrap()
        .line(r, tol)
        .unwrap()
        .tangent()
        .tangent_arc_to(Point2::new(2.0, yd - 0.5), tol)
        .unwrap()
        .tangent()
        .line(r, tol)
        .unwrap()
        .turn(-3.0 * FRAC_PI_4, tol)
        .unwrap()
        .line(yd, tol)
        .unwrap()
        .turn(-FRAC_PI_2, tol)
        .unwrap()
        .line(2.5, tol)
        .unwrap()
        .line_to(Start, tol)
        .unwrap();
    vec![path.into()]
}

macro_rules! lobe_row {
    ($name:ident, $pose:expr) => {
        #[test]
        fn $name() {
            let tol = Tol::witness();
            let mut wrong = Vec::new();
            for bands in [1.5, 4.0] {
                let g = bands * tol.k() * tol.eps();
                let what = format!("lobe(g={bands}K eps) f64 {:?}", $pose);
                let body = match posed!(f64, |x: f64| x, $pose, lobe(g), (0.0, 0.0, 1.0)) {
                    Ok(body) => body,
                    Err(door) => {
                        println!("PROBE {what} DOOR {}", &door[..door.len().min(60)]);
                        continue;
                    }
                };
                wrong.extend(swept!(
                    format!("{what} whole"),
                    body,
                    body.faces().map(|(key, _)| key).collect(),
                    g
                ));
            }
            assert!(wrong.is_empty(), "wrong verdicts:\n{}", wrong.join("\n"));
        }
    };
}

lobe_row!(lobe_f64_as_built, Pose::AsBuilt);
lobe_row!(lobe_f64_extruded_turned, Pose::ExtrudedTurned);
lobe_row!(lobe_f64_turned, Pose::Turned);
lobe_row!(lobe_f64_mirrored, Pose::Mirrored);
