//! **A spheroid face measures its closed form**: the flux and the area of
//! every iso rectangle of the chart (the whole spheroid, a cap at either
//! pole, a zone, a wedge of each, a lune), prolate and oblate to 10:1, at
//! equal radii and a rounding from them, at home and 600 m away on a
//! tilted axis, in either sense, at `f64`, `Interval`, `Dual64` and `Sym`;
//! and a face that is no iso rectangle refuses by its kind.
//!
//! The flux is held to the integral `∫(p·n)dA` of the chart in closed form,
//! which reads no loop. The areas are 50-digit quadratures of the chart's
//! area element (`scripts/oracles/spheroid_area_mpmath.py`), with their
//! derivatives in the polar radius.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::point::{p3, v3};
use crate::shared::topo::edge;
use core::f64::consts::{FRAC_PI_2, PI, TAU};
use geom::{Curve3, Ellipse, Frame, SpheroidRadii, Surface, SurfaceKind};
use geom_brep::FaceSense;
use geom_brep::props::{
    FaceContribution, LoopEdge, PropsError, boundary_material_sign, curved_face_holding,
    curved_face_loops, require_iso_rectangle, require_one_chart_branch, state_vertex_points,
};
use geom_core::test_support::RawEnds as _;
use geom_core::{
    Band, Decide, Dual64, Interval, ParamSymbol, Real, Size, Sym, SymBudget, Tol, Vec3,
};

fn band() -> Band {
    Band::linear_at(Tol::witness(), 1e-9).expect("the default ε's linear band")
}

/// A latitude: a pole, or an angle from the equator.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Lat {
    South,
    At(f64),
    North,
}
use Lat::{At, North, South};

impl Lat {
    fn angle(self) -> f64 {
        match self {
            South => -FRAC_PI_2,
            At(v) => v,
            North => FRAC_PI_2,
        }
    }

    /// Its sine and cosine, a pole's exactly.
    fn sin_cos(self) -> (f64, f64) {
        match self {
            South => (-1.0, 0.0),
            At(v) => v.sin_cos(),
            North => (1.0, 0.0),
        }
    }
}

/// The oracle's bands of latitude.
const BANDS: [(Lat, Lat); 8] = [
    (South, North),
    (At(0.4), North),
    (South, At(-0.9)),
    (At(1.5), North),
    (South, At(0.3)),
    (At(-0.35), At(0.8)),
    (At(0.5), At(0.501)),
    (At(1.4), At(1.41)),
];

/// A pair of radii `(a, c)`, and each of [`BANDS`]' area per radian of
/// azimuth with its derivative in `c`.
type Reference = ((f64, f64), [[f64; 2]; 8]);

#[rustfmt::skip]
const AREAS: [Reference; 8] = [
    ((1.0, 1.0), [
        [2.0, 1.3333333333333333],
        [0.6105816576913495, 0.2969329861045766],
        [0.21667309037251659, 0.04355649442656829],
        [0.0025050133959455692, 6.26985238393141e-06],
        [1.2955202066613396, 0.9535840641316283],
        [1.060253898354974, 0.9237642909449946],
        [0.0008773427028772945, 0.0006753172407090268],
        [0.0016503710253901631, 4.499169545808809e-05],
    ]),
    ((1.0, 10.0), [
        [15.780376623747747, 1.5641180900275549],
        [4.095765302125044, 0.40282324729941377],
        [0.9452614374687928, 0.0896241144218475],
        [0.0027935837068553777, 5.452592683250721e-05],
        [10.802236402356499, 1.073175485076346],
        [9.867670791788651, 0.9851305677340687],
        [0.007708807264942031, 0.0007685814655008967],
        [0.003173826809644637, 0.00023388968170378303],
    ]),
    ((10.0, 1.0), [
        [103.00830214985481, 5.036890180011201],
        [42.675489308699845, 0.5124170539209266],
        [19.345425966459892, 0.05090776016529938],
        [0.25019072513342056, 6.280236521087721e-06],
        [56.99750425113924, 4.289714733827377],
        [34.26050997975429, 4.328473156817633],
        [0.04279840706562127, 0.0013843620357559612],
        [0.16279476204827076, 4.561217470608683e-05],
    ]),
    ((1.0, 2.0), [
        [3.4183991523122903, 1.47279971743743],
        [0.945389092943836, 0.35959474741889413],
        [0.27278639314872843, 0.06575601664717563],
        [0.002514394771525071, 1.2477470823127338e-05],
        [2.2937229595162973, 1.0264670384112364],
        [2.0117447403836293, 0.9671015120669766],
        [0.0015959900210091962, 0.0007424665969615456],
        [0.0017165309464110155, 8.651143907623506e-05],
    ]),
    ((2.0, 0.75), [
        [4.993181256235321, 1.9924501695031085],
        [1.8318707641991856, 0.3365899214066909],
        [0.7869548409188253, 0.037264459399102945],
        [0.010009269537698323, 4.709147299599452e-06],
        [2.976625340659364, 1.5293180584475536],
        [2.0716776697776713, 1.5314771854976545],
        [0.0020418176004328836, 0.0008705255071721626],
        [0.00652369576592621, 3.414662378191322e-05],
    ]),
    ((1.0, 1.0000000596046448), [
        [2.0000000794728603, 1.3333333492279045],
        [0.6105816753899348, 0.29693299298532094],
        [0.21667309296868603, 0.04355649634000196],
        [0.0025050133963192816, 6.269852756396831e-06],
        [1.2955202634993792, 0.9535840725648126],
        [1.0602539534156168, 0.9237642967593365],
        [0.000877342743129339, 0.0006753172499778502],
        [0.0016503710280718772, 4.499169806660751e-05],
    ]),
    ((1.0, 0.9999999403953552), [
        [1.9999999205271408, 1.3333333174387605],
        [0.6105816399927645, 0.2969329792238316],
        [0.21667308777634728, 0.04355649251313454],
        [0.002505013395571857, 6.269852011465988e-06],
        [1.2955201498233004, 0.9535840556984432],
        [1.0602538432943318, 0.9237642851306518],
        [0.0008773426626252505, 0.0006753172314402021],
        [0.0016503710227084491, 4.499169284956865e-05],
    ]),
    ((0.02, 0.03), [
        [0.0010770472196086967, 0.028513648130724645],
        [0.00030819614244361685, 0.00675885017751925],
        [9.679633839611262e-05, 0.0011367943509743674],
        [1.00357119095527e-06, 1.8770470417105654e-07],
        [0.0007143913123175961, 0.020041468488044886],
        [0.0006123973463077175, 0.01908603895341247],
        [4.915829168419312e-07, 1.4463105743434474e-05],
        [6.713020007098009e-07, 1.3272993775569802e-06],
    ]),
];

/// Where a spheroid stands: its centre and its axes `(x, y, k)`.
#[derive(Clone, Copy, Debug)]
struct Place {
    centre: [f64; 3],
    x: Vec3<f64>,
    y: Vec3<f64>,
    k: Vec3<f64>,
}

impl Place {
    /// The centre's distance from the origin.
    fn distance(self) -> f64 {
        let [x, y, z] = self.centre;
        (x * x + y * y + z * z).sqrt()
    }
}

/// At the origin on `z`, and 600 m off on a tilted axis.
fn places() -> [Place; 2] {
    let k = v3(2.0, -3.0, 6.0) / 7.0;
    let x = v3(6.0, -2.0, -3.0) / 7.0;
    [
        Place {
            centre: [0.0; 3],
            x: v3(1.0, 0.0, 0.0),
            y: v3(0.0, 1.0, 0.0),
            k: v3(0.0, 0.0, 1.0),
        },
        Place {
            centre: [600.0, -200.0, 90.0],
            x,
            y: k.cross(x),
            k,
        },
    ]
}

/// A spheroid at a scalar: its place, its radii there, and their numbers.
#[derive(Clone, Copy)]
struct Spheroid<T: Real> {
    at: Place,
    radii: (T, T),
    numbers: (f64, f64),
}

/// An edge of a face, by its two chart points.
type Side = ((f64, Lat), (f64, Lat));

fn lift<T: Real>(v: Vec3<f64>) -> Vec3<T> {
    v3(v.x, v.y, v.z)
}

impl<T: Decide> Spheroid<T> {
    fn surface(&self) -> Surface<T> {
        Surface::Spheroid {
            frame: Frame::new(self.centre(), lift(self.at.k), lift(self.at.x)),
            radii: SpheroidRadii::fixture(self.radii.0, self.radii.1, Tol::witness()),
        }
    }

    fn centre(&self) -> geom_core::Point3<T> {
        let [x, y, z] = self.at.centre;
        p3(x, y, z)
    }

    fn out(&self, u: f64) -> Vec3<f64> {
        self.at.x * u.cos() + self.at.y * u.sin()
    }

    /// The iso edge of these two chart points.
    fn side(&self, ((u0, v0), (u1, v1)): Side, tags: (u32, u32)) -> LoopEdge<T> {
        let (a, c) = self.radii;
        let k: Vec3<T> = lift(self.at.k);
        if v0 == v1 {
            let (sin, cos) = v0.sin_cos();
            let rim = Curve3::circle(
                self.centre() + k * (c * T::from_f64(sin)),
                k,
                Size::fixture(a * T::from_f64(cos)),
                lift(self.at.x),
            );
            return edge(rim, u0, u1, tags.0, tags.1);
        }
        // `centre + e·a·cos v + k·c·sin v`, its longer axis first.
        let e = self.out(u0);
        let n: Vec3<T> = lift(e.cross(self.at.k));
        let (long, wide, tall) = (self.numbers, Size::fixture(a), Size::fixture(c));
        let (carrier, from) = if long.0 == long.1 {
            (Curve3::circle(self.centre(), n, wide, lift(e)), 0.0)
        } else if long.0 > long.1 {
            let frame = Frame::new(self.centre(), n, lift(e));
            (Curve3::Ellipse(Ellipse::new(frame, wide, tall)), 0.0)
        } else {
            let frame = Frame::new(self.centre(), n, k);
            (Curve3::Ellipse(Ellipse::new(frame, tall, wide)), FRAC_PI_2)
        };
        edge(
            carrier,
            v0.angle() - from,
            v1.angle() - from,
            tags.0,
            tags.1,
        )
    }

    /// The loop of these chart corners, one to the next and round.
    fn polygon(&self, corners: &[(f64, Lat)]) -> Vec<LoopEdge<T>> {
        let sides: Vec<Side> = corners
            .iter()
            .zip(corners.iter().cycle().skip(1))
            .map(|(&a, &b)| (a, b))
            // A pole's own width in `u` is no edge.
            .filter(|((_, v0), (_, v1))| !(v0 == v1 && matches!(v0, South | North)))
            .collect();
        let n = u32::try_from(sides.len()).unwrap();
        let edges: Vec<_> = (0..n)
            .zip(sides)
            .map(|(i, side)| self.side(side, (i, (i + 1) % n)))
            .collect();
        stated(edges)
    }

    fn rim(&self, v: Lat, forward: bool) -> Vec<LoopEdge<T>> {
        let (u0, u1) = if forward { (0.0, TAU) } else { (TAU, 0.0) };
        stated(vec![self.side(((u0, v), (u1, v)), (0, 0))])
    }

    /// The iso rectangle of a band over `turn` of azimuth from `0.3`, its
    /// rims whole where there is none.
    fn face(&self, (lo, hi): (Lat, Lat), turn: Option<f64>) -> Vec<Vec<LoopEdge<T>>> {
        match turn {
            Some(turn) => {
                let (u0, u1) = (0.3, 0.3 + turn);
                vec![self.polygon(&[(u0, lo), (u1, lo), (u1, hi), (u0, hi)])]
            }
            None => {
                let mut rims = Vec::new();
                if lo != South {
                    rims.push(self.rim(lo, true));
                }
                if hi != North {
                    rims.push(self.rim(hi, false));
                }
                rims
            }
        }
    }

    fn measure(
        &self,
        loops: &[Vec<LoopEdge<T>>],
        sense: FaceSense,
    ) -> Result<FaceContribution<T>, PropsError> {
        let loops: Vec<&[LoopEdge<T>]> = loops.iter().map(Vec::as_slice).collect();
        curved_face_loops(&self.surface(), &loops, sense, band())
    }
}

fn stated<T: Decide>(edges: Vec<LoopEdge<T>>) -> Vec<LoopEdge<T>> {
    let points = edges.iter().map(LoopEdge::traversal_start).collect();
    state_vertex_points(edges, points).expect("a vertex per edge")
}

/// `loops` run backwards, each edge's stored span as it was.
fn backwards<T: Real>(loops: &[Vec<LoopEdge<T>>]) -> Vec<Vec<LoopEdge<T>>> {
    let back = |e: &LoopEdge<T>| LoopEdge {
        forward: !e.forward,
        start: e.end,
        end: e.start,
        ..e.clone()
    };
    loops
        .iter()
        .map(|lp| lp.iter().rev().map(back).collect())
        .collect()
}

fn f64_at((a, c): (f64, f64), at: Place) -> Spheroid<f64> {
    Spheroid {
        at,
        radii: (a, c),
        numbers: (a, c),
    }
}

fn interval_at((a, c): (f64, f64), at: Place) -> Spheroid<Interval> {
    Spheroid {
        at,
        radii: (Interval::from_f64(a), Interval::from_f64(c)),
        numbers: (a, c),
    }
}

/// **The flux `∫(p·n)dA` of the iso rectangle about the origin**, off the
/// chart's own `n dA = (a·c·cos²v·e(u) + a²·sin v·cos v·k) du dv`: `a²c·Δu·Δ(sin
/// v)` about the centre, and the centre against the vector area.
fn flux((a, c): (f64, f64), at: Place, (lo, hi): (Lat, Lat), turn: Option<f64>) -> f64 {
    let ((s0, c0), (s1, c1)) = (lo.sin_cos(), hi.sin_cos());
    let (u0, u1) = (0.3, 0.3 + turn.unwrap_or(TAU));
    let climb = ((hi.angle() - lo.angle()) + (s1 * c1 - s0 * c0)) / 2.0;
    let side = if turn.is_some() { a * c * climb } else { 0.0 };
    let (sine, cosine) = (u1.sin() - u0.sin(), u0.cos() - u1.cos());
    let vector_area = at.x * (side * sine)
        + at.y * (side * cosine)
        + at.k * (a * a * (u1 - u0) * (s1 - s0) * (s1 + s0) / 2.0);
    let [x, y, z] = at.centre;
    a * a * c * (u1 - u0) * (s1 - s0) + v3(x, y, z).dot(vector_area)
}

const TURNS: [Option<f64>; 4] = [None, Some(0.2), Some(2.0), Some(5.5)];

/// Every face of the rows with its name, its spheroid, its band, its turn
/// and its references: flux, area and the area's derivative in `c`.
fn each_face(mut row: impl FnMut(&str, (f64, f64), Place, (Lat, Lat), Option<f64>, [f64; 3])) {
    for (radii, areas) in AREAS {
        for (at, place) in places().into_iter().zip(["at home", "far and tilted"]) {
            for (latitudes, [area, slope]) in BANDS.into_iter().zip(areas) {
                for turn in TURNS {
                    let width = turn.unwrap_or(TAU);
                    let name = format!("{radii:?} {latitudes:?} over {turn:?}, {place}");
                    let want = [
                        flux(radii, at, latitudes, turn),
                        area * width,
                        slope * width,
                    ];
                    row(&name, radii, at, latitudes, turn, want);
                }
            }
        }
    }
}

/// **Every iso rectangle's flux and area are its closed form's**, and run
/// backwards under the other bit its flux is the negative and its area the
/// same.
///
/// Mutants: the shape term without its `c/a`; the vector area read off the
/// sphere's loops; the mean stretch taken over the whole meridian; a rim's
/// side read without the face's bit.
#[test]
fn every_iso_rectangle_measures_its_closed_form() {
    each_face(|name, radii, at, latitudes, turn, [flux, area, _]| {
        let s = f64_at(radii, at);
        let loops = s.face(latitudes, turn);
        for (loops, sense, sign) in [
            (loops.clone(), FaceSense::ALONG, 1.0),
            (backwards(&loops), FaceSense::AGAINST, -1.0),
        ] {
            let got = s
                .measure(&loops, sense)
                .unwrap_or_else(|e| panic!("{name}, {sign}: {e}"));
            let slack = rounding(radii, at);
            let off = [
                (got.area - area).abs() / slack[0],
                (got.flux * sign - flux).abs() / slack[1],
            ];
            assert!(
                off.iter().all(|&miss| miss <= 16.0),
                "{name}, {sign}: {off:?}"
            );
        }
    });
}

/// What an ulp of the record moves a face's area and its flux by: an ulp
/// of a coordinate, at the place or across the spheroid, along a boundary
/// as long as the spheroid is wide; for the flux at the arm of the place.
/// Every face of a spheroid is held to its spheroid's.
fn rounding(radii: (f64, f64), at: Place) -> [f64; 2] {
    let largest = radii.0.max(radii.1);
    let reach = at.distance() + largest;
    [reach * largest, reach * reach * largest].map(|size| size * f64::EPSILON)
}

/// **An `Interval` reading holds the closed form**, and is as narrow as
/// the record's rounding.
#[test]
fn an_interval_reading_holds_the_closed_form() {
    let mut worst = [0.0_f64; 2];
    each_face(|name, radii, at, latitudes, turn, [flux, area, _]| {
        let s = interval_at(radii, at);
        let got = s
            .measure(&s.face(latitudes, turn), FaceSense::ALONG)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let ulp = rounding(radii, at);
        for (i, (got, want)) in [(got.area, area), (got.flux, flux)].into_iter().enumerate() {
            // The references are rounded, and the record they are of.
            let slack = 4.0 * ulp[i];
            assert!(
                got.lo() - slack <= want && want <= got.hi() + slack,
                "{name}: [{:e}, {:e}] misses {want:e}",
                got.lo(),
                got.hi()
            );
            worst[i] = worst[i].max((got.hi() - got.lo()) / ulp[i]);
        }
    });
    assert!(worst.iter().all(|&width| width <= 4e3), "{worst:?}");
}

/// **A dual carries the derivative in the polar radius**, through equal
/// radii as beside them: a flux's `a²·Δu·Δ(sin v)` about the centre, and an
/// area's by the oracle. The rows are whole rims, whose carriers a moving
/// polar radius keeps circles.
///
/// Mutant: the shape term without its `c/a`.
#[test]
fn a_dual_carries_the_derivative_in_the_polar_radius() {
    each_face(|name, radii, at, latitudes, turn, [_, _, slope]| {
        if turn.is_some() || at.centre != [0.0; 3] || latitudes == (South, North) {
            return;
        }
        let s = Spheroid::<Dual64> {
            at,
            radii: (Dual64::constant(radii.0), Dual64::variable(radii.1)),
            numbers: radii,
        };
        let got = s
            .measure(&s.face(latitudes, turn), FaceSense::ALONG)
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        let (lo, hi) = (latitudes.0.sin_cos().0, latitudes.1.sin_cos().0);
        for (what, got, want, scale) in [
            (
                "flux",
                got.flux.deriv,
                radii.0.powi(2) * TAU * (hi - lo),
                radii.0.powi(2),
            ),
            ("area", got.area.deriv, slope, got.area.value / radii.1),
        ] {
            assert!(
                (got - want).abs() <= 1e-12 * scale,
                "{name}: the {what}'s {got:e} against {want:e}"
            );
        }
    });
}

/// **`Sym` carries both measures**: over radii that are parameters in a box,
/// the enclosures hold the closed forms at the box's middle, and are at most
/// a thousand boxes wide.
#[test]
fn a_symbolic_scalar_encloses_both_measures() {
    type S = Sym<Interval>;
    let budget = SymBudget {
        max_terms: 512,
        max_degree: 24,
    };
    let half = 1e-6;
    for (radii, areas) in [AREAS[0], AREAS[1], AREAS[4]] {
        for (latitudes, [area, _]) in BANDS.into_iter().zip(areas).step_by(2) {
            for turn in [None, Some(2.0)] {
                if radii.0 == radii.1 && turn.is_some() {
                    continue;
                }
                let name = format!("{radii:?} {latitudes:?} over {turn:?}");
                let at = places()[0];
                let (got, _) = geom_core::sym::with_session(budget, || {
                    let over = |name: &str, x: f64| {
                        S::param_over(
                            ParamSymbol::new(test_utils::symbol_id(name)),
                            Interval::from_bounds(x - half, x + half),
                            x - half,
                            x + half,
                        )
                    };
                    let s = Spheroid::<S> {
                        at,
                        radii: (over("spheroid_a", radii.0), over("spheroid_c", radii.1)),
                        numbers: radii,
                    };
                    s.measure(&s.face(latitudes, turn), FaceSense::ALONG)
                        .map(|m| (m.flux.value(), m.area.value()))
                });
                let (f, m) = got.unwrap_or_else(|e| panic!("{name}: {e}"));
                let width = turn.unwrap_or(TAU);
                let flux = flux(radii, at, latitudes, turn);
                let largest = radii.0.max(radii.1);
                let loose = 1000.0 * half * largest * largest * largest.max(1.0);
                for (what, got, want) in [("flux", f, flux), ("area", m, area * width)] {
                    assert!(
                        got.lo() <= want && want <= got.hi() && got.hi() - got.lo() < loose,
                        "{name}: the {what} [{:e}, {:e}] against {want:e}",
                        got.lo(),
                        got.hi()
                    );
                }
            }
        }
    }
}

/// **The whole spheroid** is `4πa²c` of flux, three times `4/3·πa²c`, in
/// its sense, and its boundary encodes no side.
#[test]
fn a_whole_spheroid_is_its_volume_thrice() {
    let s = f64_at((2.0, 0.75), places()[1]);
    let got = s.measure(&[], FaceSense::AGAINST).unwrap();
    assert!((got.flux + 3.0 * (4.0 / 3.0 * PI * 4.0 * 0.75)).abs() < 1e-13);
    assert!((got.area - TAU * AREAS[4].1[0][0]).abs() < 1e-13);
}

/// **A face at equal radii reads as its sphere's does**: to a rounding at
/// `f64`, and within a few times its width at `Interval`, at every band.
#[test]
fn a_round_spheroid_reads_as_its_sphere() {
    fn both<T: Decide>(s: &Spheroid<T>, loops: &[Vec<LoopEdge<T>>]) -> [FaceContribution<T>; 2] {
        let Surface::Spheroid { frame, .. } = s.surface() else {
            unreachable!()
        };
        let sphere = Surface::Sphere {
            frame,
            radius: geom::Radius::fixture(s.radii.0, Tol::witness()),
        };
        let slices: Vec<&[LoopEdge<T>]> = loops.iter().map(Vec::as_slice).collect();
        [
            s.measure(loops, FaceSense::ALONG).unwrap(),
            curved_face_loops(&sphere, &slices, FaceSense::ALONG, band()).unwrap(),
        ]
    }
    for at in places() {
        for latitudes in BANDS {
            for turn in TURNS {
                let name = format!("{latitudes:?} over {turn:?}");
                let ulp = rounding((1.0, 1.0), at);
                let s = f64_at((1.0, 1.0), at);
                let [got, want] = both(&s, &s.face(latitudes, turn));
                assert!(
                    (got.area - want.area).abs() <= 8.0 * ulp[0]
                        && (got.flux - want.flux).abs() <= 8.0 * ulp[1],
                    "{name}: {got:?} against {want:?}"
                );
                let s = interval_at((1.0, 1.0), at);
                let [got, want] = both(&s, &s.face(latitudes, turn));
                for (got, want, ulp) in
                    [(got.area, want.area, ulp[0]), (got.flux, want.flux, ulp[1])]
                {
                    let width = |x: Interval| x.hi() - x.lo();
                    assert!(
                        width(got) <= 4.0 * width(want) + 64.0 * ulp,
                        "{name}: {:e} wide against {:e}",
                        width(got),
                        width(want)
                    );
                }
            }
        }
    }
}

fn is_unbuilt(got: &Result<FaceContribution<f64>, PropsError>) -> bool {
    matches!(
        got,
        Err(PropsError::KindUnbuilt {
            kind: SurfaceKind::Spheroid
        })
    )
}

/// **A face that is no iso rectangle refuses by its kind**: a notched band,
/// a step, and what a wedge of a cap leaves of its spheroid, which its
/// rim alone does not tell from the wedge; and a whole cap cut by a plane
/// that is square to no axis.
///
/// Mutant: a level asked to stay above one extreme or below the other,
/// and not both, which measures the wedge's complement.
#[test]
fn a_face_that_is_no_iso_rectangle_refuses_by_its_kind() {
    for radii in [(1.0, 1.0), (1.0, 3.0), (3.0, 1.0)] {
        let s = f64_at(radii, places()[1]);
        let (lo, mid, hi) = (At(-0.3), At(0.2), At(0.7));
        let notched = s.polygon(&[
            (0.0, lo),
            (1.5, lo),
            (1.5, hi),
            (1.0, hi),
            (1.0, mid),
            (0.5, mid),
            (0.5, hi),
            (0.0, hi),
        ]);
        let step = s.polygon(&[
            (0.0, lo),
            (1.5, lo),
            (1.5, hi),
            (0.7, hi),
            (0.7, mid),
            (0.0, mid),
        ]);
        for (name, loops) in [
            ("notched", vec![notched]),
            ("step", vec![step]),
            ("oblique", vec![oblique_rim(&s)]),
        ] {
            let got = s.measure(&loops, FaceSense::ALONG);
            assert!(is_unbuilt(&got), "{radii:?} {name}: {got:?}");
        }
        // The complement holds the south pole, a tip its loop drops, so its
        // side is that pole's and its bit is the true one.
        let wedge = s.polygon(&[(0.0, mid), (1.0, mid), (1.0, North), (0.0, North)]);
        let left = backwards(&[wedge]).remove(0);
        let south = s.centre() - s.at.k * radii.1;
        let got = curved_face_holding(&s.surface(), &[&left], &[south], FaceSense::ALONG, band());
        assert!(is_unbuilt(&got), "{radii:?} complement: {got:?}");
    }
}

/// The section of `s` by a plane whose image on the sphere leans 0.5 rad
/// off the axis, half a radius out.
fn oblique_rim(s: &Spheroid<f64>) -> Vec<LoopEdge<f64>> {
    let (a, c) = s.radii;
    let Place { x, y, k, .. } = s.at;
    let (sin, cos) = 0.5_f64.sin_cos();
    let rho = a * 0.75_f64.sqrt();
    let centre = s.centre() - y * (0.5 * a * sin) + k * (0.5 * c * cos);
    let across = y * (rho * cos) + k * (rho * c / a * sin);
    let (n, tall) = (x.cross(across).normalize(), across.norm());
    let carrier = if a == c {
        Curve3::circle(centre, n, Size::fixture(rho), x)
    } else if rho > tall {
        let frame = Frame::new(centre, n, x);
        Curve3::Ellipse(Ellipse::new(frame, Size::fixture(rho), Size::fixture(tall)))
    } else {
        let frame = Frame::new(centre, n, across.normalize());
        Curve3::Ellipse(Ellipse::new(frame, Size::fixture(tall), Size::fixture(rho)))
    };
    stated(vec![edge(carrier, 0.0, TAU, 0, 0)])
}

/// **An edge off its spheroid refuses for that**, as a sphere's does: a
/// parallel a micron too wide.
#[test]
fn a_rim_off_its_spheroid_is_off_its_surface() {
    let s = f64_at((1.0, 3.0), places()[1]);
    let wide = f64_at((1.0 + 1e-6, 3.0), places()[1]);
    let got = s.measure(&[wide.rim(At(0.4), true)], FaceSense::ALONG);
    assert!(matches!(got, Err(PropsError::OffSurface { .. })), "{got:?}");
}

/// **The sides, the shape door and the branch door read a spheroid as they
/// read its sphere**: a wedge's side is its loop's, a step is no rectangle,
/// and half a cap whose one meridian runs over the pole measures, and is on
/// two branches.
#[test]
fn the_chart_doors_read_a_spheroid() {
    use geom_brep::props::MaterialSign::Encoded;
    use geom_core::Sign::{Negative, Positive};
    let ((a, c), areas) = AREAS[3];
    let s = f64_at((a, c), places()[0]);
    let surface = s.surface();
    let zone = s.face((At(-0.4), At(0.6)), Some(1.2)).remove(0);
    let side = |lp: &[LoopEdge<f64>]| boundary_material_sign(&surface, lp, band()).unwrap();
    assert_eq!(side(&zone), Encoded(Positive));
    let back = backwards(std::slice::from_ref(&zone)).remove(0);
    assert_eq!(side(&back), Encoded(Negative));
    require_iso_rectangle(&surface, &zone, band()).unwrap();
    require_one_chart_branch(&surface, &zone, band()).unwrap();

    let (lo, mid, hi) = (At(-0.3), At(0.2), At(0.7));
    let corners = [
        (0.0, lo),
        (1.5, lo),
        (1.5, hi),
        (0.7, hi),
        (0.7, mid),
        (0.0, mid),
    ];
    let got = require_iso_rectangle(&surface, &s.polygon(&corners), band());
    assert!(
        matches!(got, Err(PropsError::NotIsoRectangle { .. })),
        "{got:?}"
    );

    let over = stated(vec![
        s.side(((PI, At(0.4)), (TAU, At(0.4))), (0, 1)),
        s.side(((0.0, At(0.4)), (0.0, At(PI - 0.4))), (1, 0)),
    ]);
    let got = require_one_chart_branch(&surface, &over, band());
    assert!(
        matches!(got, Err(PropsError::NotOneChartBranch { edge: 1, .. })),
        "{got:?}"
    );
    let area = s.measure(&[over], FaceSense::ALONG).unwrap().area;
    assert!((area - PI * areas[1][0]).abs() < 1e-14, "{area}");
}
