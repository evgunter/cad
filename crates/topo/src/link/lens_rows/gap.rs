//! **A thorn in the gap of a void, and a needle in a sliver**
//! ([`second_order::in_gap`]): the ring stands along a ray of the pair's
//! wedge, so it is read against the two sheets one order down. It fits
//! between them, and the link rests, or a corner of it is past one, and the
//! link crosses.

use super::*;

/// **A ring of horns along `u`**, at `deg` in the plane `x = 0` from `+y`
/// toward `+z`: one order down the convex polygon of `at`, each corner its
/// height along `+x` and how far it stands toward greater angles, the ray
/// tipped off the plane toward `+x` by the angle `tip`. A thorn of
/// material, or a needle of void. The surfaces are stand-ins: a horn is read
/// by its normal and its edges' bends.
pub(super) fn ring<T: Decide>(
    p: Point3<T>,
    keys: &[EdgeKey],
    (deg, tip): (f64, f64),
    at: &[[f64; 2]],
    needle: bool,
) -> Vec<TangentPiece<T>> {
    let (s, c) = deg.to_radians().sin_cos();
    // The picture's `(height, across)` in the rows' frame.
    let (lift, flat) = tip.sin_cos();
    let on = |[x, w]: [f64; 2]| {
        let (y, z) = (x * lift * c, x * lift * s);
        v::<T>(x * flat, -s * w - y, c * w - z)
    };
    let ray = v::<T>(2.0 * lift, 2.0 * flat * c, 2.0 * flat * s);
    let n = at.len();
    let centre = [0, 1].map(|i| at.iter().map(|q| q[i]).sum::<f64>() / n as f64);
    (0..n)
        .map(|k| {
            let (a, b) = (at[k], at[(k + 1) % n]);
            let (dx, dw) = (b[0] - a[0], b[1] - a[1]);
            let out = ((a[0] - centre[0]) * dw - (a[1] - centre[1]) * dx).signum() / dx.hypot(dw)
                * if needle { -1.0 } else { 1.0 };
            let m = [dw * out, -dx * out];
            // The face lies left of its edge out: `m × u` runs from that
            // edge's corner to the other's.
            let left = v::<f64>(m[0], -s * m[1], c * m[1]).cross(v(0.0, c, s));
            let runs = v::<f64>(dx, -s * dw, c * dw).dot(left) > 0.0;
            let ends = [curve(keys[k], on(a)), curve(keys[(k + 1) % n], on(b))];
            let ends = if runs { ends } else { [ends[1], ends[0]] };
            corner_along(p, (plane(p, on(m)), true), on(m), (ray, ray), ends)
        })
        .collect()
}

/// A triangle about height `x`, `x ± 0.02` high and `±0.1` across.
fn about(x: f64) -> [[f64; 2]; 3] {
    [[x - 0.02, -0.1], [x + 0.02, 0.0], [x - 0.01, 0.1]]
}

fn fits(got: &TouchVerdict) -> bool {
    matches!(got, TouchVerdict::Rest(_))
}

/// **A thorn that fits a void's gap rests, and one that reaches past a
/// sheet crosses**: a lune of radii 1 and 2 turned 10°, in a plane's
/// material, its sheets at −1/2 and −1/4 along 55° ([`lune_at`]). The same
/// of a needle of void in a sliver outside the plane. A thorn in a sliver
/// and a needle in a void refuse in band. A corner within the band of a
/// sheet refuses in band where no other is past one.
///
/// Red where the ring is read against the region round the pair, against one
/// sheet only, by one corner only, or against the wrong side of a sheet.
fn a_ring_in_a_gap_is_read_against_its_sheets<T: Decide>() {
    let mut wrong = Vec::new();
    // Past the band's zero and short of its escalation at the rows' arm, 2.
    let hair = (band().zero() + band().escalate()) / 4.0;
    let [below, high] = [-0.5, -0.25];
    for p in apexes::<T>() {
        let k = edges(6);
        let read_at = |void: bool, needle: bool, at: &[[f64; 2]]| {
            let radii = [1.0, 2.0];
            let mut link = lune_at(p, radii, 1.0, void, [k[0], k[1], k[2]], 10f64.to_radians());
            link.push(whole(p, v(0.0, 0.0, if void { -1.0 } else { 1.0 })));
            link.extend(ring(p, &k[3..], (55.0, 0.0), at, needle));
            read(p, link)
        };
        let mut check = |what: &str,
                         [void, needle]: [bool; 2],
                         at: [[f64; 2]; 3],
                         want: fn(&TouchVerdict) -> bool| {
            let got = read_at(void, needle, &at);
            if !want(&got) {
                wrong.push(format!(
                    "{what}, void {void}, needle {needle}, at {p:?}: {got:?}"
                ));
            }
        };
        let crosses: fn(&TouchVerdict) -> bool = |got| *got == TouchVerdict::Crossing;
        let undecided: fn(&TouchVerdict) -> bool =
            |got| *got == TouchVerdict::Unread(TouchUnread::InBand);
        for void in [true, false] {
            let its = [void, !void];
            check("between the sheets", its, about(-0.375), fits);
            check("through the high sheet", its, about(high), crosses);
            check("through the low sheet", its, about(below), crosses);
            check("above both", its, about(-0.1), crosses);
            check("below both", its, about(-0.7), crosses);
            let through = [[-0.7, 0.0], [-0.1, -0.1], [-0.1, 0.1]];
            check("through both", its, through, crosses);
            for (what, edge, to) in [
                ("on the high sheet", high, 0.0),
                ("a hair under it", high, -hair),
                ("a hair over it", high, hair),
                ("on the low sheet", below, 0.0),
                ("a hair over that", below, hair),
                ("a hair under that", below, -hair),
            ] {
                let near = [[edge + to, 0.0], [-0.375, -0.1], [-0.375, 0.1]];
                check(what, its, near, undecided);
            }
            check("the other kind", [void, void], about(-0.375), undecided);
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_ring_in_a_gap_is_read_against_its_sheets_f64() {
    a_ring_in_a_gap_is_read_against_its_sheets::<f64>();
}

#[test]
fn a_ring_in_a_gap_is_read_against_its_sheets_interval() {
    a_ring_in_a_gap_is_read_against_its_sheets::<Interval>();
}

/// **At an end of the wedge**: along a lune's cap the gap ends at the
/// floor, so a thorn standing on the floor's open side rests, and one that
/// reaches past the floor crosses though it lies between the sheets'
/// heights. Along the pinch there is no gap, so every thorn crosses, two
/// lunes kissing there included.
///
/// Red where the cap is not read, is read turned over, or a pinch's ray is
/// taken for a ray inside the wedge.
fn a_ring_at_an_end_of_a_gap_is_read_against_its_cap<T: Decide>() {
    let mut wrong = Vec::new();
    for p in apexes::<T>() {
        let k = edges(9);
        let lune = |turn: f64, k: &[EdgeKey]| {
            let phi = 10f64.to_radians();
            lune_at::<T>(p, [1.0, 2.0], turn, true, [k[0], k[1], k[2]], phi)
        };
        let mut check = |what: &str, deg, at: [[f64; 2]; 3], kissing, rests: bool| {
            let mut link = lune(1.0, &k[..3]);
            if kissing {
                link.extend(lune(-1.0, &k[3..6]));
            } else {
                link.push(whole(p, v(0.0, 0.0, -1.0)));
            }
            link.extend(ring(p, &k[6..], (deg, 0.0), &at, false));
            let got = read(p, link);
            if rests && !fits(&got) || !rests && got != TouchVerdict::Crossing {
                wrong.push(format!("{what} at {p:?}: {got:?}"));
            }
        };
        let off = |w: f64| about(-0.75).map(|[x, a]| [x, a + w]);
        check("on the floor's open side", 10.0, off(0.3), false, true);
        check("through the floor", 10.0, off(0.0), false, false);
        check("under the floor", 10.0, off(-0.3), false, false);
        check("over the sheets", 10.0, about(-0.3), false, false);
        for x in [-0.3, 0.0, 0.3] {
            check("along the pinch", 100.0, about(x), false, false);
            check("along two lunes' pinch", 100.0, about(x), true, false);
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_ring_at_an_end_of_a_gap_is_read_against_its_cap_f64() {
    a_ring_at_an_end_of_a_gap_is_read_against_its_cap::<f64>();
}

#[test]
fn a_ring_at_an_end_of_a_gap_is_read_against_its_cap_interval() {
    a_ring_at_an_end_of_a_gap_is_read_against_its_cap::<Interval>();
}

/// **What the band leaves open about a ring in a gap refuses in band**, the
/// lune turned 10° in a plane's material as above. The ray a hair off the
/// wedge at the cap, either way, or a hair off the sheets' plane; a corner
/// past a sheet by less than its tilt could be; and two thorns along one ray
/// in the one gap. Tipped well off the sheets, the thorn stands in the
/// plane's material and crosses. Along a mouth's ray, a thorn past the end of
/// a sheet and lower than it is in the open, and is not called a crossing.
///
/// Red where a ray not decided to be inside the wedge is taken for one, a
/// tilt is not charged or not held to zero, two rings in one gap are not held
/// apart, or a sheet is taken to run on past a mouth.
fn a_ring_the_band_leaves_open_is_undecided<T: Decide>() {
    let undecided = TouchVerdict::Unread(TouchUnread::InBand);
    let p = apexes::<T>()[0];
    let k = edges(16);
    let hair = (band().zero() + band().escalate()) / 4.0;
    let link = |rings: &[(f64, f64, [[f64; 2]; 3])]| {
        let phi = 10f64.to_radians();
        let mut link = lune_at::<T>(p, [1.0, 2.0], 1.0, true, [k[0], k[1], k[2]], phi);
        link.push(whole(p, v(0.0, 0.0, -1.0)));
        for (n, &(deg, tip, at)) in rings.iter().enumerate() {
            link.extend(ring(p, &k[3 + 3 * n..], (deg, tip), &at, false));
        }
        read(p, link)
    };
    let mid = about(-0.375);
    for way in [-hair, hair] {
        let got = link(&[(10.0 + way.to_degrees(), 0.0, about(-0.75))]);
        assert_eq!(got, undecided, "a hair off the cap, {way:e}");
        let got = link(&[(55.0, way, mid)]);
        assert_eq!(got, undecided, "a hair off the sheets, {way:e}");
        let got = link(&[(55.0, way.signum() * 0.01, mid)]);
        assert_eq!(got, TouchVerdict::Crossing, "off the sheets, {way:e}");
    }
    // Half of the arm's square times the height is what is read: at 2, twice.
    let past = -0.25 + 0.525 * band().escalate();
    let over = [[past, 0.0], [-0.375, -0.1], [-0.375, 0.1]];
    let got = link(&[(55.0, 0.0, over)]);
    assert_eq!(got, TouchVerdict::Crossing, "just past the high sheet");
    let got = link(&[(55.0, 0.45 * band().zero(), over)]);
    assert_eq!(got, undecided, "past it by less than its tilt could be");
    let got = link(&[(55.0, 0.0, mid), (55.0, 0.0, mid)]);
    assert!(
        matches!(got, TouchVerdict::Unread(_)),
        "two thorns: {got:?}"
    );
    let at = Corners {
        rod: [-20.0, 100.0],
        seam: None,
        bore: [60.0, 205.0],
        hollow: false,
        swapped: false,
        walls: Walls::Cylinders,
    };
    let mut beside = two_corners(p, at);
    let low = about(-1.5).map(|[x, w]| [x, w + 0.3]);
    beside.extend(ring(p, &k[7..], (100.0, 0.0), &low, false));
    let got = read(p, beside);
    assert_eq!(got, undecided, "past the end of a sheet");
}

#[test]
fn a_ring_the_band_leaves_open_is_undecided_f64() {
    a_ring_the_band_leaves_open_is_undecided::<f64>();
}

#[test]
fn a_ring_the_band_leaves_open_is_undecided_interval() {
    a_ring_the_band_leaves_open_is_undecided::<Interval>();
}

/// What a cut across a ray holds, by its height along `+x` and how far it
/// stands toward greater angles: whether a point of it is material.
type Cut = Box<dyn Fn([f64; 2]) -> bool>;

/// The cut of [`two_corners`] across `deg`: each solid up to its wall's height
/// there, over its fan, whose end is a wall square to the plane.
fn cut_of_corners(at: Corners, deg: f64) -> Cut {
    let (s, c) = deg.to_radians().sin_cos();
    let height = move |across: f64, along: f64| match at.walls {
        Walls::Cylinders | Walls::Cones => -across * across,
        Walls::Tori => -1.5 * across * across - 0.5 * along * along,
    };
    // On which side of a fan's end a point stands, where the ray is on it.
    let over = move |[from, to]: [f64; 2], w: f64| {
        let turned = |x: f64| (x + 180.0).rem_euclid(360.0) - 180.0;
        let (a, b) = (turned(deg - from), turned(to - deg));
        if a.abs() < 1e-9 {
            w > 0.0
        } else if b.abs() < 1e-9 {
            w < 0.0
        } else {
            (deg - from).rem_euclid(360.0) < to - from
        }
    };
    // Each side of the ray, `w < 0` first.
    let [rod, bore] = [at.rod, at.bore].map(|fan| [-1.0, 1.0].map(|w| over(fan, w)));
    let (low, high) = (height(s, c), height(c, s));
    Box::new(move |[x, w]| {
        let side = usize::from(w > 0.0);
        ((rod[side] && x < low) || (bore[side] && x > high)) != at.hollow
    })
}

/// The cut across `deg` of the lune of radii 1 and 2 turned 10°, a `void` or a
/// sliver, with its mirror image kissing it or beside the plane that puts it
/// in the one region it rests in.
fn cut_of_lune(void: bool, kissing: bool, deg: f64) -> Cut {
    let c = (deg - 10.0).to_radians().cos().powi(2);
    let on = |end: f64| (deg - end).abs() < 1e-9;
    // Each side of the ray, `w < 0` first.
    let first = [-1.0, 1.0].map(|w| (deg > 10.0 && deg < 100.0) || (on(10.0) && w > 0.0));
    let second =
        [-1.0, 1.0].map(|w| kissing && ((deg > 100.0 && deg < 190.0) || (on(190.0) && w < 0.0)));
    let around = if kissing { void } else { (deg < 180.0) == void };
    Box::new(move |[x, w]| {
        let side = usize::from(w > 0.0);
        let gap = first[side] && x > -c && x < -c / 2.0 || second[side] && x > c / 2.0 && x < c;
        around != gap
    })
}

/// **Random rings along random rays of the plane**, inside a wedge, on an end
/// of it, or anywhere: a thorn or a needle of three to five corners, beside
/// two solids that touch at a corner ([`two_corners`], [`Walls`]), the space
/// left about them, or a lune. A rest is a ring that lies where it may, and a
/// crossing one that does not, both told by the cut itself. Within a gap's
/// wedge a ring of the gap's own kind is read, but for the few whose region
/// the band leaves open. No corner is drawn near a sheet.
#[test]
fn random_rings_rest_only_where_they_may_lie() {
    let p = Point3::<f64>::origin();
    let k = edges(16);
    let mut rng = fuzz::start("link_ring_in_a_gap");
    let mut unit = || rng.unit();
    let (mut rests, mut crossings, mut open) = (0, 0, 0);
    let mut wrong = Vec::new();
    for i in 0..fuzz::scaled(300) {
        let (hollow, first, needle) = (unit() < 0.5, unit() < 0.5, unit() < 0.5);
        // The wedge the walls share, between the diagonals at 45 and 135.
        let (from, to) = (47.0 + 25.0 * unit(), 95.0 + 35.0 * unit());
        let of_lune = unit() < 0.3;
        let ends = if of_lune { [10.0, 100.0] } else { [from, to] };
        let (at, turn) = (unit(), unit());
        let deg = if at < 0.6 {
            ends[0] + 1.0 + (ends[1] - ends[0] - 2.0) * turn
        } else if at < 0.8 {
            ends[usize::from(turn < 0.5)]
        } else {
            360.0 * turn
        };
        // Off the plane beside a lune, and off a wedge's ends, but for on one.
        let near = |x: f64| (deg - x).rem_euclid(180.0).min((x - deg).rem_euclid(180.0)) < 0.5;
        let all = [0.0, ends[0], ends[1], ends[1] - 110.0, ends[0] + 120.0];
        if !ends.contains(&deg) && all.into_iter().any(near) {
            continue;
        }
        let (what, mut link, material) = if of_lune {
            let phi = 10f64.to_radians();
            let radii = [1.0, 2.0];
            let mut link = lune_at(p, radii, 1.0, hollow, [k[0], k[1], k[2]], phi);
            if first {
                link.extend(lune_at(p, radii, -1.0, hollow, [k[3], k[4], k[5]], phi));
            } else {
                link.push(whole(p, v(0.0, 0.0, if hollow { -1.0 } else { 1.0 })));
            }
            let what = format!("a lune, void {hollow}, kissing {first}");
            (what, link, cut_of_lune(hollow, first, deg))
        } else {
            let at = Corners {
                rod: [to - 110.0, to],
                seam: (unit() < 0.3).then_some(from - 10.0),
                bore: [from, from + 120.0],
                hollow,
                swapped: first,
                walls: [Walls::Cylinders, Walls::Cones, Walls::Tori][(3.0 * unit()) as usize],
            };
            let link = two_corners(p, at);
            (format!("{at:?}"), link, cut_of_corners(at, deg))
        };
        let n = 3 + (3.0 * unit()) as usize;
        let (mid, across) = (0.2 - 1.6 * unit(), 0.4 * (unit() - 0.5));
        let (tall, wide, start) = (0.02 + 0.4 * unit().powi(2), 0.05 + 0.4 * unit(), unit());
        let corners: Vec<[f64; 2]> = (0..n)
            .map(|j| {
                let (s, c) = ((start + j as f64 / n as f64) * core::f64::consts::TAU).sin_cos();
                [mid + tall * c, across + wide * s]
            })
            .collect();
        // Points all through the polygon, up to its corners and just past.
        let mut held = [false; 2];
        let mut close = false;
        for j in 0..n {
            let (a, b) = (corners[j], corners[(j + 1) % n]);
            for (r, t) in (1..=20).flat_map(|r| (0..=20).map(move |t| (r, t))) {
                let (r, t) = (f64::from(r) / 20.0, f64::from(t) / 20.0);
                let on = |r: f64| {
                    [0, 1].map(|i| {
                        let centre = [mid, across][i];
                        centre + r * (a[i] + t * (b[i] - a[i]) - centre)
                    })
                };
                held[usize::from(material(on(r * 0.99)))] = true;
                close |= r == 1.0 && material(on(0.99)) != material(on(1.01));
            }
        }
        if close {
            continue;
        }
        let fits_there = !held[usize::from(!needle)];
        link.extend(ring(p, &k[8..], (deg, 0.0), &corners, needle));
        let kept = std::env::var_os("THORN_OLD").map(|_| link.clone());
        let got = read(p, link);
        let old = kept.map(|l| probe::with(1, || read(p, l)));
        let own = at < 0.6 && (needle != hollow) == of_lune;
        let right = match got {
            TouchVerdict::Rest(_) => fits_there,
            TouchVerdict::Crossing => !fits_there,
            TouchVerdict::Unread(_) => true,
        };
        rests += usize::from(own && fits(&got));
        crossings += usize::from(own && got == TouchVerdict::Crossing);
        open += usize::from(own && matches!(got, TouchVerdict::Unread(_)));
        if own && matches!(got, TouchVerdict::Unread(_)) {
            eprintln!(
                "OPEN fits {fits_there} {i}: {what}, needle {needle} at {deg}, {corners:?}: {got:?} OLD {old:?}"
            );
        }
        if !right {
            wrong.push(format!(
                "{i}: {what}, needle {needle} at {deg}, {corners:?}: {got:?}"
            ));
        }
    }
    let count = wrong.len();
    eprintln!(
        "TALLY {rests} rests {crossings} crossings {open} open {count} wrong; {}",
        fuzz::replay()
    );
    for w in &wrong {
        eprintln!("WRONG {w}");
    }
    assert!(
        wrong.is_empty() && rests > 3 && crossings > 20 && open <= 1 + (rests + crossings) / 100,
        "{count} wrong; {rests} rests, {crossings} crossings and {open} unread in a gap; {:?}; {}",
        wrong.first(),
        fuzz::replay()
    );
}

mod probe;
