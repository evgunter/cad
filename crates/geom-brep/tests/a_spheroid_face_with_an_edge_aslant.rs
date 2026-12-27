//! **A spheroid face cut by planes square to no axis is measured, to
//! 100:1**: a cap about any axis, what it leaves, a band between two of
//! them, and a piece of one down to the plane from the pole, enclosed
//! against a 40-digit quadrature that reads no edge
//! (`scripts/oracles/spheroid_section_area_mpmath.py`); an edge on either
//! side of the seam between the two methods; and an edge within the band of
//! a plane section, whose distance the enclosures state.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::point::p3;
use crate::shared::topo::edge;
use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom::{Curve3, Ellipse, Frame, SpheroidRadii, Surface, SurfaceKind};
use geom_brep::FaceSense;
use geom_brep::props::quad::{FaceCutBounds, LaneRun, RoundWindow};
use geom_brep::props::{
    LoopEdge, MaterialSign, PropsError, boundary_material_sign_holding, curved_face_holding,
    reads_by_quadrature, spheroid_face_rounds, state_vertex_points,
};
use geom_core::interval::Interval;
use geom_core::scalar_map::Reads as _;
use geom_core::test_support::RawEnds as _;
use geom_core::{Band, Point3, Real as _, Size, Tol, Vec3};

fn band() -> Band {
    Band::linear_at(Tol::witness(), 1e-9).expect("the default ε's linear band")
}

/// A plane section of the unit sphere: how far its axis leans from the
/// polar one, and its distance from the centre along it.
type Section = (f64, f64);

/// The area of a section's cap on the spheroid of equatorial radius 1, and
/// where it holds the north pole the area, and the sphere's, of what the
/// azimuths [`WEDGE`] hold of it.
type Row = (Section, f64, Option<(f64, f64)>);

const WEDGE: (f64, f64) = (-0.4, 1.9);

/// By polar radius.
#[rustfmt::skip]
const CAPS: [(f64, [Row; 6]); 6] = [
    (1.0, [
        ((0.7, 0.3), 4.39822971502571, Some((2.4705344849362114, 2.4705344849362114))),
        ((0.3, 0.95), 0.3141592653589796, Some((0.22725856618382742, 0.22725856618382742))),
        ((1.2, 0.2), 5.026548245743669, Some((3.2095805545324136, 3.2095805545324136))),
        ((0.8, 0.717), 1.778141441931823, None),
        ((0.9, 0.9), 0.6283185307179585, None),
        ((1.5, 0.6), 2.513274122871835, None),
    ]),
    (1.5, [
        ((0.7, 0.3), 5.813878792557767, Some((3.352766770081721, 2.4705344849362114))),
        ((0.3, 0.95), 0.33835166566649993, Some((0.2462537244172303, 0.22725856618382742))),
        ((1.2, 0.2), 6.825574152147765, Some((4.378979568180209, 3.2095805545324136))),
        ((0.8, 0.717), 2.3149319491212736, None),
        ((0.9, 0.9), 0.8353168022792414, None),
        ((1.5, 0.6), 3.575869037471033, None),
    ]),
    (10.0, [
        ((0.7, 0.3), 33.022147467847745, Some((19.859169627320917, 2.4705344849362114))),
        ((0.3, 0.95), 1.1001509516467338, Some((0.831299723319066, 0.22725856618382742))),
        ((1.2, 0.2), 40.47409685378656, Some((26.21001943596994, 3.2095805545324136))),
        ((0.8, 0.717), 12.89504981537495, None),
        ((0.9, 0.9), 4.896582497077209, None),
        ((1.5, 0.6), 22.70319529954611, None),
    ]),
    (100.0, [
        ((0.7, 0.3), 328.2370025391704, Some((197.76878626158972, 2.4705344849362114))),
        ((0.3, 0.95), 10.475175820710666, Some((7.959214360699461, 0.22725856618382742))),
        ((1.2, 0.2), 403.03079315388646, Some((261.15648884804466, 3.2095805545324136))),
        ((0.8, 0.717), 128.10449684730304, None),
        ((0.9, 0.9), 48.793077329554464, None),
        ((1.5, 0.6), 226.75522919851213, None),
    ]),
    (0.1, [
        ((0.7, 0.3), 2.4260265216966608, Some((1.208034926287622, 2.4705344849362114))),
        ((0.3, 0.95), 0.2928524168563278, Some((0.21043461388124635, 0.22725856618382742))),
        ((1.2, 0.2), 2.4806018447213853, Some((1.5549472281362142, 3.2095805545324136))),
        ((0.8, 0.717), 1.0794916519379973, None),
        ((0.9, 0.9), 0.3750537046294213, None),
        ((1.5, 0.6), 0.95190453405053, None),
    ]),
    (0.01, [
        ((0.7, 0.3), 2.364485523333355, Some((1.1669221846313815, 2.4705344849362114))),
        ((0.3, 0.95), 0.29262689380904255, Some((0.21025594488975252, 0.22725856618382742))),
        ((1.2, 0.2), 2.401626027471681, Some((1.5037048148799537, 3.2095805545324136))),
        ((0.8, 0.717), 1.0637469773793184, None),
        ((0.9, 0.9), 0.37108123529460696, None),
        ((1.5, 0.6), 0.9003474515131197, None),
    ]),
];

/// The polar axis and the lean's direction, tilted off the world's.
fn axes() -> (Vec3<f64>, Vec3<f64>, Vec3<f64>) {
    let k = Vec3::new(1.0, -2.0, 2.0) / 3.0;
    let x = Vec3::new(2.0, 2.0, 1.0) / 3.0;
    (x, k.cross(x), k)
}

/// The spheroid of radii `scale·(1, polar)` at a centre.
struct Spheroid {
    centre: Point3<f64>,
    scale: f64,
    polar: f64,
}

impl Spheroid {
    fn surface(&self) -> Surface<f64> {
        let (x, _, k) = axes();
        Surface::Spheroid {
            frame: Frame::new(self.centre, k, x),
            radii: SpheroidRadii::fixture(self.scale, self.scale * self.polar, Tol::witness()),
        }
    }

    /// The offset that the stretch carries `(x, y, z)` of the unit sphere to.
    fn at(&self, [px, py, pz]: [f64; 3]) -> Vec3<f64> {
        let (x, y, k) = axes();
        (x * px + y * py + k * (pz * self.polar)) * self.scale
    }

    fn pole(&self, up: f64) -> Point3<f64> {
        self.centre + self.at([0.0, 0.0, up])
    }

    /// A section's centre and semi-diameters, the second a quarter turn on
    /// from the first about its axis.
    fn section(&self, (tilt, d): Section) -> [Vec3<f64>; 3] {
        let ((sin, cos), r) = (tilt.sin_cos(), (1.0 - d * d).sqrt());
        [
            self.at([d * sin, 0.0, d * cos]),
            self.at([r * cos, 0.0, -r * sin]),
            self.at([0.0, r, 0.0]),
        ]
    }

    /// The edge of a conic of these semi-diameters over `(t0, t1)`.
    fn conic(
        [c, p, q]: [Vec3<f64>; 3],
        centre: Point3<f64>,
        (t0, t1): (f64, f64),
    ) -> LoopEdge<f64> {
        let (n, long, short) = (p.cross(q), p.norm(), q.norm());
        let size = Size::fixture;
        // As the plane cut mints it: a circle where the two read as one.
        if (long - short).abs() <= 1e-10 * long {
            return edge(Curve3::circle(centre + c, n, size(long), p), t0, t1, 0, 0);
        }
        let (frame, long, short, from) = if long > short {
            (Frame::new(centre + c, n, p), long, short, 0.0)
        } else {
            (Frame::new(centre + c, n, q), short, long, FRAC_PI_2)
        };
        let carrier = Curve3::Ellipse(Ellipse::new(frame, size(long), size(short)));
        edge(carrier, t0 - from, t1 - from, 0, 0)
    }

    fn rim(&self, section: Section) -> Vec<LoopEdge<f64>> {
        stated(vec![Self::conic(
            self.section(section),
            self.centre,
            (0.0, TAU),
        )])
    }

    /// The meridian at the azimuth `u` from the angle `v0` off the pole to
    /// `v1`, down it.
    fn meridian(&self, u: f64, (v0, v1): (f64, f64)) -> LoopEdge<f64> {
        let (sin, cos) = u.sin_cos();
        let up = [
            Vec3::new(0.0, 0.0, 0.0),
            self.at([0.0, 0.0, 1.0]),
            self.at([cos, sin, 0.0]),
        ];
        Self::conic(up, self.centre, (v0, v1))
    }

    /// The section's plane's angle from the pole at the azimuth `u`.
    fn foot((tilt, d): Section, u: f64) -> f64 {
        let (a, b) = (tilt.cos(), tilt.sin() * u.cos());
        b.atan2(a) + (d / a.hypot(b)).acos()
    }

    /// The piece from the north pole down to the section over [`WEDGE`].
    fn wedge(&self, section: Section) -> Vec<LoopEdge<f64>> {
        let (u0, u1) = WEDGE;
        let foot = |u| Self::foot(section, u);
        let (tilt, _) = section;
        let turn = |u: f64| {
            let (sin, cos) = foot(u).sin_cos();
            (sin * u.sin()).atan2(sin * u.cos() * tilt.cos() - cos * tilt.sin())
        };
        let (t0, t1) = (turn(u0), turn(u1));
        let mut edges = vec![
            self.meridian(u0, (0.0, foot(u0))),
            Self::conic(
                self.section(section),
                self.centre,
                (t0, if t1 < t0 { t1 + TAU } else { t1 }),
            ),
            LoopEdge {
                forward: false,
                ..self.meridian(u1, (0.0, foot(u1)))
            },
        ];
        for (e, i) in edges.iter_mut().zip(0_u32..) {
            (e.start, e.end) = (i, (i + 1) % 3);
        }
        stated(edges)
    }

    fn read(
        &self,
        loops: &[Vec<LoopEdge<f64>>],
        held: &[Point3<f64>],
        sense: FaceSense,
    ) -> Result<FaceCutBounds, PropsError> {
        self.run(loops, held, sense).map(|run| run.bounds)
    }

    fn run(
        &self,
        loops: &[Vec<LoopEdge<f64>>],
        held: &[Point3<f64>],
        sense: FaceSense,
    ) -> Result<LaneRun, PropsError> {
        let lift = |p: &Point3<f64>| {
            let iv = Interval::from_f64;
            Point3::new(iv(p.x), iv(p.y), iv(p.z))
        };
        let loops: Vec<Vec<LoopEdge<Interval>>> = loops
            .iter()
            .map(|lp| lp.iter().map(LoopEdge::read_brackets).collect())
            .collect();
        let loops: Vec<&[LoopEdge<Interval>]> = loops.iter().map(Vec::as_slice).collect();
        let held: Vec<_> = held.iter().map(lift).collect();
        spheroid_face_rounds::<f64>(
            &self.surface().read_brackets(),
            &loops,
            &held,
            sense,
            Point3::origin(),
            band(),
            RoundWindow::at(0),
            &mut |_, _| Ok(true),
        )
    }

    /// The flux about the origin of a face whose image is `sphere` of the
    /// unit sphere and whose vector area is `vector`.
    fn flux(&self, sphere: f64, vector: Vec3<f64>) -> f64 {
        self.scale.powi(3) * self.polar * sphere + (self.centre - Point3::origin()).dot(vector)
    }

    /// The vector area of a section's cap: its plane piece's.
    fn vector(&self, section: Section) -> Vec3<f64> {
        let [_, p, q] = self.section(section);
        p.cross(q) * PI
    }

    /// What an ulp of the record moves the area and the flux by: of the
    /// place over a boundary as long as the spheroid, and along the axis of
    /// an oblate one its image's, `1/polar` times as far.
    fn rounding(&self) -> [f64; 2] {
        let far = (self.centre - Point3::origin()).norm();
        let largest = self.scale * self.polar.max(1.0);
        let place = (far + largest) * f64::EPSILON;
        let image = place / self.polar.min(1.0);
        [image * largest, image * largest * (far + largest)]
    }
}

fn stated(edges: Vec<LoopEdge<f64>>) -> Vec<LoopEdge<f64>> {
    let points = edges.iter().map(LoopEdge::traversal_start).collect();
    state_vertex_points(edges, points).expect("a vertex per edge")
}

fn backwards(lp: &[LoopEdge<f64>]) -> Vec<LoopEdge<f64>> {
    let back = |e: &LoopEdge<f64>| LoopEdge {
        forward: !e.forward,
        start: e.end,
        end: e.start,
        ..e.clone()
    };
    lp.iter().rev().map(back).collect()
}

/// `polar` at home and 40 m off, of a radius of 1 and of 0.2.
fn places(polar: f64) -> [Spheroid; 2] {
    [(p3(0.0, 0.0, 0.0), 1.0), (p3(30.0, -20.0, 17.0), 0.2)].map(|(centre, scale)| Spheroid {
        centre,
        scale,
        polar,
    })
}

/// How far `got` stands off `want`, and how wide it is, in `ulps`.
fn off(got: Interval, want: f64, ulps: f64) -> (f64, f64) {
    let miss = (got.lo() - want).max(want - got.hi()).max(0.0);
    (miss / ulps, (got.hi() - got.lo()) / ulps)
}

/// **Caps, what they leave, bands and wedges, against the quadrature.**
///
/// Mutants: an edge's part added and not taken away, or read without its
/// direction or the face's bit; the edge's own chart image for its carrier's; a semi-diameter
/// carried back across the axis alone; the integral's odd half unsigned.
#[test]
fn a_face_cut_by_a_plane_aslant_is_measured() {
    let mut worst = [0.0_f64; 4];
    for (polar, rows) in CAPS {
        for s in places(polar) {
            let ulps = s.rounding();
            let area_of = |unit: f64| unit * s.scale.powi(2);
            let mut check = |name: &str, got: Result<FaceCutBounds, PropsError>, want: [f64; 2]| {
                let got = got.unwrap_or_else(|e| panic!("{polar} {name}: {e}"));
                for (k, (got, want)) in [got.area, got.flux].into_iter().zip(want).enumerate() {
                    let (miss, wide) = off(got, want, ulps[k]);
                    worst[k] = worst[k].max(miss);
                    worst[2 + k] = worst[2 + k].max(wide);
                }
            };
            let home = s.scale == 1.0;
            for (section, cap, wedge) in rows.into_iter().take(if home { 6 } else { 2 }) {
                let (_, d) = section;
                let sphere = TAU * (1.0 - d);
                let vector = s.vector(section);
                let rim = s.rim(section);
                let name = format!("{section:?} at {:?}", s.centre);
                check(
                    &format!("cap {name}"),
                    s.read(std::slice::from_ref(&rim), &[], FaceSense::ALONG),
                    [area_of(cap), s.flux(sphere, vector)],
                );
                // The poles it holds: those past the plane.
                let left: Vec<_> = [-1.0, 1.0]
                    .into_iter()
                    .filter(|up| up * section.0.cos() < d)
                    .map(|up| s.pole(up))
                    .collect();
                let whole = [
                    CAPS_WHOLE[CAPS.iter().position(|c| c.0 == polar).unwrap()],
                    2.0 * TAU,
                ];
                // One that holds a pole and one that holds none.
                if home && [0.3, 0.717].contains(&d) {
                    check(
                        &format!("rest {name}"),
                        s.read(&[backwards(&rim)], &left, FaceSense::ALONG),
                        [area_of(whole[0] - cap), s.flux(whole[1] - sphere, -vector)],
                    );
                    check(
                        &format!("cap inside out {name}"),
                        s.read(&[backwards(&rim)], &[], FaceSense::AGAINST),
                        [area_of(cap), -s.flux(sphere, vector)],
                    );
                }
                if let Some((area, sphere)) = wedge.filter(|_| home) {
                    let lp = s.wedge(section);
                    let got = s.read(&[lp], &[], FaceSense::ALONG);
                    check(
                        &format!("wedge {name}"),
                        got,
                        [area_of(area), s.flux(sphere, Vec3::new(0.0, 0.0, 0.0))],
                    );
                }
            }
            // The first section's cap less the ninth part of its reach.
            let (tilt, _) = rows[0].0;
            let (wide, narrow) = ((tilt, 0.3), (tilt, 0.9));
            let hole = s.rim(narrow);
            let cap = |section| s.read(&[s.rim(section)], &[], FaceSense::ALONG).unwrap();
            let got = s
                .read(&[s.rim(wide), backwards(&hole)], &[], FaceSense::ALONG)
                .unwrap();
            let (all, less) = (cap(wide), cap(narrow));
            for (got, want) in [
                (got.area, all.area - less.area),
                (got.flux, all.flux - less.flux),
            ] {
                assert!(
                    got.lo() <= want.hi() && want.lo() <= got.hi(),
                    "{polar}: {got:?} {want:?}"
                );
            }
        }
    }
    // It holds each reference with none of its rounding to spare, and is no
    // wider than the settled remainder.
    assert!(worst[0] == 0.0 && worst[1] == 0.0, "{worst:?}");
    assert!(worst[2] <= 8192.0 && worst[3] <= 8192.0, "{worst:?}");
}

/// The closed form's enclosures of the same face about the origin.
fn closed(s: &Spheroid, lp: &[LoopEdge<f64>]) -> Result<FaceCutBounds, PropsError> {
    let lp: Vec<LoopEdge<Interval>> = lp.iter().map(LoopEdge::read_brackets).collect();
    let surface = s.surface().read_brackets();
    let read = curved_face_holding(&surface, &[&lp], &[], FaceSense::ALONG, band())?;
    Ok(FaceCutBounds {
        flux: read.flux,
        area: read.area,
    })
}

/// **The two methods meet at the band**: a parallel turned about a level
/// axis by less than the band, by an angle inside it, and by more, is read
/// by the closed form, the quadrature and the quadrature, and every
/// enclosure of all three holds the cap's area, which a turn moves by its
/// square alone. The quadrature reads the first as well.
///
/// Each is a circle as the plane cut mints it, so what says aslant is its
/// axis and not its kind.
///
/// Mutants: an edge in the band sent to the closed form; a definite
/// parallel sent to the quadrature; a circle taken for a parallel.
#[test]
fn the_two_methods_meet_at_the_band() {
    let d = 0.4;
    for (polar, by_quadrature) in [(1.5, [false, true, true]), (0.1, [false, true, true])] {
        let s = Spheroid {
            centre: p3(0.0, 0.0, 0.0),
            scale: 1.0,
            polar,
        };
        // A cap about the pole is its sphere's at the mean of `w`.
        let upright = closed(&s, &s.rim((0.0, d))).unwrap();
        for (tilt, quadrature) in [2e-10, 4e-9, 1e-6].into_iter().zip(by_quadrature) {
            let rim = s.rim((tilt, d));
            assert_eq!(
                reads_by_quadrature(&s.surface(), rim.iter(), band()),
                quadrature,
                "{polar} {tilt}"
            );
            let read = s.read(std::slice::from_ref(&rim), &[], FaceSense::ALONG);
            let mut reads = vec![read.unwrap()];
            if quadrature {
                assert!(closed(&s, &rim).is_err(), "{polar} {tilt}");
            } else {
                reads.push(closed(&s, &rim).unwrap());
            }
            // The second-order part, at the most that the rates allow.
            let room = 10.0 * tilt * tilt * polar.max(1.0 / polar);
            for got in reads {
                for (got, want) in [(got.area, upright.area), (got.flux, upright.flux)] {
                    assert!(
                        got.lo() <= want.hi() + room && want.lo() - room <= got.hi(),
                        "{polar} {tilt}: {got:?} and {want:?}"
                    );
                }
            }
        }
    }
}

/// **An edge a part of the band off its spheroid widens both enclosures by
/// it**: a section grown by `3e-10` of its radius, about its own centre,
/// aslant and upright. The enclosures hold the measures of the section it
/// stands beside, whichever way it is grown, and are as wide as the strip
/// between and no wider than some forty of it.
///
/// Mutants: the strip left out of the area, or of the flux, of either
/// method.
#[test]
fn an_edge_within_the_band_states_its_distance() {
    for polar in [0.1, 1.0, 1.5, 10.0] {
        let s = Spheroid {
            centre: p3(0.0, 0.0, 0.0),
            scale: 1.0,
            polar,
        };
        for section in [(0.7, 0.3), (0.0, 0.3)] {
            let grown = |by: f64| {
                let [c, p, q] = s.section(section);
                let conic = Spheroid::conic([c, p * by, q * by], s.centre, (0.0, TAU));
                stated(vec![conic])
            };
            let read = |lp: &Vec<LoopEdge<f64>>| {
                if section.0 == 0.0 {
                    closed(&s, lp).unwrap()
                } else {
                    s.read(std::slice::from_ref(lp), &[], FaceSense::ALONG)
                        .unwrap()
                }
            };
            let want = read(&s.rim(section));
            // The strip's own measure, off a circle about as long as `TAU`.
            let (r, by) = ((1.0_f64 - 0.09).sqrt(), 3e-10);
            let strip = TAU * r * r * by;
            for grow in [1.0 + by, 1.0 - by] {
                let got = read(&grown(grow));
                for (got, want, size) in [
                    (got.area, want.area, polar.max(1.0)),
                    (got.flux, want.flux, polar),
                ] {
                    let name = format!("{polar} {section:?} {grow}: {got:?} and {want:?}");
                    assert!(got.lo() <= want.lo() && want.hi() <= got.hi(), "{name}");
                    let wide = (got.hi() - got.lo()) / (strip * size);
                    assert!((1.0..=40.0).contains(&wide), "{wide}: {name}");
                }
            }
        }
    }
}

/// **What no plane section bounds refuses, typed**: a section a micron off
/// its spheroid is off its surface, and a chord is no edge of a kind that
/// this reads.
#[test]
fn an_edge_that_is_no_plane_section_refuses() {
    let [s, _] = places(1.5);
    let [c, p, q] = s.section((0.7, 0.3));
    let wide = stated(vec![Spheroid::conic(
        [c, p * (1.0 + 1e-6), q * (1.0 + 1e-6)],
        s.centre,
        (0.0, TAU),
    )]);
    let got = s.read(&[wide], &[], FaceSense::ALONG);
    assert!(matches!(got, Err(PropsError::OffSurface { .. })), "{got:?}");

    let mut wedge = s.wedge((0.7, 0.3));
    let (from, to) = wedge[1].traversal_ends();
    let chord = (to - from).norm();
    let line = Curve3::line(from, geom::stated_direction((to - from) / chord));
    wedge[1] = LoopEdge {
        start: wedge[1].start,
        end: wedge[1].end,
        ..edge(line, 0.0, chord, 0, 0)
    };
    assert!(reads_by_quadrature(&s.surface(), wedge.iter(), band()));
    let got = s.read(&[stated(wedge)], &[], FaceSense::ALONG);
    let unbuilt = PropsError::KindUnbuilt {
        kind: SurfaceKind::Spheroid,
    };
    assert_eq!(got.unwrap_err(), unbuilt);
}

/// **The side that loops with an aslant edge encode is their sphere's**, at
/// both scalars and run either way: for a loop with both poles on one side
/// of it, for one that parts them and holds one as a tip, and for a wedge
/// down from a pole; and a loop off the spheroid encodes none.
///
/// Mutants: the bound on an edge's distance not asked; the carried circle
/// run against its edge.
#[test]
fn the_side_of_loops_with_an_aslant_edge_is_their_spheres() {
    let sides =
        |s: &Spheroid, surface: &Surface<f64>, lp: &[LoopEdge<f64>], held: &[Point3<f64>]| {
            let point = boundary_material_sign_holding(surface, &[lp], held, band());
            let iv = Interval::from_f64;
            let wide: Vec<LoopEdge<Interval>> = lp.iter().map(LoopEdge::read_brackets).collect();
            let held: Vec<_> = held
                .iter()
                .map(|p| Point3::new(iv(p.x), iv(p.y), iv(p.z)))
                .collect();
            let boxed =
                boundary_material_sign_holding(&surface.read_brackets(), &[&wide], &held, band());
            assert_eq!(
                point.is_ok(),
                boxed.is_ok(),
                "{}: {point:?}, {boxed:?}",
                s.polar
            );
            if let (Ok(point), Ok(boxed)) = (&point, &boxed) {
                assert_eq!(point, boxed, "{}", s.polar);
            }
            point
        };
    let mut read = 0;
    for (polar, rows) in CAPS {
        for (s, ball) in places(polar).into_iter().zip(places(1.0)) {
            let (x, _, k) = axes();
            let sphere = Surface::Sphere {
                frame: Frame::new(ball.centre, k, x),
                radius: geom::Radius::fixture(ball.scale, Tol::witness()),
            };
            for (section, _, wedge) in rows {
                let held =
                    |s: &Spheroid| wedge.map(|_| s.pole(1.0)).into_iter().collect::<Vec<_>>();
                let mut pairs = vec![(s.rim(section), ball.rim(section))];
                if wedge.is_some() {
                    pairs.push((s.wedge(section), ball.wedge(section)));
                }
                for (own, its) in pairs {
                    let tips = |s: &Spheroid| if own.len() == 1 { held(s) } else { Vec::new() };
                    for turned in [false, true] {
                        let run = |lp: &[LoopEdge<f64>]| {
                            if turned { backwards(lp) } else { lp.to_vec() }
                        };
                        let got = sides(&s, &s.surface(), &run(&own), &tips(&s));
                        let want = sides(&ball, &sphere, &run(&its), &tips(&ball));
                        let at = format!("{polar}, {section:?}, {} edges, {turned}", own.len());
                        assert_eq!(got.is_ok(), want.is_ok(), "{at}: {got:?}, {want:?}");
                        if let (Ok(got), Ok(want)) = (got, want) {
                            assert_eq!(got, want, "{at}");
                            read += usize::from(got != MaterialSign::Unencoded);
                        }
                    }
                }
            }
            let [c, p, q] = s.section((0.8, 0.717));
            let wide = [c, p * (1.0 + 1e-6), q * (1.0 + 1e-6)];
            let wide = stated(vec![Spheroid::conic(wide, s.centre, (0.0, TAU))]);
            let got = sides(&s, &s.surface(), &wide, &[]);
            assert!(
                matches!(got, Err(PropsError::OffSurface { .. })),
                "{polar}: {got:?}"
            );
        }
    }
    assert!(read >= 150, "{read} read a side");
}

/// The whole spheroid's area, by polar radius ([`CAPS`]' order).
const CAPS_WHOLE: [f64; 6] = [
    12.566370614359172,
    16.918218163459972,
    99.15103054409207,
    987.0093729198178,
    6.472202505854832,
    6.28651448891731,
];
