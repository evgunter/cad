//! Reviewer probes: families across the band's edge, read through the
//! verdict door at the scalar of the module that compiles them.

use super::*;

fn short(v: &Embedding) -> String {
    let s = format!("{v:?}");
    let head: String = s.chars().take(150).collect();
    head.replace('\n', " ")
}

/// Pair and body verdicts, or tier 3's refusal.
fn verdicts(built: &Built, faces: [&str; 2], b: Budgets) -> Result<(Embedding, Embedding), String> {
    let band = Band::linear(tol()).unwrap();
    let geometric = crate::geometric(&built.body, tol()).map_err(|e| {
        let s = format!("{e:?}");
        s.chars().take(160).collect::<String>()
    })?;
    let pair = faces.map(|name| built.faces[name]).to_vec();
    let all: Vec<FaceKey> = built.body.faces().map(|(k, _)| k).collect();
    Ok((
        crate::clearance::embedded(&geometric, pair, band, b).verdict,
        crate::clearance::embedded(&geometric, all, band, b).verdict,
    ))
}

fn show(what: &str, built: &Built, faces: [&str; 2], b: Budgets) -> Option<(bool, bool)> {
    let t = std::time::Instant::now();
    match verdicts(built, faces, b) {
        Ok((pair, body)) => {
            println!(
                "PROBE {SCALAR} {what}: pair={} | body={} | {:.1}s",
                short(&pair),
                short(&body),
                t.elapsed().as_secs_f64()
            );
            Some((
                matches!(pair, Embedding::Embedded),
                matches!(body, Embedding::Embedded),
            ))
        }
        Err(e) => {
            println!("PROBE {SCALAR} {what}: TIER3 {e}");
            None
        }
    }
}

/// A wedge prism: `P` is `z = 0` over `[0, l] × [0, w]`, `S` leaves it
/// about the `x` axis and stands `h` over `P` at `y = w`.
fn the_wedge(l: f64, w: f64, h: f64, pose: Pose) -> Built {
    polyhedron(
        &[
            ("P0", [0.0, 0.0, 0.0]),
            ("P1", [l, 0.0, 0.0]),
            ("P2", [l, w, 0.0]),
            ("P3", [0.0, w, 0.0]),
            ("S2", [l, w, h]),
            ("S3", [0.0, w, h]),
        ],
        &[
            ("S", &["P0", "P1", "S2", "S3"]),
            ("P", &["P0", "P3", "P2", "P1"]),
            ("back", &["P3", "S3", "S2", "P2"]),
            ("end0", &["P0", "S3", "P3"]),
            ("end2", &["P1", "P2", "S2"]),
        ],
        pose,
    )
}

#[test]
fn probe_wedge_family() {
    let mut wrong = Vec::new();
    for scale in [1e-2, 1.0, 100.0] {
        for k in [0.3, 0.9, 1.5, 3.0, 10.0, 1e3] {
            for pose in [POSES[0], POSES[1]] {
                if (scale == 100.0 || tol().eps() < 1e-9) && pose.name != "as built" {
                    continue;
                }
                let what = format!("wedge scale {scale} h {k} bands, {}", pose.name);
                let Ok(built) = std::panic::catch_unwind(|| the_wedge(scale, scale, k * band(), pose)) else {
                    println!("PROBE {SCALAR} {what}: NOT BUILT");
                    continue;
                };
                let got = show(&what, &built, ["S", "P"], budgets());
                if let Some((pair, body)) = got {
                    if k < 1.0 && (pair || body) {
                        wrong.push(format!("EMBEDDED IN BAND: {what}"));
                    }
                    if k > 1.2 && !(pair && body) {
                        wrong.push(format!("valid refused: {what}"));
                    }
                }
            }
        }
    }
    println!("PROBE SUMMARY wedge {SCALAR}: {wrong:#?}");
}

fn floor_at(deg: f64, reach: f64) -> P {
    let r = deg.to_radians();
    [reach * r.cos(), reach * r.sin(), 0.0]
}
fn wall_at(deg: f64, reach: f64) -> P {
    let r = deg.to_radians();
    [0.0, reach * r.sin(), reach * r.cos()]
}

/// `no_lever`'s wall over a rim, the rim's far vertex `d` off the wall,
/// the whole scaled by `s`.
fn rim_off_wall(d: f64, s: f64, pose: Pose) -> Built {
    let sc = |p: P| [p[0] * s, p[1] * s, p[2] * s];
    polyhedron(
        &[
            ("O", [0.0, 0.0, 0.0]),
            ("Q1", sc(floor_at(35.0, 4.0))),
            ("Q2", [d, 3.0 * s, 0.0]),
            ("Z", sc([0.9, 2.7, 0.9])),
            ("W1", sc(wall_at(60.0, 4.0))),
            ("W2", sc(wall_at(120.0, 4.0))),
            ("Pk", sc([1.0, 6.0, 0.3])),
        ],
        &[
            ("B", &["O", "Q1", "Q2"]),
            ("X1", &["O", "Q2", "Z"]),
            ("X2", &["O", "Z", "W1"]),
            ("A", &["O", "W1", "W2"]),
            ("Y", &["O", "W2", "Q1"]),
            ("PB", &["Pk", "Q2", "Q1"]),
            ("PX1", &["Pk", "Z", "Q2"]),
            ("PX2", &["Pk", "W1", "Z"]),
            ("PA", &["Pk", "W2", "W1"]),
            ("PY", &["Pk", "Q1", "W2"]),
        ],
        pose,
    )
}

#[test]
fn probe_rim_off_wall_family() {
    let mut wrong = Vec::new();
    let quick = Budgets { max_cell_pairs: 8192, ..budgets() };
    for s in [1.0, 1e-2] {
        for k in [-3.0, -0.5, 0.5, 0.9, 1.5, 3.0, 1e3] {
            for pose in [POSES[0], POSES[1]] {
                if tol().eps() < 1e-9 && pose.name != "as built" {
                    continue;
                }
                let what = format!("rim scale {s} off {k} bands, {}", pose.name);
                let got = show(&what, &rim_off_wall(k * band(), s, pose), ["A", "B"], quick);
                if let Some((pair, body)) = got {
                    if k < 1.0 && (pair || body) {
                        wrong.push(format!("EMBEDDED IN BAND OR CROSSING: {what}"));
                    }
                    if k > 1.2 && !(pair && body) {
                        wrong.push(format!("valid refused: {what}"));
                    }
                }
            }
        }
    }
    println!("PROBE SUMMARY rim {SCALAR}: {wrong:#?}");
}

/// The L, the notch and the taper at widths across the band's edge.
#[test]
fn probe_arm_family() {
    let mut wrong = Vec::new();
    let unit = band() / wedge_sine();
    for k in [0.3, 0.9, 1.5, 3.0] {
        for pose in [POSES[0], POSES[1]] {
            if tol().eps() < 1e-9 && pose.name != "as built" {
                continue;
            }
            for (name, build) in [
                ("L", the_l as fn(f64, Pose) -> Built),
                ("notch", the_notch),
                ("taper", the_taper),
            ] {
                let what = format!("{name} arm end {k} bands over P, {}", pose.name);
                let got = show(&what, &build(k * unit, pose), ["S", "P"], budgets());
                if let Some((pair, body)) = got {
                    if k < 1.0 && (pair || body) {
                        wrong.push(format!("EMBEDDED IN BAND: {what}"));
                    }
                    if k > 1.2 && !(pair && body) {
                        wrong.push(format!("valid refused: {what}"));
                    }
                }
            }
        }
    }
    println!("PROBE SUMMARY arm {SCALAR}: {wrong:#?}");
}

/// A sphere cap `k` bands deep over its rim's disc, through the whole walk.
#[test]
fn probe_cap_walk() {
    if SCALAR != "f64" {
        return;
    }
    let band_ = Band::linear(tol()).unwrap();
    for k in [0.5, 0.9, 1.1, 1.5, 3.0, 10.0, 100.0, 1e4, 1e6] {
        let frame = geom::Frame::new(
            geom_core::Point3::origin(),
            geom_core::Vec3::new(1.0, 2.0, 3.0),
            geom_core::Vec3::new(3.0, 0.0, -1.0),
        );
        let h = k * band();
        let Ok((body, _cap)) = std::panic::catch_unwind(|| {
            crate::test_support_fixtures::sphere_cap_framed(h - 1.0, frame, Tol::witness())
        }) else {
            println!("PROBE cap {k} bands: NOT BUILT");
            continue;
        };
        let t = std::time::Instant::now();
        match crate::geometric(&body, Tol::witness()) {
            Err(e) => {
                let s = format!("{e:?}");
                println!("PROBE cap {k} bands: TIER3 {}", s.chars().take(160).collect::<String>());
            }
            Ok(geometric) => {
                let all: Vec<FaceKey> = body.faces().map(|(k, _)| k).collect();
                let quick = Budgets { max_cell_pairs: 8192, ..budgets() };
                let v = crate::clearance::embedded(&geometric, all, band_, quick).verdict;
                println!("PROBE cap {k} bands: body={} | {:.1}s", short(&v), t.elapsed().as_secs_f64());
            }
        }
    }
}
