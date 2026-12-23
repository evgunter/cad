//! REVIEW PROBE (not for merge): the door with and without `stands_beside`,
//! station by station, and each answer against the closed form.

use super::*;
use crate::region::PROBE_MODE;

fn under<R>(mode: u8, f: impl FnOnce() -> R) -> R {
    PROBE_MODE.with(|c| c.set(mode));
    let r = f();
    PROBE_MODE.with(|c| c.set(255));
    r
}

fn door_at(body: &Body<f64>, face: FaceKey, p: Point3<f64>, band: Band) -> Option<bool> {
    match crate::contain::curved_face_containment(body, face, p, band) {
        Ok(Some(FaceContainment::In)) => Some(true),
        Ok(Some(FaceContainment::Out)) => Some(false),
        _ => None,
    }
}

fn new_mode() -> u8 {
    std::env::var("CONE_MUT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0)
}

/// Like `skewed`, but both the body's faces.
fn skewed2(face: &Face, by: f64) -> (Body<f64>, [FaceKey; 2]) {
    let mut sides = face.sides();
    let ((u0, _), (v0, v1)) = (face.patch.u, face.patch.v);
    let last = sides.len() - 1;
    sides[last].ends = [
        face.beside((u0, v1), by, 0.0),
        face.beside((u0, v0), -by, 0.0),
    ];
    let (top, bottom) = (sides[last].ends[0], sides[last].ends[1]);
    sides[last - 1].ends[1] = top;
    sides[0].ends[0] = bottom;
    face.patch.bounded_by::<f64>(&sides)
}

#[test]
fn probe_the_two_doors_agree_wherever_the_old_one_answers() {
    let e = eps();
    let new = new_mode();
    let scale: usize = std::env::var("PROBE_SCALE")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(1);
    let wide = Band::linear(tol()).unwrap();
    let mut total = [0usize; 8];
    let mut bad = Vec::new();
    let mut panics: Vec<String> = Vec::new();
    for (pname, pose) in [("built", Pose::as_built()), ("turned", Pose::turned())] {
        for (what, face) in [
            ("rectangle", Face::whole(CONE)),
            ("to the apex", Face::whole(TIPPED)),
            ("reflex", reflex()),
            ("wall", Face::whole(WALL)),
        ] {
            if std::env::var("PROBE_ONLY").is_ok_and(|only| !what.contains(&only)) {
                continue;
            }
            let face = Face {
                patch: posed(face.patch, pose),
                ..face
            };
            let ((u0, u1), (v0, v1)) = (face.patch.u, face.patch.v);
            let mut at = vec![(u0, v0), (u1, v0), (u0, v1), (u1, v1)];
            for f in [0.02, 0.1, 0.3, 0.5, 0.7, 0.9, 0.98] {
                let v = v0 + f * (v1 - v0);
                at.push((u0, v));
                at.push((u1, v));
            }
            if let Some((ul, vl)) = face.less {
                at.extend([(ul, vl), (u1, vl), (ul, v1), (ul, 0.5 * (vl + v1)), (ul, vl + 1e-8)]);
            }
            if v0 == 0.0 {
                for v in [3e-9, 2e-8, 1e-6, 1e-3] {
                    at.extend([(u0, v), (u1, v), (0.5 * (u0 + u1), v)]);
                }
            }
            let bodies: Vec<(f64, (Body<f64>, [FaceKey; 2]))> = if matches!(what, "rectangle" | "wall") {
                [-0.8, 0.0, 0.8, 0.45]
                    .map(|by| (by, skewed2(&face, by * e)))
                    .into()
            } else {
                vec![(0.0, face.patch.bounded_by::<f64>(&face.sides()))]
            };
            let across = [1.3, 2.2, 3.0, 5.0, 9.8, 10.5, 20.0, 100.0, 1e4];
            let ups = [0.0, 1.3, 3.0, 10.5, 30.0, 1e3, 1e6];
            // counts: asked, old answered, new answered, gained, lost, flipped, new wrong, old wrong
            let mut counts = [0usize; 8];
            let mut k = 0usize;
            for &corner in &at {
                for &a in &across {
                    for sa in [-1.0, 1.0] {
                        for &u in &ups {
                            for su in [-1.0, 1.0] {
                                if u == 0.0 && su < 0.0 {
                                    continue;
                                }
                                k += 1;
                                if k % scale != 0 {
                                    continue;
                                }
                                let (ac, up) = (sa * a * e, su * u * e);
                                if corner.1 + up <= 0.0 {
                                    continue;
                                }
                                let p = face.beside(corner, ac, up);
                                let holds = face.holds(p);
                                for (by, (body, keys)) in &bodies {
                                    let x = if *by == 0.0 { 0.6 } else { 2.0 };
                                    let known = ![(x, 0.0), (-x, 0.0), (0.0, x), (0.0, -x)].iter().any(
                                        |&(da, db)| {
                                            face.holds(face.beside(corner, ac + da * e, up + db * e))
                                                != holds
                                        },
                                    );
                                    for (bi, band) in [trim_band(), wide].into_iter().enumerate() {
                                        for (fi, &key) in keys.iter().enumerate() {
                                            let want = if fi == 0 { holds } else { !holds };
                                            let caught = |mode: u8| {
                                                std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                                                    under(mode, || door_at(body, key, p, band))
                                                }))
                                            };
                                            let (old, got) = match (caught(1), caught(new)) {
                                                (Ok(a), Ok(b)) => (a, b),
                                                (a, b) => {
                                                    PROBE_MODE.with(|c| c.set(255));
                                                    panics.push(format!(
                                                        "PANIC old {} new {}: {pname} {what} skew {by} band {bi} face {fi} at {corner:?} across {:.2}ε up {:.2}ε p {p:?}",
                                                        a.is_err(), b.is_err(), ac / e, up / e
                                                    ));
                                                    continue;
                                                }
                                            };
                                            counts[0] += 1;
                                            counts[1] += usize::from(old.is_some());
                                            counts[2] += usize::from(got.is_some());
                                            let mut note = |i: usize, why: &str| {
                                                counts[i] += 1;
                                                if i == 3 && std::env::var("PROBE_GAINS").is_ok() {
                                                    println!("GAIN {pname} {what} skew {by} band {bi} face {fi} at {corner:?} across {:.2}ε up {:.2}ε new {got:?}", ac / e, up / e);
                                                }
                                                if i != 3 && bad.len() < 60 {
                                                    bad.push(format!(
                                                        "{why}: {pname} {what} skew {by} band {bi} face {fi} at {corner:?} across {:.2}ε up {:.2}ε: old {old:?} new {got:?} want {want} known {known}",
                                                        ac / e, up / e
                                                    ));
                                                }
                                            };
                                            match (old, got) {
                                                (None, Some(_)) => note(3, ""),
                                                (Some(_), None) => note(4, "LOST"),
                                                (Some(a), Some(b)) if a != b => note(5, "FLIPPED"),
                                                _ => {}
                                            }
                                            if known && got.is_some_and(|g| g != want) {
                                                note(6, "NEW WRONG");
                                            }
                                            if known && old.is_some_and(|g| g != want) {
                                                note(7, "OLD WRONG");
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            println!("PROBE\tmode {new}\t{pname}\t{what}\tasked {}\told {}\tnew {}\tgained {}\tlost {}\tflipped {}\tnew-wrong {}\told-wrong {}",
                counts[0], counts[1], counts[2], counts[3], counts[4], counts[5], counts[6], counts[7]);
            for i in 0..8 {
                total[i] += counts[i];
            }
        }
    }
    println!("PROBE TOTAL\tmode {new}\t{total:?}");
    println!("PANICS {}", panics.len());
    for p in panics.iter().take(40) {
        println!("{p}");
    }
    assert!(bad.is_empty(), "{bad:#?}");
}

/// The clamps: an edge square to the leg at exactly the stretch's end.
#[test]
fn probe_the_clamps() {
    use geom_core::{Decide, Interval, Real};
    fn rows<T: Decide>() {
        let e = 1e-9;
        let band = Band::new(0.5 * e, e).unwrap();
        let at = T::from_f64;
        let ask = |o: [f64; 2], p: [f64; 2], end: Option<f64>| {
            crate::region::probe_one_side_along(o.map(at), p.map(at), end.map(at), band)
        };
        for (what, o, p, end) in [
            ("square, exactly a band behind, across", [1.0, -1.0], [-e, -e], None),
            ("square, exactly a band behind, beside", [1.0, 2.0], [-e, -e], None),
            ("square, exactly at far, across", [1.0, -1.0], [0.5 + e, 0.5 + e], Some(0.5)),
            ("square, at the start, across", [1.0, -1.0], [0.0, 0.0], None),
            ("square, inside, beside", [1.0, 2.0], [0.5, 0.5], None),
            ("square, inside, beside, end", [1.0, 2.0], [0.5, 0.5], Some(1.0)),
            ("square, no end, places equal max", [1.0, -1.0], [3.0, 3.0], None),
            ("nan offset", [f64::NAN, 1.0], [0.0, 1.0], None),
            ("inf place", [1.0, 1.0], [0.0, f64::INFINITY], None),
            ("inf place across", [1.0, -1.0], [0.0, f64::INFINITY], None),
            ("inf both places", [1.0, -1.0], [f64::NEG_INFINITY, f64::INFINITY], None),
            ("nan place", [1.0, 1.0], [f64::NAN, 1.0], None),
            ("inf end", [1.0, -1.0], [0.0, 1.0], Some(f64::INFINITY)),
            ("tiny along +, across", [1.0, -1.0], [0.5, 0.5 + 1e-300], None),
            ("tiny along -, across", [1.0, -1.0], [0.5, 0.5 - 1e-17], None),
            ("across in second order", [-1.0, 1.0], [1.0, 0.0], Some(0.3)),
            ("crossing just past corner by 0.5 band", [1.0, -1.0], [0.0, 1.0], Some(0.5 - 0.5 * e)),
            ("crossing just before start by 0.5 band", [1.0, -1.0], [-1.0 + 0.5 * e, 1.0 + 0.5 * e], None),
            ("crossing at the edge's own end inside", [1.0, 0.0], [0.2, 0.4], None),
            ("edge ends a band-fraction short of plane", [1.0, 0.4 * e], [0.2, 0.4], None),
            ("edge ends 2 bands short of plane", [1.0, 2.0 * e], [0.2, 0.4], None),
        ] {
            println!("CLAMP\t{}\t{what}\t{}", <T as Real>::NAME, ask(o, p, end));
        }
    }
    rows::<f64>();
    rows::<Interval>();
    // A wide enclosure of the places: the edge anywhere from behind to ahead.
    let band = Band::new(0.5e-9, 1e-9).unwrap();
    let wide = Interval::from_bounds;
    let i = Interval::from_f64;
    for (what, o, p) in [
        ("wide place, across", [i(1.0), i(-1.0)], [wide(-1.0, 1.0), wide(-1.0, 1.0)]),
        ("wide place, beside", [i(1.0), i(2.0)], [wide(-1.0, 1.0), wide(-1.0, 1.0)]),
        ("wide along straddling zero, across", [i(1.0), i(-1.0)], [wide(0.4, 0.6), wide(0.5, 0.7)]),
        ("wide offset straddling", [wide(-1.0, 1.0), i(1.0)], [i(0.0), i(1.0)]),
    ] {
        println!("CLAMP\tinterval\t{what}\t{}", crate::region::probe_one_side_along(o, p, None, band));
    }
}

/// The band before the leg's start: a steep edge crossing the leg's line half a
/// band behind the start. The unit says no; a stretch that stops at the start says beside.
#[test]
fn probe_the_band_before_the_start_has_a_row() {
    let e = 1e-9;
    let band = Band::new(0.5 * e, e).unwrap();
    let got = crate::region::probe_one_side_along([10.0, -10.0], [-1.0, 1.0 - e], None, band);
    assert!(!got, "an edge crossing half a band behind the start is read beside the leg");
}


/// A gap at a vertex wider than the band: the arc ends on the true ruling, the line `by` off it.
#[test]
fn probe_a_gap_at_a_vertex() {
    let e = eps();
    let wide = Band::linear(tol()).unwrap();
    for (what, patch) in [("cone", CONE), ("wall", WALL)] {
        let face = Face::whole(posed(patch, Pose::turned()));
        let ((u0, _), (_, v1)) = (face.patch.u, face.patch.v);
        for by in [0.8, 1.5, 3.0, 6.0, 30.0] {
            let Ok((body, keys)) = std::panic::catch_unwind(|| skewed2(&face, by * e)) else {
                println!("GAP {what} skew {by}ε: the body does not build");
                continue;
            };
            let mut wrong = 0;
            let mut n = 0;
            for (bi, band) in [trim_band(), wide].into_iter().enumerate() {
                for up in [-200.0, -50.0, -5.0, 5.0, 50.0, 200.0] {
                    let mut k = -4.0;
                    while k <= by + 4.0 {
                        let p = face.beside((u0, v1), k * e, up * e);
                        let truth = if up > 0.0 {
                            Some(false)
                        } else if k > by + 1.5 {
                            Some(true)
                        } else if k < -1.5 {
                            Some(false)
                        } else {
                            None
                        };
                        let old = under(1, || door_at(&body, keys[0], p, band));
                        let new = under(0, || door_at(&body, keys[0], p, band));
                        n += 1;
                        let bad = |g: Option<bool>| g.is_some() && truth.is_some() && g != truth;
                        if bad(new) || bad(old) || (old.is_some() && old != new) {
                            wrong += 1;
                            println!("GAP {what} skew {by}ε band {bi} across {k}ε up {up}ε: old {old:?} new {new:?} truth {truth:?}");
                        }
                        k += 0.5;
                    }
                }
            }
            println!("GAP {what} skew {by}ε: {n} stations, {wrong} flagged");
        }
    }
}
