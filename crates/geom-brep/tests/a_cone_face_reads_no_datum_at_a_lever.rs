//! **A cone face reads no datum at a lever**
//! (`[geom-brep.face-anchored.shape]`). A cone face's flux about the
//! world origin is `a·A⃗ + S(a)`: `A⃗` summed about the face's anchor `a`,
//! and the shape term `S(a) = ∫(x − a)·n dA` read in the face's own frame.
//! The apex, as far off as the cone is nearly a cylinder or the face is
//! small, levers no term, and the area divides by nothing that vanishes
//! with the half angle.
//!
//! The faces here are walls about a metre wide on cones whose apexes
//! stand up to 200 km off: nearly cylindrical ones, small patches of wide
//! cones, nearly flat ones, walls cut by an oblique plane, whole bands,
//! and sectors that hold the apex. Each is read at home and again turned
//! 1.3 rad about `(1, 2, 3)` and moved 600 m. The references are 60-digit
//! readings of each face's stored record
//! (`scripts/oracles/cone_face_mpmath.py`). Read about the apex, the
//! placed walls missed by up to 1.8e-2 of their area, in their flux and in
//! the area itself
//! (`work/nearpoint/a-cone-wall-far-from-its-apex-measures-its-rounding-at-the-apex-lever.md`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::point::{p3, v3};
use crate::shared::topo::edge;
use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};
use geom::{Curve3, Surface};
use geom_brep::FaceSense;
use geom_brep::props::{LoopEdge, curved_face_loops, face_anchor, loop_vector_area};
use geom_core::test_support::RawEnds;
use geom_core::{Band, Interval, Point3, Tol, Vec3};

/// **The band the faces are read in: the default ε's, pinned to the
/// records' scale rather than to the run's ε.** A placed face's apex
/// stands up to 200 km off, so its stored rims and generators round to
/// about `1e-11` off the cone; what these rows measure is the reading's
/// miss against the mpmath reference, which no band moves.
fn band() -> Band {
    Band::linear_at(Tol::witness(), 1e-9).expect("the default ε's linear band")
}

/// Rodrigues: `p` turned by `angle` about the unit `n`.
fn turn(p: Vec3<f64>, n: Vec3<f64>, angle: f64) -> Vec3<f64> {
    let (s, c) = angle.sin_cos();
    p * c + n.cross(p) * s + n * (n.dot(p) * (1.0 - c))
}

/// What bounds a face away from the apex.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Top {
    /// A rim.
    Rim,
    /// A plane section, its plane rising by this much per unit across the
    /// axis towards the face's middle.
    Cut(f64),
}

/// What bounds it towards the apex.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Foot {
    /// A rim one slant below its top.
    Rim,
    /// The apex.
    Apex,
}

/// A face of the cone of half angle `alpha`: `width` round the axis, its
/// middle `radius` from it, a slant long, or down to the apex.
#[derive(Clone, Copy, Debug)]
struct Face {
    alpha: f64,
    radius: f64,
    width: f64,
    top: Top,
    foot: Foot,
    /// On the nappe the stored axis points away from.
    lower: bool,
}

use Foot::Apex;
use Top::Cut;

const fn wall(alpha: f64, radius: f64, width: f64, top: Top) -> Face {
    Face {
        alpha,
        radius,
        width,
        top,
        foot: Foot::Rim,
        lower: false,
    }
}

const fn sector(alpha: f64, radius: f64, width: f64, top: Top) -> Face {
    Face {
        foot: Apex,
        ..wall(alpha, radius, width, top)
    }
}

const fn lower(face: Face) -> Face {
    Face {
        lower: true,
        ..face
    }
}

/// The faces, by what each is for.
const FACES: [Face; 33] = [
    // Nearly cylindrical: the apex 100 m, 1 km, 10 km, 100 km and 200 km off.
    wall(1e-2, 1.0, 1.0, Top::Rim),
    wall(1e-3, 1.0, 1.0, Top::Rim),
    wall(1e-4, 1.0, 1.0, Top::Rim),
    wall(1e-5, 1.0, 1.0, Top::Rim),
    wall(5e-6, 1.0, 1.0, Top::Rim),
    // A metre of a wide cone, the apex 250 m and 17.7 km off.
    wall(FRAC_PI_4, 176.8, 1.0 / 176.8, Top::Rim),
    wall(FRAC_PI_4, 12500.0, 1.0 / 12500.0, Top::Rim),
    // Nearly flat.
    wall(1.5, 1000.0, 1e-3, Top::Rim),
    wall(FRAC_PI_2 - 1e-3, 2.0, 1.0, Top::Rim),
    // Round the axis: half its rim, whose anchor stands near the axis, and
    // the whole of it, two loops.
    wall(0.5, 1.0, PI, Top::Rim),
    wall(1e-3, 1.0, TAU, Top::Rim),
    wall(1e-5, 1.0, TAU, Top::Rim),
    // Down to the apex: a sector, a needle, a nearly flat disc's.
    sector(0.5, 0.5, 1.0, Top::Rim),
    sector(1e-3, 1e-3, 1.0, Top::Rim),
    sector(1.5, 0.5, 5.0, Top::Rim),
    // Cut by an oblique plane, far from the apex and near it.
    wall(1e-3, 1.0, 1.0, Cut(0.5)),
    wall(1e-5, 1.0, 1.0, Cut(0.5)),
    wall(1e-3, 1.0, TAU, Cut(0.25)),
    wall(0.5, 100.0, 0.01, Cut(0.5)),
    wall(1.2, 50.0, 0.02, Cut(0.2)),
    wall(0.5, 1.0, 2.0, Cut(0.5)),
    sector(0.5, 1.0, 1.0, Cut(0.5)),
    // The other nappe.
    lower(wall(1e-3, 1.0, 1.0, Top::Rim)),
    lower(wall(1e-3, 1.0, 1.0, Cut(0.5))),
    // Cut by a plane that falls towards the face's middle, so the arc runs
    // away from the apex round the axis; and by one so steep that it comes
    // most of the way back to the apex, past where the quadrature's bound is
    // proved. The rule still reads that sector, whose integrand is a
    // trigonometric polynomial where the slant is counted from the apex, and
    // misses the wall by 1e-10 of its area.
    sector(0.5, 0.3, 4.5, Cut(-0.4)),
    sector(0.5, 1.0, 4.5, Cut(-1.75)),
    wall(0.5, 1.0, 4.5, Cut(-1.8)),
    // Cut by a plane so nearly along the generator behind the face that the
    // ellipse's far end all but reaches the apex, though its arc does not.
    sector(0.5, 1.0, 4.5, along_a_generator(COT_0_5, 1e-6)),
    sector(0.5, 1.0, 4.5, along_a_generator(COT_0_5, 1e-8)),
    sector(0.5, 1.0, 4.5, along_a_generator(COT_0_5, 1e-12)),
    sector(0.5, 0.3, 4.5, along_a_generator(COT_0_5, 1e-9)),
    sector(1.2, 1.0, 4.5, along_a_generator(COT_1_2, 1e-8)),
    sector(1.2, 1.0, 4.5, along_a_generator(COT_1_2, 1e-10)),
];

/// `cot 0.5` and `cot 1.2`.
const COT_0_5: f64 = 1.830_487_721_712_452;
const COT_1_2: f64 = 0.388_779_569_368_205_2;

/// The cut that rises towards the face's middle by all but `less` of what a
/// generator does.
const fn along_a_generator(cot: f64, less: f64) -> Top {
    Cut(cot * (1.0 - less))
}

/// One record's 60-digit readings: its flux about the world origin, its
/// area and its shape term about its anchor; and what its `f64` shape
/// term, flux and area are held to, and its interval flux's and area's
/// widths, all over its area. A guard is four times what was read, rounded
/// up, and an area's at least [`AREA_MISS`]. A placed record's misses turn
/// on the last places of its pose, so each is also at least twice the worst
/// read over 21 poses, 0.007 rad apart about the row's own.
struct Reading {
    flux: f64,
    area: f64,
    shape: f64,
    shape_miss: f64,
    flux_miss: f64,
    area_miss: f64,
    flux_width: f64,
    area_width: f64,
}

const fn reading(
    [flux, area, shape]: [f64; 3],
    [shape_miss, flux_miss, area_miss]: [f64; 3],
    [flux_width, area_width]: [f64; 2],
) -> Reading {
    Reading {
        flux,
        area,
        shape,
        shape_miss,
        flux_miss,
        area_miss,
        flux_width,
        area_width,
    }
}

/// What an `f64` area may miss by, over itself, on a face of its own size.
const AREA_MISS: f64 = 64.0 * f64::EPSILON;

/// [`FACES`]' readings, at home and placed. A face all but along a
/// generator is a sliver of a metre-long ellipse, some 1e-3 to 1e-6 m², and
/// a placed one's misses are the ellipse's rounding over that. Its widths
/// are not: they are the floor of the closed form's bound, some 1e-14 of
/// the ellipse's size squared, four to five orders over what a home one's
/// `f64` reading misses by
/// (`work/nearpoint/a-sliver-cut-along-a-generator-is-enclosed-to-its-ellipses-size.md`).
#[rustfmt::skip]
// A whole turn of a unit slant has an area a rounding off τ.
#[allow(clippy::approx_constant)]
const READINGS: [[Reading; 2]; 33] = [
    [reading([0.041146865362599844, 1.0, 0.1585210888073975], [3e-16, 3e-16, AREA_MISS], [5e-14, 3e-14]),
     reading([179.99601304366718, 1.0000000000000135, 0.1585210888073883], [5e-14, 2e-13, AREA_MISS], [4e-11, 4e-14])],
    [reading([0.0411489022171344, 1.0, 0.15852893592760256], [3e-16, 3e-16, AREA_MISS], [5e-14, 2e-14]),
     reading([183.6338991519556, 1.0000000000000742, 0.15852893592761552], [5e-14, 3e-13, AREA_MISS], [5e-11, 4e-14])],
    [reading([0.041148922585849214, 0.9999999999999999, 0.1585290143994582], [3e-16, 3e-16, AREA_MISS], [5e-14, 2e-14]),
     reading([183.99687453092983, 0.9999999999999829, 0.15852901439970987], [5e-14, 3e-13, AREA_MISS], [3e-10, 4e-14])],
    [reading([0.041148922789536586, 1.0, 0.15852901518417706], [3e-16, 3e-16, AREA_MISS], [5e-14, 2e-14]),
     reading([184.03316387661906, 1.000000000000008, 0.1585290151863533], [5e-14, 2e-13, AREA_MISS], [2e-9, 4e-14])],
    [reading([0.04114892279107971, 1.0, 0.15852901519012194], [3e-16, 3e-16, AREA_MISS], [5e-14, 2e-14]),
     reading([184.0351799076756, 1.0000000000000338, 0.1585290151936519], [7e-14, 3e-13, AREA_MISS], [4e-9, 4e-14])],
    [reading([0.00016664463104374807, 1.0, 0.0006665777244843605], [3e-16, 3e-16, AREA_MISS], [4e-12, 6e-14]),
     reading([-149.42060520547386, 1.0000000000000167, 0.0006665777244890177], [5e-14, 2e-11, AREA_MISS], [3e-9, 7e-14])],
    [reading([2.3570229086785536e-06, 1.0000000000000002, 9.428090218434025e-06], [3e-16, 3e-16, AREA_MISS], [3e-10, 1e-11]),
     reading([-149.42058865906264, 0.9999999999999464, 9.42809086261817e-06], [4e-14, 9e-10, AREA_MISS], [2e-7, 1e-11])],
    [reading([2.947383354499172e-06, 1.00000000000007, 1.1789533005345647e-05], [3e-16, 3e-16, AREA_MISS], [3e-12, 2e-14]),
     reading([-388.6208773276097, 1.00000000000007, 1.178953302726826e-05], [1e-13, 7e-11, AREA_MISS], [2e-8, 2e-14])],
    [reading([0.00016459566373375415, 2.0000000000000004, 0.000634115955082378], [3e-16, 3e-16, AREA_MISS], [2e-16, 2e-14]),
     reading([-806.0411017295662, 2.0000000000000004, 0.000634115955143469], [8e-14, 5e-13, AREA_MISS], [4e-11, 2e-14])],
    [reading([1.0018418055725595, 3.141592653589793, 2.7570069293533046], [3e-16, 3e-16, AREA_MISS], [4e-14, 2e-14]),
     reading([-269.4865404339848, 3.1415926535898935, 2.7570069293533717], [3e-14, 3e-13, AREA_MISS], [2e-11, 4e-14])],
    [reading([6.2831821655871956, 6.283185307179587, 6.2831821655871956], [3e-16, 3e-16, AREA_MISS], [8e-14, 3e-14]),
     reading([3.7497719192735626, 6.2831853071800525, 6.283182165587661], [1e-15, 1e-13, AREA_MISS], [4e-11, 4e-14])],
    [reading([6.283185306865427, 6.283185307179586, 6.283185306865428], [8e-16, 6e-16, AREA_MISS], [8e-14, 3e-14]),
     reading([6.257851200180687, 6.283185307179637, 6.283185306865478], [7e-16, 1e-13, AREA_MISS], [3e-9, 4e-14])],
    [reading([0.010303660274329513, 0.5706568976922114, 0.039151073483193154], [3e-16, 3e-16, AREA_MISS], [4e-14, 2e-14]),
     reading([-18.156542043828193, 0.5706568976922163, 0.03915107348319213], [3e-14, 2e-13, AREA_MISS], [2e-11, 4e-14])],
    [reading([4.629251756608284e-08, 0.0011250000625000107, 1.783450529185543e-07], [3e-16, 3e-16, AREA_MISS], [9e-17, 3e-14]),
     reading([0.2065419017980201, 0.001125000062500081, 1.7834505290930665e-07], [4e-14, 2e-11, AREA_MISS], [5e-10, 4e-14])],
    [reading([0.06725448548145332, 2.5000039317817375, 0.14033011219422134], [3e-16, 3e-16, AREA_MISS], [9e-15, 2e-14]),
     reading([-997.2976957261858, 2.5000039317817375, 0.1403301121941401], [9e-14, 3e-13, AREA_MISS], [2e-11, 2e-14])],
    [reading([0.039575000169785865, 0.9789458313392401, 0.15445767433067967], [3e-16, 3e-16, AREA_MISS], [6e-14, 2e-13]),
     reading([179.9027051059973, 0.978945831339276, 0.15445767433069882], [3e-14, 4e-13, AREA_MISS], [5e-11, 3e-11])],
    [reading([0.039631681069546676, 0.9794207405669084, 0.15467712271029774], [3e-16, 3e-16, AREA_MISS], [6e-14, 2e-13]),
     reading([180.3738770101099, 0.9794207405690236, 0.15467712271292183], [2e-12, 2e-12, AREA_MISS], [2e-9, 3e-9])],
    [reading([3.925515079098694, 4.711308223326562, 5.495722038141891], [1e-15, 8e-16, AREA_MISS], [4e-13, 2e-13]),
     reading([152.81301987126108, 4.711308223327063, 5.4957220381423975], [9e-15, 2e-13, AREA_MISS], [1e-10, 3e-11])],
    [reading([0.0001576802096498146, 0.7554418469395043, 0.000630789566131658], [3e-16, 3e-16, AREA_MISS], [4e-12, 6e-13]),
     reading([-18.814757029332014, 0.7554418469395121, 0.0006307895661282717], [7e-15, 1e-11, 2e-14], [2e-9, 2e-12])],
    [reading([5.4792920663368344e-05, 0.5660687729832209, 0.00021920945872300998], [3e-16, 3e-16, AREA_MISS], [8e-13, 7e-13]),
     reading([-173.36949155088612, 0.5660687729832314, 0.00021920945873858596], [8e-14, 4e-12, 2e-14], [5e-10, 1e-12])],
    [reading([0.1103007529332446, 1.3957937682624237, 0.4082511920081234], [4e-16, 3e-16, AREA_MISS], [8e-14, 2e-13]),
     reading([-55.81841283512373, 1.3957937682623986, 0.40825119200811305], [4e-14, 2e-13, AREA_MISS], [3e-11, 3e-13])],
    [reading([0.024967986567136096, 1.200388613976022, 0.07949935930079957], [3e-16, 3e-16, AREA_MISS], [8e-14, 2e-13]),
     reading([-34.66240146003118, 1.2003886139759854, 0.07949935930079549], [2e-14, 4e-13, AREA_MISS], [3e-11, 2e-13])],
    [reading([0.0411489022171344, 1.0, 0.15852893592760256], [3e-16, 3e-16, AREA_MISS], [5e-14, 2e-14]),
     reading([183.6338991519556, 1.0000000000000742, 0.15852893592761552], [5e-14, 3e-13, AREA_MISS], [5e-11, 4e-14])],
    [reading([0.039575000169785865, 0.9789458313392401, 0.15445767433067967], [3e-16, 3e-16, AREA_MISS], [6e-14, 2e-13]),
     reading([179.9027051059973, 0.978945831339276, 0.15445767433069882], [3e-14, 4e-13, AREA_MISS], [5e-11, 3e-11])],
    [reading([0.458430209431899, 2.019309111489092, 1.0230384892387652], [5e-16, 4e-16, AREA_MISS], [3e-13, 2e-13]),
     reading([-343.06396484178396, 2.0193091114893873, 1.0230384892389595], [3e-13, 7e-13, 6e-13], [3e-11, 6e-12])],
    [reading([1228.6099111705134, 732.3683268689914, 1889.349899151664], [3e-14, 4e-14, AREA_MISS], [4e-10, 1e-12]),
     reading([-252772.01038502558, 732.3683268689904, 1889.3498991516387], [2e-13, 1e-12, 3e-14], [2e-9, 3e-12])],
    [reading([5377.764281321275, 3115.0346337983706, 6043.867323855438], [4e-14, 6e-14, AREA_MISS], [2e-9, 2e-12]),
     reading([-1104154.5894482767, 3115.0346337983638, 6043.867323855223], [2e-13, 2e-12, AREA_MISS], [4e-9, 5e-12])],
    [reading([1.464031817067493e-09, 0.0034319628173731685, 2.2513804756603977e-09], [3e-16, 6e-16, AREA_MISS], [5e-11, 2e-13]),
     reading([-0.08547482596066944, 0.0034319628173730744, 2.2513804575567874e-09], [7e-15, 2e-11, 7e-12], [2e-9, 6e-12])],
    [reading([1.4640307524404352e-12, 0.0003431961153643151, 2.2513788250206684e-12], [3e-16, 4e-16, AREA_MISS], [1e-9, 2e-9]),
     reading([-0.00854745078471307, 0.00034319611536431525, 2.251378863429161e-12], [1e-14, 2e-10, 2e-10], [2e-8, 3e-9])],
    [reading([1.4642534726035847e-18, 3.432113673542569e-06, 2.2515434443557284e-18], [3e-16, 3e-16, AREA_MISS], [9e-8, 1e-7]),
     reading([-8.547830362713102e-05, 3.432113673542547e-06, 2.2469041839866987e-18], [9e-15, 2e-8, 8e-9], [2e-6, 4e-7])],
    [reading([2.632417326274253e-15, 2.056958905331526e-05, 5.874534189813448e-15], [3e-16, 3e-16, AREA_MISS], [2e-9, 4e-9]),
     reading([-0.0005122946824041236, 2.0569589053315568e-05, 5.87459340092986e-15], [1e-14, 3e-10, 7e-10], [4e-8, 2e-8])],
    [reading([4.348346649317293e-13, 0.00024686911704420634, 7.907536689709954e-13], [3e-16, 3e-16, AREA_MISS], [4e-10, 2e-14]),
     reading([-0.07560836598774735, 0.00024686911704420575, 7.907569639239424e-13], [6e-14, 2e-11, 2e-10], [6e-9, 3e-11])],
    [reading([4.3483230006317606e-16, 2.4686858253084142e-05, 7.907488746938202e-16], [3e-16, 3e-16, AREA_MISS], [4e-9, 2e-14]),
     reading([-0.0075608202200687915, 2.4686858253084155e-05, 7.906120120057144e-16], [7e-14, 2e-10, 6e-10], [3e-8, 3e-10])],
];

/// `face`'s record: at home, its middle on the world origin, its axis
/// along `z`; placed, turned 1.3 rad about `(1, 2, 3)` and moved 600 m
/// along `x`.
fn record(face: Face, placed: bool) -> (Surface<f64>, Vec<Vec<LoopEdge<f64>>>) {
    let (at, about, angle) = if placed {
        (v3(600.0, 0.0, 0.0), v3(1.0, 2.0, 3.0), 1.3)
    } else {
        (v3(0.0, 0.0, 0.0), v3(0.0, 0.0, 1.0), 0.0)
    };
    let n = about / about.norm();
    // `k` from the apex into the face.
    let k = turn(v3(0.0, 0.0, 1.0), n, angle);
    let x = turn(v3(1.0, 0.0, 0.0), n, angle);
    let y = k.cross(x);
    let (s, c) = face.alpha.sin_cos();
    let middle = face.radius / s;
    // The foot of the face's middle on the axis.
    let o = p3(0.0, 0.0, 0.0) + at - x * face.radius;
    let apex = o - k * (middle * c);
    let stored = if face.lower { -k } else { k };
    let surface = Surface::Cone {
        frame: geom::Frame::new(apex, stored, x),
        slope: geom::ConeSlope::fixture_half_angle(face.alpha),
    };
    let half = 0.5 * face.width;
    let whole = face.width == TAU;
    let rim = |w: f64, from: f64, to: f64, a: u32, b: u32| {
        edge(
            Curve3::circle(
                o + k * (w * c),
                k,
                geom_core::Size::fixture(face.radius + w * s),
                x,
            ),
            from,
            to,
            a,
            b,
        )
    };
    let generator = |u: f64, from: f64, to: f64, a: u32, b: u32| {
        let e = x * u.cos() + y * u.sin();
        edge(
            Curve3::line(o + e * face.radius, geom::stated_direction(k * c + e * s)),
            from,
            to,
            a,
            b,
        )
    };
    // The top at half a slant past the middle, and its ends' azimuths and
    // slants past it.
    let (top, ends) = match face.top {
        Top::Rim => (rim(0.5, half, -half, 2, 3), [(half, 0.5), (-half, 0.5)]),
        Cut(slope) => {
            // Across the axis through the point at half a slant on the
            // middle generator: the plane `z = z₀ + slope·ξ` off the axis.
            let (reach, tan) = (face.radius + 0.5 * s, s / c);
            let radius = reach * (1.0 - tan * slope);
            let flat = 1.0 - (tan * slope).powi(2);
            let (along, across) = (radius / flat, radius / flat.sqrt());
            let centre = tan * slope * radius / flat;
            let lean = (1.0 + slope * slope).sqrt();
            let u_ref = (x + k * slope) / lean;
            let height = 0.5 * c + slope * (centre - reach);
            let carrier = Curve3::ellipse(
                o + x * centre + k * height,
                (k - x * slope) / lean,
                geom_core::Size::fixture(along * lean),
                geom_core::Size::fixture(across),
                u_ref,
            )
            .unwrap();
            let at = |t: f64| {
                let (xi, eta) = (centre + along * t.cos(), across * t.sin());
                let z = 0.5 * c + slope * (xi - reach);
                (eta.atan2(xi), z / c)
            };
            (edge(carrier, half, -half, 2, 3), [at(half), at(-half)])
        }
    };
    if whole {
        let close = |mut e: LoopEdge<f64>, tag: u32| {
            (e.start, e.end) = (tag, tag);
            vec![e]
        };
        return (
            surface,
            vec![close(rim(-0.5, -PI, PI, 0, 0), 0), close(top, 1)],
        );
    }
    let [(u1, w1), (u0, w0)] = ends;
    let edges = if face.foot == Apex {
        vec![
            generator(u1, -middle, w1, 0, 2),
            top,
            generator(u0, w0, -middle, 3, 0),
        ]
    } else {
        vec![
            rim(-0.5, u0, u1, 0, 1),
            generator(u1, -0.5, w1, 1, 2),
            top,
            generator(u0, w0, -0.5, 3, 0),
        ]
    };
    (surface, vec![edges])
}

fn slices(loops: &[Vec<LoopEdge<f64>>]) -> Vec<&[LoopEdge<f64>]> {
    loops.iter().map(Vec::as_slice).collect()
}

/// A face's `f64` reading: its shape term (its flux less `a·A⃗`, both
/// summed as the face sums them), its flux and its area.
fn read(surface: &Surface<f64>, loops: &[Vec<LoopEdge<f64>>]) -> (f64, f64, f64) {
    let f = curved_face_loops(surface, &slices(loops), FaceSense::ALONG, band()).unwrap();
    let anchor = face_anchor(loops.iter().flatten().map(LoopEdge::traversal_start)).unwrap();
    let va = loops.iter().fold(v3(0.0, 0.0, 0.0), |va, lp| {
        va + loop_vector_area(lp, anchor.lever).unwrap()
    });
    let lever = anchor.from(Point3::origin()).dot(va);
    (f.flux - lever, f.flux, f.area)
}

/// A record's interval reading: its carriers lifted, its spans stated.
fn interval_read(
    surface: &Surface<f64>,
    loops: &[Vec<LoopEdge<f64>>],
) -> geom_brep::props::FaceContribution<Interval> {
    let isurf = surface.fixture_at(geom_core::lift::Embed);
    let iloops: Vec<Vec<LoopEdge<Interval>>> = loops
        .iter()
        .map(|lp| {
            lp.iter()
                .map(geom_core::scalar_map::Reads::read_brackets)
                .collect()
        })
        .collect();
    let slices: Vec<&[LoopEdge<Interval>]> = iloops.iter().map(Vec::as_slice).collect();
    curved_face_loops(&isurf, &slices, FaceSense::ALONG, band()).unwrap()
}

/// Every face with its record's readings, at home and placed.
fn cases() -> impl Iterator<Item = (String, Face, bool, &'static Reading)> {
    FACES.iter().zip(&READINGS).flat_map(|(face, readings)| {
        [false, true]
            .into_iter()
            .zip(readings)
            .map(move |(placed, r)| {
                let how = if placed {
                    "turned and moved"
                } else {
                    "at home"
                };
                (format!("{face:?}, {how}"), *face, placed, r)
            })
    })
}

/// **A cone face reads its shape term, its flux and its area to its own
/// digits**, at home and placed, wherever its apex stands: a wall of a
/// metre within `3e-13` of its area, where the apex form missed by up to
/// 1.8e-2 of it. A placed flux is levered by the 600 m to the origin, and a
/// small patch's by its record's rounding off its own cone.
#[test]
fn a_cone_face_reads_its_shape_term_flux_and_area() {
    let mut wrong = Vec::new();
    for (what, face, placed, want) in cases() {
        let (surface, loops) = record(face, placed);
        let (shape, flux, area) = read(&surface, &loops);
        for (name, got, want_at, allowed) in [
            ("shape term", shape, want.shape, want.shape_miss),
            ("flux", flux, want.flux, want.flux_miss),
            ("area", area, want.area, want.area_miss),
        ] {
            let miss = (got - want_at).abs() / want.area;
            if miss > allowed {
                wrong.push(format!(
                    "{what}: {name} {got:e} misses {want_at:e} by {miss:.1e}"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// **At `Interval` a cone face encloses its readings**, and no wider
/// than its guards. The reading's own reference is the record's, whose
/// rims, rulings and cone part by its rounding, so the flux enclosed is
/// the reference's to within that.
#[test]
fn an_interval_cone_face_encloses_its_readings() {
    let mut wrong = Vec::new();
    for (what, face, placed, want) in cases() {
        let (surface, loops) = record(face, placed);
        let got = interval_read(&surface, &loops);
        for (name, got, want_at, width) in [
            ("flux", got.flux, want.flux, want.flux_width),
            ("area", got.area, want.area, want.area_width),
        ] {
            let (lo, hi) = (got.lo(), got.hi());
            if !(lo <= want_at && want_at <= hi) {
                wrong.push(format!(
                    "{what}: {name} [{lo:e}, {hi:e}] misses {want_at:e}"
                ));
            }
            if hi - lo > width * want.area {
                wrong.push(format!("{what}: {name} {:.1e} wide", (hi - lo) / want.area));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// **The records' stored values, for `scripts/oracles/cone_face_mpmath.py`**:
/// one `CONEDUMP` JSON line per record, with the reading's `f64` flux,
/// area and shape term and its interval flux and area, which the oracle
/// meets with its 60-digit readings.
#[test]
#[ignore = "an oracle dump: cargo nextest run -p geom-brep --run-ignored only -E 'test(dump_for_the_mpmath_oracle)' --no-capture"]
#[allow(clippy::disallowed_methods)]
fn dump_for_the_mpmath_oracle() {
    let v = |p: Vec3<f64>| format!("[{:?},{:?},{:?}]", p.x, p.y, p.z);
    let o = Point3::origin();
    for (i, face) in FACES.iter().enumerate() {
        for placed in [false, true] {
            let (surface, loops) = record(*face, placed);
            let Surface::Cone { frame, slope } = &surface else {
                unreachable!("a cone")
            };
            let edges: Vec<Vec<String>> = loops
                .iter()
                .map(|lp| {
                    lp.iter()
                        .map(|e| {
                            let kind = match &e.carrier {
                                Curve3::Line(l) => format!(
                                    "\"kind\":\"line\",\"o\":{},\"dir\":{}",
                                    v(l.origin - o),
                                    v(l.dir.get())
                                ),
                                Curve3::Circle(c) => format!(
                                    "\"kind\":\"conic\",\"o\":{},\"k\":{},\"x\":{},\"a\":{:?},\"b\":{:?}",
                                    v(c.frame().origin() - o),
                                    v(c.axis()),
                                    v(c.frame().u_ref()),
                                    c.radius(),
                                    c.radius()
                                ),
                                Curve3::Ellipse(c) => format!(
                                    "\"kind\":\"conic\",\"o\":{},\"k\":{},\"x\":{},\"a\":{:?},\"b\":{:?}",
                                    v(c.frame().origin() - o),
                                    v(c.axis()),
                                    v(c.frame().u_ref()),
                                    c.semi_u(),
                                    c.semi_v()
                                ),
                                _ => unreachable!("a line or a conic"),
                            };
                            format!(
                                "{{{kind},\"t0\":{:?},\"t1\":{:?},\"forward\":{}}}",
                                e.t0, e.t1, e.forward
                            )
                        })
                        .collect()
                })
                .collect();
            let loops_json: Vec<String> =
                edges.iter().map(|l| format!("[{}]", l.join(","))).collect();
            let anchor =
                face_anchor(loops.iter().flatten().map(LoopEdge::traversal_start)).unwrap();
            let (shape, flux, area) = read(&surface, &loops);
            let i_read = interval_read(&surface, &loops);
            println!(
                "CONEDUMP {{\"case\":{i},\"name\":{:?},\"placed\":{placed},\"apex\":{},\"k\":{},\"slope\":{:?},\"loops\":[{}],\"lever\":{},\"offset\":{},\"flux\":{flux:?},\"area\":{area:?},\"shape\":{shape:?},\"iflux\":[{:?},{:?}],\"iarea\":[{:?},{:?}]}}",
                format!("{face:?}"),
                v(frame.origin() - o),
                v(frame.axis()),
                slope.get(),
                loops_json.join(","),
                v(anchor.lever - o),
                v(anchor.offset),
                i_read.flux.lo(),
                i_read.flux.hi(),
                i_read.area.lo(),
                i_read.area.hi()
            );
        }
    }
}
