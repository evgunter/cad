//! **A cylinder or cone face along its own ruling, read by its chord**
//! ([`FaceSector::chord`], [`chords_clear`]), the edge lying in a planar
//! face of its own solid and judged against it ([`rest::judge`]): the
//! arc's side read where its tangent leaves the face's plane and, where
//! the tangent lies on it, by its bend; the cone as the cylinder; an
//! arc crossing the plane short of its chord, a tangent in band, an arc
//! in the plane, a sheet in the lens and an edge off the ruling refused.
//! Near the origin and a kilometre off it.

#![allow(clippy::expect_used, clippy::panic, clippy::unwrap_used)]

use crate::link::LinkRead;
use core::f64::consts::{FRAC_PI_2, FRAC_PI_3, PI};

use geom_core::Tol;

use super::*;

fn band() -> Band {
    Band::linear(Tol::witness()).expect("the witness tolerance is a band")
}

fn v(x: f64, y: f64, z: f64) -> Vec3<f64> {
    Vec3::new(x, y, z)
}

const Z: Vec3<f64> = Vec3::new(0.0, 0.0, 1.0);

/// Near the origin, and a kilometre off it.
const AT: [Point3<f64>; 2] = [
    Point3::new(0.0, 0.0, 0.0),
    Point3::new(1000.0, -1000.0, 1000.0),
];

/// The unit direction at angle `a` about `z` from `+x`.
fn dir(a: f64) -> Vec3<f64> {
    let (s, c) = a.sin_cos();
    v(c, s, 0.0)
}

fn plane(n: Vec3<f64>, p: Point3<f64>) -> geom::Surface<f64> {
    geom::Surface::Plane {
        frame: geom::Frame::new(p, n, n.cross(Z).normalize()),
    }
}

/// A planar sheet through `p`: the half-plane off the line along `a`
/// to its left about `outward`, or the whole plane.
fn sheet(p: Point3<f64>, outward: Vec3<f64>, a: Vec3<f64>, half: bool) -> FaceSector<f64> {
    FaceSector {
        sector: Sector {
            outward,
            apex: p,
            wedges: fan(p, outward, a, 2.0, half),
            closed: !half,
        },
        face: LinkFace {
            surface: plane(outward, p),
            sense: geom_brep::FaceSense::ALONG,
            clear: None,
            tangent: None,
        },
    }
}

/// The carrier a ruled face lies on, its ruling through `p` along `z`,
/// bending toward `bend` at `p` with radius `rho` across it.
#[derive(Clone, Copy)]
enum Carrier {
    Cylinder,
    /// A cone of this half-angle, its apex below `p` on the ruling, as
    /// far as puts the axis `rho` across from `p`.
    Cone(f64),
}

impl Carrier {
    fn surface(self, p: Point3<f64>, bend: Vec3<f64>, rho: f64) -> geom::Surface<f64> {
        match self {
            Self::Cylinder => geom::Surface::Cylinder {
                frame: geom::Frame::new(p + bend * rho, Z, -bend),
                radius: geom::Radius::fixture(rho, geom_core::Tol::witness()),
            },
            Self::Cone(alpha) => {
                let axis = Z * alpha.cos() + bend * alpha.sin();
                geom::Surface::Cone {
                    frame: geom::Frame::new(
                        p - Z * (rho / alpha.sin()),
                        axis,
                        axis.cross(bend.cross(axis)).normalize() * -1.0,
                    ),
                    slope: geom::ConeSlope::fixture_half_angle(alpha),
                }
            }
        }
    }
}

/// **One edge along `z` through `p` lying in the face `y = 0` there**,
/// outward `floor`. The edge's wedge runs counterclockwise about `z`
/// from its ruled face's tangent `dir(a)` to its planar face's ray
/// `dir(b)`; the ruled face (on `carrier`, radius `rho` across the edge)
/// bends into the wedge where `into`, out of it otherwise; its other
/// edges clear `p` by `clear`, and the edge runs between `ends`.
#[allow(clippy::too_many_arguments)] // the edge's geometry, its whole
fn judged(
    p: Point3<f64>,
    (a, b): (f64, f64),
    carrier: Carrier,
    into: bool,
    rho: f64,
    floor: Vec3<f64>,
    clear: f64,
    ends: [Point3<f64>; 2],
) -> TouchVerdict {
    let h = dir(a);
    // The wedge lies counterclockwise of `h`, behind the outward normal.
    let outward = -(Z.cross(h));
    let bend = if into { -outward } else { outward };
    let ruled = Ruled {
        surface: carrier.surface(p, bend, rho),
        sense: geom_brep::FaceSense::of_same_sense(into),
        outward,
        along: -Z,
        ends,
        clear,
    };
    let d = dir(b);
    let read = || -> Result<TouchVerdict, TouchUnread> {
        let chord = FaceSector::chord(&ruled, p, floor, RestReach, band())?;
        let mut sectors = chords_clear(p, vec![chord], &[d], band())?;
        sectors.push(sheet(p, Z.cross(d), Z, true));
        let edge = Link::of(p, sectors)?;
        let face = Link::of(p, vec![sheet(p, floor, v(1.0, 0.0, 0.0), false)])?;
        Ok(rest::judge(&edge, &face, band()))
    };
    read().unwrap_or_else(TouchVerdict::Unread)
}

/// [`judged`] with the radius `1` across the edge, its other edges `1`
/// off, from `2` below `p` to `2` above.
fn read(p: Point3<f64>, ab: (f64, f64), carrier: Carrier, into: bool, up: bool) -> TouchVerdict {
    let floor = v(0.0, if up { 1.0 } else { -1.0 }, 0.0);
    judged(
        p,
        ab,
        carrier,
        into,
        1.0,
        floor,
        1.0,
        [p - Z * 2.0, p + Z * 2.0],
    )
}

fn rests(t: &TouchVerdict) -> bool {
    matches!(t, TouchVerdict::Rest(_))
}

const CARRIERS: [(&str, Carrier); 2] = [
    ("a cylinder", Carrier::Cylinder),
    ("a cone", Carrier::Cone(0.4)),
];

/// **A ruled face leaving the face across it reads by its chord.** The
/// edge's wedge from `60°` to `120°` about it, its ruled face bending
/// either way, on a cylinder or a cone: above the face `y = 0` whose
/// material is below, a rest; with the face's material above, a
/// crossing; the reflex wedge from `120°` round to `60°`, a crossing.
/// Red if the ruled face does not read (its sector refuses), or its
/// chord stands on the wrong side.
#[test]
fn a_ruled_face_leaving_the_face_across_it_reads_by_its_chord() {
    for p in AT {
        for (what, carrier) in CARRIERS {
            for into in [true, false] {
                let at = format!("{what} bending into the wedge {into}, at {p:?}");
                let up = (FRAC_PI_3, 2.0 * FRAC_PI_3);
                assert!(rests(&read(p, up, carrier, into, true)), "{at}: rests");
                assert_eq!(
                    read(p, up, carrier, into, false),
                    TouchVerdict::Crossing,
                    "{at}: the face's material in the wedge"
                );
                assert_eq!(
                    read(p, (2.0 * FRAC_PI_3, FRAC_PI_3), carrier, into, true),
                    TouchVerdict::Crossing,
                    "{at}: the face's sheet in the wedge"
                );
            }
        }
    }
}

/// **A ruled face tangent to the face reads by its bend.** The tangent
/// along `+x`, in the face `y = 0` whose material is below, the wedge
/// to `90°`: bending up into the wedge, off the face, a rest; bending
/// down into the face's material, a crossing. The keel: the tangent
/// along `−x`, the wedge from it round through `−y` to `60°`, the face's
/// material above and the ruled face bending up into it, a crossing.
/// On a cylinder and a cone. Red if a tangent reading Zero is not read
/// by the point the arc bends to (refused, or read as its tangent's
/// half-plane, which lies on the face).
#[test]
fn a_ruled_face_tangent_to_the_face_reads_by_its_bend() {
    for p in AT {
        for (what, carrier) in CARRIERS {
            let at = format!("{what} at {p:?}");
            assert!(
                rests(&read(p, (0.0, FRAC_PI_2), carrier, true, true)),
                "{at}: bending up off the face rests"
            );
            assert_eq!(
                read(p, (0.0, FRAC_PI_2), carrier, false, true),
                TouchVerdict::Crossing,
                "{at}: bending down into the face's material"
            );
            assert_eq!(
                read(p, (PI, FRAC_PI_3), carrier, false, false),
                TouchVerdict::Crossing,
                "{at}: the keel bending into the face's material"
            );
        }
    }
}

/// **A tangent tilted under the band reads by its bend; one in the band
/// refuses.** The ruled face's tangent tilted `θ` below the face `y = 0`,
/// bending up off it into a wedge to `90°`: at a tilt whose rise at the
/// lever (`½`) is half the band's zero, the tangent reads Zero and the
/// bend decides, a rest (the arc dips under the face by `ρ·θ²`, far
/// inside the band, before it crosses back); at the band's geometric
/// middle, in band. A tangent decided below the face with the arc's
/// point decided above (`θ = 0.05`), the arc crossing the face short of
/// its chord, refuses in band too. Red if the tangent is read decided
/// past the band, or a decided pair that disagrees is read.
#[test]
fn a_tangent_tilted_under_the_band_reads_by_its_bend() {
    let band = band();
    let lever = 0.5;
    let under = (0.5 * band.zero() / lever).asin();
    let inside = ((band.zero() * band.escalate()).sqrt() / lever).asin();
    for p in AT {
        for (what, carrier) in CARRIERS {
            let at = format!("{what} at {p:?}");
            assert!(
                rests(&read(p, (-under, FRAC_PI_2), carrier, true, true)),
                "{at}: tilted {under:e}, under the band"
            );
            assert_eq!(
                read(p, (-inside, FRAC_PI_2), carrier, true, true),
                TouchVerdict::Unread(TouchUnread::InBand),
                "{at}: tilted {inside:e}, in band"
            );
            assert_eq!(
                read(p, (-0.05, FRAC_PI_2), carrier, true, true),
                TouchVerdict::Unread(TouchUnread::InBand),
                "{at}: the arc crosses the face short of its chord"
            );
        }
    }
}

/// **A tangent on the face with the arc's point in band refuses in
/// band.** A cylinder or cone tangent to the face `y = 0` along `+x`,
/// bending up, so wide across the edge that the arc's point at the lever
/// `½` rises the band's geometric middle off it: the chord itself
/// refuses `InBand`. Red if the tangent's Zero is taken to decide with
/// its point unread.
#[test]
fn a_tangent_with_its_arcs_point_in_band_refuses_in_band() {
    let band = band();
    let lever = 0.5;
    let rho = lever * lever / (2.0 * (band.zero() * band.escalate()).sqrt());
    let outward = -(Z.cross(dir(0.0)));
    for p in AT {
        for (what, carrier) in CARRIERS {
            let ruled = Ruled {
                surface: carrier.surface(p, -outward, rho),
                sense: geom_brep::FaceSense::ALONG,
                outward,
                along: -Z,
                ends: [p - Z * 2.0, p + Z * 2.0],
                clear: 1.0,
            };
            assert!(
                matches!(
                    FaceSector::chord(&ruled, p, v(0.0, 1.0, 0.0), RestReach, band),
                    Err(TouchUnread::InBand)
                ),
                "{what} at {p:?}"
            );
        }
    }
}

/// **An arc lying in the face to its chord refuses as two sheets on
/// each other.** A cylinder or cone tangent to the face `y = 0`, so wide
/// across the edge that the arc's point at the lever rises half the
/// band's zero off the face: `Degenerate`. Red if a Zero pair is read.
#[test]
fn an_arc_in_the_face_to_its_chord_refuses_degenerate() {
    let lever = 0.5;
    let rho = lever * lever / band().zero();
    for p in AT {
        for (what, carrier) in CARRIERS {
            assert_eq!(
                judged(
                    p,
                    (0.0, FRAC_PI_2),
                    carrier,
                    true,
                    rho,
                    v(0.0, 1.0, 0.0),
                    1.0,
                    [p - Z * 2.0, p + Z * 2.0]
                ),
                TouchVerdict::Unread(TouchUnread::Degenerate),
                "{what} at {p:?}"
            );
        }
    }
}

/// **A chord read for a crossing stops where the plane's face does.** A
/// cylinder or cone of radius `1` across the edge, tangent to the plane
/// `y = 0` and bending off it, its other edges `1` off: the arc's point
/// stands half as far off as the plane's face is said to run, or at the
/// wall's own lever `½` where the face runs farther. The one tilted by
/// `0.05` into the plane comes back through it `0.1` out: read level with
/// the plane its point is `0.05` out, where it is deepest (a little farther
/// on the cone, whose circle is aslant to the section). Red if a reach does
/// not hold the lever in.
#[test]
fn a_chord_for_a_crossing_stops_where_the_planes_face_does() {
    for p in AT {
        for (what, carrier) in CARRIERS {
            let lever = |tilt: f64, reach: Option<CrossingReach<f64>>| {
                let outward = -(Z.cross(dir(tilt)));
                let ruled = Ruled {
                    surface: carrier.surface(p, -outward, 1.0),
                    sense: geom_brep::FaceSense::ALONG,
                    outward,
                    along: -Z,
                    ends: [p - Z * 2.0, p + Z * 2.0],
                    clear: 1.0,
                };
                let up = v(0.0, 1.0, 0.0);
                match reach {
                    None => FaceSector::chord(&ruled, p, up, RestReach, band()),
                    Some(reach) => FaceSector::chord(&ruled, p, up, reach, band()),
                }
                .unwrap_or_else(|why| panic!("{what} at {p:?}: {why:?}"))
                .lever
            };
            // The cone's circle is aslant to the section square to the edge
            // by the half-angle, and meets the tilt steeper by its cosine.
            let level = match carrier {
                Carrier::Cylinder => 0.05,
                Carrier::Cone(alpha) => (0.05_f64.tan() / alpha.cos()).atan(),
            };
            for (tilt, reach, want) in [
                (0.0, None, 0.5),
                (0.0, Some(CrossingReach::Filled(4.0)), 0.5),
                (0.0, Some(CrossingReach::Filled(0.2)), 0.1),
                (
                    -0.05,
                    Some(CrossingReach::Level(4.0)),
                    2.0 * (0.5 * level).sin(),
                ),
                (-0.05, Some(CrossingReach::Level(0.02)), 0.01),
            ] {
                let got = lever(tilt, reach);
                assert!(
                    (got - want).abs() < 1e-9 * want.max(1e-3) + 1e-12 * p.x.abs(),
                    "{what} at {p:?}, tilted {tilt}: {got:e} for {want:e}"
                );
            }
        }
    }
}

/// **A point of the arc behind the plane is a crossing whatever the tangent
/// reads, and no rest.** A cylinder or cone of radius `1` across the edge
/// bends down through the plane `y = 0`, its tangent off the plane by a tilt
/// from nothing, through the band, to decidedly up: its point `½` out is
/// `⅛` behind. The arc that bends up has its point off the plane and reads
/// no chord for a tangent decided below. Red if the tangent has to agree, or
/// if a rest takes the point alone.
#[test]
fn a_point_behind_the_plane_is_a_crossings_whatever_the_tangent_reads() {
    let up = v(0.0, 1.0, 0.0);
    for p in AT {
        for (what, carrier) in CARRIERS {
            let ruled = |tilt: f64, down: bool| {
                let outward = -(Z.cross(dir(tilt)));
                Ruled {
                    surface: carrier.surface(p, if down { outward } else { -outward }, 1.0),
                    sense: geom_brep::FaceSense::of_same_sense(!down),
                    outward,
                    along: -Z,
                    ends: [p - Z * 2.0, p + Z * 2.0],
                    clear: 1.0,
                }
            };
            let filled = CrossingReach::Filled(4.0);
            let mid = 2.0 * (band().zero() * band().escalate()).sqrt();
            for tilt in [0.0, mid, 1e-2, 1e-1] {
                let down = ruled(tilt, true);
                assert!(
                    FaceSector::chord(&down, p, up, filled, band()).is_ok(),
                    "{what} at {p:?}, tilted {tilt}"
                );
                assert_eq!(
                    FaceSector::chord(&down, p, up, RestReach, band()).is_ok(),
                    tilt == 0.0,
                    "{what} at {p:?}, tilted {tilt}, for a rest"
                );
            }
            assert!(matches!(
                FaceSector::chord(&ruled(-1e-1, false), p, up, filled, band()),
                Err(TouchUnread::InBand)
            ));
        }
    }
}

/// **A sheet of the edge inside the lens refuses; one past it reads.**
/// The ruled face tangent along `+x`, bending up toward the edge's planar
/// face at `b`: the lens between the arc and its chord spans
/// `asin(¼) ≈ 0.25` about the edge at the lever `½` of radius `1`, so
/// the planar face at `0.05` lies inside it and refuses, and at `0.4`
/// lies past it and rests. Red if a sheet inside the lens is not held
/// out of it, or one past it is.
#[test]
fn a_sheet_inside_the_lens_refuses() {
    for p in AT {
        for (what, carrier) in CARRIERS {
            let at = format!("{what} at {p:?}");
            assert_eq!(
                read(p, (0.0, 0.05), carrier, true, true),
                TouchVerdict::Unread(TouchUnread::Curved(CurvedUnread::Unreadable)),
                "{at}: the planar face inside the lens"
            );
            assert!(
                rests(&read(p, (0.0, 0.4), carrier, true, true)),
                "{at}: the planar face past the lens"
            );
        }
    }
}

/// **An edge off its face's ruling refuses.** The edge's far end `1e-3`
/// off the ruling through `p`, along the face's tangent or along its
/// outward normal: `Unreadable`. Red if the edge is taken for the ruling
/// unread.
#[test]
fn an_edge_off_the_ruling_refuses() {
    for p in AT {
        for (what, carrier) in CARRIERS {
            // Along the face's tangent at `60°`, and along its outward
            // normal there.
            for off in [dir(FRAC_PI_3) * 1e-3, dir(FRAC_PI_3 - FRAC_PI_2) * 1e-3] {
                assert_eq!(
                    judged(
                        p,
                        (FRAC_PI_3, 2.0 * FRAC_PI_3),
                        carrier,
                        true,
                        1.0,
                        v(0.0, 1.0, 0.0),
                        1.0,
                        [p - Z * 2.0, p + Z * 2.0 + off]
                    ),
                    TouchVerdict::Unread(TouchUnread::Curved(CurvedUnread::Unreadable)),
                    "{what} at {p:?}, the end {off:?} off"
                );
            }
        }
    }
}

/// **The chord is the half-plane from the edge through the arc's real
/// point, oriented as the face.** A cylinder or cone of radius `1`
/// across the edge, its tangent along `60°`, bending into its wedge: the
/// arc's point at the lever `½`, found here by turning `p` about the
/// carrier's axis, lies on the chord's plane, the chord leaves the edge
/// toward it and the face's tangent into the face, its outward normal is
/// within a quarter turn of the face's, its fan lies on the point's side
/// of the plane `y = 0` it is read against, and its ball is the distance
/// from `p` to the carrier's ruling through the point. At the origin and
/// a kilometre off. Red if the point leaves the carrier, the chord or the
/// tangent turns off the face, its sense flips, or its ball is read off
/// another line.
#[test]
fn the_chord_is_the_half_plane_through_the_arcs_point() {
    let h = dir(FRAC_PI_3);
    let outward = -(Z.cross(h));
    let floor = v(0.0, 1.0, 0.0);
    for p in AT {
        for (what, carrier) in CARRIERS {
            let at = format!("{what} at {p:?}");
            let surface = carrier.surface(p, -outward, 1.0);
            let ruled = Ruled {
                surface: surface.clone(),
                sense: geom_brep::FaceSense::ALONG,
                outward,
                along: -Z,
                ends: [p - Z * 2.0, p + Z * 2.0],
                clear: 1.0,
            };
            let chord = FaceSector::chord(&ruled, p, floor, RestReach, band()).expect("a chord");
            let (origin, axis, apex) = match surface {
                geom::Surface::Cylinder { frame, .. } => {
                    let (origin, axis) = (frame.origin(), frame.axis());
                    (origin, axis, None)
                }
                geom::Surface::Cone { frame, .. } => {
                    let (apex, axis) = (frame.origin(), frame.axis());
                    (apex, axis, Some(apex))
                }
                _ => unreachable!("a ruled carrier"),
            };
            let centre = origin + axis * axis.dot(p - origin);
            let radial = p - centre;
            let rho = radial.norm();
            let turn = 2.0 * (0.5 / (2.0 * rho)).asin();
            let side = if axis.cross(radial).dot(h) > 0.0 {
                1.0
            } else {
                -1.0
            };
            let q = centre + radial * turn.cos() + axis.cross(radial) * (side * turn.sin());
            assert!(((q - p).norm() - 0.5).abs() < 1e-9, "{at}: the lever");
            let s = &chord.sector.sector;
            assert!(
                s.outward.dot(q - p).abs() < 1e-9,
                "{at}: on the chord's plane"
            );
            assert!(s.outward.dot(outward) > 0.9, "{at}: oriented as the face");
            assert!(
                (chord.bounds[0] - h).norm() < 1e-12,
                "{at}: the tangent into the face"
            );
            let u = (q - p) - Z * Z.dot(q - p);
            assert!(
                chord.bounds[1].dot(u.normalize()) > 1.0 - 1e-9,
                "{at}: the chord toward the point"
            );
            let square = (s.wedges[1].1 - p).normalize();
            assert!(
                square.dot(chord.bounds[1]) > 1.0 - 1e-9,
                "{at}: the fan's quarter turn from the edge is toward it: {square:?}"
            );
            assert!(
                floor.dot(s.wedges[1].1 - p) > 0.0 && floor.dot(q - p) > 0.0,
                "{at}: the fan on the point's side of the plane"
            );
            let next = apex.map_or(axis, |a| (q - a).normalize());
            let ball = ((q - p) - next * next.dot(q - p)).norm();
            assert!(
                (chord.sector.face.clear.unwrap() - ball).abs() < 1e-9,
                "{at}: the ball, {:?} against {ball}",
                chord.sector.face.clear
            );
        }
    }
}

/// **The lever stays inside the section's circle.** A cylinder or cone
/// of radius `0.1` across the edge whose other edges stand `10` off: the
/// arc's point is read at half the radius, not half the clearance, which
/// no circle of that radius reaches; the wedge from `60°` to `120°`
/// rests. Red if the lever outruns the circle (its point unread, the
/// edge in band).
#[test]
fn the_lever_stays_inside_the_sections_circle() {
    for p in AT {
        for (what, carrier) in CARRIERS {
            // The cone's apex is `0.1 / sin 0.4` below `p`: the edge stops
            // short of it.
            let below = match carrier {
                Carrier::Cylinder => 20.0,
                Carrier::Cone(alpha) => 0.09 / alpha.sin(),
            };
            assert!(
                rests(&judged(
                    p,
                    (FRAC_PI_3, 2.0 * FRAC_PI_3),
                    carrier,
                    true,
                    0.1,
                    v(0.0, 1.0, 0.0),
                    10.0,
                    [p - Z * below, p + Z * 20.0]
                )),
                "{what} at {p:?}"
            );
        }
    }
}

/// **A cone's apex inside the edge refuses.** A cone of half-angle `0.4`
/// with its apex `3` below `p` (the radius across the edge `3·sin 0.4`)
/// and the edge from `4` below `p` to `2` above, through the apex: past
/// the apex the cone's strip lies point-reflected through it, on the
/// face's other side, which no section at `p` sees. With the wedge from
/// `60°` to `120°` over `y = 0`, `Unreadable`, at the origin and a
/// kilometre off; the edge stopping at the apex reads. Red if the apex is
/// not held off the edge.
#[test]
fn a_cones_apex_inside_the_edge_refuses() {
    let alpha = 0.4;
    let rho = 3.0 * f64::sin(alpha);
    for p in AT {
        // The edge's ends either way round, so the apex is read past
        // each of them.
        for flip in [false, true] {
            let read = |below: f64| {
                let (lo, hi) = (p - Z * below, p + Z * 2.0);
                judged(
                    p,
                    (FRAC_PI_3, 2.0 * FRAC_PI_3),
                    Carrier::Cone(alpha),
                    true,
                    rho,
                    v(0.0, 1.0, 0.0),
                    1.0,
                    if flip { [hi, lo] } else { [lo, hi] },
                )
            };
            assert_eq!(
                read(4.0),
                TouchVerdict::Unread(TouchUnread::Curved(CurvedUnread::Unreadable)),
                "at {p:?}, ends flipped {flip}: the edge through the apex"
            );
            assert!(
                rests(&read(3.0)),
                "at {p:?}, ends flipped {flip}: the edge ending at the apex"
            );
        }
    }
}

/// **One edge along `z` through `p` both of whose faces are ruled**, in
/// the face `y = 0` there, outward `+y`: the wedge from the first's
/// tangent `dir(a)` counterclockwise to the second's `dir(b)`, each
/// cylinder of radius `1` across the edge bending into the wedge.
fn two_ruled(p: Point3<f64>, (a, b): (f64, f64)) -> TouchVerdict {
    let floor = v(0.0, 1.0, 0.0);
    let read = || -> Result<TouchVerdict, TouchUnread> {
        let (ha, hb) = (dir(a), dir(b));
        let (na, nb) = (-(Z.cross(ha)), Z.cross(hb));
        let face = |n: Vec3<f64>, along: Vec3<f64>| Ruled {
            surface: Carrier::Cylinder.surface(p, -n, 1.0),
            sense: geom_brep::FaceSense::ALONG,
            outward: n,
            along,
            ends: [p - Z * 2.0, p + Z * 2.0],
            clear: 1.0,
        };
        let chords = vec![
            FaceSector::chord(&face(na, -Z), p, floor, RestReach, band())?,
            FaceSector::chord(&face(nb, Z), p, floor, RestReach, band())?,
        ];
        let edge = Link::of(p, chords_clear(p, chords, &[], band())?)?;
        let face = Link::of(p, vec![sheet(p, floor, v(1.0, 0.0, 0.0), false)])?;
        Ok(rest::judge(&edge, &face, band()))
    };
    read().unwrap_or_else(TouchVerdict::Unread)
}

/// **Two ruled faces of one edge read their chords, and refuse where
/// one's tangent enters the other's lens.** Both faces cylinders bending
/// into the wedge: from `60°` to `120°` over the face whose material is
/// below, a rest; from `60°` to `60° + 0.05`, the second's tangent
/// inside the first's lens (`asin(¼)` wide), `Unreadable`. At the origin and a
/// kilometre off. Red if the chords are not read against each other.
#[test]
fn two_ruled_faces_of_one_edge_hold_each_other_out_of_their_lenses() {
    for p in AT {
        assert!(
            rests(&two_ruled(p, (FRAC_PI_3, 2.0 * FRAC_PI_3))),
            "at {p:?}: rests"
        );
        assert_eq!(
            two_ruled(p, (FRAC_PI_3, FRAC_PI_3 + 0.05)),
            TouchVerdict::Unread(TouchUnread::Curved(CurvedUnread::Unreadable)),
            "at {p:?}: one tangent inside the other's lens"
        );
    }
}

/// **An edge tilted off the ruling inside the face's tangent plane
/// refuses.** The edge through `p` along `z` turned `0.01` toward the
/// face's tangent at `60°`, both ends and its direction on that line: it
/// lies in the tangent plane, so only the carrier's own ruling parts it
/// from the edge. `Unreadable`. Red if the ruling is read off the edge's
/// direction rather than the carrier.
#[test]
fn an_edge_tilted_in_the_tangent_plane_refuses() {
    for p in AT {
        for (what, carrier) in CARRIERS {
            let h = dir(FRAC_PI_3);
            let outward = -(Z.cross(h));
            let edge = (Z + h * 0.01).normalize();
            let ruled = Ruled {
                surface: carrier.surface(p, -outward, 1.0),
                sense: geom_brep::FaceSense::ALONG,
                outward,
                along: -edge,
                ends: [p - edge * 2.0, p + edge * 2.0],
                clear: 1.0,
            };
            assert!(
                matches!(
                    FaceSector::chord(&ruled, p, v(0.0, 1.0, 0.0), RestReach, band()),
                    Err(TouchUnread::Curved(CurvedUnread::Unreadable))
                ),
                "{what} at {p:?}"
            );
        }
    }
}

/// **A chord's outward normal points the way its carrier's does.** The
/// pairing of two coplanar sectors reads the sectors' own outward normals
/// ([`pairing`]), where it once read the faces' carriers at the point, so
/// the one sector the link mints off a carrier rather than a face's plane
/// has to agree in sign with that carrier's outward gradient at the
/// point. Every chord the edge rows read, on a cylinder and a cone, the
/// face bending either way, tangent and across the face, near the origin
/// and a kilometre off it: the chord's normal against the carrier's outward
/// normal at `p` decides positive at the run band. Red if a chord's normal
/// is turned against its face's material.
#[test]
fn a_chords_outward_normal_agrees_with_its_carriers() {
    let band = band();
    let mut read = 0;
    for p in AT {
        for (what, carrier) in CARRIERS {
            for into in [true, false] {
                for a in [0.0, -0.3, FRAC_PI_3, 2.0 * FRAC_PI_3, PI - 0.2] {
                    for up in [true, false] {
                        let h = dir(a);
                        let outward = -(Z.cross(h));
                        let bend = if into { -outward } else { outward };
                        let surface = carrier.surface(p, bend, 1.0);
                        let m = geom_brep::implicit_outward_normal(
                            &surface,
                            geom_brep::FaceSense::of_same_sense(into),
                            p,
                        )
                        .vec();
                        let ruled = Ruled {
                            surface,
                            sense: geom_brep::FaceSense::of_same_sense(into),
                            outward: m,
                            along: -Z,
                            ends: [p - Z * 2.0, p + Z * 2.0],
                            clear: 1.0,
                        };
                        let floor = v(0.0, if up { 1.0 } else { -1.0 }, 0.0);
                        let Ok(chord) = FaceSector::chord(&ruled, p, floor, RestReach, band) else {
                            continue;
                        };
                        read += 1;
                        let n = chord.sector.sector.outward;
                        assert_eq!(
                            metric::sign_as(LinkRead::Normal, Distance::of(p + n, p, m), band),
                            Some(Sign::Positive),
                            "{what}, bending into the wedge {into}, tangent at {a}, \
                             floor up {up}, at {p:?}: chord normal {n:?}, carrier's {m:?}"
                        );
                    }
                }
            }
        }
    }
    assert!(read >= 16, "the rows read chords: {read}");
}
