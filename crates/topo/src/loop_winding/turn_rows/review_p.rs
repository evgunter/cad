//! **A second reading of the reader** ([`super::super::turn`]): shapes of
//! its own, held against a branch-and-bound search of the plane.

use super::*;

/// Whether no two edges of `poly` meet but at the corner they share.
fn simple(poly: &[P]) -> bool {
    let n = poly.len();
    let seg = |i: usize| (poly[i], poly[(i + 1) % n]);
    let side = |a: P, b: P, c: P| cross(sub(b, a), sub(c, a));
    for i in 0..n {
        for k in i + 1..n {
            let ((a, b), (c, d)) = (seg(i), seg(k));
            let next = k == i + 1 || (i == 0 && k == n - 1);
            if next {
                // Folding straight back is the one way neighbours overlap.
                let (u, v) = if k == i + 1 {
                    (sub(a, b), sub(d, c))
                } else {
                    (sub(b, a), sub(c, d))
                };
                if cross(u, v).abs() < 1e-12 * norm(u) * norm(v) && u[0] * v[0] + u[1] * v[1] > 0.0
                {
                    return false;
                }
                continue;
            }
            if side(a, b, c) * side(a, b, d) <= 0.0 && side(c, d, a) * side(c, d, b) <= 0.0 {
                return false;
            }
        }
    }
    true
}

/// How deep the deepest point inside `poly` stands, to `tol`, by cells of
/// the plane, the most hopeful first: 0 where none stands past `floor`.
fn deepest(poly: &[P], floor: f64, tol: f64) -> f64 {
    let n = poly.len();
    let depth = |q: P| {
        let d = (0..n)
            .map(|i| off(q, poly[i], poly[(i + 1) % n]))
            .fold(f64::MAX, f64::min);
        if winds(poly, q) == 0.0 { -d } else { d }
    };
    let ends = |k: usize| {
        poly.iter()
            .fold((f64::MAX, f64::MIN), |(l, h), p| (l.min(p[k]), h.max(p[k])))
    };
    let ((x0, x1), (y0, y1)) = (ends(0), ends(1));
    let half = (x1 - x0).min(y1 - y0) * 0.5;
    let mut heap = std::collections::BinaryHeap::new();
    // A cell by its bound, in whole thousandths of `tol` for the order.
    let key = |bound: f64| (bound / tol * 1e3) as i64;
    let mut best = 0.0_f64;
    // What a cell has to promise to be looked into.
    let past = |best: f64| if best > floor { best + tol } else { floor };
    let mut cells = Vec::new();
    let mut x = x0 + half;
    while x < x1 + half {
        let mut y = y0 + half;
        while y < y1 + half {
            cells.push(([x, y], half));
            y += 2.0 * half;
        }
        x += 2.0 * half;
    }
    let mut store: Vec<(P, f64)> = Vec::new();
    loop {
        for (c, h) in cells.drain(..) {
            let d = depth(c);
            best = best.max(d);
            let bound = d + h * core::f64::consts::SQRT_2;
            if bound > past(best) {
                store.push((c, h));
                heap.push((key(bound), store.len() - 1));
            }
        }
        let Some((k, i)) = heap.pop() else {
            return if best > floor { best } else { 0.0 };
        };
        if k <= key(past(best)) {
            return if best > floor { best } else { 0.0 };
        }
        let (c, h) = store[i];
        let h = h * 0.5;
        for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
            cells.push(([c[0] + sx * h, c[1] + sy * h], h));
        }
    }
}

/// The ribbon `w` wide (`w(i)` at corner `i`) about the path `mid`,
/// counter-clockwise.
fn ribbon(mid: &[P], w: impl Fn(usize) -> f64) -> Vec<P> {
    let n = mid.len();
    let unit = |a: P, b: P| {
        let d = sub(b, a);
        [d[0] / norm(d), d[1] / norm(d)]
    };
    let (mut right, mut left) = (Vec::new(), Vec::new());
    for i in 0..n {
        let into = unit(mid[i.max(1) - 1], mid[i.max(1)]);
        let out = unit(mid[i.min(n - 2)], mid[i.min(n - 2) + 1]);
        let s = [into[0] + out[0], into[1] + out[1]];
        let len2 = s[0] * s[0] + s[1] * s[1];
        // The mitre: along the bisector's normal by w/2 over cos(half turn).
        let m = [-s[1] * w(i) / len2, s[0] * w(i) / len2];
        left.push([mid[i][0] + m[0], mid[i][1] + m[1]]);
        right.push([mid[i][0] - m[0], mid[i][1] - m[1]]);
    }
    right.extend(left.into_iter().rev());
    right
}

/// A loop of family `kind`, in units of ε.
fn drawn(rng: &mut Rng, kind: usize) -> Vec<P> {
    let w = rng.range(1.7, 2.8);
    let turn = |t: f64, r: f64| [r * t.cos(), r * t.sin()];
    match kind {
        // A spiral of one to four turns.
        0 => {
            let (turns, per) = (1 + rng.below(4), 6 + rng.below(10));
            let pitch = rng.range(1.3, 3.0) * w;
            let mid: Vec<P> = (0..=turns * per)
                .map(|i| {
                    let t = i as f64 / per as f64;
                    turn(t * core::f64::consts::TAU, 3.0 * w + pitch * t)
                })
                .collect();
            ribbon(&mid, |_| w)
        }
        // A comb: a thin back and thin teeth.
        1 => {
            let teeth = 2 + rng.below(8);
            let (gap, high) = (rng.range(0.5, 6.0), rng.range(2.0, 60.0));
            let pitch = w + gap;
            let mut out = vec![[0.0, 0.0], [teeth as f64 * pitch - gap, 0.0]];
            for k in (0..teeth).rev() {
                let x = k as f64 * pitch;
                let h = w + high * rng.range(0.5, 1.0);
                out.extend([[x + w, h], [x, h]]);
                if k > 0 {
                    out.extend([[x, w], [x - gap, w]]);
                }
            }
            // The first corner stands above the back's end already.
            out
        }
        // A star with narrow points about a small body.
        2 => {
            let n = 3 + rng.below(9);
            let r = rng.range(0.9, 1.9);
            let far = rng.log_uniform(3.0, 60.0);
            (0..2 * n)
                .map(|i| {
                    let t = (i as f64 + 0.3 * rng.unit()) * core::f64::consts::PI / n as f64;
                    turn(
                        t,
                        if i % 2 == 0 {
                            far * rng.range(0.6, 1.0)
                        } else {
                            r
                        },
                    )
                })
                .collect()
        }
        // A thin corridor to a pocket of many short edges.
        3 => {
            let (long, t) = (rng.log_uniform(20.0, 300.0), rng.range(0.1, 0.8));
            let (n, r) = (5 + rng.below(40), rng.range(1.0, 1.8));
            let open = (t * 0.5 / r).min(0.9).asin();
            let mut out: Vec<P> = (0..=n)
                .map(|i| {
                    let s = i as f64 / n as f64;
                    turn(open + s * (core::f64::consts::TAU - 2.0 * open), r)
                })
                .collect();
            out.extend([[long, -t * 0.5], [long, t * 0.5]]);
            out
        }
        // A path that wanders, of uneven width.
        4 => {
            let n = 3 + rng.below(20);
            let (mut at, mut way) = ([0.0, 0.0], 0.0_f64);
            let mut mid = vec![at];
            for _ in 0..n {
                way += rng.range(-0.9, 0.9);
                let s = rng.range(2.0, 14.0);
                at = [at[0] + s * way.cos(), at[1] + s * way.sin()];
                mid.push(at);
            }
            let widths: Vec<f64> = mid.iter().map(|_| rng.range(0.4, 2.7)).collect();
            ribbon(&mid, |i| widths[i])
        }
        // A triangle or a kite with unlike ends.
        5 => {
            let long = rng.log_uniform(3.0, 500.0);
            let s = rng.unit();
            let (up, down) = (rng.range(0.2, 3.6), rng.range(0.0, 2.0));
            if rng.below(2) == 0 {
                vec![[0.0, 0.0], [long, 0.0], [long * s, up + down]]
            } else {
                vec![[0.0, 0.0], [long * s, -down], [long, 0.0], [long * s, up]]
            }
        }
        // A cross of thin arms, whose room is in the middle.
        _ => {
            let n = 3 + rng.below(4);
            let t = rng.range(0.3, 1.9);
            let far = rng.log_uniform(4.0, 200.0);
            let half = core::f64::consts::PI / n as f64;
            let inner = t * 0.5 / half.sin();
            let mut out = Vec::new();
            for i in 0..n {
                let way = 2.0 * half * i as f64;
                let end = far * rng.range(0.7, 1.0);
                let (c, s) = (way.cos(), way.sin());
                out.push([end * c + t * 0.5 * s, end * s - t * 0.5 * c]);
                out.push([end * c - t * 0.5 * s, end * s + t * 0.5 * c]);
                out.push(turn(way + half, inner));
            }
            out
        }
    }
}

const KINDS: [&str; 7] = [
    "spiral", "comb", "star", "pocket", "wander", "triangle", "cross",
];

/// `poly` from its `by`th corner.
fn from(poly: &[P], by: usize) -> Loop {
    let mut p = poly.to_vec();
    p.rotate_left(by % poly.len());
    polygon(&p)
}

/// **No shape drawn here is read the wrong way, or read where a movement
/// takes it back; and two readings of one loop, from another corner, the
/// other way round or at `Interval`, never part.** Prints how many of
/// those with a point ε off are refused.
#[test]
fn shapes_of_another_hand_are_read_right_or_refused() {
    let mut rng = fuzz::start("loop_turn_review_p");
    let b = band(1.0);
    let mut table = [[0usize; 6]; 7];
    let mut most = [0.0_f64; 7];
    for i in 0..fuzz::scaled(700) {
        let kind = i % 7;
        let poly = drawn(&mut rng, kind);
        if !simple(&poly) || area(&poly) <= 0.0 {
            continue;
        }
        let row = &mut table[kind];
        row[0] += 1;
        let read = polygon(&poly).read(1.0, b);
        let good = |r: &LoopWinding| *r == LoopWinding::Wound(Ok(NonzeroSign::Positive));
        let refused = |r: &LoopWinding| matches!(r, LoopWinding::Wound(Err(u)) if !u.crosses);
        assert!(good(&read) || refused(&read), "{poly:?}: {read:?}");
        if good(&read) {
            // Any point will do.
            let deep = deepest(&poly, 0.998, 1e3);
            assert!(deep > 0.0, "{poly:?}: read with no point 1ε off");
        } else {
            let deep = deepest(&poly, 1.002, 0.02);
            row[1] += 1;
            if deep > 0.0 {
                row[2] += 1;
                most[kind] = most[kind].max(deep);
            }
        }
        let by = 1 + rng.below(poly.len() - 1);
        let again = from(&poly, by).read(1.0, b);
        let back = polygon(&poly).back().read(-1.0, b);
        // A box costs many times a number, so it is asked of some.
        let boxed = if i % 5 == 0 {
            polygon(&poly).read_at(1.0, b, Interval::from_certified::<f64>)
        } else {
            read
        };
        for (k, other) in [again, back, boxed].iter().enumerate() {
            assert!(good(other) || refused(other), "{poly:?}: {k}: {other:?}");
            row[3 + k] += usize::from(good(other) != good(&read));
        }
    }
    println!(
        "kind: met, refused, refused though a point is 1ε off, parts: corner/back/Interval; deepest refused"
    );
    for ((name, row), most) in KINDS.iter().zip(table).zip(most) {
        println!("{name}: {row:?} {most:.3}");
    }
}

/// `n` corridor edges a side, `t` wide and `long` in all, to a square
/// pocket of side `s`.
fn corridor(n: usize, long: f64, t: f64, s: f64) -> Vec<P> {
    let x = |i: usize| long * i as f64 / n as f64;
    let mut out: Vec<P> = (0..=n).map(|i| [x(i), 0.0]).collect();
    out.extend([
        [long, -(s - t) * 0.5],
        [long + s, -(s - t) * 0.5],
        [long + s, (s + t) * 0.5],
        [long, (s + t) * 0.5],
    ]);
    out.extend((0..=n).rev().map(|i| [x(i), t]));
    out
}

/// **Which corner a loop is stored from does not say whether it reads**: a
/// corridor of 700 edges a side, 0.3 ε wide, to a square pocket 37 000 ε
/// across. More than 256 edges are looked from in steps, and where the
/// pocket's five fall between two of them no point of it is found.
#[test]
fn a_loop_of_many_edges_reads_from_every_corner_or_from_none() {
    let e = 1e-9;
    let poly = corridor(700, 1.0, 0.3 * e, (1.4 * e).sqrt());
    let read: Vec<bool> = (0..16)
        .map(|by| {
            from(&poly, by).read(1.0, band(e)) == LoopWinding::Wound(Ok(NonzeroSign::Positive))
        })
        .collect();
    assert!(read.iter().all(|&r| r == read[0]), "{read:?}");
}

/// **A star with narrow points is read off its middle, from any corner and
/// either way round**: `n` points 60 ε long about a middle whose centre
/// stands well over ε off every edge. A disc grown on an edge starts out in
/// a point, and the climb's eight ways, which are the first edge's, seldom
/// run along it.
#[test]
fn a_star_with_narrow_points_reads_off_its_middle() {
    let mut unread = Vec::new();
    for (n, r) in [
        (3, 1.5),
        (5, 1.9),
        (9, 3.0),
        (20, 8.0),
        (40, 15.0),
        (80, 30.0),
    ] {
        for far in [60.0, 400.0, 4000.0] {
            let star: Vec<P> = (0..2 * n)
                .map(|i| {
                    let t = (f64::from(i) + 0.1) * core::f64::consts::PI / f64::from(n);
                    let d = if i % 2 == 0 { far } else { r };
                    [d * t.cos(), d * t.sin()]
                })
                .collect();
            let corners = star.len();
            let deep = (0..corners)
                .map(|i| off([0.0, 0.0], star[i], star[(i + 1) % corners]))
                .fold(f64::MAX, f64::min);
            assert!(deep > 1.2, "{n} points: the middle stands {deep} off");
            let ok = |l: Loop, up: f64| {
                l.read(up, band(1.0)) == LoopWinding::Wound(Ok(NonzeroSign::Positive))
            };
            let way = [
                ok(from(&star, 0), 1.0),
                ok(from(&star, 1), 1.0),
                ok(from(&star, 0).back(), -1.0),
            ];
            if way != [true; 3] {
                unread.push((n, far, (deep * 100.0).round() / 100.0, way));
            }
        }
    }
    assert!(
        unread.is_empty(),
        "refused, as (points, length, centre's distance in ε, read from two corners and backward): \
         {unread:?}"
    );
}

/// **A thin closed edge is read where a point stands ε off it**: an
/// ellipse 1 m by `b`, whose centre stands `b` off its edge. Its own far
/// side is no other edge, so no disc is grown between the two, and its
/// length bound is a tenth over its length.
#[test]
fn a_thin_closed_edge_reads_off_its_own_centre() {
    let mut unread = Vec::new();
    for e in EPS {
        for b in [1.05, 1.2, 1.35, 1.6, 2.0] {
            let c = Curve3::Ellipse(geom::Ellipse::new(
                geom::Frame::new(at3([0.0, 0.0]), Vec3::unit_z(), Vec3::unit_x()),
                geom_core::Size::fixture(1.0),
                geom_core::Size::fixture(b * e),
            ));
            let read = Body::closed_curve_winding(
                (&c, (0.0, core::f64::consts::TAU)),
                Vec3::unit_z(),
                band(e),
            );
            if read != LoopWinding::Wound(Ok(NonzeroSign::Positive)) {
                unread.push((e, b));
            }
        }
    }
    assert!(unread.is_empty(), "unread, as (ε, b in ε): {unread:?}");
}

/// **The turn is the plane's own**: moved far off, tilted, and with its
/// corners pushed off the plane by some ε, a loop reads as it does flat,
/// or refuses.
#[test]
fn a_loop_in_a_tilted_plane_far_off_reads_as_it_does_flat() {
    let mut rng = fuzz::start("loop_turn_review_p_tilt");
    let mut counts = std::collections::BTreeMap::<String, [usize; 3]>::new();
    for i in 0..fuzz::scaled(1500) {
        let e = EPS[i % 3];
        let far = [0.0, 1.0, 100.0][rng.below(3)];
        let poly: Vec<P> = if i % 2 == 0 {
            drawn(&mut rng, i % 7)
                .iter()
                .map(|p| p.map(|x| x * e))
                .collect()
        } else {
            thin_loop(&mut rng, e).sampled(12)
        };
        if !simple(&poly) || area(&poly) <= 0.0 {
            continue;
        }
        let mut dir = || {
            Vec3::new(
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
                rng.range(-1.0, 1.0),
            )
        };
        let n = dir().normalize();
        let u = n.cross(dir()).normalize();
        let v = n.cross(u);
        let o = Point3::new(0.0, 0.0, 0.0) + dir() * far;
        let up: Vec<f64> = poly.iter().map(|_| rng.range(-3.0, 3.0) * e).collect();
        let at = |k: usize| {
            let k = k % poly.len();
            o + u * poly[k][0] + v * poly[k][1] + n * up[k]
        };
        let sides = (0..poly.len())
            .map(|k| Side {
                name: named(k),
                from: at(k),
                to: at(k + 1),
                curve: None,
            })
            .collect();
        let got = Body::winding_of((sides, 0), n, band(e));
        let flat = polygon(&poly).read(1.0, band(e));
        let ok = |r: &LoopWinding| *r == LoopWinding::Wound(Ok(NonzeroSign::Positive));
        let row = counts.entry(format!("{e:e} at {far}")).or_default();
        row[0] += 1;
        row[1] += usize::from(ok(&got) != ok(&flat));
        if !ok(&got) && !matches!(&got, LoopWinding::Wound(Err(u)) if !u.crosses) {
            row[2] += 1;
            println!(
                "{e:e} far {far}: {got:?} flat {flat:?} area {:e} {} edges",
                area(&poly),
                poly.len()
            );
        }
    }
    println!("met, parts from flat, wrong or crossing: {counts:?}");
    assert!(counts.values().all(|row| row[2] == 0), "{counts:?}");
}

/// Loops that cross themselves at random: where the mean width and the
/// reader both read, do they agree?
#[test]
fn a_crossing_loop_reads_as_its_mean_width_did() {
    let mut rng = fuzz::start("loop_turn_review_p_cross");
    let b = band(1.0);
    let (mut both, mut old, mut new, mut other) = (0, 0, 0, 0);
    let mut parted = 0;
    for _ in 0..fuzz::scaled(3000) {
        let n = 4 + rng.below(6);
        let (x, y) = (rng.log_uniform(5.0, 1000.0), rng.log_uniform(3.0, 60.0));
        let poly: Vec<P> = (0..n)
            .map(|_| [rng.range(0.0, x), rng.range(0.0, y)])
            .collect();
        let length: f64 = (0..n).map(|i| norm(sub(poly[(i + 1) % n], poly[i]))).sum();
        let mean = area(&poly) / length;
        let read = polygon(&poly).read(1.0, b);
        let was = (mean.abs() >= 10.0).then(|| mean > 0.0);
        let is = match read {
            LoopWinding::Wound(Ok(t)) => Some(t == NonzeroSign::Positive),
            _ => None,
        };
        let by = 1 + rng.below(n - 1);
        let again = match from(&poly, by).read(1.0, b) {
            LoopWinding::Wound(Ok(t)) => Some(t == NonzeroSign::Positive),
            _ => None,
        };
        if let (Some(a), Some(b)) = (is, again) {
            assert_eq!(a, b, "{poly:?} from {by}");
        }
        parted += usize::from(is.is_some() != again.is_some());
        match (was, is) {
            (Some(a), Some(b)) if a == b => both += 1,
            (Some(_), Some(_)) => {
                other += 1;
                println!("other way: {poly:?}");
            }
            (Some(_), None) => old += 1,
            (None, Some(_)) => new += 1,
            (None, None) => {}
        }
    }
    println!(
        "both {both}, only the mean width {old}, only here {new}, other way {other}; read from one corner alone {parted}"
    );
    assert_eq!(
        (old, other),
        (0, 0),
        "read by the mean width and not here, or the other way"
    );
}

/// **A piece's length bound is no less than the piece**, for every closed
/// carrier drawn, and a dual reads its value's turn.
#[test]
fn a_piece_is_no_longer_than_its_bound() {
    let mut rng = fuzz::start("loop_turn_review_p_piece");
    let mut worst = f64::MAX;
    for i in 0..fuzz::scaled(600) {
        let frame = geom::Frame::new(at3([1.0, 2.0]), Vec3::unit_z(), Vec3::unit_x());
        let c = match i % 3 {
            0 => Curve3::circle(
                at3([0.0, 0.0]),
                Vec3::unit_z(),
                geom_core::Size::fixture(rng.log_uniform(1e-6, 1e3)),
                Vec3::unit_x(),
            ),
            1 => Curve3::Ellipse(geom::Ellipse::new(
                frame,
                geom_core::Size::fixture(rng.log_uniform(1.0, 1e3)),
                geom_core::Size::fixture(rng.log_uniform(1e-6, 1.0)),
            )),
            _ => {
                let p =
                    |rng: &mut Rng| Point3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), 0.0);
                Curve3::Nurbs(std::sync::Arc::new(
                    geom::NurbsCurve3::new(
                        geom_core::spline::Knots::from(
                            geom_core::spline::KnotVector::clamped(
                                vec![0.0, 0.0, 0.0, 0.0, 0.3, 0.3, 0.7, 1.0, 1.0, 1.0, 1.0],
                                3,
                            )
                            .unwrap(),
                        ),
                        (0..7).map(|_| p(&mut rng)).collect(),
                        (0..7).map(|_| rng.range(0.3, 3.0)).collect(),
                    )
                    .unwrap(),
                ))
            }
        };
        let whole = if i % 3 == 2 {
            1.0
        } else {
            core::f64::consts::TAU
        };
        let width = whole * rng.log_uniform(1e-9, 1.0);
        let a = rng.range(0.0, whole - width);
        let bound = crate::loop_winding::turn::piece_length_of(&c, (a, a + width));
        let at = |k: u32| c.eval(a + width * f64::from(k) / 400.0);
        let long: f64 = (0..400).map(|k| (at(k + 1) - at(k)).norm()).sum();
        // The sum of 400 chords carries its own rounding.
        if width > 1e-5 * whole {
            assert!(
                bound >= long * (1.0 - 1e-9),
                "{i}: {bound:e} under {long:e}"
            );
            worst = worst.min(bound / long);
        }
    }
    println!("least bound over length {worst}");
    for e in EPS {
        for (name, shape) in read_shapes(e) {
            let read = shape.read_at(1.0, band(e), geom_core::Dual64::constant);
            assert_eq!(
                read,
                LoopWinding::Wound(Ok(NonzeroSign::Positive)),
                "{e:e} {name}"
            );
        }
    }
}

/// A zigzag strip that nothing reads, of `n` edges a side.
fn unread_zigzag(n: usize, e: f64) -> Vec<P> {
    let mid: Vec<P> = (0..=n)
        .map(|i| [i as f64 * 1e-2, if i % 2 == 0 { 0.0 } else { 3e-3 }])
        .collect();
    ribbon(&mid, |_| 1.8 * e)
}

/// What a loop that nothing reads costs, straight and of splines.
#[test]
#[ignore = "a timing"]
fn what_an_unread_loop_costs() {
    let e = 1e-9;
    for n in [200, 1000] {
        let poly = unread_zigzag(n, e);
        let straight = polygon(&poly);
        let bent = Loop(
            (0..poly.len())
                .map(|i| {
                    let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
                    let at = |s: f64| at3([a[0] + (b[0] - a[0]) * s, a[1] + (b[1] - a[1]) * s]);
                    let c = Curve3::Nurbs(std::sync::Arc::new(
                        geom::NurbsCurve3::new(
                            geom_core::spline::Knots::from(
                                geom_core::spline::KnotVector::clamped(
                                    vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
                                    2,
                                )
                                .unwrap(),
                            ),
                            vec![at(0.0), at(0.5), at(1.0)],
                            vec![1.0; 3],
                        )
                        .unwrap(),
                    ));
                    (a, Some((c, (0.0, 1.0), true)))
                })
                .collect(),
        );
        for (name, shape) in [("straight", &straight), ("splines", &bent)] {
            let start = std::time::Instant::now();
            let read = shape.read(1.0, band(e));
            println!(
                "{} {name} edges: {:?}, read {}",
                poly.len(),
                start.elapsed(),
                matches!(read, LoopWinding::Wound(Ok(_)))
            );
        }
    }
}
