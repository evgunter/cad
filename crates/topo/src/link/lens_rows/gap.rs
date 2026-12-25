//! **A thorn in the gap of a void, and a needle in a sliver**
//! ([`second_order::in_gap`]): the ring stands along a ray of the pair's
//! wedge, so it is read against the two sheets one order down. It fits
//! between them, and the link rests, or a corner of it is past one, and the
//! link crosses.

use super::*;

/// **A ring of horns along `u`**, at `deg` in the plane `x = 0` from `+y`
/// toward `+z`: one order down the convex polygon of `at`, each corner its
/// height along `+x` and how far it stands toward greater angles. A thorn of
/// material, or a needle of void. The surfaces are stand-ins: a horn is read
/// by its normal and its edges' bends.
pub(super) fn ring<T: Decide>(
    p: Point3<T>,
    keys: &[EdgeKey],
    deg: f64,
    at: &[[f64; 2]],
    needle: bool,
) -> Vec<TangentPiece<T>> {
    let (s, c) = deg.to_radians().sin_cos();
    // The picture's `(height, across)` in the rows' frame.
    let on = |[x, w]: [f64; 2]| v::<T>(x, -s * w, c * w);
    let ray = v::<T>(0.0, 2.0 * c, 2.0 * s);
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
            link.extend(ring(p, &k[3..], 55.0, at, needle));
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
            link.extend(ring(p, &k[6..], deg, &at, false));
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

/// **Random rings in a random gap** ([`two_corners`], [`Walls`]), a mouth
/// on each sheet: a thorn in the void between two solids, or a needle in
/// the sliver left of the space about them, of three to five corners. It
/// rests exactly where every corner stands between the two sheets, and
/// crosses where one does not, whichever solid the link lists first.
/// No corner is drawn near a sheet.
#[test]
fn random_rings_rest_only_in_their_gap() {
    let p = Point3::<f64>::origin();
    let k = edges(12);
    let mut rng = fuzz::start("link_ring_in_a_gap");
    let mut unit = || rng.unit();
    let (mut rests, mut crossings) = (0, 0);
    let mut wrong = Vec::new();
    for i in 0..fuzz::scaled(200) {
        // The wedge the walls share, between the diagonals at 45 and 135.
        let (from, to) = (52.0 + 20.0 * unit(), 100.0 + 25.0 * unit());
        let deg = from + 2.0 + (to - from - 4.0) * unit();
        let walls = [Walls::Cylinders, Walls::Cones, Walls::Tori][(3.0 * unit()) as usize];
        let hollow = unit() < 0.5;
        let at = Corners {
            rod: [to - 110.0, to],
            seam: None,
            bore: [from, from + 120.0],
            hollow,
            swapped: unit() < 0.5,
            walls,
        };
        let (s, c) = deg.to_radians().sin_cos();
        let height = |across: f64, along: f64| match walls {
            Walls::Cylinders | Walls::Cones => -across * across,
            Walls::Tori => -1.5 * across * across - 0.5 * along * along,
        };
        let (low, high) = (height(s, c), height(c, s));
        // An ellipse of centre and half-height about the gap's own.
        let gap = high - low;
        let mid = low + gap * (0.5 + 0.8 * (unit() - 0.5));
        let (tall, wide) = (gap * (0.05 + 0.6 * unit()), 0.05 + unit());
        let n = 3 + (3.0 * unit()) as usize;
        let start = unit();
        let corners: Vec<[f64; 2]> = (0..n)
            .map(|j| {
                let (s, c) = ((start + j as f64 / n as f64) * core::f64::consts::TAU).sin_cos();
                [mid + tall * c, wide * s]
            })
            .collect();
        if corners
            .iter()
            .any(|q| (q[0] - low).abs() < 0.01 * gap || (q[0] - high).abs() < 0.01 * gap)
        {
            continue;
        }
        let within = corners.iter().all(|q| low < q[0] && q[0] < high);
        let mut link = two_corners(p, at);
        link.extend(ring(p, &k[7..], deg, &corners, hollow));
        let got = read(p, link);
        let held = if within {
            rests += 1;
            fits(&got)
        } else {
            crossings += 1;
            got == TouchVerdict::Crossing
        };
        if !held {
            wrong.push(format!("{i}: {at:?}, {deg}, {corners:?}: {got:?}"));
        }
    }
    let first = wrong.first();
    assert!(
        first.is_none(),
        "{} of {rests} that fit and {crossings} that do not; {first:?}; {}",
        wrong.len(),
        fuzz::replay()
    );
}
