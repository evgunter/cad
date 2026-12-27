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

/// **No face refuses for standing in the band**: a small cap beside a pole,
/// turned by less than the band, by an angle in it, and by more, where the
/// sphere's metres read the turn `max(κ, 1/κ)` times as large as the
/// spheroid's do. The method that it is sent to measures it, at `f64` as at
/// a bracket, and so does the quadrature wherever the closed form does.
/// The same of a plane turned from a meridian's.
///
/// Mutants: the family of an edge asked of its carried circle; its latitude
/// asked of that.
#[test]
fn a_face_in_the_band_is_measured() {
    for polar in [1.5, 3.0, 10.0, 100.0, 0.1, 0.01] {
        let everywhere = [10.0, 0.01].contains(&polar);
        for s in places(polar)
            .into_iter()
            .take(if everywhere { 2 } else { 1 })
        {
            let steep = f64::max(polar, 1.0 / polar);
            let check = |section: Section, want: Interval, room: f64| {
                let rim = s.rim(section);
                let name = format!("{polar} {} {section:?}", s.scale);
                let mut reads = Vec::new();
                let surface = s.surface();
                let boxed: Vec<_> = rim.iter().map(LoopEdge::read_brackets).collect();
                if !reads_by_quadrature(&surface.read_brackets(), boxed.iter(), band()) {
                    reads.push(closed(&s, &rim));
                }
                // The quadrature by itself, and one place more.
                if reads.is_empty() || section.0 == 1e-9 {
                    reads.push(s.read(std::slice::from_ref(&rim), &[], FaceSense::ALONG));
                }
                if !reads_by_quadrature(&surface, rim.iter(), band()) {
                    let plain =
                        curved_face_holding(&surface, &[&rim], &[], FaceSense::ALONG, band())
                            .unwrap_or_else(|e| panic!("{name}: {e}"));
                    let miss = (want.lo() - plain.area).max(plain.area - want.hi());
                    assert!(
                        miss <= room + 8.0 * s.rounding()[0],
                        "{name}: {plain:?} {want:?}"
                    );
                }
                for got in reads {
                    let got = got.unwrap_or_else(|e| panic!("{name}: {e}")).area;
                    assert!(
                        got.lo() <= want.hi() + room && want.lo() - room <= got.hi(),
                        "{name}: {got:?} {want:?}"
                    );
                }
            };
            for d in [-0.6, 0.4, 0.99, 0.9999, 0.999_999] {
                let upright = closed(&s, &s.rim((0.0, d))).unwrap().area;
                for tilt in [1e-10, 3e-10, 1e-9, 2e-9, 3e-9, 5e-9, 1e-8, 1e-7, 1e-6] {
                    // A turn moves the area by its square alone.
                    let room = 10.0 * tilt * tilt * steep * s.scale.powi(2);
                    check((tilt, d), upright, room);
                }
            }
            let whole = CAPS_WHOLE[CAPS.iter().position(|c| c.0 == polar).unwrap_or(0)];
            let whole = if polar == 3.0 {
                2.0 * closed(&s, &s.rim((0.0, 0.0))).unwrap().area.lo()
            } else {
                whole * s.scale.powi(2)
            };
            for lean in [0.0, 1e-10, 1e-9, 3e-9, 1e-8, 1e-5] {
                for d in [0.0, 1e-10, 2e-9, 1e-7] {
                    let room = whole * (4.0 * (lean + d) * steep + 1e-13);
                    check((FRAC_PI_2 - lean, d), pt(0.5 * whole), room);
                }
            }
        }
    }
}

fn pt(x: f64) -> Interval {
    Interval::from_f64(x)
}

/// `∮ f·(δ × dx)` over the turn of a section that `δ(t)` moves.
fn strip(
    [c, p, q]: [Vec3<f64>; 3],
    f: impl Fn(Vec3<f64>) -> Vec3<f64>,
    moved: impl Fn(f64) -> Vec3<f64>,
) -> f64 {
    let n = 4096_u32;
    let step = TAU / f64::from(n);
    (0..n)
        .map(|i| {
            let t = f64::from(i) * step;
            let (sin, cos) = t.sin_cos();
            let along = q * cos - p * sin;
            f(c + p * cos + q * sin).dot(moved(t).cross(along)) * step
        })
        .sum()
}

/// **An edge a part of the band off its spheroid is held for what the face
/// is**: by the crate's README, `[geom-brep.face-anchored.strip]`, its area
/// is the spheroid's inside the feet of its edges, and its flux is that of
/// the spheroid and the strip out to the edges as they are stored. A
/// section's plane is moved along the axis, across it, along its own axis,
/// turned, and its rim is grown and shrunk, by a third of the band, upright
/// and aslant, high and low, at home and far from the origin. Both methods'
/// enclosures hold both, and are no wider than some six of the strip.
///
/// What a move does is read to first order off the section itself: `∮ n·(δ
/// × dx)` of the area, with `n` the normal, and `∮ p·(δ × dx)` of the flux.
///
/// Mutants: the strip left out of either measure of either method; its area
/// not `max(1, κ)` times; the edge's circle, or its distance from the
/// sphere, left out of it; the sphere's reader handed the plane circle and
/// not the one on the sphere.
#[test]
fn an_edge_within_the_band_is_held_for_its_feet() {
    let by = 3e-10;
    let mut worst = [0.0_f64; 2];
    for polar in [
        0.01, 0.1, 0.5, 0.8, 0.9, 1.0, 1.1, 1.25, 1.5, 3.0, 10.0, 100.0,
    ] {
        let everywhere = [0.1, 1.0, 10.0].contains(&polar);
        for s in places(polar)
            .into_iter()
            .take(if everywhere { 2 } else { 1 })
        {
            for (tilt, d) in [
                (0.0, 0.3),
                (0.0, 0.72),
                (0.0, 0.85),
                (0.0, 0.93),
                (0.0, 0.96),
                (0.0, 0.99),
                (0.7, 0.3),
                (0.7, 0.93),
            ] {
                let at = s.section((tilt, d));
                let [c, p, q] = at;
                let (x, y, k) = axes();
                let axis = p.cross(q) / p.cross(q).norm();
                let read = |lp: &Vec<LoopEdge<f64>>| {
                    let mut got = vec![s.read(std::slice::from_ref(lp), &[], FaceSense::ALONG)];
                    if tilt == 0.0 {
                        got.push(closed(&s, lp));
                    }
                    got
                };
                let exact: Vec<_> = read(&s.rim((tilt, d)))
                    .into_iter()
                    .map(Result::unwrap)
                    .collect();
                // What of an enclosure's width is rounding.
                let own: Vec<_> = exact
                    .iter()
                    .map(|got| got.area.hi() - got.area.lo())
                    .collect();
                let exact = exact[0];
                let (long, short) = (p / p.norm(), q / q.norm());
                for (name, [dc, dp, dq]) in [
                    ("along the axis", [k, k * 0.0, k * 0.0]),
                    ("across it", [x, k * 0.0, k * 0.0]),
                    ("across it", [y, k * 0.0, k * 0.0]),
                    ("along its own", [axis, k * 0.0, k * 0.0]),
                    ("turned", [k * 0.0, axis, k * 0.0]),
                    ("grown", [k * 0.0, long, short]),
                ] {
                    for by in [by, -by] {
                        let conic = [c + dc * by, p + dp * by, q + dq * by];
                        let lp = stated(vec![Spheroid::conic(conic, s.centre, (0.0, TAU))]);
                        let moved = |t: f64| (dc + dp * t.cos() + dq * t.sin()) * by;
                        let normal = |x: Vec3<f64>| {
                            let n = x + k * (x.dot(k) * (1.0 / polar.powi(2) - 1.0));
                            n / n.norm()
                        };
                        let far = s.centre - Point3::origin();
                        let want = [
                            (exact.area, strip(at, normal, moved)),
                            (exact.flux, strip(at, |x| far + x, moved)),
                        ];
                        let name = format!("{polar} {} {:?} {name} {by:e}", s.scale, (tilt, d));
                        for (which, got) in read(&lp).into_iter().enumerate() {
                            let got = got.unwrap_or_else(|e| panic!("{name}, {which}: {e}"));
                            // The band's square, by the steepest that it is
                            // read at.
                            let second = 100.0 * by * by * polar.max(1.0 / polar).powi(2);
                            for (i, (got, (from, more))) in
                                [got.area, got.flux].into_iter().zip(want).enumerate()
                            {
                                let room = second + s.rounding()[i] + (from.hi() - from.lo());
                                let want = from.lo() + more;
                                assert!(
                                    got.lo() - room <= want && want <= got.hi() + room,
                                    "{name}, {which}, {i}: {:e} of {:e}",
                                    (got.lo() - want).max(want - got.hi()),
                                    got.hi() - got.lo()
                                );
                            }
                            // Over a strip as long as the section's image.
                            let r = (1.0 - d * d).sqrt();
                            // A turn about the rim's own centre is read as one
                            // about the spheroid's, on a longer arm.
                            let arm = if name.contains("turned") { 1.0 } else { r };
                            let around = TAU * arm * s.scale * by.abs();
                            let wide = (got.area.hi() - got.area.lo() - own[which])
                                / (around * polar.max(1.0) * (1.0 / polar).max(1.0));
                            worst[which] = worst[which].max(wide);
                        }
                    }
                }
            }
        }
    }
    assert!(worst.iter().all(|&wide| wide <= 6.0), "{worst:?}");
}

/// **An edge that is on its spheroid to the band is taken there, however
/// slender**: a section moved along the axis by up to nine tenths of it, so
/// that each of its points is that near and no nearer, and refused for being
/// off its surface past it.
///
/// Mutant: the farthest place's distance read at the least rate of any.
#[test]
fn a_section_moved_within_the_band_is_on_its_spheroid() {
    for polar in [0.01, 0.1, 1.5, 100.0] {
        let [s, _] = places(polar);
        for (tilt, d) in [(0.7, 0.3), (1.2, 0.2), (0.0, 0.3), (0.0, 0.9)] {
            let [c, p, q] = s.section((tilt, d));
            let (_, _, k) = axes();
            let read = |by: f64| {
                let conic = Spheroid::conic([c + k * by, p, q], s.centre, (0.0, TAU));
                s.read(&[stated(vec![conic])], &[], FaceSense::ALONG)
            };
            for by in [5e-11, 1e-10, 5e-10, 9e-10] {
                let got = read(by);
                assert!(got.is_ok(), "{polar} {tilt} {d} {by:e}: {got:?}");
            }
        }
        // By a hundred times the band where the normal is nearest the axis.
        let conic = Spheroid::conic(
            {
                let [c, p, q] = s.section((0.0, 0.9));
                let (_, _, k) = axes();
                [c + k * (1e-7 * polar.max(1.0)), p, q]
            },
            s.centre,
            (0.0, TAU),
        );
        let got = s.read(&[stated(vec![conic])], &[], FaceSense::ALONG);
        assert!(
            matches!(got, Err(PropsError::OffSurface { .. })),
            "{polar}: {got:?}"
        );
    }
}

/// **A hole that crosses its cap's edge has no measure, nor one that crosses
/// another hole**, the two circles aslant and all but tangent: from 12 to a
/// thousand ε past the edge, along the spheroid, it is refused, and as far
/// short it is measured.
///
/// Mutants: a crossing past the band told as one in it; the question not
/// asked; an arc asked over a plane alone, and not under it, which is where
/// two holes have each other.
#[test]
fn a_hole_across_an_edge_aslant_has_no_measure() {
    for polar in [0.01, 0.1, 1.0, 1.5, 10.0, 100.0] {
        for s in places(polar) {
            let (tilt, reach) = (0.7, 0.9);
            // The angle from the pole that the edge comes to, and the one
            // along the meridian there that is a metre.
            let edge = tilt + reach;
            let metre = 1.0 / (s.scale * edge.cos().hypot(polar * edge.sin()));
            for far in [12.0, 30.0, 300.0, 1000.0] {
                for over in [-1.0, 1.0] {
                    let small = 0.3;
                    let to = edge + over * far * 1e-9 * metre;
                    let hole = s.rim((to - small, small.cos()));
                    let got = s.read(
                        &[s.rim((tilt, reach.cos())), backwards(&hole)],
                        &[],
                        FaceSense::ALONG,
                    );
                    assert!(as_far(&got, over, far), "{polar} {far} {over}: {got:?}");
                    // Its own kind on the other side of the same place.
                    let beside = s.rim((edge + small, small.cos()));
                    let got = s.read(
                        &[backwards(&beside), backwards(&hole)],
                        &[s.pole(1.0)],
                        FaceSense::ALONG,
                    );
                    assert!(as_far(&got, over, far), "{polar} {far} {over}: {got:?}");
                }
            }
        }
    }
}

/// Whether a face whose edges are `far` ε past each other is refused by the
/// question's name, and at a thousand as a crossing and no escalation; and
/// one as far short is measured. Two edges that all but touch cross at a
/// small angle, and nearer than that no piece of either need be seen on both
/// sides of the other.
fn as_far(got: &Result<FaceCutBounds, PropsError>, over: f64, far: f64) -> bool {
    if over < 0.0 {
        return got.is_ok();
    }
    let asked = geom_brep::SphereFaceRead::EdgesApart.erased();
    meet(got)
        || far < 1000.0
            && matches!(got, Err(PropsError::Escalated { cause, .. }) if cause.predicate == asked)
}

/// Whether a face was refused for edges that meet, and shown to.
fn meet(got: &Result<FaceCutBounds, PropsError>) -> bool {
    matches!(got, Err(PropsError::SphereLoop { what })
        if *what == geom_brep::SphereFaceRead::EdgesApart.key())
}

/// The sphere's arc from `a` to `b` through `c`, on the spheroid.
fn through(s: &Spheroid, [a, c, b]: [Vec3<f64>; 3]) -> LoopEdge<f64> {
    let n = (c - a).cross(b - c).normalize();
    let up = n * n.dot(a);
    let p = a - up;
    let q = n.cross(p);
    let turn = q.dot(b).atan2(p.dot(b));
    let on = |v: Vec3<f64>| s.at([v.x, v.y, v.z]);
    let turn = if turn <= 0.0 { turn + TAU } else { turn };
    // The conic's own diameters: the image's are square, and the stretch's
    // are not.
    let (pp, qq, pq) = {
        let (p, q) = (on(p), on(q));
        (p.norm_squared(), q.norm_squared(), p.dot(q))
    };
    let own = 0.5 * (2.0 * pq).atan2(pp - qq);
    let (sin, cos) = own.sin_cos();
    let along = [on(up), on(p) * cos + on(q) * sin, on(q) * cos - on(p) * sin];
    Spheroid::conic(along, s.centre, (-own, turn - own))
}

fn looped(edges: Vec<LoopEdge<f64>>) -> Vec<LoopEdge<f64>> {
    let n = u32::try_from(edges.len()).unwrap();
    let tag = |(mut e, i): (LoopEdge<f64>, u32)| {
        (e.start, e.end) = (i, (i + 1) % n);
        e
    };
    stated(edges.into_iter().zip(0_u32..).map(tag).collect())
}

/// **A loop whose edges cross again beside a vertex that they share has no
/// measure**: four arcs of a square's sides, drawn past two of its corners,
/// one turned out and one in, so that the loop's turning is a simple one's.
/// The same with the two crossings drawn apart is measured, and so is a rim
/// in three arcs of one circle, and a piece whose two arcs share both of
/// their vertices.
///
/// Mutants: edges that share a vertex not asked; two along one circle
/// refused; asked of one of the two arcs alone.
#[test]
fn edges_that_cross_again_past_their_vertex_have_no_measure() {
    for polar in [0.01, 0.3, 1.0, 3.0, 100.0] {
        for s in places(polar) {
            for (v, u) in [(0.4_f64, 0.3_f64), (1.0, 0.8)] {
                let c = Vec3::new(v.cos() * u.cos(), v.cos() * u.sin(), v.sin());
                let e = Vec3::new(0.0, 0.0, 1.0).cross(c).normalize();
                let g = c.cross(e);
                // The plane's `(x, y)` on the sphere, which keeps circles.
                let at = |x: f64, y: f64| {
                    let (x, y) = (0.2 * x, 0.2 * (y - 0.8));
                    let square = x * x + y * y;
                    ((c * (1.0 - square) + e * (2.0 * x) + g * (2.0 * y)) / (1.0 + square))
                        .normalize()
                };
                let (q, p) = (at(-1.0, -1.0), at(1.0, -1.0));
                let (x1, x2) = (at(0.0, 2.0), at(0.0, 0.0));
                let (b1, b2) = (at(0.0, 2.6), at(0.0, 0.6));
                let arcs = [[q, x2, b2], [b2, x2, p], [p, x1, b1], [b1, x1, q]];
                let lp = looped(arcs.map(|arc| through(&s, arc)).to_vec());
                let got = s.read(&[lp], &[], FaceSense::ALONG);
                assert!(meet(&got), "{polar} {v}: {got:?}");

                // The same corners, each arc bent to its own side.
                let (l2, r2) = (at(-0.4, 0.0), at(0.4, 0.0));
                let (l1, r1) = (at(-0.6, 1.4), at(0.6, 1.4));
                let arcs = [[q, l2, b2], [b2, r2, p], [p, r1, b1], [b1, l1, q]];
                let lp = looped(arcs.map(|arc| through(&s, arc)).to_vec());
                let got = s.read(&[lp], &[], FaceSense::ALONG);
                assert!(got.is_ok(), "{polar} {v}: {got:?}");

                // One circle in three arcs, and in two.
                let on = |t: f64| at(t.cos(), 0.8 + t.sin());
                for n in [3, 2] {
                    let step = TAU / f64::from(n);
                    let arcs = (0..n).map(|k| {
                        let from = f64::from(k) * step;
                        through(&s, [from, from + 0.5 * step, from + step].map(on))
                    });
                    let got = s.read(&[looped(arcs.collect())], &[], FaceSense::ALONG);
                    assert!(got.is_ok(), "{polar} {v}, {n} arcs: {got:?}");
                }
            }
        }
    }
}

/// **A slice of a cap whose plane leans in the band is measured**, by the
/// method that it is sent to: from the pole down two meridians to a parallel
/// that leans, whose image leans `κ` times as much and meets them where they
/// end. And so is one whose small rim leans about its own middle, no place
/// of it by more than `3e-10`.
///
/// Mutants: the parallel read in its own plane and not its image's; read
/// about its plane's normal alone.
#[test]
fn a_slice_of_a_cap_that_leans_in_the_band_is_measured() {
    let mut by_both = 0;
    for polar in [0.1, 1.0, 1.5, 3.0, 10.0, 100.0] {
        for s in places(polar) {
            let mut check = |name: String, lp: Vec<LoopEdge<f64>>| {
                let own = s
                    .read(std::slice::from_ref(&lp), &[], FaceSense::ALONG)
                    .unwrap_or_else(|e| panic!("{name}: {e}"));
                let boxed: Vec<_> = lp.iter().map(LoopEdge::read_brackets).collect();
                let surface = s.surface();
                if !reads_by_quadrature(&surface.read_brackets(), boxed.iter(), band()) {
                    let got = closed(&s, &lp).unwrap_or_else(|e| panic!("{name}: {e}"));
                    for (got, own) in [(got.area, own.area), (got.flux, own.flux)] {
                        assert!(
                            got.lo() <= own.hi() && own.lo() <= got.hi(),
                            "{name}: {got:?} {own:?}"
                        );
                    }
                }
                if !reads_by_quadrature(&surface, lp.iter(), band()) {
                    by_both += 1;
                    let plain =
                        curved_face_holding(&surface, &[&lp], &[], FaceSense::ALONG, band());
                    assert!(plain.is_ok(), "{name}: {plain:?}");
                }
            };
            for d in [0.99, 0.9999, 0.999_999] {
                for tilt in [1e-10, 3e-10, 1e-9, 2e-9, 1e-8, 1e-7] {
                    check(
                        format!("{polar} {} {d} {tilt}", s.scale),
                        s.wedge((tilt, d)),
                    );
                }
            }
            for r in [0.3_f64, 0.1, 0.03, 0.01, 1e-3] {
                let section = (0.0, (1.0 - r * r).sqrt());
                let mut lp = s.wedge(section);
                let [c, p, q] = s.section(section);
                let (_, _, k) = axes();
                lp[1].carrier =
                    Spheroid::conic([c, p + k * 3e-10, q], s.centre, (0.0, TAU)).carrier;
                check(format!("{polar} {} {r} leaning", s.scale), stated(lp));
            }
        }
    }
    assert!(by_both > 100, "{by_both}");
}

/// **A whole circle's cost, at its worst to 100:1**: one through or beside
/// the poles, where the rest of the row's circles are read by fewer.
#[test]
fn a_circle_beside_the_poles_costs_its_panels() {
    let mut most = 0;
    for polar in [100.0, 0.01] {
        let [s, _] = places(polar);
        for (tilt, d) in [
            (0.7, 0.3),
            (1.5, 0.05),
            (FRAC_PI_2, 1e-6),
            (FRAC_PI_2 - 1e-3, 2e-3),
            (0.3, 0.3_f64.cos()),
        ] {
            let run = s.run(&[s.rim((tilt, d))], &[], FaceSense::ALONG).unwrap();
            most = most.max(run.spent / 236);
        }
    }
    assert!((200..=360).contains(&most), "{most}");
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

/// Review probe (reviewer y5), claim 6: a loop whose aslant edge stands
/// `k·ε` off the spheroid, by a shift, a scale or a lean. Prints each that
/// reads a side; asserts nothing.
#[test]
#[allow(clippy::print_stdout)]
fn y5_a_loop_whose_edge_misses_the_spheroid() {
    let eps = 1e-9;
    let (mut asked, mut read, mut exact_refused) = (0, 0, 0);
    for (polar, _) in CAPS {
        for s in places(polar) {
            for section in [(0.8, 0.717), (0.7, 0.3), (1.5, 0.6), (0.05, 0.4), (1.52, 0.1)] {
                let [c, p, q] = s.section(section);
                let n = p.cross(q).normalize();
                let exact = stated(vec![Spheroid::conic([c, p, q], s.centre, (0.0, TAU))]);
                let got = boundary_material_sign_holding(&s.surface(), &[&exact], &[], band());
                if got.is_err() {
                    exact_refused += 1;
                    println!("EXACT-REFUSED polar {polar} scale {} {section:?}: {got:?}", s.scale);
                }
                for k in [2.0, 5.0, 12.0, 30.0, 60.0, 100.0, 300.0] {
                    let by = k * eps;
                    let moved: [(&str, [Vec3<f64>; 3]); 5] = [
                        ("along n", [c + n * by, p, q]),
                        ("along p", [c + p.normalize() * by, p, q]),
                        ("wider", [c, p * (1.0 + by / p.norm()), q * (1.0 + by / q.norm())]),
                        ("leaned", [c, p + n * by, q]),
                        ("one axis", [c, p, q * (1.0 + by / q.norm())]),
                    ];
                    for (how, conic) in moved {
                        asked += 1;
                        let lp = stated(vec![Spheroid::conic(conic, s.centre, (0.0, TAU))]);
                        let got = boundary_material_sign_holding(&s.surface(), &[&lp], &[], band());
                        // How far it truly stands off, sampled: the form over
                        // its gradient.
                        let (x, y, kz) = axes();
                        let (a, cc) = (s.scale, s.scale * polar);
                        let off = (0..720)
                            .map(|i| {
                                let t = TAU * f64::from(i) / 720.0;
                                let d = conic[0] + conic[1] * t.cos() + conic[2] * t.sin();
                                let (px, py, pz) = (d.dot(x), d.dot(y), d.dot(kz));
                                let g = (px * px + py * py) / (a * a) + pz * pz / (cc * cc) - 1.0;
                                let grad = 2.0
                                    * ((px * px + py * py) / a.powi(4) + pz * pz / cc.powi(4)).sqrt();
                                (g / grad).abs()
                            })
                            .fold(0.0, f64::max);
                        if got.is_ok() && off > 1e-8 {
                            read += 1;
                            println!(
                                "SIDE-OF-A-MISS polar {polar} scale {} {section:?} {how} by {k}ε: {got:?}, stands {:.1}ε off",
                                s.scale,
                                off / eps
                            );
                        }
                    }
                }
            }
        }
    }
    println!("SUMMARY side: asked {asked}, read a side past Kε {read}, exact refused {exact_refused}");
}
