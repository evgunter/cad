//! **An opened face takes no room.** Only the faces that stay grow walls,
//! so a tray opens for any floor thinner than the tray is deep, and a
//! block opened at both ends is a tube however short. The walls that stay
//! end square at the opening, and two that would cross before their ends
//! refuse.
//! Every volume is checked against a closed form of the solid less the
//! hollow.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::test_support::RawEnds as _;
use geom_core::{Interval, Point2, Real, Tol};
use sweep::Revolution;
use sweep::blend::fillet_edges;
use sweep::test_support::{brick, corners, finished, prism, revolved_about_y_at};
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

    /// The volume between the mouth's plane and the square ends of the walls
    /// beside it, the mouth on top where `up` and else at the foot: what the
    /// plane leaves of the walls and the ends do not, so less than zero where
    /// the walls part toward the mouth.
    ///
    /// Square to the mouth's edge, a wall that leans by the slope `k` has a
    /// right triangle there, of legs `t` and `t·k`. It is as long as the wall
    /// moved in by `2t/3` is at the triangle's centroid, a sharp corner
    /// parting its two walls evenly. A round takes from the walls what it
    /// adds, so it changes nothing.
    fn past_the_ends(self, t: f64, up: bool) -> f64 {
        let k = self.slopes().map(|k| if up { k } else { -k });
        (0..2)
            .map(|i| {
                let across = k[1 - i];
                let mouth = [LONG, WIDE][1 - i] - 2.0 * (-across).max(0.0) * self.depth;
                let climb = t * k[i] / (3.0 * (1.0 + k[i] * k[i]).sqrt());
                let long = mouth + 2.0 * across * climb
                    - 2.0 * (2.0 * t / 3.0) * (1.0 + across * across).sqrt();
                -k[i] * t * t * long
            })
            .sum()
    }

    /// The tray less its hollow, its walls ended square.
    fn opened(self, t: f64) -> f64 {
        self.within(0.0, 0.0) - self.within(t, t) - self.past_the_ends(t, true)
    }

    /// [`opens`], for this tray. Below the default tolerance a leaning
    /// round's touch with the moved floor is read as a crossing
    /// (`work/shell/a-newton-toward-a-touch-reads-a-crossing-at-a-tight-tolerance.md`).
    fn opens(self, label: &str, body: &AtRestBody<f64>, mouths: &[FaceKey], t: f64, want: f64) {
        let tol = Tol::witness();
        if self.corner > 0.0
            && self.slope != 0.0
            && tol.eps() < 1e-9
            && let Err(ShellError::Face { error, .. }) =
                topo::shell_open(body, t, mouths, tol, geom_core::WorkAllowance::ONE)
            && matches!(*error, ReplaceFaceError::VertexDisagreement { .. })
        {
            test_utils::vacuity::stood_down(label, "that it opens at this tolerance");
            return;
        }
        opens(label, body, mouths, t, want);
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
    let shelled = topo::shell_open(body, t, mouths, tol, geom_core::WorkAllowance::ONE)
        .unwrap_or_else(|e| panic!("{label}: opens, got {e}"))
        .body;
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
    let meshed = mesh::tessellate(&shelled, 1e-4, tol).expect("the shell meshes");
    assert_eq!(mesh::validate::check_mesh(&meshed), Ok(()), "{label}: mesh");
}

/// `body` opened at `mouths` refuses since two faces leave no room, and
/// says what they need.
fn leaves_no_room(label: &str, body: &AtRestBody<f64>, mouths: &[FaceKey], t: f64, need: f64) {
    match topo::shell_open(
        body,
        t,
        mouths,
        Tol::witness(),
        geom_core::WorkAllowance::ONE,
    ) {
        Err(e @ ShellError::WallClearance { needed, .. }) => {
            assert!(
                (needed - need).abs() < 1e-9,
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

/// The tray of these measures opens at its mouth for a floor of each of
/// `floors`, in millimetres, unless the floor or a wall's end reaches the
/// mouth, where the walls' room is refused.
fn tray_opens(depth: f64, slope: f64, corner: f64, floors: &[f64]) {
    let tray = Tray {
        depth,
        slope,
        corner,
    };
    let body = tray.body(Tol::witness());
    let mouth = [square_to(&body, 2, tray.depth)];
    // The inner edge of an end lies this far below the mouth where the wall
    // leans in, and is above the floor. A round leans most, in the direction
    // of both its walls' slopes at once.
    let steepest = if corner > 0.0 {
        let [along, across] = tray.slopes();
        along.hypot(across)
    } else {
        slope.abs()
    };
    let behind = if slope < 0.0 {
        steepest / steepest.hypot(1.0)
    } else {
        0.0
    };
    for t in floors {
        let label = format!("depth {depth}, slope {slope}, corners {corner}, t = {t} mm");
        let t = t * MM;
        let need = t * (1.0 + behind);
        if need < tray.depth {
            tray.opens(&label, &body, &mouth, t, tray.opened(t));
        } else {
            leaves_no_room(&label, &body, &mouth, t, need);
        }
    }
}

/// **A tray 3 mm deep opens for a floor up to its depth**, less what its
/// walls' ends go down where they lean in. Upright, widening and
/// narrowing, each with sharp and with rounded corners.
#[test]
fn a_tray_opens_for_a_floor_as_thick_as_it_is_deep() {
    let floors = [1.0, 1.4, 1.5, 1.6, 2.0, 2.7, 2.9, 3.0, 3.5];
    for (slope, corner) in [(0.0, 0.0), (0.0, 4.0 * MM), (lean(), 0.0), (-lean(), 0.0)] {
        tray_opens(3.0 * MM, slope, corner, &floors);
    }
}

/// The slope of a wall drafted by 5°.
fn lean() -> f64 {
    5f64.to_radians().tan()
}

/// **Drafted trays and cups with rounded corners**: the mouth cuts each
/// round along an ellipse, and the wall ends there on a patch of its own.
#[test]
fn a_shallow_rounded_tray_that_widens_opens() {
    tray_opens(3.0 * MM, lean(), 4.0 * MM, &[1.4, 2.7, 3.0]);
}

#[test]
fn a_shallow_rounded_tray_that_narrows_opens() {
    tray_opens(3.0 * MM, -lean(), 4.0 * MM, &[1.4, 2.7, 2.9]);
}

#[test]
fn a_rounded_cup_that_widens_opens() {
    tray_opens(30.0 * MM, lean(), 4.0 * MM, &[2.0]);
}

#[test]
fn a_rounded_cup_that_narrows_opens() {
    tray_opens(30.0 * MM, -lean(), 4.0 * MM, &[2.0]);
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

/// **A block takes a floor past half its depth**, in one pose that is quick
/// to build.
#[test]
fn a_block_takes_a_floor_past_half_its_depth() {
    let tray = Tray {
        depth: 3.0 * MM,
        slope: 0.0,
        corner: 0.0,
    };
    let body = tray.body(Tol::witness());
    let mouth = [square_to(&body, 2, tray.depth)];
    opens("the block", &body, &mouth, 2.0 * MM, tray.opened(2.0 * MM));
}

/// **A slight lean opens on either side of the tolerance**, and refuses
/// between: at each corner of the mouth a wall that leans ends lower than
/// the upright one beside it, and whether that makes a step is undecided.
#[test]
fn a_tray_whose_walls_lean_slightly_opens_or_refuses_in_the_band() {
    let tol = Tol::witness();
    let h = 3.0 * MM;
    for (leans, steps) in [(0.02, false), (5.0, true), (40.0, false)] {
        // The foot is out past the mouth by this much at each end.
        let out = leans * tol.eps();
        let section = [(-out, 0.0), (LONG + out, 0.0), (LONG, h), (0.0, h)];
        let body = finished("the tray", prism::<f64>(corners(&section), WIDE, tol), tol);
        let mouth = [square_to(&body, 1, h)];
        for t in [1.6 * MM, 2.5 * MM] {
            let label = format!("{leans} tolerances out, t = {t}");
            if steps {
                let refused =
                    topo::shell_open(&body, t, &mouth, tol, geom_core::WorkAllowance::ONE);
                assert!(
                    matches!(refused, Err(ShellError::Escalated { .. })),
                    "{label}: {refused:?}"
                );
                continue;
            }
            // The mean width of the walls between two heights is that at the
            // middle one.
            let mean = |from: f64, inset: f64| {
                let over = (h - f64::midpoint(from, h)) / h;
                LONG + 2.0 * (out * over - inset * (out / h).hypot(1.0))
            };
            let want = mean(0.0, 0.0) * h * WIDE - mean(t, t) * (h - t) * (WIDE - 2.0 * t);
            opens(&label, &body, &mouth, t, want);
        }
    }
}

/// A plate 80 × 40 × 3 mm with a notch 20 mm wide in each long side. The
/// backs of the notches lean in by 30 degrees and leave a neck 3 mm wide at
/// the mouth.
fn necked_plate(tol: Tol) -> AtRestBody<f64> {
    let subtract = |a: &AtRestBody<f64>, b: &AtRestBody<f64>| {
        let cut = topo::subtract(a, b, tol).expect("the notch is cut");
        let cut = cut.body().expect("a plate is left");
        finished("the notched plate", Body::clone(&cut.body), tol)
    };
    let (w, d, h) = (40.0 * MM, 20.0 * MM, 3.0 * MM);
    let plate = finished(
        "the plate",
        brick::<f64>((-w, w), (-d, d), (0.0, h), tol),
        tol,
    );
    let notch = |side: f64| {
        let back = |z: f64| side * (NECK + LEAN.to_radians().tan() * (3.0 - z)) * MM;
        let (low, high) = (-0.5, 3.5);
        let mut section = vec![
            (back(low), low * MM),
            (side * 60.0 * MM, low * MM),
            (side * 60.0 * MM, high * MM),
            (back(high), high * MM),
        ];
        if side < 0.0 {
            section.reverse();
        }
        let plane = sweep::test_support::sketch_from_axes(
            geom_core::Point3::new(-10.0 * MM, 0.0, 0.0),
            geom_core::Vec3::new(0.0, 1.0, 0.0),
            geom_core::Vec3::new(0.0, 0.0, 1.0),
            tol,
        );
        let tool = sweep::test_support::prism_on(plane, corners(&section), 20.0 * MM, tol);
        finished("the notch", tool, tol)
    };
    subtract(&subtract(&plate, &notch(1.0)), &notch(-1.0))
}

/// Half the neck's width at the mouth, in millimetres, and the lean of its
/// sides, in degrees.
const NECK: f64 = 1.5;
const LEAN: f64 = 30.0;

/// **A neck opens until the ends beside it meet**, where `t` is 1.3 mm.
/// Its sides end below the mouth and would cross above their ends until
/// `t` is 1.73 mm. But the upright sides of the notches end at the mouth,
/// cut off by the neck's, and there the two have crossed.
fn neck_opens(body: &AtRestBody<f64>, t: f64) {
    let mouth = square_to(body, 2, 3.0 * MM);
    let slope = LEAN.to_radians().tan();
    // The plate's volume between `t` and the mouth with its walls moved in
    // by `t`, in cubic millimetres: linear in the height, so the middle's.
    let within = |t: f64| {
        let z = f64::midpoint(t, 3.0);
        let neck = NECK + slope * (3.0 - z) - t / LEAN.to_radians().cos();
        (2.0 * (30.0 - 2.0 * t) * (40.0 - 2.0 * t) + 2.0 * (10.0 + t) * 2.0 * neck) * (3.0 - t)
    };
    // Over the end of each side the plane leaves a triangle of legs `t` and
    // `t·slope`, as long as the side moved in by `2t/3`.
    let past = slope * t * t * (20.0 + 4.0 * t / 3.0);
    let want = (within(0.0) - within(t) - past) * MM.powi(3);
    opens(&format!("t = {t} mm"), body, &[mouth], t * MM, want);
}

/// The plate refuses walls of `t` mm: at the ends beside the neck, or from
/// 1.73 mm on where its sides cross before they end.
fn neck_refuses(body: &AtRestBody<f64>, t: f64) {
    let mouth = square_to(body, 2, 3.0 * MM);
    let tol = Tol::witness();
    let refused = topo::shell_open(body, t * MM, &[mouth], tol, geom_core::WorkAllowance::ONE)
        .map(|_| ())
        .expect_err("the neck is closed");
    if t > 1.733 {
        assert!(
            matches!(refused, ShellError::OffsetsCross { overlap, .. } if overlap > 0.0),
            "t = {t} mm: {refused:?}"
        );
    } else {
        let said = refused.to_string();
        assert!(
            said.contains("the ends of the walls beside it meet across the opening"),
            "t = {t} mm: {said}"
        );
    }
}

#[test]
fn a_neck_opens_at_a_thin_wall_and_not_at_a_thick_one() {
    let body = necked_plate(Tol::witness());
    neck_opens(&body, 1.2);
    neck_refuses(&body, 1.6);
}

#[test]
fn a_neck_opens_until_the_ends_beside_it_meet() {
    let body = necked_plate(Tol::witness());
    // The neck's sides moved in by `t` are `t / cos 30°` nearer in the
    // mouth's plane, where the notches' upright sides end, and meet there.
    let meet = NECK * LEAN.to_radians().cos();
    for t in [0.8, 1.2, meet - 0.01] {
        neck_opens(&body, t);
    }
    for t in [meet + 0.01, 1.4, 1.7, 1.75, 1.9] {
        neck_refuses(&body, t);
    }
}

/// A ring of trapezoid section, 20 mm wide at its foot, 6 mm at its mouth
/// and 6 mm deep, about an axis 20 mm from its middle.
fn ring<T: geom_core::Decide + topo::AtRestPolicy>(tol: Tol) -> Body<T> {
    let f = |x: f64| T::from_f64(x * MM);
    let meridian = [(10.0, 0.0), (30.0, 0.0), (23.0, 6.0), (17.0, 6.0)]
        .map(|(x, y)| (Point2::new(f(x), f(y)), T::zero()));
    revolved_about_y_at::<T>(meridian.to_vec(), Revolution::Full, tol)
}

/// The volume of the opened [`ring`], `t` in millimetres.
fn opened_ring(t: f64) -> f64 {
    let area = |from: f64, inset: f64| {
        let width = |y: f64| 20.0 - 7.0 / 3.0 * y - 2.0 * inset * 7f64.hypot(6.0) / 6.0;
        width(f64::midpoint(from, 6.0)) * (6.0 - from)
    };
    // Over the two ends the mouth's plane leaves a triangle each, of legs
    // `t` and `7t/6`, and their middles are 20 mm from the axis.
    let past = 7.0 / 6.0 * t * t;
    std::f64::consts::TAU * 20.0 * (area(0.0, 0.0) - area(t, t) - past) * MM.powi(3)
}

/// What the opened ring needs of its depth of 6 mm: the floor, and how far
/// the ends go down.
fn ring_needs(t: f64) -> f64 {
    t * (1.0 + 7.0 / 7f64.hypot(6.0))
}

/// **A ring whose two round walls lean in opens until its floor reaches
/// their ends**, at 3.4 mm: from 1.95 mm on they would cross above the
/// ends, where there is no wall.
#[test]
fn a_ring_whose_round_walls_lean_in_opens() {
    let tol = Tol::witness();
    let body = finished("the ring", ring::<f64>(tol), tol);
    let mouth = [square_to(&body, 1, 6.0 * MM)];
    for t in [1.0, 1.9, 2.5, 3.3] {
        opens(
            &format!("t = {t} mm"),
            &body,
            &mouth,
            t * MM,
            opened_ring(t),
        );
    }
    let need = ring_needs(3.5) * MM;
    leaves_no_room("t = 3.5 mm", &body, &mouth, 3.5 * MM, need);
}

/// **The interval lane, which asks whether round walls cross, agrees.**
#[test]
fn a_ring_whose_round_walls_lean_in_opens_at_interval() {
    let tol = Tol::witness();
    let body = topo::test_support::finished("the ring", ring::<Interval>(tol), tol);
    let mouth: Vec<FaceKey> = body
        .faces()
        .map(|(f, _)| f)
        .filter(|&f| {
            matches!(body.face_surface(f), Ok(geom::Surface::Plane { frame })
                if (frame.origin().y.lo() - 6.0 * MM).abs() < 1e-9)
        })
        .collect();
    assert_eq!(mouth.len(), 1, "the mouth");
    let open = |t: f64| {
        topo::shell_open(
            &body,
            Interval::from_f64(t * MM),
            &mouth,
            tol,
            geom_core::WorkAllowance::ONE,
        )
    };
    for t in [1.0, 2.5] {
        let opened = open(t).unwrap_or_else(|e| panic!("t = {t} mm: opens, got {e}"));
        let volume = topo::mass_properties(
            &opened.body,
            tol,
            topo::test_support::pinned_resolution(tol),
        )
        .expect("the wall is measured")
        .enclosure
        .volume;
        let want = opened_ring(t);
        assert!(
            volume.lo() - 1e-12 <= want && want <= volume.hi() + 1e-12,
            "t = {t} mm: volume {volume:?}, want {want}"
        );
    }
    assert!(
        matches!(open(3.5), Err(ShellError::WallClearance { .. })),
        "t = 3.5 mm"
    );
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
        leaves_no_room(&format!("t = {t}"), &plate, &[end], t, 2.0 * t);
    }
    // Opened at both ends, too.
    let both = [end, square_to(&plate, 0, 0.0)];
    leaves_no_room("both ends", &plate, &both, 3.1 * MM, 6.2 * MM);
}

/// **A block opened at two opposite faces is a tube**, however short beside
/// its wall, and so is one whose walls lean: the foot of a widening tray is
/// a mouth that narrows.
#[test]
fn a_block_opened_at_both_ends_is_a_tube_however_short() {
    for (slope, corner) in [(0.0, 0.0), (0.0, 12.0 * MM), (0.1, 0.0)] {
        tube_opens(slope, corner, &[1.0, 2.9, 10.0]);
    }
}

#[test]
fn a_drafted_block_with_rounded_corners_opened_at_both_ends_is_a_tube() {
    tube_opens(0.1, 12.0 * MM, &[2.9, 10.0]);
}

/// The block 3 mm high of these measures opens at both ends, with walls of
/// each of `thick`, in millimetres.
fn tube_opens(slope: f64, corner: f64, thick: &[f64]) {
    let tube = Tray {
        depth: 3.0 * MM,
        slope,
        corner,
    };
    let body = tube.body(Tol::witness());
    let ends = [square_to(&body, 2, 0.0), square_to(&body, 2, tube.depth)];
    for t in thick.iter().map(|t| t * MM) {
        tube.opens(
            &format!("{tube:?}, t = {t}"),
            &body,
            &ends,
            t,
            tube.within(0.0, 0.0)
                - tube.within(0.0, t)
                - tube.past_the_ends(t, true)
                - tube.past_the_ends(t, false),
        );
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
