//! Review probes of PR 11243.
use super::*;

/// A ring as [`super::ring`], its ray `len` long, each corner's ray turned in
/// the plane by `lean[j]`.
fn ring_at(
    p: Point3<f64>,
    keys: &[EdgeKey],
    (deg, tip, len): (f64, f64, f64),
    at: &[[f64; 2]],
    needle: bool,
) -> Vec<TangentPiece<f64>> {
    let (s, c) = deg.to_radians().sin_cos();
    let (lift, flat) = tip.sin_cos();
    let on = |[x, w]: [f64; 2]| {
        let (y, z) = (x * lift * c, x * lift * s);
        v::<f64>(x * flat, -s * w - y, c * w - z)
    };
    let ray = v::<f64>(len * lift, len * flat * c, len * flat * s);
    let n = at.len();
    let centre = [0, 1].map(|i| at.iter().map(|q| q[i]).sum::<f64>() / n as f64);
    (0..n)
        .map(|k| {
            let (a, b) = (at[k], at[(k + 1) % n]);
            let (dx, dw) = (b[0] - a[0], b[1] - a[1]);
            let out = ((a[0] - centre[0]) * dw - (a[1] - centre[1]) * dx).signum() / dx.hypot(dw)
                * if needle { -1.0 } else { 1.0 };
            let m = [dw * out, -dx * out];
            let left = v::<f64>(m[0], -s * m[1], c * m[1]).cross(v(0.0, c, s));
            let runs = v::<f64>(dx, -s * dw, c * dw).dot(left) > 0.0;
            let ends = [curve(keys[k], on(a)), curve(keys[(k + 1) % n], on(b))];
            let ends = if runs { ends } else { [ends[1], ends[0]] };
            corner_along(p, (plane(p, on(m)), true), on(m), (ray, ray), ends)
        })
        .collect()
}

/// Rings with corners a few to tens of the band from a wall, on rays a few of
/// it from a wedge's end, at arms from a hundredth to a hundred: the exact
/// verdict of the cut against what is read.
#[test]
fn near_the_band() {
    let mut rng = fuzz::start("thorn_review_near");
    let mut u = || rng.unit();
    let k = edges(20);
    let z = band().zero();
    let kz = band().escalate();
    let mut n = std::collections::BTreeMap::<String, usize>::new();
    let mut bad = 0;
    for i in 0..fuzz::scaled(3000) {
        let p = apexes::<f64>()[usize::from(u() < 0.3)];
        let void = u() < 0.5;
        let kissing = u() < 0.4;
        let len = 10f64.powf(-2.0 + 4.0 * u());
        let arm = len.min(2.0);
        let half = arm * arm / 2.0;
        let phi: f64 = 10.0;
        let r1 = 0.2 + 2.0 * u();
        let radii = [r1, r1 * (1.05 + 3.0 * u())];
        // Off an end by some multiple of the band, or anywhere in it.
        let off = [0.0, 0.3, 0.9, 1.5, 3.0, 9.0, 11.0, 15.0, 40.0, 1e3][(10.0 * u()) as usize] * z
            / arm
            * if u() < 0.5 { 1.0 } else { -1.0 };
        let place = (4.0 * u()) as usize;
        let deg = match place {
            0 => phi + off.to_degrees(),
            1 => phi + 90.0 + off.to_degrees(),
            _ => phi + 1.0 + 88.0 * u(),
        };
        let lune = |turn: f64, k: &[EdgeKey]| {
            lune_at::<f64>(p, radii, turn, void, [k[0], k[1], k[2]], phi.to_radians())
        };
        let mut link = lune(1.0, &k[..3]);
        if kissing {
            link.extend(lune(-1.0, &k[3..6]));
        } else {
            link.push(whole(p, v(0.0, 0.0, if void { -1.0 } else { 1.0 })));
        }
        let c2 = (deg - phi).to_radians().cos().powi(2);
        let (low, high) = (-c2 / radii[0], -c2 / radii[1]);
        let hair = |x: f64| x * kz / half;
        let m = [
            -30.0, -5.0, -1.2, -0.5, -0.05, 0.0, 0.05, 0.5, 1.2, 5.0, 30.0,
        ];
        let mut pick = || m[(11.0 * u()) as usize];
        let (a, b) = (pick(), pick());
        // One corner `a` over the low sheet, one `b` under the high one.
        let mid = low + (high - low) * (0.3 + 0.4 * u());
        let w = 0.05 + 0.3 * u();
        let shift = 0.6 * (u() - 0.5) + if place == 0 { 0.4 } else { 0.0 };
        let at = [
            [low + hair(a), shift - w],
            [mid, shift],
            [high - hair(b), shift + w * u()],
        ];
        // Drop slivers of rings.
        let area = (at[1][0] - at[0][0]) * (at[2][1] - at[0][1])
            - (at[2][0] - at[0][0]) * (at[1][1] - at[0][1]);
        if area.abs() * half < 50.0 * kz {
            continue;
        }
        link.extend(ring_at(p, &k[8..], (deg, 0.0, len), &at, !void));
        let got = read(p, link);
        // The germ's own verdict.
        let on_cap = place == 0 && off == 0.0;
        let inside_w = deg > phi && deg < phi + 90.0;
        let truth = if on_cap {
            a > 0.0 && b > 0.0 && at.iter().all(|q| q[1] > 0.0)
        } else {
            inside_w && a > 0.0 && b > 0.0 && low + hair(a) < high && high - hair(b) > low
        };
        // Within the band's zero of the cap's ray either way is on it.
        let truth = if place == 0 && off.abs() * arm < z {
            a > 0.0 && b > 0.0 && at.iter().all(|q| q[1] > 0.0)
        } else {
            truth
        };
        let sure = off.abs() * arm > 20.0 * z || place > 1;
        let tag = match &got {
            TouchVerdict::Rest(_) => "rest",
            TouchVerdict::Crossing => "crossing",
            TouchVerdict::Unread(TouchUnread::InBand) => "band",
            _ => "unreadable",
        };
        *n.entry(format!("place {} truth {truth} got {tag}", place.min(2)))
            .or_default() += 1;
        let wrong = match tag {
            "rest" => !truth,
            "crossing" => truth,
            _ => false,
        };
        // Read where nothing is near.
        let lost = sure
            && place > 1
            && a.abs() >= 1.2
            && b.abs() >= 1.2
            && (high - low) * half > 70.0 * kz
            && tag != "rest"
            && tag != "crossing";
        if wrong || lost {
            bad += 1;
            if bad < 25 {
                eprintln!(
                    "{} {i}: void {void} kissing {kissing} len {len:e} deg {deg} place {place} off/z {} radii {radii:?} a {a} b {b} {at:?} at {p:?}: {got:?}",
                    if wrong { "WRONG" } else { "LOST" },
                    off * arm / z
                );
            }
        }
    }
    eprintln!("NEAR {n:#?} bad {bad} {}", fuzz::replay());
    assert_eq!(bad, 0);
}

/// `f` read with the probe's switch at `k` (1: as main reads; 2: without the
/// check that each pair is of the ring's kind).
pub(super) fn with<R>(k: u8, f: impl FnOnce() -> R) -> R {
    rest::PROBE.with(|p| p.set(k));
    let r = f();
    rest::PROBE.with(|p| p.set(0));
    r
}

fn tag(got: &TouchVerdict) -> &'static str {
    match got {
        TouchVerdict::Rest(_) => "rest",
        TouchVerdict::Crossing => "crossing",
        TouchVerdict::Unread(TouchUnread::InBand) => "band",
        _ => "unreadable",
    }
}

/// Links of many shapes, one to three rings, planes at large: old against new,
/// with and without the kind check, and each link's faces in another order.
#[test]
fn old_and_new() {
    let mut rng = fuzz::start("thorn_review_old_new");
    let mut u = || rng.unit();
    let k = edges(40);
    let mut n = std::collections::BTreeMap::<String, usize>::new();
    let mut shown = std::collections::BTreeMap::<String, usize>::new();
    for i in 0..fuzz::scaled(4000) {
        let p = Point3::<f64>::origin();
        let shape = (6.0 * u()) as usize;
        let hollow = u() < 0.5;
        let mut planar = false;
        let mut corners_at = None;
        let mut link = match shape {
            0 | 1 => {
                let mut l = lune_at(
                    p,
                    [1.0, 2.0],
                    1.0,
                    hollow,
                    [k[0], k[1], k[2]],
                    10f64.to_radians(),
                );
                if shape == 1 {
                    l.extend(lune_at(
                        p,
                        [1.0, 2.0],
                        -1.0,
                        hollow,
                        [k[3], k[4], k[5]],
                        10f64.to_radians(),
                    ));
                } else {
                    l.push(whole(p, v(0.0, 0.0, if hollow { -1.0 } else { 1.0 })));
                }
                l
            }
            2 | 3 => {
                let from = 47.0 + 25.0 * u();
                let to = 95.0 + 35.0 * u();
                let at = Corners {
                    rod: [to - 110.0, to],
                    seam: (u() < 0.3).then_some(from - 10.0),
                    bore: [from, from + 120.0],
                    hollow,
                    swapped: u() < 0.5,
                    walls: [Walls::Cylinders, Walls::Cones, Walls::Tori][(3.0 * u()) as usize],
                };
                corners_at = Some(at);
                two_corners(p, at)
            }
            4 => ridge_end(
                p,
                6.0 * u(),
                [Ridge::Rests(0.5 + u()), Ridge::Cone, Ridge::Sunk][(3.0 * u()) as usize],
            ),
            _ => crescent(p, 0.5 + u(), [k[6], k[7], k[8], k[9]]),
        };
        // A plane at large, or one nearly through the wedge, or tilted a hair.
        if u() < 0.25 {
            let t = std::f64::consts::TAU * u();
            let tilt = if u() < 0.5 { 0.0 } else { u() - 0.5 };
            link.push(whole(p, v::<f64>(tilt, t.cos(), t.sin()).normalize()));
            planar = true;
        }
        let rings = 1 + (3.0 * u()) as usize;
        let first = [10.0, 100.0, 55.0, 90.0, 360.0 * u(), 10.0 + 90.0 * u()][(6.0 * u()) as usize];
        let mut degs = Vec::new();
        for r in 0..rings {
            let deg = if r > 0 && u() < 0.4 {
                first
            } else if r == 0 {
                first
            } else {
                360.0 * u()
            };
            let mid = if u() < 0.7 {
                -0.7 * u()
            } else {
                1.5 * (u() - 0.5)
            };
            let t = 0.01 + 0.2 * u();
            let w = 0.4 * (u() - 0.5);
            let at = [[mid - t, w - 0.1], [mid + t, w], [mid - 0.5 * t, w + 0.1]];
            let tip = if u() < 0.8 { 0.0 } else { 0.2 * (u() - 0.5) };
            let needle = u() < 0.4;
            degs.push((deg, tip, at, needle));
            link.extend(ring_at(p, &k[12 + 3 * r..], (deg, tip, 2.0), &at, needle));
        }
        let old = with(1, || read(p, link.clone()));
        let kindless = with(2, || read(p, link.clone()));
        let new = read(p, link.clone());
        // The cut's own verdict, where it is known.
        let rests = if planar || shape > 3 || degs.iter().any(|d| d.1 != 0.0) {
            None
        } else {
            let mut fine = true;
            let mut shaky = false;
            for (n, &(deg, _, at, needle)) in degs.iter().enumerate() {
                let cut = match corners_at {
                    Some(c) => cut_of_corners(c, deg),
                    None => cut_of_lune(hollow, shape == 1, deg.rem_euclid(360.0)),
                };
                let mid = [0, 1].map(|i| at.iter().map(|q| q[i]).sum::<f64>() / 3.0);
                for j in 0..3 {
                    for (r, t) in (0..=30).flat_map(|r| (0..=30).map(move |t| (r, t))) {
                        let (r, t) = (0.999 * f64::from(r) / 30.0, f64::from(t) / 30.0);
                        let (a, b) = (at[j], at[(j + 1) % 3]);
                        let q = [0, 1].map(|i| mid[i] + r * (a[i] + t * (b[i] - a[i]) - mid[i]));
                        fine &= cut(q) == needle;
                    }
                }
                shaky |= degs[..n].iter().any(|d| d.0 == deg);
            }
            (!shaky || !fine).then_some(fine)
        };
        let why = tag(&new);
        if let Some(rests) = rests {
            if why == "rest" && !rests || why == "crossing" && rests {
                eprintln!("WRONG {why} {i}: shape {shape} hollow {hollow} {corners_at:?} {degs:?}");
            }
            *n.entry(format!("oracle rests {rests}: {why}")).or_default() += 1;
        }
        let mut turned = link;
        turned.reverse();
        let back = read(p, turned);
        let mut note = |key: String| {
            *n.entry(key.clone()).or_default() += 1;
            let s = shown.entry(key.clone()).or_default();
            *s += 1;
            if *s <= 2 && !key.ends_with("same") {
                eprintln!("{key} {i}: shape {shape} hollow {hollow} {degs:?}");
            }
        };
        if tag(&old) == tag(&new) {
            note(format!("{} same", tag(&new)));
        } else {
            note(format!("OLD {} NEW {} rings {rings}", tag(&old), tag(&new)));
        }
        if tag(&kindless) != tag(&new) {
            note(format!("KINDLESS {} NEW {}", tag(&kindless), tag(&new)));
        }
        if tag(&back) != tag(&new) {
            note(format!("REVERSED {} NEW {}", tag(&back), tag(&new)));
        }
    }
    eprintln!("OLDNEW {n:#?} {}", fuzz::replay());
}

/// Rings a few of the band from a mouth's ray and a few from a wall, beside
/// two corners: a verdict given agrees with the cut on the ray's own side,
/// or, within the band of the mouth, on both.
#[test]
fn near_a_mouth() {
    let mut rng = fuzz::start("thorn_review_mouth");
    let mut u = || rng.unit();
    let k = edges(20);
    let (z, kz) = (band().zero(), band().escalate());
    let mut n = std::collections::BTreeMap::<String, usize>::new();
    let mut bad = 0;
    for i in 0..fuzz::scaled(3000) {
        let p = Point3::<f64>::origin();
        let (from, to) = (47.0 + 25.0 * u(), 100.0 + 25.0 * u());
        let at = Corners {
            rod: [to - 110.0, to],
            seam: None,
            bore: [from, from + 120.0],
            hollow: u() < 0.5,
            swapped: u() < 0.5,
            walls: [Walls::Cylinders, Walls::Cones, Walls::Tori][(3.0 * u()) as usize],
        };
        if ((to - from) - 50.0).abs() < 0.5 {
            continue;
        }
        let len = 10f64.powf(-1.5 + 3.0 * u());
        let arm = len.min(2.0);
        let half = arm * arm / 2.0;
        let mult = [0.0, 0.5, 1.5, 5.0, 9.0, 12.0, 30.0, 1e3, 1e4][(9.0 * u()) as usize];
        let off = mult * z / arm * if u() < 0.5 { 1.0 } else { -1.0 };
        let deg = [from, to][usize::from(u() < 0.5)] + off.to_degrees();
        let (s, c) = deg.to_radians().sin_cos();
        let h = |a: f64, b: f64| match at.walls {
            Walls::Tori => -1.5 * a * a - 0.5 * b * b,
            _ => -a * a,
        };
        let (low, high) = (h(s, c), h(c, s));
        let m = [-30.0, -1.2, 0.5, 1.2, 5.0, 30.0, 1e3];
        let mut pick = || m[(7.0 * u()) as usize] * kz / half;
        let (a, b) = (low + pick(), high - pick());
        let w = 0.3 * (u() - 0.5);
        let ring = [[a, w - 0.1], [0.5 * (low + high), w + 0.1], [b, w - 0.05]];
        if (b - a).abs() * 0.1 * half < 50.0 * kz {
            continue;
        }
        let mut link = two_corners(p, at);
        link.extend(ring_at(p, &k[8..], (deg, 0.0, len), &ring, at.hollow));
        let got = read(p, link);
        let cut = cut_of_corners(at, deg);
        let mut holds = true;
        for j in 0..3 {
            for t in 0..=40 {
                let t = f64::from(t) / 40.0;
                let (x, y) = (ring[j], ring[(j + 1) % 3]);
                holds &= cut([0, 1].map(|i| x[i] + t * (y[i] - x[i]))) == at.hollow;
            }
        }
        let g = tag(&got);
        *n.entry(format!("off {mult} truth {holds}: {g}"))
            .or_default() += 1;
        if g == "rest" && !holds || g == "crossing" && holds {
            bad += 1;
            if bad < 12 {
                eprintln!("WRONG {g} {i}: {at:?} deg {deg} off {mult} len {len} {ring:?}");
            }
        }
    }
    eprintln!("MOUTH {n:#?} bad {bad} {}", fuzz::replay());
}

/// Two voids one over the other on one wedge, a ring in one, in the other, in
/// the wall between, or through it.
#[test]
fn stacked_voids() {
    let p = Point3::<f64>::origin();
    let k = edges(20);
    for void in [true, false] {
        for swap in [false, true] {
            for (what, x) in [
                ("low", -0.375),
                ("wall", -0.21),
                ("high", -0.145),
                ("over", -0.05),
                ("none", 9.0),
            ] {
                let l = |r, i: usize| {
                    lune_at(
                        p,
                        r,
                        1.0,
                        void,
                        [k[i], k[i + 1], k[i + 2]],
                        10f64.to_radians(),
                    )
                };
                let (a, b) = (l([1.0, 2.0], 0), l([3.0, 4.0], 3));
                let mut link = if swap {
                    b.into_iter().chain(a).collect::<Vec<_>>()
                } else {
                    a.into_iter().chain(b).collect()
                };
                link.push(whole(p, v(0.0, 0.0, if void { -1.0 } else { 1.0 })));
                if x < 1.0 {
                    link.extend(ring_at(
                        p,
                        &k[8..],
                        (55.0, 0.0, 2.0),
                        &[[x - 0.01, -0.1], [x + 0.01, 0.0], [x - 0.005, 0.1]],
                        !void,
                    ));
                }
                eprintln!("STACK void {void} swap {swap} {what}: {:?}", read(p, link));
            }
        }
    }
}
