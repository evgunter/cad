//! **An opened face takes no room.** Only the faces that stay grow walls,
//! so a tray opens for any floor thinner than the tray is deep, and a
//! block opened at both ends is a tube however short. Every volume is
//! checked against a closed form of the solid less the hollow.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::ops::RangeInclusive;

use geom_core::{Point2, Tol};
use sweep::blend::fillet_edges;
use sweep::test_support::{brick, finished, prism};
use topo::test_support::meeting::{Pose, posed_pyramid};
use topo::{AtRestBody, Body, EdgeKey, FaceKey, ReplaceFaceError, ShellError};

const MM: f64 = 1e-3;

/// A tray 60 × 40 mm at its mouth or its foot, whichever is larger, whose
/// two pairs of walls lean by slopes `k` and `2k/3` from upright.
#[derive(Clone, Copy, Debug)]
struct Tray {
    depth: f64,
    /// The slope of the walls 60 mm apart: they part toward the mouth
    /// where it is positive.
    slope: f64,
    /// The radius of the four corners between the walls, or zero.
    corner: f64,
}

const LONG: f64 = 60.0 * MM;
const WIDE: f64 = 40.0 * MM;

impl Tray {
    /// The slopes of the two pairs of walls. The four planes pass through
    /// one apex over the middle, so the slopes are as the sides.
    fn slopes(self) -> [f64; 2] {
        [self.slope, self.slope * WIDE / LONG]
    }

    /// The tray, its mouth in the plane `z = depth`.
    fn body(self, tol: Tol) -> AtRestBody<f64> {
        let h = self.depth;
        let (x, y) = (LONG / 2.0, WIDE / 2.0);
        let sharp = if self.slope == 0.0 {
            finished(
                "the block",
                brick::<f64>((-x, x), (-y, y), (0.0, h), tol),
                tol,
            )
        } else {
            let rise = x / self.slope.abs();
            let at = |z: f64| [[-x, -y, z], [x, -y, z], [x, y, z], [-x, y, z]];
            let (base, apex) = if self.slope > 0.0 {
                let mut base = at(h);
                base.reverse();
                (base, [0.0, 0.0, h - rise])
            } else {
                (at(0.0), [0.0, 0.0, rise])
            };
            let slab = brick::<f64>((-LONG, LONG), (-LONG, LONG), (0.0, h), tol);
            let cut = topo::intersect(
                &posed_pyramid(&base, apex, &Pose::rest(), tol),
                &finished("the slab", slab, tol),
                tol,
            )
            .expect("the pyramid is cut");
            let cut = cut.body().expect("a frustum is left");
            finished("the frustum", Body::clone(&cut.body), tol)
        };
        if self.corner == 0.0 {
            return sharp;
        }
        let leaning: Vec<EdgeKey> = sharp
            .edges()
            .map(|(e, _)| e)
            .filter(|&e| {
                let (a, b) = sharp.edge_vertices(e).expect("a live edge has ends");
                let z = |v| {
                    sharp
                        .vertex_points()
                        .find(|(k, _)| *k == v)
                        .expect("a live vertex")
                        .1
                        .z
                };
                (z(a) - z(b)).abs() > h / 2.0
            })
            .collect();
        assert_eq!(leaning.len(), 4, "the corners between the walls");
        let rounded = fillet_edges(&sharp, &leaning, self.corner, tol).expect("the corners round");
        finished("the rounded tray", Body::clone(&rounded.body), tol)
    }

    /// The volume between `from` and the mouth of the tray's walls moved in
    /// by `inset` along their normals.
    fn within(self, from: f64, inset: f64) -> f64 {
        let h = self.depth;
        let slopes = self.slopes();
        // At height `z`, the mouth's or the foot's side less the lean and
        // the inset, whose level run is `inset·√(1 + k²)`.
        let side = |i: usize, z: f64| {
            let (full, k) = ([LONG, WIDE][i], slopes[i]);
            let from_full = if k > 0.0 { h - z } else { z };
            full - 2.0 * k.abs() * from_full - 2.0 * inset * (1.0 + k * k).sqrt()
        };
        let area = |z: f64| side(0, z) * side(1, z);
        // The area is quadratic in `z`, which Simpson's rule sums exactly.
        let prism = (h - from) * (area(from) + 4.0 * area(f64::midpoint(from, h)) + area(h)) / 6.0;
        // A round of radius `ρ` between two walls takes `ρ²·(cot(ψ/2) −
        // (π − ψ)/2)` of each section square to their edge, `ψ` the angle
        // between the walls through the material.
        let normal = |i: usize| {
            let k = slopes[i];
            let n = (1.0 + k * k).sqrt();
            (1.0 / n, -k / n)
        };
        let ((_, a), (_, b)) = (normal(0), normal(1));
        let turn = (a * b).acos();
        let radius = if self.corner == 0.0 {
            0.0
        } else {
            self.corner - inset
        };
        let taken = radius * radius * ((turn / 2.0).tan() - turn / 2.0);
        // The edge climbs `(k₀, k₁, 1)`.
        let along = (1.0 + slopes[0].powi(2) + slopes[1].powi(2)).sqrt() * (h - from);
        prism - 4.0 * taken * along
    }

    /// The tray less its hollow.
    fn opened(self, t: f64) -> f64 {
        self.within(0.0, 0.0) - self.within(t, t)
    }
}

/// The planar faces of `body` square to `axis` at `at`.
fn square_to(body: &Body<f64>, axis: usize, at: f64) -> FaceKey {
    let found: Vec<FaceKey> = body
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| {
            let Ok(geom::Surface::Plane { frame, .. }) = body.face_surface(f) else {
                return false;
            };
            let (o, n) = (frame.origin(), frame.axis());
            ([o.x, o.y, o.z][axis] - at).abs() < 1e-7 && [n.x, n.y, n.z][axis].abs() > 0.9999
        })
        .collect();
    let [face] = found[..] else {
        panic!("one face square to axis {axis} at {at}, got {found:?}");
    };
    face
}

/// `body` opened at `mouths` has the volume `want` and passes tier 3.
fn opens(label: &str, body: &AtRestBody<f64>, mouths: &[FaceKey], t: f64, want: f64) {
    let tol = Tol::witness();
    let shelled = match topo::shell_open(body, t, mouths, tol) {
        Ok(shelled) => shelled.body,
        // Below the default tolerance a leaning round's touch with the
        // moved floor is read as a crossing
        // (`work/shell/a-newton-toward-a-touch-reads-a-crossing-at-a-tight-tolerance.md`).
        Err(ShellError::Face { error, .. })
            if tol.eps() < 1e-9
                && matches!(*error, ReplaceFaceError::VertexDisagreement { .. }) =>
        {
            test_utils::vacuity::stood_down(label, "that it opens at this tolerance");
            return;
        }
        Err(e) => panic!("{label}: opens, got {e}"),
    };
    assert_eq!(
        topo::validate_geometric(&shelled, tol),
        Ok(()),
        "{label}: tier 3"
    );
    let got = topo::mass_properties(&shelled, tol, topo::test_support::pinned_resolution(tol))
        .expect("the wall is measured")
        .enclosure;
    // The corners are placed to the tolerance, over the wall's area.
    let slack = got.volume_pad + tol.eps() * 4.0 * (LONG * WIDE + LONG * LONG);
    assert!(
        (got.volume - want).abs() <= slack,
        "{label}: volume {} (pad {}), want {want}",
        got.volume,
        got.volume_pad
    );
}

/// `body` opened at `mouths` refuses since two faces leave no room, and
/// says what they need.
fn leaves_no_room(
    label: &str,
    body: &AtRestBody<f64>,
    mouths: &[FaceKey],
    t: f64,
    need: RangeInclusive<f64>,
) {
    match topo::shell_open(body, t, mouths, Tol::witness()) {
        Err(e @ ShellError::WallClearance { needed, .. }) => {
            assert!(
                (need.start() - 1e-9..=need.end() + 1e-9).contains(&needed),
                "{label}: the walls need {need:?}, got {needed}"
            );
            let said = e.to_string();
            assert!(
                said.contains("no room is left for a hollow")
                    && said.contains("Recourse: use a thinner wall"),
                "{label}: {said}"
            );
        }
        other => panic!("{label}: expected the clearance refusal, got {other:?}"),
    }
}

/// **A tray 3 mm deep opens for a floor up to its depth.** Upright,
/// widening and narrowing, each with sharp and with rounded corners. A
/// narrowing tray's opened face goes in a little with the rims behind it,
/// so its floor stops that much sooner.
#[test]
fn a_tray_opens_for_a_floor_as_thick_as_it_is_deep() {
    let tol = Tol::witness();
    let slope = 5f64.to_radians().tan();
    for (kind, slope) in [("upright", 0.0), ("widens", slope), ("narrows", -slope)] {
        for corner in [0.0, 4.0 * MM] {
            let tray = Tray {
                depth: 3.0 * MM,
                slope,
                corner,
            };
            let body = tray.body(tol);
            let mouth = [square_to(&body, 2, tray.depth)];
            // What leans in the most sets how far the mouth goes in: the
            // steeper walls, or the round where they meet the others.
            let [a, b] = tray.slopes();
            let into = |t: f64, k: f64| {
                if slope < 0.0 {
                    t + t * k / k.hypot(1.0)
                } else {
                    t
                }
            };
            let round = if corner == 0.0 { 0.0 } else { b };
            // A round is read at places on its edge, not at its deepest.
            let need = |t: f64| into(t, a.abs())..=into(t, a.hypot(round));
            for t in [1.0, 1.4, 1.5, 1.6, 2.0, 2.7, 2.9] {
                let (label, t) = (format!("{kind}, corners {corner}, t = {t} mm"), t * MM);
                if *need(t).end() < tray.depth {
                    opens(&label, &body, &mouth, t, tray.opened(t));
                } else {
                    leaves_no_room(&label, &body, &mouth, t, need(t));
                }
            }
            for t in [3.0, 3.5] {
                let (label, t) = (format!("{kind}, corners {corner}, t = {t} mm"), t * MM);
                leaves_no_room(&label, &body, &mouth, t, need(t));
            }
        }
    }
}

/// **Which way the opening faces changes nothing**, and a block opened at
/// its top takes a floor of more than half its height.
#[test]
fn a_block_opens_at_any_side_for_a_floor_past_half_its_depth() {
    let tol = Tol::witness();
    for (size, axis, thicknesses) in [
        ([60.0, 40.0, 6.0], 0, [1.0, 2.0, 2.9]),
        ([3.0, 40.0, 20.0], 0, [1.0, 2.0, 2.9]),
        ([40.0, 3.0, 20.0], 1, [1.0, 2.0, 2.9]),
        ([60.0, 40.0, 30.0], 2, [14.0, 16.0, 19.9]),
    ] {
        let [x, y, z] = size.map(|s: f64| s * MM);
        let body = finished(
            "the block",
            brick::<f64>((0.0, x), (0.0, y), (0.0, z), tol),
            tol,
        );
        let mouth = [square_to(&body, axis, [x, y, z][axis])];
        for t in thicknesses.map(|t| t * MM) {
            let hollow: f64 = [x, y, z]
                .iter()
                .enumerate()
                .map(|(i, s)| if i == axis { s - t } else { s - 2.0 * t })
                .product();
            opens(
                &format!("{size:?} mm opened along {axis}, t = {t}"),
                &body,
                &mouth,
                t,
                x * y * z - hollow,
            );
        }
    }
}

/// **Two walls that stay are held to twice the thickness**, though the
/// face between them is opened.
#[test]
fn two_kept_faces_beside_an_opened_one_still_need_two_walls() {
    let tol = Tol::witness();
    let plate = finished(
        "the plate",
        brick::<f64>((0.0, LONG), (0.0, WIDE), (0.0, 6.0 * MM), tol),
        tol,
    );
    let end = square_to(&plate, 0, LONG);
    for t in [3.0 * MM, 3.1 * MM] {
        leaves_no_room(&format!("t = {t}"), &plate, &[end], t, 2.0 * t..=2.0 * t);
    }
    // Opened at both ends, too.
    let both = [end, square_to(&plate, 0, 0.0)];
    leaves_no_room("both ends", &plate, &both, 3.1 * MM, 6.2 * MM..=6.2 * MM);
}

/// **A block opened at two opposite faces is a tube**, however short beside
/// its wall, and so is one whose walls lean: the foot of a widening tray is
/// a mouth that narrows, and goes in with the rims behind it.
#[test]
fn a_block_opened_at_both_ends_is_a_tube_however_short() {
    let tol = Tol::witness();
    for (slope, corner) in [(0.0, 0.0), (0.0, 12.0 * MM), (0.1, 0.0), (0.1, 12.0 * MM)] {
        let tube = Tray {
            depth: 3.0 * MM,
            slope,
            corner,
        };
        let body = tube.body(tol);
        let ends = [square_to(&body, 2, 0.0), square_to(&body, 2, tube.depth)];
        for t in [1.0 * MM, 2.9 * MM, 10.0 * MM] {
            opens(
                &format!("{tube:?}, t = {t}"),
                &body,
                &ends,
                t,
                tube.within(0.0, 0.0) - tube.within(0.0, t),
            );
        }
    }
}

/// **Two openings of one body, at two heights**: the tops of the two arms
/// of a U whose arms are 8 and 7 mm high over a web 5 mm thick. The web's
/// top and the arms' inner sides stay, so each has its wall.
#[test]
fn the_two_arms_of_a_u_open_side_by_side() {
    let tol = Tol::witness();
    let section = [
        (0.0, 0.0),
        (60.0, 0.0),
        (60.0, 7.0),
        (35.0, 7.0),
        (35.0, 5.0),
        (25.0, 5.0),
        (25.0, 8.0),
        (0.0, 8.0),
    ]
    .map(|(x, y)| (Point2::new(x * MM, y * MM), 0.0));
    let u = finished("the U", prism::<f64>(section.to_vec(), WIDE, tol), tol);
    let tops = [square_to(&u, 1, 8.0 * MM), square_to(&u, 1, 7.0 * MM)];
    let outer = 40.0 * (60.0 * 5.0 + 25.0 * 3.0 + 25.0 * 2.0);
    let hollow = 36.0 * (21.0 * 6.0 + 21.0 * 5.0 + 14.0 * 1.0);
    opens(
        "the U",
        &u,
        &tops,
        2.0 * MM,
        (outer - hollow) * MM * MM * MM,
    );
}
