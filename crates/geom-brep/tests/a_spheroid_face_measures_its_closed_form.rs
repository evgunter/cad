//! **A spheroid face measures its closed form**: the flux and the area of
//! every iso rectangle of the chart (the whole spheroid, a cap at either
//! pole, a zone, a wedge of each, a lune), prolate and oblate to 10:1, at
//! equal radii and a rounding from them, at home and 600 m away on a
//! tilted axis, in either sense, at `f64`, `Interval`, `Dual64` and `Sym`;
//! a face of other parallels and meridians, windows among them, is the sum
//! of its rectangles; and a face with an edge aslant refuses by its kind.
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
use geom_brep::props::quad::RoundWindow;
use geom_brep::props::{
    EdgeRule, FaceContribution, LoopEdge, PropsError, boundary_material_sign,
    boundary_material_sign_holding, curved_face_holding, curved_face_loops, reads_by_quadrature,
    require_iso_rectangle, require_one_chart_branch, seam_loops, sphere_region_cover,
    sphere_region_material_sign, spheroid_face_rounds, state_vertex_points,
};
use geom_core::scalar_map::Reads as _;
use geom_core::test_support::RawEnds as _;
use geom_core::{
    Band, Dual64, DualInterval, Interval, ParamSymbol, Real, Size, Sym, SymBudget, Tol, Vec3,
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

impl<T: EdgeRule> Spheroid<T> {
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

fn stated<T: EdgeRule>(edges: Vec<LoopEdge<T>>) -> Vec<LoopEdge<T>> {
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
    // The widest is the thin strip of the spheroid ten times as wide as high,
    // far and tilted: the stretch takes the rounding of its edges' planes
    // over `c/a`, here tenfold and more on a flatter one. It is that wide
    // with each edge about its own plane's normal, which the sphere refuses
    // for some that lean in the band, and nearly twice as wide about the
    // axis that both methods read.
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
/// `f64`, and within a few times its width at `Interval`, at every band: a
/// sphere's states no distance of its edges from it, and a spheroid's does.
#[test]
fn a_round_spheroid_reads_as_its_sphere() {
    fn both<T: EdgeRule>(s: &Spheroid<T>, loops: &[Vec<LoopEdge<T>>]) -> [FaceContribution<T>; 2] {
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

/// An iso rectangle: its latitudes and its azimuths.
type Rectangle = ((Lat, Lat), (f64, f64));

/// The faces of parallels and meridians that are no iso rectangle, each with
/// its loops, the point it holds off them, and the rectangles it is: those
/// added, and those taken away.
type Pieced<T> = (
    &'static str,
    Vec<Vec<LoopEdge<T>>>,
    Vec<geom_core::Point3<T>>,
    Vec<Rectangle>,
    Vec<Rectangle>,
);

fn pieced<T: EdgeRule>(s: &Spheroid<T>) -> Vec<Pieced<T>> {
    let (lo, mid, hi) = (At(-0.3), At(0.2), At(0.7));
    let whole = (0.0, TAU);
    let pole = |up: f64| s.centre() + lift::<T>(s.at.k) * (s.radii.1 * T::from_f64(up));
    let hole = |(lo, hi): (Lat, Lat), (u0, u1): (f64, f64)| {
        s.polygon(&[(u0, lo), (u0, hi), (u1, hi), (u1, lo)])
    };
    vec![
        (
            "a notched band",
            vec![s.polygon(&[
                (0.0, lo),
                (1.5, lo),
                (1.5, hi),
                (1.0, hi),
                (1.0, mid),
                (0.5, mid),
                (0.5, hi),
                (0.0, hi),
            ])],
            vec![],
            vec![((lo, hi), (0.0, 1.5))],
            vec![((mid, hi), (0.5, 1.0))],
        ),
        (
            "a step",
            vec![s.polygon(&[
                (0.0, lo),
                (1.5, lo),
                (1.5, hi),
                (0.7, hi),
                (0.7, mid),
                (0.0, mid),
            ])],
            vec![],
            vec![((lo, mid), (0.0, 1.5)), ((mid, hi), (0.7, 1.5))],
            vec![],
        ),
        (
            "a zone with two windows",
            vec![
                s.rim(lo, true),
                s.rim(hi, false),
                hole((At(-0.1), mid), (0.4, 1.0)),
                hole((At(0.3), At(0.5)), (2.0, 5.0)),
            ],
            vec![],
            vec![((lo, hi), whole)],
            vec![
                ((At(-0.1), mid), (0.4, 1.0)),
                ((At(0.3), At(0.5)), (2.0, 5.0)),
            ],
        ),
        (
            "what a wedge of the north cap leaves",
            vec![hole((mid, North), (0.0, 1.0))],
            vec![pole(-1.0)],
            vec![((South, North), whole)],
            vec![((mid, North), (0.0, 1.0))],
        ),
        (
            "what a wedge of the south cap leaves",
            vec![hole((South, mid), (0.0, 1.0))],
            vec![pole(1.0)],
            vec![((South, North), whole)],
            vec![((South, mid), (0.0, 1.0))],
        ),
    ]
}

/// The area per radian of the unit-radius spheroid from the equator to the
/// sine `s`: `∫₀ˢ √(κ² + (1 − κ²)t²) dt`.
fn risen(polar: f64, s: f64) -> f64 {
    let bend = (1.0 - polar) * (1.0 + polar);
    let e = bend.abs().sqrt();
    let turn = if bend > 0.0 {
        (e * s / polar).asinh() / e
    } else if bend < 0.0 {
        (e * s / polar).asin() / e
    } else {
        s / polar
    };
    0.5 * (s * (polar * polar + bend * s * s).sqrt() + polar * polar * turn)
}

/// The loop of a face of a parallel at `v`, about the band between `lo` and
/// `hi`: a notch's floor or a step's, or a window's; the edges that end on
/// it, and the azimuth that it sweeps, its sign how the area goes with `v`.
type Floored = (&'static str, Vec<(f64, Lat)>, f64);

/// **The derivative of a face in the latitude of one of its parallels**, at
/// a dual: the parallel sweeps `turn`, so the area's is `turn·cos v·w(sin v)`
/// and the flux's `turn·κ·cos v`. It is on the equator, beside it on either
/// side to a rounding, and far off it, to 100:1 both ways, where the edges
/// about it move with it. A round face is read on a `Sphere` as well. The
/// faces are of the three sizes that the sphere has a form of its own for:
/// over a steradian, short of a radius across, and a thin one that is
/// neither.
fn a_parallel_carries_its_derivative<T: EdgeRule>(
    moving: impl Fn(f64) -> T,
    read: impl Fn(T) -> (f64, f64),
) {
    for polar in [0.01, 1.0, 1.6551, 100.0] {
        let s = Spheroid::<T> {
            at: places()[0],
            radii: (T::one(), T::from_f64(polar)),
            numbers: (1.0, polar),
        };
        let ball = Surface::Sphere {
            frame: Frame::new(s.centre(), lift(s.at.k), lift(s.at.x)),
            radius: geom::Radius::fixture(T::one(), Tol::witness()),
        };
        for (lo, hi, wide) in [(-0.5, 0.7, 1.0), (-0.279, 0.665, 0.4), (-0.1, 0.12, 2.0)] {
            for v in [-0.06, -1e-16, 0.0, 1e-300, 1e-9] {
                let floor = At(v);
                let corner = |(u, at): (f64, Lat)| (u * wide, at);
                let faces: [Floored; 3] = [
                    (
                        "a notch",
                        vec![
                            (0.0, At(lo)),
                            (1.5, At(lo)),
                            (1.5, At(hi)),
                            (1.0, At(hi)),
                            (1.0, floor),
                            (0.5, floor),
                            (0.5, At(hi)),
                            (0.0, At(hi)),
                        ],
                        0.5,
                    ),
                    (
                        "a step",
                        vec![
                            (0.0, At(lo)),
                            (1.5, At(lo)),
                            (1.5, At(hi)),
                            (0.7, At(hi)),
                            (0.7, floor),
                            (0.0, floor),
                        ],
                        0.7,
                    ),
                    (
                        "a rectangle",
                        vec![(0.0, floor), (1.3, floor), (1.3, At(hi)), (0.0, At(hi))],
                        -1.3,
                    ),
                ];
                for (name, corners, turn) in faces {
                    let corners: Vec<_> = corners.into_iter().map(corner).collect();
                    let turn = turn * wide;
                    let mut lp = s.polygon(&corners);
                    let v_moving = moving(v);
                    let by = v_moving - T::from_f64(v);
                    let n = corners.len();
                    for (i, e) in lp.iter_mut().enumerate() {
                        let [from, to] = [corners[i].1, corners[(i + 1) % n].1];
                        if from == floor && to == floor {
                            e.carrier = Curve3::circle(
                                s.centre() + lift::<T>(s.at.k) * (s.radii.1 * v_moving.sin()),
                                lift(s.at.k),
                                Size::fixture(v_moving.cos()),
                                lift(s.at.x),
                            );
                        } else if from == floor || to == floor {
                            // The parallel is each side's lower end.
                            e.t0 = e.t0 + by;
                        }
                    }
                    let lp = stated(lp);
                    let surfaces = [(s.surface(), "spheroid"), (ball.clone(), "sphere")];
                    let kinds = if polar == 1.0 { 2 } else { 1 };
                    for (surface, kind) in surfaces.into_iter().take(kinds) {
                        let name = format!("{polar} {lo} {v:e} {name} by {wide} on a {kind}");
                        let got = curved_face_loops(&surface, &[&lp], FaceSense::ALONG, band())
                            .unwrap_or_else(|e| panic!("{name}: {e}"));
                        let (sin, cos) = v.sin_cos();
                        let w = (polar * polar * cos * cos + sin * sin).sqrt();
                        // What stands over the parallel, and the rest.
                        let over = |rise: &dyn Fn(f64) -> f64| {
                            let above = turn * (rise(v) - rise(hi));
                            above
                                + if turn > 0.0 {
                                    1.5 * wide * (rise(hi) - rise(lo))
                                } else {
                                    0.0
                                }
                        };
                        let area = over(&|v| risen(polar, v.sin()));
                        let flux = over(&|v| polar * v.sin());
                        for (what, got, want) in [
                            ("area", read(got.area), (area, turn * cos * w)),
                            ("flux", read(got.flux), (flux, turn * polar * cos)),
                        ] {
                            let size = polar.max(1.0);
                            assert!(
                                (got.0 - want.0).abs() <= 1e-13 * size
                                    && (got.1 - want.1).abs() <= 1e-12 * size,
                                "{name}: the {what} is {got:?} against {want:?}"
                            );
                        }
                    }
                }
            }
        }
    }
}

/// [`a_parallel_carries_its_derivative`] at both duals.
///
/// Mutants, each a sign times an even form, whose rate at the equator is the
/// other hemisphere's: the edge sum's odd term; the segment between a
/// parallel and its chords, in the sphere's own curvature; the sphere's area
/// over a parallel's plane, by its solid angle.
#[test]
fn a_dual_carries_the_derivative_of_a_parallel_through_the_equator() {
    a_parallel_carries_its_derivative(Dual64::variable, |x| (x.value, x.deriv));
    a_parallel_carries_its_derivative(
        |v| DualInterval::variable(Interval::from_f64(v)),
        |x| {
            let mid = |x: Interval| 0.5 * (x.lo() + x.hi());
            (mid(x.value), mid(x.deriv))
        },
    );
}

/// **A loop open by less than the band is read as the straight join closes
/// it**, by both methods: an edge of a rectangle, and of a step, stops short
/// of its vertex along itself, by half the band, so what it leaves out is
/// the join's and the face is the closed one's. To 100:1.
///
/// Mutants: the joins left out of the area's sum; read with the other sign;
/// what a join moves a rectangle by left out.
#[test]
fn a_gap_in_a_loop_is_closed_by_its_join() {
    let gap = 5e-10;
    for polar in [0.01, 0.1, 1.0, 1.5, 10.0, 100.0] {
        for at in places() {
            let radii = (1.0, polar);
            let s = interval_at(radii, at);
            let (lo, mid, hi) = (At(-0.3), At(0.2), At(0.7));
            let risen = |v: Lat| risen(polar, v.sin_cos().0);
            let rectangle = [(0.0, mid), (1.0, mid), (1.0, hi), (0.0, hi)];
            let step = [
                (0.0, lo),
                (1.5, lo),
                (1.5, hi),
                (0.7, hi),
                (0.7, mid),
                (0.0, mid),
            ];
            for (name, corners, area) in [
                ("rectangle", &rectangle[..], risen(hi) - risen(mid)),
                (
                    "step",
                    &step[..],
                    1.5 * (risen(hi) - risen(lo)) - 0.7 * (risen(hi) - risen(mid)),
                ),
            ] {
                for short in 0..corners.len() {
                    let mut lp = s.polygon(corners);
                    // Where it is quickest, an edge runs `max(1, κ)` metres
                    // a radian.
                    let by = Interval::from_f64(gap / polar.max(1.0));
                    if lp[short].forward {
                        lp[short].t1 = lp[short].t1 - by;
                    } else {
                        lp[short].t0 = lp[short].t0 + by;
                    }
                    let closed = curved_face_loops(&s.surface(), &[&lp], FaceSense::ALONG, band())
                        .unwrap_or_else(|e| panic!("{polar} {name} {short}: {e}"))
                        .area;
                    let quadrature = spheroid_face_rounds::<f64>(
                        &s.surface(),
                        &[&lp],
                        &[],
                        FaceSense::ALONG,
                        geom_core::Point3::origin(),
                        band(),
                        RoundWindow::at(0),
                        &mut |_, _| Ok(true),
                    )
                    .unwrap_or_else(|e| panic!("{polar} {name} {short}: {e}"))
                    .bounds
                    .area;
                    let room = 4.0 * rounding(radii, at)[0];
                    for (how, got) in [("closed", closed), ("quadrature", quadrature)] {
                        assert!(
                            got.lo() - room <= area && area <= got.hi() + room,
                            "{polar} {name} {short}, {how}: {got:?} misses {area} by {:e}",
                            (got.lo() - area).max(area - got.hi())
                        );
                    }
                }
            }
        }
    }
}

/// **A rectangle's side in two arcs a gap apart is held by its enclosure**:
/// one rim in two parallels that are decided one latitude, the longer of
/// them most of a turn, on a spheroid whose element there is far from its
/// mean. The rectangle reads the second arc's strip at its mean.
///
/// Mutant: what a join moves a rectangle by, taken for an arc of one radian.
#[test]
fn a_side_in_two_arcs_a_gap_apart_is_held() {
    for polar in [0.01, 0.1, 10.0, 100.0] {
        for by in [3e-10, -3e-10] {
            let s = interval_at((1.0, polar), places()[0]);
            // The rim's height over the equator, in metres and in radians.
            let up = by / polar;
            let (first, all, hi) = (0.1, 6.0, 1.2);
            let corners = [
                (0.0, At(0.0)),
                (first, At(0.0)),
                (all, At(0.0)),
                (all, At(hi)),
                (0.0, At(hi)),
            ];
            let mut lp = s.polygon(&corners);
            let f = Interval::from_f64;
            lp[1].carrier = Curve3::circle(
                s.centre() + lift::<Interval>(s.at.k) * (s.radii.1 * f(up).sin()),
                lift(s.at.k),
                Size::fixture(f(up).cos()),
                lift(s.at.x),
            );
            lp[2].t0 = lp[2].t0 + f(up);
            // Its other end's vertex is on it, so the gap is the only one.
            let lp = stated(lp);
            let got = curved_face_loops(&s.surface(), &[&lp], FaceSense::ALONG, band())
                .unwrap_or_else(|e| panic!("{polar} {by:e}: {e}"))
                .area;
            let risen = |v: f64| risen(polar, v.sin());
            let area = all * risen(hi) - (all - first) * risen(up);
            let room = 4.0 * rounding((1.0, polar), places()[0])[0];
            assert!(
                got.lo() - room <= area && area <= got.hi() + room,
                "{polar} {by:e}: {got:?} misses {area} by {:e}",
                (got.lo() - area).max(area - got.hi())
            );
        }
    }
}

/// `e`'s carrier turned by `angle` about the line through `about` along
/// `axis`.
#[allow(
    clippy::disallowed_methods,
    reason = "a circle's frame, turned to build another"
)]
fn turned(
    e: &LoopEdge<f64>,
    about: geom_core::Point3<f64>,
    axis: Vec3<f64>,
    angle: f64,
) -> Curve3<f64> {
    let turn = geom_core::Affine3::rotation_about_axis(about, axis, angle);
    let turn = geom_core::test_support::rigid(&turn, Tol::witness());
    match &e.carrier {
        Curve3::Circle(c) => Curve3::Circle(geom::Circle::new(
            c.frame().moved(&turn),
            Size::fixture(c.radius()),
        )),
        Curve3::Ellipse(c) => Curve3::Ellipse(c.mapped(|at| at.moved(&turn))),
        _ => unreachable!("an iso edge is a conic"),
    }
}

/// **One edge of a face turned by less than the band is held for its feet**:
/// a rectangle's and a step's, each edge in turn turned about two level
/// lines or an upright one through its middle, or moved along the axis, by
/// `3e-10` at its carrier's farthest. The vertices stay, so the area is the face's and
/// the strip's from its place to there, by `∫ n·(δ × dx)` along the edge.
/// Along an arc a turn does not cancel as it does round a whole rim. Both
/// methods' enclosures hold it.
///
/// Mutants: how far the iso circle stands from the edge that is decided to
/// be it left out; what a join moves a rectangle by left out.
#[test]
fn an_arc_turned_within_the_band_is_held_for_its_feet() {
    let by = 3e-10;
    let (mut by_both, mut all) = (0, 0);
    for polar in [0.01, 0.8, 1.5, 100.0] {
        let at = places()[0];
        let s = f64_at((1.0, polar), at);
        let (lo, mid, hi) = (At(-0.3), At(0.2), At(1.2));
        let risen = |v: Lat| risen(polar, v.sin_cos().0);
        let rectangle = [(0.0, mid), (1.0, mid), (1.0, hi), (0.0, hi)];
        let step = [
            (0.0, lo),
            (1.5, lo),
            (1.5, hi),
            (0.7, hi),
            (0.7, mid),
            (0.0, mid),
        ];
        for (name, corners, area) in [
            ("rectangle", &rectangle[..], risen(hi) - risen(mid)),
            (
                "step",
                &step[..],
                1.5 * (risen(hi) - risen(lo)) - 0.7 * (risen(hi) - risen(mid)),
            ),
        ] {
            let own = s.polygon(corners);
            for (i, (how, axis)) in (0..own.len()).flat_map(|i| {
                [("x", at.x), ("y", at.y), ("k", at.k), ("along k", at.k)].map(|how| (i, how))
            }) {
                let e = &own[i];
                let (from, to) = (e.carrier.eval(e.t0), e.carrier.eval(e.t1));
                let middle = from + (to - from) * 0.5;
                // By which no place of the carrier moves further.
                let angle = by / (2.0 * polar.max(1.0));
                for sign in [1.0, -1.0] {
                    let carrier = if how == "along k" {
                        e.carrier.translated(at.k * (sign * by)).unwrap()
                    } else {
                        turned(e, middle, axis, sign * angle)
                    };
                    let mut lp = own.clone();
                    lp[i].carrier = carrier;
                    // Simpson's rule along the edge, in its traversal's way.
                    let n = 4096_u32;
                    let step = (e.t1 - e.t0) / f64::from(n);
                    let strip: f64 = (0..=n)
                        .map(|k| {
                            let t = e.t0 + f64::from(k) * step;
                            let x = e.carrier.eval(t);
                            let near = 1e-4;
                            let dx = (e.carrier.eval(t + near) - e.carrier.eval(t - near))
                                / (2.0 * near);
                            let out = x - s.centre();
                            let normal = out + at.k * (out.dot(at.k) * (1.0 / polar.powi(2) - 1.0));
                            let weight = match k {
                                0 => 1.0,
                                k if k == n => 1.0,
                                k if k % 2 == 1 => 4.0,
                                _ => 2.0,
                            };
                            let moved = lp[i].carrier.eval(t) - x;
                            weight * normal.dot(moved.cross(dx)) / normal.norm()
                        })
                        .sum::<f64>()
                        * step
                        / 3.0;
                    let want = area + if e.forward { strip } else { -strip };
                    let boxed: Vec<LoopEdge<Interval>> =
                        lp.iter().map(LoopEdge::read_brackets).collect();
                    let surface = s.surface().read_brackets();
                    // One in the band is the quadrature's alone.
                    let closed = (!reads_by_quadrature(&surface, boxed.iter(), band()))
                        .then(|| curved_face_loops(&surface, &[&boxed], FaceSense::ALONG, band()));
                    by_both += usize::from(closed.is_some());
                    let quadrature = spheroid_face_rounds::<f64>(
                        &surface,
                        &[&boxed],
                        &[],
                        FaceSense::ALONG,
                        geom_core::Point3::origin(),
                        band(),
                        RoundWindow::at(0),
                        &mut |_, _| Ok(true),
                    );
                    all += 1;
                    let name = format!("{polar} {name} {i} {how} {sign}");
                    // The band's square at its steepest, and rounding: the
                    // finite rate's is a ten millionth of the strip.
                    let steep = polar.max(1.0 / polar);
                    let room = 100.0 * (by * steep).powi(2)
                        + 4.0 * rounding((1.0, polar), at)[0]
                        + 1e-6 * strip.abs();
                    let closed = closed.map(|got| ("closed", got.map(|m| m.area)));
                    let quadrature = ("quadrature", quadrature.map(|run| run.bounds.area));
                    for (method, got) in closed.into_iter().chain([quadrature]) {
                        let got = got.unwrap_or_else(|e| panic!("{name}, {method}: {e}"));
                        assert!(
                            got.lo() - room <= want && want <= got.hi() + room,
                            "{name}, {method}: {got:?} misses {want} by {:e} of a strip {strip:e}",
                            (got.lo() - want).max(want - got.hi())
                        );
                    }
                }
            }
        }
    }
    assert!(2 * by_both > all, "{by_both} of {all}");
}

/// **A face whose rims are in the band of one latitude is measured**: two
/// sides of a notch end `3e-9` apart, so whether it is a rectangle is not
/// decided, and the sum over its edges reads it.
///
/// Mutant: the undecided latitudes refused.
#[test]
fn a_face_not_decided_a_rectangle_is_read_by_its_edges() {
    for polar in [0.1, 1.5, 10.0] {
        let s = f64_at((1.0, polar), places()[0]);
        let (lo, mid, hi) = (At(-0.5), At(0.1), At(0.7));
        let near = At(0.7 - 3e-9 / polar.max(1.0));
        let lp = s.polygon(&[
            (0.5, near),
            (0.0, near),
            (0.0, lo),
            (1.5, lo),
            (1.5, hi),
            (1.0, hi),
            (1.0, mid),
            (0.5, mid),
        ]);
        let got = s
            .measure(&[lp], FaceSense::ALONG)
            .unwrap_or_else(|e| panic!("{polar}: {e}"));
        let risen = |v: Lat| risen(polar, v.sin_cos().0);
        let want = 0.5 * risen(near) + 0.5 * risen(hi) + 0.5 * risen(mid) - 1.5 * risen(lo);
        assert!(
            (got.area - want).abs() <= 1e-13 * polar.max(1.0),
            "{polar}: {} against {want}",
            got.area
        );
    }
}

/// **A thin step near a flat spheroid's pole has a width**: its element is
/// nearly its sphere's there, and a hundredth of that at the equator, where
/// the step would be no wider than the band.
///
/// Mutant: the mean sine of a face that is no rectangle read as nothing.
#[test]
fn a_thin_step_near_a_flat_pole_has_a_width() {
    let polar = 0.01;
    let s = f64_at((1.0, polar), places()[0]);
    let thin = 2e-8;
    let (lo, mid, hi) = (At(1.2), At(1.2 + thin), At(1.2 + 2.0 * thin));
    let lp = s.polygon(&[
        (0.0, lo),
        (1.0, lo),
        (1.0, hi),
        (0.5, hi),
        (0.5, mid),
        (0.0, mid),
    ]);
    let got = s.measure(&[lp], FaceSense::ALONG).unwrap().area;
    let (sin, cos) = 1.2_f64.sin_cos();
    let want = 1.5 * thin * cos * (polar * cos).hypot(sin);
    assert!((got / want - 1.0).abs() <= 1e-6, "{got:e} against {want:e}");
}

/// **A narrow band keeps its digits**: at `f64` a rectangle's area is read by
/// the mean over its own latitudes, to a relative rounding of its own, where
/// the sum over its rims is of terms as large as the whole surface's.
///
/// Mutant: a rectangle read by the sum.
#[test]
fn a_narrow_bands_area_keeps_its_digits() {
    for polar in [0.01, 0.1] {
        let s = f64_at((1.0, polar), places()[0]);
        for v in [-1e-5, 0.0, 1e-4] {
            let high = 1e-5;
            let got = s
                .measure(&s.face((At(v), At(v + high)), Some(2.0)), FaceSense::ALONG)
                .unwrap()
                .area;
            // Simpson's rule over the sine, to the height's fourth power.
            let w = |v: f64| (polar * v.cos()).hypot(v.sin());
            let mid = v + 0.5 * high;
            let mean = (w(v) + 4.0 * w(mid) + w(v + high)) / 6.0;
            let want = 2.0 * mean * mid.cos() * 2.0 * (0.5 * high).sin();
            assert!(
                (got / want - 1.0).abs() <= 1e-10,
                "{polar} {v}: {got:e} against {want:e}"
            );
        }
    }
}

/// The area and the flux about the origin of a rectangle over the azimuths
/// `(u0, u1)`, each read by the row above.
fn rectangle(
    s: &Spheroid<f64>,
    (lo, hi): (Lat, Lat),
    (u0, u1): (f64, f64),
) -> FaceContribution<f64> {
    if u1 - u0 < TAU {
        return s
            .measure(
                &[s.polygon(&[(u0, lo), (u1, lo), (u1, hi), (u0, hi)])],
                FaceSense::ALONG,
            )
            .unwrap();
    }
    // A whole turn as two halves, so that no face of it is the surface.
    let (one, other) = (
        rectangle(s, (lo, hi), (u0, 0.5 * (u0 + u1))),
        rectangle(s, (lo, hi), (0.5 * (u0 + u1), u1)),
    );
    FaceContribution {
        flux: one.flux + other.flux,
        area: one.area + other.area,
    }
}

/// **A face of parallels and meridians is the rectangles it is made of**,
/// with notches, steps and windows, holding a pole off its loops, under
/// either bit, to 100:1; and its enclosures hold them.
///
/// Mutants: a parallel's part added and not taken away, left out, or read
/// without its direction, its hemisphere or the face's bit; the loops past
/// the first left out.
#[test]
fn a_face_of_parallels_and_meridians_is_the_sum_of_its_rectangles() {
    for radii in [
        (1.0, 1.0),
        (1.0, 3.0),
        (3.0, 1.0),
        (1.0, 10.0),
        (10.0, 1.0),
        (1.0, 100.0),
        (100.0, 1.0),
    ] {
        for at in places() {
            let s = f64_at(radii, at);
            let boxed = interval_at(radii, at);
            for (face, wide) in pieced(&s).into_iter().zip(pieced(&boxed)) {
                let (name, loops, held, added, taken) = face;
                let sum = |pieces: &[Rectangle]| {
                    pieces.iter().fold([0.0; 2], |sum, &(band, turn)| {
                        let piece = rectangle(&s, band, turn);
                        [sum[0] + piece.area, sum[1] + piece.flux]
                    })
                };
                let (more, less) = (sum(&added), sum(&taken));
                let want = [more[0] - less[0], more[1] - less[1]];
                let slack = rounding(radii, at);
                for (loops, sense, sign) in [
                    (loops.clone(), FaceSense::ALONG, 1.0),
                    (backwards(&loops), FaceSense::AGAINST, -1.0),
                ] {
                    let loops: Vec<&[LoopEdge<f64>]> = loops.iter().map(Vec::as_slice).collect();
                    let got = curved_face_holding(&s.surface(), &loops, &held, sense, band())
                        .unwrap_or_else(|e| panic!("{radii:?} {name}, {sign}: {e}"));
                    let off = [
                        (got.area - want[0]).abs() / slack[0],
                        (got.flux * sign - want[1]).abs() / slack[1],
                    ];
                    assert!(
                        off.iter().all(|&miss| miss <= 32.0),
                        "{radii:?} {name}, {sign}: {off:?}"
                    );
                }
                let loops: Vec<&[LoopEdge<Interval>]> = wide.1.iter().map(Vec::as_slice).collect();
                let got = curved_face_holding(
                    &boxed.surface(),
                    &loops,
                    &wide.2,
                    FaceSense::ALONG,
                    band(),
                )
                .unwrap_or_else(|e| panic!("{radii:?} {name}, boxed: {e}"));
                for (k, (got, want)) in [got.area, got.flux].into_iter().zip(want).enumerate() {
                    let miss = (got.lo() - want).max(want - got.hi()) / slack[k];
                    assert!(miss <= 32.0, "{radii:?} {name}, boxed: {got:?} and {want}");
                }
            }
        }
    }
}

/// Faces whose edges come within `long` of meeting, along the spheroid, or
/// are that far past it where it is positive: a window at its zone's rim, a
/// notch in one loop at its band's other end, and two windows of one height,
/// one beside the other.
fn nearly_met<T: EdgeRule>(s: &Spheroid<T>, polar: f64, long: f64) -> [Vec<Vec<LoopEdge<T>>>; 3] {
    // The angle along the meridian that `long` is at `v`.
    let past = |v: f64| long / v.sin().hypot(polar * v.cos());
    let (top, low) = (At(1.1 + past(1.1)), At(0.4 - past(0.4)));
    let beside = 1.0 - long / 0.8_f64.cos();
    let window = |(lo, hi): (Lat, Lat), (u0, u1): (f64, f64)| {
        s.polygon(&[(u0, lo), (u0, hi), (u1, hi), (u1, lo)])
    };
    let zone = || [s.rim(At(0.4), true), s.rim(At(1.1), false)];
    let two = [(0.3, 1.0), (beside, 1.7)].map(|turn| window((At(0.6), At(0.8)), turn));
    [
        zone()
            .into_iter()
            .chain([window((At(0.7), top), (0.5, 1.4))])
            .collect(),
        vec![s.polygon(&[
            (0.0, At(0.4)),
            (2.0, At(0.4)),
            (2.0, At(1.1)),
            (1.4, At(1.1)),
            (1.4, low),
            (0.5, low),
            (0.5, At(1.1)),
            (0.0, At(1.1)),
        ])],
        zone().into_iter().chain(two).collect(),
    ]
}

/// **A face whose edges meet away from their vertices has no measure**, by
/// either method and at either scalar, though its sums are numbers
/// ([`nearly_met`]). From 12 to a thousand ε past each other they are
/// refused, and as far short the face is measured: in the spheroid's own
/// metres, where a flat one's height is as little as a hundredth of that.
///
/// Mutants: a crossing past the band told as one in it; the question not
/// asked, or by one method; asked of two loops'
/// edges alone; of a height over a plane and not of a distance; an arc
/// halved into one half; two arcs of one circle asked their own circles'
/// planes alone.
#[test]
fn a_face_whose_edges_meet_has_no_measure() {
    fn read<T: EdgeRule>(s: &Spheroid<T>, loops: &[Vec<LoopEdge<T>>]) -> Result<(), PropsError> {
        s.measure(loops, FaceSense::ALONG).map(|_| ())
    }
    for polar in [0.01, 0.1, 1.0, 1.5, 10.0, 100.0] {
        for at in places() {
            let (s, boxed) = (f64_at((1.0, polar), at), interval_at((1.0, polar), at));
            for far in [12.0, 30.0, 300.0, 1000.0] {
                for over in [-1.0, 1.0] {
                    let long = over * far * 1e-9;
                    let faces = nearly_met(&s, polar, long);
                    for (k, (loops, wide)) in faces
                        .iter()
                        .zip(nearly_met(&boxed, polar, long))
                        .enumerate()
                    {
                        let slices: Vec<&[LoopEdge<Interval>]> =
                            wide.iter().map(Vec::as_slice).collect();
                        let mut reads =
                            vec![("closed", read(&s, loops)), ("boxed", read(&boxed, &wide))];
                        // The nearest alone, since it is the row's cost.
                        if far == 12.0 {
                            let run = spheroid_face_rounds::<f64>(
                                &boxed.surface(),
                                &slices,
                                &[],
                                FaceSense::ALONG,
                                geom_core::Point3::origin(),
                                band(),
                                RoundWindow::at(0),
                                &mut |_, _| Ok(true),
                            );
                            reads.push(("quadrature", run.map(|_| ())));
                        }
                        for (how, got) in reads {
                            let name = format!("{polar} face {k} at {long:e}, {how}");
                            let met = match got {
                                Ok(()) => false,
                                Err(PropsError::SphereLoop { what }) => {
                                    assert_eq!(
                                        what,
                                        geom_brep::SphereFaceRead::EdgesApart.key(),
                                        "{name}"
                                    );
                                    true
                                }
                                Err(PropsError::Escalated { cause, .. }) => {
                                    let asked = geom_brep::SphereFaceRead::EdgesApart.erased();
                                    assert_eq!(cause.predicate, asked, "{name}");
                                    // Two windows of one height have
                                    // a corner on each other's edge.
                                    let corner = k == 2;
                                    assert!(corner || far < 1000.0, "{name}: no band's");
                                    true
                                }
                                Err(e) => panic!("{name}: {e}"),
                            };
                            assert_eq!(met, over > 0.0, "{name}");
                        }
                    }
                }
            }
        }
    }
}

/// **A sector from a pole is measured at every turn**, by both methods and
/// from each of its edges first: over half a turn, where the parallel passes
/// a meridian's own circle again, and at half a turn to within any part of
/// the band and past it, where the two meridians go on nearly straight
/// through the pole and their planes tell neither from the other.
///
/// Mutants: two edges asked of one far end alone, either of them; two that go
/// on nearly straight not asked by their pieces.
#[test]
fn a_sector_from_a_pole_is_measured_at_every_turn() {
    let nearly = [0.0, 1e-10, 1e-9, 2e-9, 5e-9, 1e-8, 2e-8, 1e-7, 1e-5];
    let turns = (nearly.iter()).flat_map(|x| [PI + x, PI - x]).chain([5.0]);
    let turns: Vec<f64> = turns.collect();
    for polar in [0.01, 0.1, 1.0, 1.5, 10.0, 100.0] {
        let at = places()[0];
        let (s, boxed) = (f64_at((1.0, polar), at), interval_at((1.0, polar), at));
        for v in [-1.43, -0.3, 0.0, 1.1] {
            let cap = s.measure(&s.face((South, At(v)), None), FaceSense::ALONG);
            let cap = cap.unwrap().area / TAU;
            for (i, &turn) in turns.iter().enumerate() {
                let name = format!("{polar} {v} {turn}");
                let corners = [(turn, At(v)), (0.0, At(v)), (0.0, South), (turn, South)];
                for first in 0..4 {
                    let mut corners = corners;
                    corners.rotate_left(first);
                    let got = s.measure(&[s.polygon(&corners)], FaceSense::ALONG);
                    let got = got.unwrap_or_else(|e| panic!("{name}: {e}")).area;
                    assert!((got - cap * turn).abs() <= 1e-11 * cap, "{name}: {got}");
                }
                let lp = boxed.polygon(&corners);
                let got = boxed.measure(std::slice::from_ref(&lp), FaceSense::ALONG);
                assert!(got.is_ok(), "{name}, boxed: {got:?}");
                // The quadrature asks the same, and is the row's cost.
                if i % 6 == 0 && v == -1.43 {
                    let run = spheroid_face_rounds::<f64>(
                        &boxed.surface(),
                        &[&lp],
                        &[],
                        FaceSense::ALONG,
                        geom_core::Point3::origin(),
                        band(),
                        RoundWindow::at(0),
                        &mut |_, _| Ok(true),
                    );
                    assert!(run.is_ok(), "{name}, by quadrature: {:?}", run.err());
                }
            }
        }
    }
}

/// **A face with an edge aslant refuses by its kind**: a whole cap cut by a
/// plane that is square to no axis.
#[test]
fn a_face_with_an_edge_aslant_refuses_by_its_kind() {
    for radii in [(1.0, 1.0), (1.0, 3.0), (3.0, 1.0)] {
        let s = f64_at(radii, places()[1]);
        let got = s.measure(&[oblique_rim(&s)], FaceSense::ALONG);
        assert!(is_unbuilt(&got), "{radii:?}: {got:?}");
    }
}

/// What a radian's wedge of the cap `latitudes` leaves of its spheroid, and
/// the pole it holds, on the `other` side of the centre.
fn complement(
    s: &Spheroid<f64>,
    latitudes: (Lat, Lat),
    other: f64,
) -> (Vec<LoopEdge<f64>>, geom_core::Point3<f64>) {
    let (lo, hi) = latitudes;
    let wedge = s.polygon(&[(0.0, lo), (1.0, lo), (1.0, hi), (0.0, hi)]);
    let tip = s.centre() + s.at.k * (other * s.radii.1);
    (backwards(&[wedge]).remove(0), tip)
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
        matches!(got, Err(PropsError::NotOneChartBranch { edge: 1, what })
            if what.starts_with("a spheroid meridian arc")),
        "{got:?}"
    );
    let area = s.measure(&[over], FaceSense::ALONG).unwrap().area;
    assert!((area - PI * areas[1][0]).abs() < 1e-14, "{area}");
}

/// **A tip a loop dropped says which side the face is on**: what a wedge
/// leaves of its spheroid holds the far pole, and with no word of it the
/// loop reads as the wedge's own.
///
/// Mutant: the side read without the points the face holds.
#[test]
fn a_held_pole_turns_the_side() {
    use geom_brep::props::MaterialSign::Encoded;
    use geom_core::Sign::{Negative, Positive};
    for radii in [(1.0, 1.0), (1.0, 10.0), (10.0, 1.0)] {
        let s = f64_at(radii, places()[1]);
        for (band_of, other) in [((At(0.2), North), -1.0), ((South, At(0.2)), 1.0)] {
            let (left, tip) = complement(&s, band_of, other);
            let side = |held: &[geom_core::Point3<f64>]| {
                boundary_material_sign_holding(&s.surface(), &[&left], held, band()).unwrap()
            };
            assert_eq!(side(&[]), Encoded(Negative), "{radii:?} {band_of:?}");
            // As near the pole as the band asks, along the axis and across.
            for off in [v3(0.0, 0.0, 0.0), s.at.k * 0.9e-9, s.at.x * 0.9e-9] {
                assert_eq!(side(&[tip + off]), Encoded(Positive), "{radii:?} {off:?}");
            }
        }
    }
}

/// **A seam region of a spheroid's faces reads as its sphere's**: its side,
/// and how many of its faces lie over a point, for faces that tile it and
/// for one of them turned.
///
/// Mutant: `seam_loops` refusing a spheroid.
#[test]
fn a_seam_region_reads_as_its_spheres() {
    let read = |radii: (f64, f64)| {
        let s = f64_at(radii, places()[1]);
        let zone = |u0: f64, turn: f64, (lo, hi): (Lat, Lat)| {
            s.polygon(&[(u0, lo), (u0 + turn, lo), (u0 + turn, hi), (u0, hi)])
        };
        let (all, belt, cap) = ((South, North), (At(-0.3), At(0.5)), (At(0.3), North));
        let regions = [
            (vec![], [zone(0.0, 2.0, all), zone(2.0, TAU - 2.0, all)]),
            (
                vec![zone(0.0, 2.0, belt)],
                [zone(0.0, 1.0, belt), zone(1.0, 1.0, belt)],
            ),
            (
                vec![s.rim(At(0.3), true)],
                [zone(0.0, 3.0, cap), zone(3.0, TAU - 3.0, cap)],
            ),
        ];
        let mut out = Vec::new();
        for (boundary, members) in &regions {
            let boundary: Vec<&[LoopEdge<f64>]> = boundary.iter().map(Vec::as_slice).collect();
            let members: Vec<&[LoopEdge<f64>]> = members.iter().map(Vec::as_slice).collect();
            let loops = seam_loops(&s.surface(), &boundary, &members, band()).unwrap();
            let side = sphere_region_material_sign(&loops, band());
            for bits in [[true, true], [true, false]] {
                let claims = [(bits[0], 0..1), (bits[1], 1..2)];
                let cover = sphere_region_cover(&loops, &claims, band());
                out.push(format!("{side:?} {cover:?}"));
            }
        }
        out
    };
    let sphere = read((1.0, 1.0));
    assert!(sphere.iter().all(|r| !r.contains("Err")), "{sphere:?}");
    for radii in [(1.0, 10.0), (10.0, 1.0), (3.0, 0.5)] {
        assert_eq!(read(radii), sphere, "{radii:?}");
    }
}

const SLENDER: [(f64, f64); 7] = [
    (1.0, 1.0),
    (1.0, 3.0),
    (3.0, 1.0),
    (1.0, 10.0),
    (10.0, 1.0),
    (1.0, 100.0),
    (100.0, 1.0),
];

/// `loops`, each edge's carrier and vertices moved by `by`.
fn moved(edges: &[LoopEdge<f64>], by: Vec3<f64>) -> Vec<LoopEdge<f64>> {
    let edges = edges
        .iter()
        .map(|e| LoopEdge {
            carrier: e.carrier.translated(by).unwrap(),
            ..e.clone()
        })
        .collect();
    stated(edges)
}

/// **An edge is on its spheroid by its distance from it in metres**,
/// however slender the spheroid: a cap whose rim stands `δ` off along the
/// normal, out or in, measures at `0.9 ε`, is in the band at `5 ε` and is
/// off its surface past it; and a lune one of whose meridians stands `0.9
/// ε` off, along the axis, out from it or across, measures.
///
/// Mutants: the stand-off read on the sphere, or grown by `c/a`; the
/// sphere's premises read in the sphere's metres.
#[test]
fn an_edge_is_on_its_spheroid_to_the_band_in_metres() {
    for at in places() {
        for radii in SLENDER {
            let (a, c) = radii;
            let s = f64_at(radii, at);
            for v in [-1.2, -0.4, 0.0, 0.05, 0.7, 1.3, 1.5] {
                // The normal's parts out from the axis and along it.
                let (sin, cos) = v.sin_cos();
                let len = ((cos / a).powi(2) + (sin / c).powi(2)).sqrt();
                let (out, up) = (cos / a / len, sin / c / len);
                let measured = |off: f64| {
                    let centre = s.centre() + at.k * (c * sin + off * up);
                    let rim =
                        Curve3::circle(centre, at.k, Size::fixture(a * cos + off * out), at.x);
                    let rim = stated(vec![edge(rim, 0.0, TAU, 0, 0)]);
                    s.measure(&[rim], FaceSense::ALONG)
                };
                for way in [1.0, -1.0] {
                    let name = format!("{radii:?} at {v}, {way}");
                    let got = measured(way * 0.9e-9);
                    assert!(got.is_ok(), "{name}, in the band: {got:?}");
                    let got = measured(way * 5e-9);
                    assert!(
                        matches!(got, Err(PropsError::Escalated { .. })),
                        "{name}, undecided: {got:?}"
                    );
                    let got = measured(way * 2e-8);
                    assert!(
                        matches!(got, Err(PropsError::OffSurface { .. })),
                        "{name}, off: {got:?}"
                    );
                }
            }
            let lune = s.face((South, North), Some(2.0)).remove(0);
            for by in [at.k, at.x, at.y] {
                let one = moved(&lune, by * 0.9e-9).remove(0);
                let got = s.measure(&[vec![one, lune[1].clone()]], FaceSense::ALONG);
                assert!(got.is_ok(), "{radii:?} a meridian moved {by:?}: {got:?}");
            }
        }
    }
}

/// **A meridian that is no meridian of its spheroid refuses**: a lune of a
/// spheroid a micron taller or wider, and half a spheroid whose one great
/// ellipse is turned a microradian in its own plane.
///
/// Mutants: the section's height, its width, or its turn not asked.
#[test]
fn a_meridian_off_its_spheroid_refuses() {
    for (a, c) in [(1.0, 3.0), (3.0, 1.0)] {
        let s = f64_at((a, c), places()[1]);
        for other in [(a, c + 1e-6), (a + 1e-6, c)] {
            let lune = f64_at(other, s.at).face((South, North), Some(2.0));
            let got = s.measure(&lune, FaceSense::ALONG);
            assert!(is_unbuilt(&got), "{other:?} on {:?}: {got:?}", (a, c));
        }
        let turned = |off: f64| {
            let half = s.face((South, North), Some(PI)).remove(0);
            let edges = half
                .into_iter()
                .map(|e| {
                    let Curve3::Ellipse(ellipse) = e.carrier else {
                        unreachable!()
                    };
                    let frame = ellipse.frame();
                    let (u, v) = (frame.u_ref(), frame.v_ref());
                    // The two arcs' normals are opposite, so one way round.
                    let off = off.copysign(frame.axis().dot(s.at.y));
                    let u = u * off.cos() + v * off.sin();
                    let frame = Frame::new(frame.origin(), frame.axis(), u);
                    let (long, short) = (ellipse.semi_u(), ellipse.semi_v());
                    LoopEdge {
                        carrier: Curve3::Ellipse(Ellipse::new(
                            frame,
                            Size::fixture(long),
                            Size::fixture(short),
                        )),
                        ..e
                    }
                })
                .collect();
            s.measure(&[stated(edges)], FaceSense::ALONG)
        };
        assert!(turned(0.0).is_ok());
        let got = turned(1e-6);
        assert!(is_unbuilt(&got), "{:?} turned: {got:?}", (a, c));
    }
}

/// **A loop is closed, and a face is wide, in its spheroid's metres**: on
/// `(1, 100)` and `(100, 1)`, a wedge whose rim stops `2e-8` m short of its
/// meridian is open; and a belt a tenth of a nanometre high about the
/// equator of `(100, 1)`, ten on its sphere, has no width.
///
/// Mutants: the closure left to the sphere's reader, which reads that gap a
/// hundredth as long; the width read off the sphere's area alone.
#[test]
fn a_gap_and_a_width_are_read_in_metres() {
    for radii in [(1.0, 100.0), (100.0, 1.0)] {
        let s = f64_at(radii, places()[0]);
        let mut wedge = s.face((At(0.2), At(0.6)), Some(1.0)).remove(0);
        wedge[0].t1 -= 2e-8 / (radii.0 * 0.2_f64.cos());
        let got = s.measure(&[stated(wedge)], FaceSense::ALONG);
        assert!(
            matches!(got, Err(PropsError::SphereLoop { .. })),
            "{radii:?}: {got:?}"
        );
    }
    let s = f64_at((100.0, 1.0), places()[0]);
    let belt = |high: f64| {
        s.measure(
            &s.face((At(-high / 2.0), At(high / 2.0)), None),
            FaceSense::ALONG,
        )
    };
    assert!(belt(1e-7).is_ok());
    let got = belt(1e-10);
    assert_eq!(got.unwrap_err(), PropsError::DegenerateFace);
}

/// **A narrow face over a box is measured at `Sym`**: its width is open to
/// the box, and is decided on the sphere's area and one root. Read off the
/// spheroid's own area it is a form that the budget does not decide, and
/// this row is refused as undecided after a minute's work.
#[test]
fn a_narrow_face_over_a_box_has_a_width_at_sym() {
    type S = Sym<Interval>;
    let budget = SymBudget {
        max_terms: 512,
        max_degree: 24,
    };
    let numbers = (1.0, 2.0);
    let got = geom_core::sym::with_session(budget, || {
        let over = |name: &str, x: f64| {
            let (lo, hi) = (x - 1e-6 * x, x + 1e-6 * x);
            let symbol = ParamSymbol::new(test_utils::symbol_id(name));
            S::param_over(symbol, Interval::from_bounds(lo, hi), lo, hi)
        };
        let s = Spheroid::<S> {
            at: places()[0],
            radii: (over("spheroid_a", numbers.0), over("spheroid_c", numbers.1)),
            numbers,
        };
        s.measure(&s.face((At(-0.35), At(0.8)), Some(1e-4)), FaceSense::ALONG)
            .map(|m| m.area.value())
    })
    .0;
    let area = got.unwrap();
    assert!(area.lo() > 0.0, "[{:e}, {:e}]", area.lo(), area.hi());
}
