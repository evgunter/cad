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
//! 1.3 rad about `(1, 2, 3)` and moved 600 m. The references are 50-digit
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

/// One record's 50-digit readings: its flux about the world origin, its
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
///
/// A face's area is its cone's out to its boundary's feet, so a ruling sweeps
/// the area its rounding turns it by. An enclosure's axis is an ulp wide
/// where the face is turned, and it is that ulp at the apex's distance: some
/// 2e-12 of a wall's area at 100 m and 4e-10 at 200 km, and 3e-9 of a
/// needle's, a millimetre across at its rim
/// (`work/nearpoint/a-placed-ellipse-cuts-interval-area-is-an-ulp-of-its-axis-at-the-apexs-distance.md`).
///
/// The wall whose cut climbs all but along a generator, out to tens of metres
/// from a foot of one, reads its shape term at home to 5.4e-14 of its area,
/// which is 130 ulps of the term, and its flux, off the same sums, to 2.9e-15.
#[rustfmt::skip]
// A whole turn of a unit slant has an area a rounding off τ.
#[allow(clippy::approx_constant)]
const READINGS: [[Reading; 2]; 33] = [
    [reading([0.041146865362599955, 1.0, 0.1585210888073976], [3e-16, 3e-16, AREA_MISS], [5e-14, 3e-14]),
     reading([179.99601304366715, 1.0000000000000424, 0.15852108880736063], [5e-14, 2e-13, AREA_MISS], [4e-11, 8e-12])],
    [reading([0.04114890221713455, 1.0, 0.15852893592760273], [3e-16, 3e-16, AREA_MISS], [5e-14, 2e-14]),
     reading([183.6338991519556, 1.0000000000001246, 0.15852893592763018], [5e-14, 3e-13, AREA_MISS], [5e-11, 2e-11])],
    [reading([0.041148922585848895, 0.9999999999999999, 0.15852901439945788], [3e-16, 3e-16, AREA_MISS], [5e-14, 2e-14]),
     reading([183.9968745309304, 1.0000000000002864, 0.15852901440023043], [5e-14, 3e-13, AREA_MISS], [3e-10, 1e-10])],
    [reading([0.04114892278953664, 1.0, 0.1585290151841771], [3e-16, 3e-16, AREA_MISS], [5e-14, 2e-14]),
     reading([184.03316387662346, 1.000000000002232, 0.15852901519071533], [5e-14, 2e-13, AREA_MISS], [2e-9, 1e-9])],
    [reading([0.04114892279107984, 1.0, 0.15852901519012205], [3e-16, 3e-16, AREA_MISS], [5e-14, 2e-14]),
     reading([184.0351799076827, 1.0000000000036076, 0.15852901520071355], [7e-14, 3e-13, AREA_MISS], [4e-9, 2e-9])],
    [reading([0.00016664463107215135, 1.0000000000000042, 0.0006665777245127638], [3e-16, 3e-16, AREA_MISS], [4e-12, 6e-14]),
     reading([-149.4206052054769, 1.0000000000000477, 0.0006665777245140375], [5e-14, 2e-11, AREA_MISS], [3e-9, 3e-11])],
    [reading([2.3570233408320693e-06, 0.9999999999987983, 9.428090650587543e-06], [3e-16, 3e-16, AREA_MISS], [3e-10, 1e-11]),
     reading([-149.42058865880364, 0.9999999999993328, 9.428090559739412e-06], [4e-14, 9e-10, 2e-12], [2e-7, 2e-9])],
    [reading([2.947383324543991e-06, 1.0000000000000695, 1.1789532975390465e-05], [3e-16, 3e-16, AREA_MISS], [3e-12, 2e-14]),
     reading([-388.6208773276311, 1.0000000000000542, 1.1789533014736953e-05], [1e-13, 7e-11, 2e-13], [2e-8, 6e-11])],
    [reading([0.00016459566373375304, 2.0000000000000004, 0.0006341159550823769], [3e-16, 3e-16, AREA_MISS], [2e-16, 2e-14]),
     reading([-806.041101729566, 2.000000000000025, 0.0006341159553227965], [8e-14, 5e-13, AREA_MISS], [4e-11, 4e-12])],
    [reading([1.0018418055725593, 3.141592653589793, 2.7570069293533046], [3e-16, 3e-16, AREA_MISS], [4e-14, 2e-14]),
     reading([-269.4865404339849, 3.141592653589913, 2.75700692935338], [3e-14, 3e-13, AREA_MISS], [2e-11, 2e-12])],
    [reading([6.283182165587196, 6.283185307179587, 6.283182165587196], [3e-16, 3e-16, AREA_MISS], [8e-14, 3e-14]),
     reading([3.74977191927354, 6.2831853071800525, 6.283182165587661], [1e-15, 1e-13, AREA_MISS], [4e-11, 5e-13])],
    [reading([6.283185306865428, 6.283185307179586, 6.283185306865428], [8e-16, 6e-16, AREA_MISS], [8e-14, 3e-14]),
     reading([6.2578512001806645, 6.283185307179637, 6.283185306865479], [7e-16, 1e-13, AREA_MISS], [3e-9, 5e-13])],
    [reading([0.010303660274329494, 0.5706568976922114, 0.03915107348319313], [3e-16, 3e-16, AREA_MISS], [4e-14, 2e-14]),
     reading([-18.156542043828146, 0.5706568976922244, 0.03915107348319217], [3e-14, 2e-13, AREA_MISS], [2e-11, 3e-11])],
    [reading([4.629251756608261e-08, 0.0011250000625000105, 1.7834505291855408e-07], [3e-16, 3e-16, AREA_MISS], [4e-14, 3e-14]),
     reading([0.2065419017980212, 0.0011250000624455376, 1.7834505287757786e-07], [4e-14, 2e-11, 4e-13], [5e-10, 2e-8])],
    [reading([0.06725448548145324, 2.500003931781737, 0.14033011219422126], [3e-16, 3e-16, AREA_MISS], [9e-15, 2e-14]),
     reading([-997.297695726186, 2.5000039317816776, 0.14033011219386868], [9e-14, 3e-13, AREA_MISS], [2e-11, 4e-12])],
    [reading([0.03957500016978607, 0.9789458313392402, 0.15445767433067986], [3e-16, 3e-16, AREA_MISS], [6e-14, 2e-13]),
     reading([179.9027051059973, 0.9789458313392916, 0.15445767433071605], [3e-14, 4e-13, AREA_MISS], [5e-11, 3e-11])],
    [reading([0.03963168106954676, 0.9794207405669083, 0.15467712271029782], [3e-16, 3e-16, AREA_MISS], [6e-14, 2e-13]),
     reading([180.37387701011372, 0.9794207405689747, 0.15467712271670464], [2e-12, 2e-12, AREA_MISS], [2e-9, 3e-9])],
    [reading([3.9255150790986946, 4.711308223326562, 5.495722038141892], [1e-15, 8e-16, AREA_MISS], [4e-13, 2e-13]),
     reading([152.81301987126105, 4.711308223327063, 5.495722038142384], [9e-15, 2e-13, AREA_MISS], [1e-10, 3e-11])],
    [reading([0.00015768020965606513, 0.7554418469395048, 0.0006307895661379088], [2e-14, 2e-14, AREA_MISS], [4e-12, 6e-13]),
     reading([-18.814757029330856, 0.7554418469394791, 0.0006307895661175606], [7e-15, 1e-11, 2e-14], [2e-9, 3e-11])],
    [reading([5.479292066477337e-05, 0.5660687729832204, 0.000219209458724415], [2e-15, 2e-15, AREA_MISS], [8e-13, 7e-13]),
     reading([-173.36949155088644, 0.566068772983173, 0.0002192094587795256], [8e-14, 4e-12, 2e-14], [5e-10, 2e-11])],
    [reading([0.11030075293324461, 1.3957937682624237, 0.4082511920081234], [4e-16, 3e-16, AREA_MISS], [8e-14, 2e-13]),
     reading([-55.81841283512372, 1.3957937682624049, 0.40825119200809507], [4e-14, 2e-13, AREA_MISS], [3e-11, 4e-12])],
    [reading([0.02496798656713611, 1.2003886139760223, 0.07949935930079957], [3e-16, 3e-16, AREA_MISS], [5e-13, 2e-13]),
     reading([-34.662401460031184, 1.2003886139759468, 0.07949935930078787], [2e-14, 4e-13, AREA_MISS], [3e-11, 3e-11])],
    [reading([0.04114890221713455, 1.0, 0.15852893592760273], [3e-16, 3e-16, AREA_MISS], [5e-14, 2e-14]),
     reading([183.6338991519556, 1.0000000000001246, 0.15852893592763018], [5e-14, 3e-13, AREA_MISS], [5e-11, 2e-11])],
    [reading([0.03957500016978607, 0.9789458313392402, 0.15445767433067986], [3e-16, 3e-16, AREA_MISS], [6e-14, 2e-13]),
     reading([179.9027051059973, 0.9789458313392916, 0.15445767433071605], [3e-14, 4e-13, AREA_MISS], [5e-11, 3e-11])],
    [reading([0.45843020943189905, 2.019309111489092, 1.0230384892387652], [5e-16, 4e-16, AREA_MISS], [3e-13, 5e-12]),
     reading([-343.063964841784, 2.0193091114892985, 1.0230384892389952], [3e-13, 7e-13, 6e-13], [3e-11, 6e-12])],
    [reading([1228.609911170537, 732.3683268689923, 1889.349899151662], [3e-14, 4e-14, AREA_MISS], [4e-10, 1e-12]),
     reading([-252772.01038502576, 732.3683268689931, 1889.3498991516333], [2e-13, 1e-12, 3e-14], [2e-9, 3e-12])],
    [reading([5377.764281321425, 3115.0346337983733, 6043.86732385544], [2.2e-13, 6e-14, AREA_MISS], [2e-9, 2e-12]),
     reading([-1104154.5894482771, 3115.0346337983683, 6043.867323855073], [2e-13, 2e-12, AREA_MISS], [4e-9, 5e-12])],
    [reading([1.46403181723641e-09, 0.0034319628173731685, 2.2513804758500144e-09], [3e-16, 6e-16, AREA_MISS], [5e-11, 2e-13]),
     reading([-0.08547482596067506, 0.0034319628173636305, 2.2513804267140066e-09], [7e-15, 2e-11, 7e-12], [2e-9, 2e-9])],
    [reading([1.4640307281593194e-12, 0.0003431961153643151, 2.251378802298824e-12], [3e-16, 4e-16, AREA_MISS], [1e-9, 2e-9]),
     reading([-0.00854745078470721, 0.00034319611538125326, 2.2513788570260032e-12], [1e-14, 2e-10, 2e-10], [2e-8, 2e-8])],
    [reading([1.4640700047882341e-18, 3.432113673542569e-06, 2.2513371536846672e-18], [3e-16, 3e-16, AREA_MISS], [9e-8, 1e-7]),
     reading([-8.54783036271822e-05, 3.432113681116885e-06, 2.2387690722393247e-18], [9e-15, 2e-8, 8e-9], [2e-6, 4e-7])],
    [reading([2.632415189360632e-15, 2.0569589053315263e-05, 5.874531743708957e-15], [3e-16, 3e-16, AREA_MISS], [2e-9, 4e-9]),
     reading([-0.0005122946824030428, 2.0569589043643532e-05, 5.87463789976229e-15], [1e-14, 3e-10, 7e-10], [4e-8, 2e-7])],
    [reading([4.34834685657726e-13, 0.00024686911704420634, 7.907536853227206e-13], [3e-16, 3e-16, AREA_MISS], [4e-10, 2e-14]),
     reading([-0.07560836598774771, 0.0002468691170369782, 7.907523069047183e-13], [3e-12, 2e-11, 2e-10], [6e-9, 2e-8])],
    [reading([4.3483648224724223e-16, 2.4686858253084142e-05, 7.907529807845534e-16], [3e-16, 3e-16, AREA_MISS], [4e-9, 2e-14]),
     reading([-0.007560820220069622, 2.4686858256836698e-05, 7.907526471546583e-16], [7e-14, 2e-10, 6e-10], [3e-8, 2e-7])],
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
    let surface = Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(apex, stored, x),
        geom::ConeSlope::fixture_half_angle(face.alpha),
    ));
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
/// meets with its 50-digit readings.
#[test]
#[ignore = "an oracle dump: cargo nextest run -p geom-brep --run-ignored only -E 'test(dump_for_the_mpmath_oracle)' --no-capture"]
#[allow(clippy::disallowed_methods)]
fn dump_for_the_mpmath_oracle() {
    let v = |p: Vec3<f64>| format!("[{:?},{:?},{:?}]", p.x, p.y, p.z);
    let o = Point3::origin();
    for (i, face) in FACES.iter().enumerate() {
        for placed in [false, true] {
            let (surface, loops) = record(*face, placed);
            let Surface::Cone(cone) = &surface else {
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
                v(cone.apex() - o),
                v(cone.axis()),
                cone.slope().get(),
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
