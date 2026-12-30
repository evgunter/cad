//! **What the boolean hands a spline pair's reading as known**: the rows
//! and corners two spline faces share, read off their edges.
//!
//! - **A shared row** is an edge of either face whose image on its own
//!   wall ([`crate::pcurves::pcurve_of`]) is an iso row on a side of its
//!   chart ([`geom_brep::is_side_row`]), and which runs along a side of
//!   the other wall too, over the whole of it or part. Each face's edges
//!   are asked: a side two solids share may be an edge of either, or part
//!   of it one's and part the other's, as where a wall was cut across. An
//!   edge that both have is one row. Where an edge runs along the other
//!   wall's side for a stretch only, and past its end, as where one round
//!   loft stands turned on another, neither edge is the shared run: an
//!   edge that shows no row as a whole is cut at the ends of the other
//!   face's edges that stand on it, and each run is asked as an edge is.
//!   An arc or a line may run along part of a side
//!   ([`crate::pcurves::side_image_of`]).
//!   The other wall's image is the topology's where it has one: across
//!   the edge stands a face that the operation settled one carrier with
//!   the other face, so the edge's image there is a row of that carrier.
//!   Where it has none, or that image does not certify on the other
//!   wall's own chart, the side pick shows it, stated on the same carrier
//!   parameter ([`crate::pcurves::side_image_of`]). Each image is
//!   certified on its own wall ([`geom_brep::certify_side_row`]), so
//!   the two trace one curve, each on its own wall; the refusal of an
//!   edge's picked row is the boolean's finding
//!   ([`BooleanError::KnownRowUncertified`]), never a row left out. The
//!   reading admits only a row on a side of each chart
//!   ([`geom_brep::ssi::PairRow`]).
//! - **A side of either wall that the other holds over the whole of it is
//!   one row** ([`whole_side`]), along the other's side or a part of that,
//!   whatever part of it the edges cover, or none: the
//!   pair's reading is over the two whole charts, and past a cut a side is
//!   an edge of neither face. It is asked before the edges, and certified
//!   on both walls as an edge's image is, over that length. The edges along
//!   it are part of that row and are not asked, so nothing is read here of
//!   how they stand to it. That each lies on its own wall is the operand's
//!   premise: an operand is finished ([`crate::AtRestBody`]), and the
//!   at-rest check 8 ([`crate::ValidationError::Pcurve`]) certifies every
//!   stored image on its face. It holds of the operands cut in
//!   mid-operation too (`Pass::CutIn`): a cut runs in a sphere's face, so
//!   an edge on a spline wall is a finished operand's or a piece of one. A
//!   side not so certified is not held whole, which is no finding, and its
//!   edges are asked. The row's ends are corners of the charts, where
//!   neither face need have a vertex, and nothing is taken of them: past an
//!   end the reading certifies a cell from the walls' Jacobian there
//!   (`geom_brep::ssi`), and an end it does not read is left in the
//!   section, which refuses.
//! - **A shared corner** is a vertex of `F` at a corner of its wall's
//!   rectangle (a joint of its loop's lift whose chart point is exactly
//!   two domain ends: where a row held at one meets a column held at
//!   another, [`crate::pcurves::Lift::joint_point`]) and one of `G` at a
//!   corner of its own, their gap not
//!   decided past the band (`SplineKnownRead::SharedCorner`). The reading of a corner holds whether or not the
//!   corner is a point of the section, so the pairing only chooses which
//!   corners are read.
//!
//! - **A cut corner** is a corner of each rectangle at one point, proved
//!   so to within the band's zero (`SplineKnownRead::CutCorner`), where
//!   no two faces have such vertices ([`chart_corners_met`]). As a side is
//!   asked for whole, a corner is asked for whatever the cuts left of it: the
//!   pair's reading is over the two whole charts, and meets the section
//!   there. It is a point of both walls, and may be one of neither face.
//!   One the pair's reading cannot read is as one not handed in.
//! - **A corner on a side** ([`PairStand`]) is a vertex of one face at a
//!   corner of its wall's rectangle that the operation decided inside an
//!   edge of the other's ([`super::Mints::landed`]), that edge's image a
//!   side of its wall's, as a boss's corner stands on part of a wall's
//!   rim. Where on the side is that image, read at the vertex. It is
//!   handed in only where the vertex, its wall's corner and the side's
//!   point are proved one point to within the band's zero
//!   (`SplineKnownRead::StandsOn`); what is left between the walls there
//!   is the reading's to charge.
//!
//! A row or corner not handed in is the boundary pass's to read, where
//! the section running along a side or through a corner refuses.

use geom::Surface;
use geom_brep::KnownPair;
use geom_brep::ssi::{
    BoundaryChart, ChartAxis, ChartCorner, ChartEnd, ChartSide, PairCorner, PairStand,
};
use geom_core::k_stats::{Magnitude, decide_magnitude, prove_one_sided, proved};
use geom_core::{Band, Decide, Margin, Point3, Real, SizedPass, Vec3};

use super::Operand;
use crate::BooleanError;
use crate::body::Body;
use crate::entity::{FaceKey, HalfEdgeKey};
use crate::live::BoundaryMember;
use crate::props::AtRestPolicy;

geom_core::decisions! {
    /// What two spline faces share.
    pub enum SplineKnownRead {
        /// Two corners are one point.
        SharedCorner,
        /// Two corners of the charts are one point, with no vertex there.
        CutCorner,
        /// Two edges along one side are one row.
        SharedRow,
        /// An end of one face's edge is a point of the other's.
        StretchEnd,
        /// That point is inside the edge.
        StretchInside,
        /// A corner of one chart is a point of a side of the other's.
        StandsOn,
        /// That point is inside the side.
        StandsInside,
        /// The corner is clear of the side.
        ClearOfSide,
        /// Two places on the side are one.
        OnePlace,
    }
}

/// **What the faces on one pair of spline walls share**, gathered over
/// their face pairs ([`add_shared`]). A row is certified on both walls
/// and a corner is one of both charts, so each is a fact of the two walls
/// whichever faces it was read off, and one reading of the walls takes
/// them all.
///
/// **Which rows and corners it holds does not turn on the order the face
/// pairs are asked in**: a run held already is not added, a run that is an
/// edge of both operands is held on `A`'s edge whichever was found first,
/// and the reading orders rows and corners by where they lie
/// ([`geom_brep::spline_pair_section`]). Two things do turn on it, and
/// neither is an answer. A run that two edges of one operand show is held by
/// the images of the one asked first, each certified on both walls. And an
/// edge along a run held already is not asked, so where one face's edge
/// certifies and another's along it does not, whether the second is refused
/// is whether its pair was asked first.
#[derive(Clone, Debug)]
pub(super) struct Known<T: Real> {
    pair: KnownPair<T>,
    /// Where each of `pair`'s rows was found, in their order.
    found: Vec<Found<T>>,
    /// The sides of each wall's chart handed in whole ([`whole_sides`]),
    /// once they are asked.
    whole: Option<[Vec<ChartSide>; 2]>,
    /// The landing each of `pair`'s corners on a side was read off, with the
    /// corner and the side, in their order.
    stood: Vec<(super::Landed, ChartCorner, ChartSide)>,
}

/// Where a shared row was found.
#[derive(Clone, Debug)]
struct Found<T: Real> {
    /// The operand whose edge it is.
    of: Operand,
    /// The side of each wall's chart it runs along.
    sides: [Option<ChartSide>; 2],
    /// Its stretch of the second wall's.
    stretch: Stretch<T>,
}

/// **The stretch of a chart's side that a row's image covers**: the wall's
/// points at its two ends and at the middle of it. The ends alone do not
/// tell it: on a side that closes, each half of the rim has both.
#[derive(Clone, Copy, Debug)]
struct Stretch<T: Real> {
    ends: [Point3<T>; 2],
    middle: Point3<T>,
}

impl<T: Decide> Stretch<T> {
    /// What `image` covers on `wall` over `span`.
    fn of(wall: &Surface<T>, image: &geom_brep::Pcurve<T>, (t0, t1): (T, T)) -> Self {
        let (p, q) = (image.eval(t0), image.eval(t1));
        let m = p.mid(q);
        Self {
            ends: [wall.eval(p.x, p.y), wall.eval(q.x, q.y)],
            middle: wall.eval(m.x, m.y),
        }
    }
}

impl<T: Decide> Found<T> {
    /// The row of these two images, an edge of `of`.
    fn of(of: Operand, walls: [&Surface<T>; 2], images: &[geom_brep::PcurveCache<T>; 2]) -> Self {
        let side = |k: usize| geom_brep::side_row(walls[k], images[k].pcurve());
        Self {
            of,
            sides: [side(0), side(1)],
            stretch: Stretch::of(walls[1], images[1].pcurve(), images[1].params()),
        }
    }

    /// **Whether `other` is this row**: the same stretch of the same side of
    /// the second wall, and the same side of the first. A first wall that
    /// closes has two sides along one curve, and each is a row. `A`'s own
    /// edge says which it is, so between an edge of `A` and one of `B`, whose
    /// image on the first wall is a pick, the first wall's is not compared.
    fn is(&self, other: &Self, band: Band) -> bool {
        (self.of != other.of || self.sides[0] == other.sides[0])
            && self.sides[1].is_some()
            && self.sides[1] == other.sides[1]
            && one_run(&self.stretch, &other.stretch, band)
    }
}

impl<T: Real> Default for Known<T> {
    fn default() -> Self {
        Self {
            pair: KnownPair::default(),
            found: Vec::new(),
            whole: None,
            stood: Vec::new(),
        }
    }
}

impl<T: Real> Known<T> {
    /// The rows and corners, as the pair's reading takes them.
    pub(super) fn pair(&self) -> &KnownPair<T> {
        &self.pair
    }
}

/// **Adds to `known` the rows and corners `F` of `a` and `G` of `b`
/// share** (module docs), a run or a corner it holds already left as it is:
/// none unless both faces lie on spline walls. `coincident` is the face pairs
/// the operation settled one carrier, `(A face, B face)`. The corners that
/// stand on a side are [`add_stands`]'s.
///
/// # Errors
///
/// [`BooleanError::KnownRowUncertified`] where a picked row's image does
/// not certify on its wall, the first met; every other run and corner is
/// added all the same.
pub(in crate::boolean) fn add_shared<T: Decide + AtRestPolicy>(
    Known {
        pair: known,
        found,
        whole,
        stood: _,
    }: &mut Known<T>,
    (a, f, sf): (&Body<T>, FaceKey, &Surface<T>),
    (b, g, sg): (&Body<T>, FaceKey, &Surface<T>),
    coincident: &[(FaceKey, FaceKey)],
    band: Band,
) -> Result<(), BooleanError> {
    let (Some(na), Some(nb)) = (sf.spline_chart(), sg.spline_chart()) else {
        return Ok(());
    };
    let one_carrier = |x: Operand, across: FaceKey| {
        coincident.contains(&match x {
            Operand::A => (across, g),
            Operand::B => (f, across),
        })
    };
    let (rows_f, rows_g) = (images(a, f, band), images(b, g, band));
    // Facts of the two walls, so asked by the first face pair on them alone.
    let whole = whole.get_or_insert_with(|| {
        let WholeSides { rows, sides } = whole_sides([sf, sg], band);
        for row in rows {
            found.push(Found::of(Operand::A, [sf, sg], &row.images));
            known.rows.push(row);
        }
        known.cut_corners = chart_corners_met([na, nb], band);
        known.stands = chart_stands([sf, sg], band);
        sides
    });
    let mut refused = None;
    // Each operand's edges, with its wall, the other's wall and the other's
    // edges.
    let sides = [
        (Operand::A, (a, f, sf), &rows_f, &whole[0], (b, sg), &rows_g),
        (Operand::B, (b, g, sg), &rows_g, &whole[1], (a, sf), &rows_f),
    ];
    for (x, (body, face, own), mine, covered, (across, other), theirs) in sides {
        for (he, image) in mine {
            let he = *he;
            let side = geom_brep::side_row(own, image.pcurve());
            if side.is_some_and(|side| covered.contains(&side)) {
                continue;
            }
            let Ok((carrier, t0, t1)) = crate::pcurves::half_edge_carrier(body, he) else {
                continue;
            };
            // Whether the span is a run of both walls, handed in or refused.
            let mut asked = |span: (T, T)| {
                // A run both faces have is one row, found from `F`'s, and one
                // that another face pair found from this edge is held.
                if x == Operand::B && side.is_some() {
                    let stretch = Stretch::of(own, image.pcurve(), span);
                    if (found.iter())
                        .any(|row| row.sides[1] == side && one_run(&row.stretch, &stretch, band))
                    {
                        return true;
                    }
                }
                let row = shared_row(
                    (body, he),
                    (&carrier, span),
                    (own, image),
                    other,
                    |n| one_carrier(x, n),
                    band,
                );
                match row {
                    Ok(None) => return false,
                    Ok(Some(mut images)) => {
                        // `A`'s wall first.
                        if x == Operand::B {
                            images.reverse();
                        }
                        let row = Found::of(x, [sf, sg], &images);
                        hold_row((known, found), row, geom_brep::KnownRow { images }, band);
                    }
                    Err(error) => {
                        refused.get_or_insert(BooleanError::KnownRowUncertified {
                            face,
                            half_edge: he,
                            error,
                        });
                    }
                }
                true
            };
            if asked((t0, t1)) {
                continue;
            }
            let ends = theirs.iter().filter_map(|&(he, _)| {
                let (c, s0, s1) = crate::pcurves::half_edge_carrier(across, he).ok()?;
                Some([c.eval(s0), c.eval(s1)])
            });
            for span in stretches((&carrier, (t0, t1)), ends.flatten(), band) {
                asked(span);
            }
        }
    }
    let (corners_f, corners_g) = (corners(a, f, na), corners(b, g, nb));
    for &(cf, pf) in &corners_f {
        for &(cg, pg) in &corners_g {
            // One point, as two vertices of one body meet (`vertices_meet`,
            // whose decision this is): their gap decided Zero. A gap in
            // the band is read too, since a corner's reading holds
            // whether or not the corner lies on the section.
            let apart = matches!(
                decide_magnitude(SplineKnownRead::SharedCorner, Margin::norm3(pf - pg), band),
                Ok(Magnitude::Positive)
            );
            if !apart {
                let pair = PairCorner([cf, cg]);
                if !known.corners.contains(&pair) {
                    known.corners.push(pair);
                }
            }
        }
    }
    // Handed in by the faces' own vertices, and not as a cut's.
    let KnownPair {
        corners,
        cut_corners,
        ..
    } = known;
    cut_corners.retain(|c| !corners.contains(c));
    refused.map_or(Ok(()), Err)
}

/// **Holds `row`, which `is` tells, among the rows two walls share**: once
/// however many face pairs hand it in, and on `A`'s edge where both operands
/// have it.
fn hold_row<T: Decide>(
    (known, found): (&mut KnownPair<T>, &mut Vec<Found<T>>),
    is: Found<T>,
    row: geom_brep::KnownRow<T>,
    band: Band,
) {
    match found.iter().position(|other| is.is(other, band)) {
        Some(k) if found[k].of == Operand::B && is.of == Operand::A => {
            found[k] = is;
            known.rows[k] = row;
        }
        Some(_) => {}
        None => {
            found.push(is);
            known.rows.push(row);
        }
    }
}

/// **Adds to `known` each corner of one wall that stands on a side of the
/// other** (module docs), `landed` the vertices the operation decided
/// inside an edge: those of `F` on an edge of `G`, and of `G` on one of `F`.
/// One it holds already is left as it is.
///
/// Apart from [`add_shared`], since the operation decides where a vertex
/// lands after the glue door has gathered what the walls' edges share
/// (`SectionTable::hold_landings`).
pub(super) fn add_stands<T: Decide + AtRestPolicy>(
    known: &mut Known<T>,
    (a, f, sf): (&Body<T>, FaceKey, &Surface<T>),
    (b, g, sg): (&Body<T>, FaceKey, &Surface<T>),
    landed: &[super::Landed],
    band: Band,
) {
    let (Some(na), Some(nb)) = (sf.spline_chart(), sg.spline_chart()) else {
        return;
    };
    for landed in landed {
        // The corner's wall, and the edge's.
        let (of, (body_of, face_of, net), (body, face, wall, theirs)) = match landed.edge_of {
            Operand::B => (BoundaryChart::First, (a, f, na), (b, g, sg, nb)),
            Operand::A => (BoundaryChart::Second, (b, g, nb), (a, f, sf, na)),
        };
        let edge_of =
            |he| crate::live::proven(&body.half_edges, he, crate::entity::EntityId::HalfEdge).edge;
        let on_face = body
            .proven_face(face)
            .boundary()
            .any(|member| match member {
                BoundaryMember::Edge { he, .. } => edge_of(he) == landed.edge,
                BoundaryMember::Isolated { .. } => false,
            });
        if !on_face {
            continue;
        }
        let Ok(vertex) = crate::readback::vertex_point(body_of, landed.vertex) else {
            continue;
        };
        let one = |p, q| within(SplineKnownRead::StandsOn, p, q, band);
        let mut corners = corners(body_of, face_of, net);
        corners.retain(|c| one(vertex, c.1));
        if corners.is_empty() {
            continue;
        }
        let images = images(body, face, band);
        for (corner, point) in corners {
            for (he, image) in &images {
                if edge_of(*he) != landed.edge {
                    continue;
                }
                let (Some(side), Ok((carrier, t0, t1))) = (
                    geom_brep::side_row(wall, image.pcurve()),
                    crate::pcurves::half_edge_carrier(body, *he),
                ) else {
                    continue;
                };
                let Some(t) = carrier.param_near(point, geom::mid_param(t0, t1)) else {
                    continue;
                };
                let q = image.pcurve().eval(t);
                // The side's own point is the corner too, or the corner is not
                // handed in and the walk meets it.
                if !one(theirs.eval(q.x, q.y), point) {
                    continue;
                }
                let stand = PairStand {
                    of,
                    corner,
                    side,
                    at: match side.fixed {
                        ChartAxis::U => q.y,
                        ChartAxis::V => q.x,
                    },
                };
                let key = (*landed, corner, side);
                if !known.stood.contains(&key) {
                    known.stood.push(key);
                    known.pair.stands.push(stand);
                }
            }
        }
    }
}

/// **Each corner of the one chart at one point with a corner of the
/// other's**, proved so to within the band's zero.
fn chart_corners_met<T: Decide>(nets: [&geom::NurbsSurface<T>; 2], band: Band) -> Vec<PairCorner> {
    let [of_f, of_g] = nets.map(chart_corners);
    let mut met = Vec::new();
    for &(cf, pf) in &of_f {
        for &(cg, pg) in &of_g {
            if within(SplineKnownRead::CutCorner, pf, pg, band) {
                met.push(PairCorner([cf, cg]));
            }
        }
    }
    met
}

/// The four corners of `net`'s chart, each with the wall's point there.
fn chart_corners<T: Decide>(net: &geom::NurbsSurface<T>) -> [(ChartCorner, Point3<T>); 4] {
    let (du, dv) = (net.knot_values_u().domain(), net.knot_values_v().domain());
    let ends = [ChartEnd::Low, ChartEnd::High];
    core::array::from_fn(|k| {
        let (u, v) = (ends[k / 2], ends[k % 2]);
        let at = |end, (lo, hi)| match end {
            ChartEnd::Low => lo,
            ChartEnd::High => hi,
        };
        (ChartCorner { u, v }, net.eval(at(u, du), at(v, dv)))
    })
}

/// **Each corner of the one chart that stands inside a side of the
/// other's** ([`places_on`]), at each place of the side where it does.
fn chart_stands<T: Decide + AtRestPolicy>(
    walls: [&Surface<T>; 2],
    band: Band,
) -> Vec<PairStand<T>> {
    let mut stands = Vec::new();
    for (of, own, other) in [
        (BoundaryChart::First, walls[0], walls[1]),
        (BoundaryChart::Second, walls[1], walls[0]),
    ] {
        let corners = own.spline_chart().map(chart_corners);
        for fixed in [ChartAxis::U, ChartAxis::V] {
            for end in [ChartEnd::Low, ChartEnd::High] {
                let side = ChartSide { fixed, end };
                let Some(curve) = geom_brep::chart_side_curve(other, side) else {
                    continue;
                };
                for (corner, p) in corners.into_iter().flatten() {
                    stands.extend(places_on(&curve, p, band).into_iter().map(|at| PairStand {
                        of,
                        corner,
                        side,
                        at,
                    }));
                }
            }
        }
    }
    stands
}

/// **Where `p` stands inside a chart's side**, in the chart's coordinate
/// along it: each place where the side's own point is proved `p` to within
/// the band's zero, and proved past the band from both the side's ends. At
/// an end it is a corner of both charts, or it is in the band of one and is
/// not handed in.
///
/// The places tried are `p`'s feet on each knot span of the side, cut in as
/// many pieces as its degree. What is proved is the side's point there, so a
/// foot not found hands in nothing, and the pair's reading refuses as it does
/// for any corner not handed in.
fn places_on<T: Decide + AtRestPolicy>(
    (curve, (t0, t1), _): &geom_brep::SideCurve<T>,
    p: Point3<T>,
    band: Band,
) -> Vec<T> {
    let (geom::Curve3::Nurbs(net), Some(breaks)) = (curve, curve.knot_breaks()) else {
        return Vec::new();
    };
    // The side lies in the box of its net.
    let axes: [fn(Vec3<T>) -> T; 3] = [|d| d.x, |d| d.y, |d| d.z];
    let past = |least: Option<T>| {
        least.is_some_and(|least| {
            prove_one_sided(
                SplineKnownRead::ClearOfSide,
                Margin::of(least - band.zero_width().at::<T>()),
                "the side's feet are asked",
            )
            .prunes(SizedPass::Positive)
            .is_some()
        })
    };
    if axes.into_iter().any(|along| {
        let off = || net.control().iter().map(|&c| along(p - c));
        past(off().reduce(T::min)) || past(off().map(|d| -d).reduce(T::min))
    }) {
        return Vec::new();
    }
    let inside = |q: Point3<T>| {
        [*t0, *t1].into_iter().all(|end| {
            proved(
                SplineKnownRead::StandsInside,
                Margin::of((q - curve.eval(end)).norm() - band.escalate_width().at::<T>()),
                "a corner in the band of the side's end is not handed in",
            )
        })
    };
    let pieces = T::integer(u32::try_from(net.degree()).unwrap_or(1).max(1));
    let mut places: Vec<T> = Vec::new();
    for span in breaks.windows(2) {
        let step = (span[1] - span[0]) / pieces;
        for k in 0..net.degree() {
            let from = span[0] + step * T::integer(u32::try_from(k).unwrap_or(0));
            let to = from + step;
            let foot = curve.foot_within(p, (from, to), geom::mid_param(from, to), band);
            #[expect(
                clippy::disallowed_methods,
                reason = "a foot's seed: the side's own point at it is what is proved"
            )]
            let t = foot.seed();
            let q = curve.eval(t);
            let speed = curve.deriv(t).norm();
            let found = |&other: &T| {
                proved(
                    SplineKnownRead::OnePlace,
                    Margin::of(band.zero_width().at::<T>() - (t - other).abs() * speed),
                    "the place is handed in beside the other, each read for itself",
                )
            };
            if within(SplineKnownRead::StandsOn, q, p, band)
                && inside(q)
                && !places.iter().any(found)
            {
                places.push(t);
            }
        }
    }
    places
}

/// The sides of two charts handed in whole ([`whole_sides`]).
struct WholeSides<T: AtRestPolicy> {
    rows: Vec<geom_brep::KnownRow<T>>,
    /// Those of `F`'s chart, then of `G`'s. An edge along one is part of a
    /// row handed in.
    sides: [Vec<ChartSide>; 2],
}

/// **Each side of either chart that the other wall holds over the whole
/// of it** ([`whole_side`]), once each. One that is part of the other's
/// longer side covers that side too: what is left of the longer one is
/// along no more of it, and another side along the longer one is asked for
/// itself, whole or by its own edges. `walls` is `F`'s and `G`'s. The
/// faces' edges are not read: a shared side that is an edge of neither is
/// in the pair's reading as any other is.
fn whole_sides<T: Decide + AtRestPolicy>(walls: [&Surface<T>; 2], band: Band) -> WholeSides<T> {
    let mut whole = WholeSides {
        rows: Vec::new(),
        sides: [Vec::new(), Vec::new()],
    };
    for x in [0, 1] {
        for fixed in [ChartAxis::U, ChartAxis::V] {
            for end in [ChartEnd::Low, ChartEnd::High] {
                let side = ChartSide { fixed, end };
                if whole.sides[x].contains(&side) {
                    continue;
                }
                let Some((theirs, [on_own, on_other])) =
                    whole_side(walls[x], side, walls[1 - x], band)
                else {
                    continue;
                };
                whole.sides[x].push(side);
                whole.sides[1 - x].push(theirs);
                let images = if x == 0 {
                    [on_own, on_other]
                } else {
                    [on_other, on_own]
                };
                whole.rows.push(geom_brep::KnownRow { images });
            }
        }
    }
    whole
}

/// **`own`'s chart side `side` as a row of both walls over its whole
/// length**: the side of `other`'s chart that it is, or is part of, with the image of
/// `own`'s own curve along it on each wall, certified there as an edge's is
/// ([`geom_brep::certify_side_row`]). `None` where the pick shows it along
/// no side of `other`'s, or either certificate refuses. A refusal in band,
/// or of a bound not read, is one with a side read off the wall: nothing
/// but the certificates says that the walls share the side, so what is not
/// certified is not handed in, and the edges along it are asked, whose own
/// refusals are the boolean's finding.
///
/// On a wall narrower than ε either side may be the one picked: both are
/// within ε of `own`'s, and the certificate is of the one named.
fn whole_side<T: Decide>(
    own: &Surface<T>,
    side: ChartSide,
    other: &Surface<T>,
    band: Band,
) -> Option<(ChartSide, [geom_brep::PcurveCache<T>; 2])> {
    let (curve, (t0, t1), on_own) = geom_brep::chart_side_curve(own, side)?;
    let on_other = crate::pcurves::side_image_of(&curve, (t0, t1), other, band)?;
    let theirs = geom_brep::side_row(other, &on_other)?;
    let certify = |wall: &Surface<T>, pcurve| {
        let image = geom_brep::ChartImage::Image { pcurve, t0, t1 };
        geom_brep::certify_side_row(wall, &image, (&curve, (t0, t1)), band).ok()
    };
    Some((theirs, [certify(own, on_own)?, certify(other, on_other)?]))
}

/// **`carrier`'s span cut at each of `ends` that stands on it**, the ends
/// of the other face's edges. Two edges that overlap along one side share
/// the run between an end of each, which is one of these; the other runs
/// are along no edge of both. Empty where nothing cuts it.
///
/// An end not proved to stand there cuts nothing: the run it would end is
/// not handed in, and the pair's reading, which meets the walls along the
/// side there, refuses.
///
/// How far inside the edge an end stands is `(hi − lo)` × the carrier's speed
/// at the end: exact on a line and a circle, and an estimate on a spline.
/// Nothing rests on it but the choice of where to cut, since each run is
/// certified on both walls before it is handed in.
fn stretches<T: Decide>(
    (carrier, (t0, t1)): (&geom::Curve3<T>, (T, T)),
    ends: impl IntoIterator<Item = Point3<T>>,
    band: Band,
) -> Vec<(T, T)> {
    let mut runs = vec![(t0, t1)];
    for p in ends {
        let Some(t) = carrier.param_near(p, geom::mid_param(t0, t1)) else {
            continue;
        };
        if !within(SplineKnownRead::StretchEnd, p, carrier.eval(t), band) {
            continue;
        }
        let speed = carrier.deriv(t).norm();
        let past = |lo: T, hi: T| {
            proved(
                SplineKnownRead::StretchInside,
                Margin::of((hi - lo) * speed - band.escalate_width().at::<T>()),
                "the end cuts nothing",
            )
        };
        if let Some(k) = runs.iter().position(|&(lo, hi)| past(lo, t) && past(t, hi)) {
            let (lo, hi) = runs[k];
            runs[k] = (lo, t);
            runs.push((t, hi));
        }
    }
    if runs.len() == 1 { Vec::new() } else { runs }
}

/// Whether `p` and `q` are proved one point to within the band's zero.
fn within<T: Decide>(read: SplineKnownRead, p: Point3<T>, q: Point3<T>, band: Band) -> bool {
    proved(
        read,
        Margin::of(band.zero_width().at::<T>() - (p - q).norm()),
        "nothing is left out: the run is asked for itself, or the pair's reading refuses there",
    )
}

/// **Whether two stretches of one side of a chart are one run of it**: their
/// ends meet, either way round, and so do their middles, which those of the
/// two halves of a side that closes do not. Points not proved to meet leave
/// them two rows, each read for itself.
fn one_run<T: Decide>(p: &Stretch<T>, q: &Stretch<T>, band: Band) -> bool {
    let meet = |p, q| within(SplineKnownRead::SharedRow, p, q, band);
    let ends = |i: usize, k: usize| meet(p.ends[0], q.ends[i]) && meet(p.ends[1], q.ends[k]);
    (ends(0, 1) || ends(1, 0)) && meet(p.middle, q.middle)
}

/// **`he`'s edge, `carrier` over `span`, as a row of its own wall and of `other`'s**, each image
/// certified on its wall: `None` where its `image` is no row on a side of
/// `own`'s chart, or nothing shows it along a side of `other`'s. `settled`
/// says whether a face of `he`'s body lies on `other`'s carrier.
///
/// # Errors
///
/// The certificate's refusal of a picked row on either wall.
fn shared_row<T: Decide + AtRestPolicy>(
    (body, he): (&Body<T>, HalfEdgeKey),
    (carrier, (t0, t1)): (&geom::Curve3<T>, (T, T)),
    (own, image): (&Surface<T>, &geom_brep::ChartImage<T>),
    other: &Surface<T>,
    settled: impl Fn(FaceKey) -> bool,
    band: Band,
) -> Result<Option<[geom_brep::PcurveCache<T>; 2]>, geom_brep::PcurveCertifyError> {
    if !geom_brep::is_side_row(own, image.pcurve()) {
        return Ok(None);
    }
    let certify = |wall: &Surface<T>, image: &geom_brep::ChartImage<T>| {
        geom_brep::certify_side_row(wall, image, (carrier, (t0, t1)), band)
    };
    // The edge's image on the face across it, offered on `other`'s chart:
    // the two charts of one carrier may differ, and the certificate says.
    let across = body
        .mate(he)
        .filter(|&mate| body.face_of_half_edge(mate).is_some_and(&settled))
        .and_then(|mate| crate::pcurves::picked_pcurve_of(body, mate, band).ok())
        .filter(|image| geom_brep::is_side_row(other, image.pcurve()))
        .and_then(|image| {
            let (pcurve, t0, t1) = (image.into_pcurve(), t0, t1);
            certify(other, &geom_brep::ChartImage::Image { pcurve, t0, t1 }).ok()
        });
    let on_other = match across {
        Some(cache) => cache,
        None => match crate::pcurves::side_image_of(carrier, (t0, t1), other, band) {
            Some(pcurve) => certify(other, &geom_brep::ChartImage::Image { pcurve, t0, t1 })?,
            None => return Ok(None),
        },
    };
    Ok(Some([certify(own, image)?, on_other]))
}

/// Each half-edge of `face` whose image on its wall is an iso row, with
/// that image as the pick reads it ([`crate::pcurves::picked_pcurve_of`]:
/// a picked arc rim unchecked, so [`add_shared`] is where its certificate
/// runs). A half-edge whose derivation refuses carries no picked row:
/// what refuses there is a lane the pick sent it to (the general image,
/// a tangency's) or an edge with no carrier, never a picked row's
/// certificate, so it is no known row, as a `General` image would be.
fn images<T: Decide + AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    band: Band,
) -> Vec<(HalfEdgeKey, geom_brep::ChartImage<T>)> {
    let view = body.proven_face(face);
    view.boundary()
        .filter_map(|member| match member {
            BoundaryMember::Edge { he, .. } => Some(he),
            BoundaryMember::Isolated { .. } => None,
        })
        .filter_map(|he| {
            let image = crate::pcurves::picked_pcurve_of(body, he, band).ok()?;
            matches!(
                image.pcurve(),
                geom_brep::Pcurve::IsoLine { .. } | geom_brep::Pcurve::IsoArc { .. }
            )
            .then_some((he, image))
        })
        .collect()
}

/// The corners of `net`'s rectangle a joint of `face`'s boundary stands
/// at exactly, each with the wall's point there: each end of each iso
/// image of each loop, as the loop's lift reads it
/// ([`crate::pcurves::Lift::joint_point`], [`crate::pcurves::Lift::exit_point`]).
/// Where a row meets a column that point is the meet of their held
/// values, so a corner is found wherever both lines are held at domain
/// ends, however the images' maps read their own ends; an end between
/// two images on one line is the image's value there, a corner only
/// where it is one exactly.
///
/// **A loop with no lift to read hands in no corner**
/// ([`crate::pcurves::Lift::read`] refuses: a member stores no image, or
/// no element on the joint into it). A finished body has none: tier 3
/// refuses a curved face that stores no rows (`PcurveMintError::Unminted`),
/// and the boolean takes finished bodies. Such a loop is a face a caller
/// reads mid-operation or off an unfinished body, and its corners are
/// left out, not derived: a corner handed in only widens what the pair's
/// reading may read, so leaving one out can refuse a section through it
/// (the boundary pass's `geom_brep::PairTangency::Boundary`, as
/// `sweep`'s `a_sheath_grafted_on_its_blade` shows with every corner left
/// out) and can accept nothing. The rows above are read from derived
/// images and do not need the lift.
fn corners<T: Decide + AtRestPolicy>(
    body: &Body<T>,
    face: FaceKey,
    net: &geom::NurbsSurface<T>,
) -> Vec<(ChartCorner, Point3<T>)> {
    use geom_core::period::domain_end as end;
    let (du, dv) = (net.knot_values_u().domain(), net.knot_values_v().domain());
    let mut out: Vec<(ChartCorner, Point3<T>)> = Vec::new();
    for (r#loop, _) in body.proven_face(face).cycles() {
        // No lift to read: no corner from this loop (the doc above).
        let Ok(lift) = crate::pcurves::Lift::read(body, r#loop) else {
            continue;
        };
        for (i, row) in lift.rows().iter().enumerate() {
            if row.coordinate_line().is_none() {
                continue;
            }
            for p in [lift.joint_point(i), lift.exit_point(i)] {
                let (Some(u), Some(v)) = (end(p.x, du), end(p.y, dv)) else {
                    continue;
                };
                let corner = ChartCorner { u, v };
                if out.iter().all(|(c, _)| *c != corner) {
                    out.push((corner, net.eval(p.x, p.y)));
                }
            }
        }
    }
    out
}
/// The known row's certificate refusing, on the bent ring of
/// `tests/a_circle_no_row_holds_ends_alike_in_every_form.rs`: an edge's
/// picked row whose image does not certify on either wall is the boolean's
/// finding, never a row left out.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod known_row_rows {
    use std::sync::Arc;

    use geom::{NurbsSurface, Surface};
    use geom_core::spline::KnotVector;
    use geom_core::{Band, Point3, Tol};

    use crate::test_support::{CylFrame, CylKey, cyl_wall_sheet_keyed};
    use crate::{Body, BooleanError, FaceKey};

    const TURN: f64 = 1.2;

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// A face, its body and its wall.
    type On<'r, T> = (&'r Body<T>, FaceKey, &'r Surface<T>);

    /// What `f` and `g` alone share, as the table gathers it.
    fn shared<T: geom_core::Decide + crate::AtRestPolicy>(
        f: On<'_, T>,
        g: On<'_, T>,
    ) -> Result<geom_brep::KnownPair<T>, BooleanError> {
        let mut known = super::Known::default();
        super::add_shared(&mut known, f, g, &[], band())?;
        Ok(known.pair)
    }

    /// [`shared`], with the corners that `landed` stands on a side.
    fn shared_landed(
        f: On<'_, f64>,
        g: On<'_, f64>,
        landed: &[crate::boolean::Landed],
    ) -> geom_brep::KnownPair<f64> {
        let mut known = super::Known::default();
        super::add_shared(&mut known, f, g, &[], band()).expect("reads");
        super::add_stands(&mut known, f, g, landed, band());
        known.pair
    }

    /// The fixture's ring: the unit cylinder over `TURN` in two rational
    /// sub-arcs, its `v = 0` row's second middle control point pushed off.
    fn ring(push: f64) -> NurbsSurface<f64> {
        ring_from(0.0, push)
    }

    /// [`ring`] from the azimuth `from`.
    fn ring_from(from: f64, push: f64) -> NurbsSurface<f64> {
        ring_over(from, push, (0.0, 1.0))
    }

    /// [`ring_from`] over these heights.
    fn ring_over(from: f64, push: f64, (z0, z1): (f64, f64)) -> NurbsSurface<f64> {
        let m = 2;
        let h = TURN / 2.0;
        let mut ku = vec![0.0; 3];
        ku.extend([0.5; 2]);
        ku.extend([1.0; 3]);
        let (mut control, mut weights) = (Vec::new(), Vec::new());
        for j in 0..=2 * m {
            let theta = from + f64::from(j) * h / 2.0;
            let (reach, w) = if j % 2 == 1 {
                (1.0 / (h / 2.0).cos(), (h / 2.0).cos())
            } else {
                (1.0, 1.0)
            };
            for (z, bend) in [(z0, push), (z1, 0.0)] {
                let r = reach * if j == 3 { 1.0 + bend } else { 1.0 };
                control.push(Point3::new(r * theta.cos(), r * theta.sin(), z));
                weights.push(w);
            }
        }
        NurbsSurface::new(
            KnotVector::clamped(ku, 2).unwrap(),
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            control,
            weights,
        )
        .unwrap()
    }

    /// The cylinder sheet with its wall swapped for [`ring`]`(push)`: an
    /// unminted body, its rims described as before.
    fn sheet(push: f64) -> (Body<f64>, FaceKey, Surface<f64>) {
        sheet_at::<f64>(push)
    }

    /// [`sheet`]`(0.0)` turned by `from` about the axis.
    fn turned_sheet(from: f64) -> (Body<f64>, FaceKey, Surface<f64>) {
        let mut body = Body::<f64>::new();
        let (wall, cyl) = cyl_wall_sheet_keyed(
            &mut body,
            CylFrame::canonical(1.0),
            CylKey::Bare,
            (from, from + TURN),
            (0.0, 1.0),
            Tol::witness(),
        );
        let net = Surface::Nurbs(Arc::new(ring_from(from, 0.0)));
        let body = body.with_surface_moved_for_tests(cyl, net.clone()).unwrap();
        (body, wall, net)
    }

    /// [`sheet`] at `T`.
    fn sheet_at<T: geom_core::Decide + crate::AtRestPolicy>(
        push: f64,
    ) -> (Body<T>, FaceKey, Surface<T>) {
        let mut body = Body::<T>::new();
        let (wall, cyl) = cyl_wall_sheet_keyed(
            &mut body,
            CylFrame::canonical(1.0),
            CylKey::Bare,
            (0.0, TURN),
            (0.0, 1.0),
            Tol::witness(),
        );
        let net = Surface::Nurbs(Arc::new(ring(push).fixture_at(T::from_f64)));
        let body = body.with_surface_moved_for_tests(cyl, net.clone()).unwrap();
        (body, wall, net)
    }

    fn in_band_push() -> f64 {
        let b = band();
        0.5 * (b.zero() + b.escalate()) * (1.0 + (TURN / 4.0).cos())
    }

    /// The control: two true rings share their rows.
    #[test]
    fn two_true_rings_share_their_rims() {
        let (a, f, sf) = sheet(0.0);
        let (b, g, sg) = sheet(0.0);
        let known = shared((&a, f, &sf), (&b, g, &sg)).expect("shared rows");
        assert!(
            known.rows.len() >= 2,
            "both rims are shared: {} rows",
            known.rows.len()
        );
    }

    /// `G`'s wall bent in band under a rim of `F`: the side pick shows the
    /// row on `G`, its certificate refuses, and the boolean refuses.
    #[test]
    fn a_row_picked_on_g_whose_certificate_refuses_is_the_booleans_finding() {
        let (a, f, sf) = sheet(0.0);
        let (b, g, sg) = sheet(in_band_push());
        let got = shared((&a, f, &sf), (&b, g, &sg));
        assert!(
            matches!(got, Err(BooleanError::KnownRowUncertified { face, .. }) if face == f),
            "{:?}",
            got.map(|k| k.rows.len())
        );
    }

    /// `F`'s own wall bent in band under its rim: the pick shows the rim
    /// on `F`'s row (unchecked, `picked_pcurve_of`) and on `G`'s, `G`'s
    /// image certifies, and `F`'s own certificate refuses: the boolean's
    /// finding, naming `F`'s rim.
    #[test]
    fn a_row_picked_on_f_whose_certificate_refuses_is_the_booleans_finding() {
        let (a, f, sf) = sheet(in_band_push());
        let (b, g, sg) = sheet(0.0);
        let got = shared((&a, f, &sf), (&b, g, &sg));
        assert!(
            matches!(got, Err(BooleanError::KnownRowUncertified { face, .. }) if face == f),
            "F's bent rim is left out with no finding: {:?}",
            got.map(|k| k.rows.len())
        );
    }

    /// The unit circle a sheet's rim runs on.
    fn rim() -> geom::Curve3<f64> {
        let (body, ..) = sheet(0.0);
        body.half_edges()
            .filter_map(|(he, _)| crate::pcurves::half_edge_carrier(&body, he).ok())
            .map(|(carrier, ..)| carrier)
            .find(|c| matches!(c, geom::Curve3::Circle(_)))
            .expect("a rim is an arc")
    }

    /// **An edge is cut only at an end decided on it and inside it**: an end
    /// within ε of the edge's own, or in the band past it, ends no run, and
    /// two ends within ε of each other end one between them.
    #[test]
    fn an_edge_is_cut_at_the_ends_that_stand_inside_it() {
        let circle = rim();
        let at = |t: f64| circle.eval(t);
        let (zero, past) = (band().zero(), 2.0 * band().escalate());
        let span = (0.0, std::f64::consts::FRAC_PI_2);
        let cuts = |ends: &[Point3<f64>]| {
            let mut runs = super::stretches((&circle, span), ends.iter().copied(), band());
            runs.sort_by(|p, q| p.0.total_cmp(&q.0));
            runs
        };
        for t in [
            0.0,
            0.5 * zero,
            2.0 * zero,
            span.1 - 0.5 * zero,
            span.1 - 2.0 * zero,
        ] {
            assert!(cuts(&[at(t)]).is_empty(), "{t:e} of the span");
        }
        for t in [past, 0.7, span.1 - past] {
            let runs = cuts(&[at(t)]);
            assert_eq!(runs.len(), 2, "{t:e}: {runs:?}");
            assert!((runs[0].1 - t).abs() <= zero && runs[0].1 == runs[1].0);
        }
        for t in [-0.7, 2.0, 3.0] {
            assert!(cuts(&[at(t)]).is_empty(), "{t} is past the edge");
        }
        assert_eq!(cuts(&[at(0.7), at(0.7 + 0.5 * zero)]).len(), 2, "one cut");
        assert_eq!(cuts(&[at(1.1), at(0.4)]).len(), 3, "two cuts");
        let p = at(0.7);
        assert!(cuts(&[Point3::new(p.x, p.y, p.z + past)]).is_empty());
    }

    /// **A stretch is a row of the wall it runs along alone**: two rings
    /// that overlap along part of their rims share that part, and the rest
    /// of each rim, an arc of the same circle, is handed over for neither.
    #[test]
    fn rings_that_overlap_share_the_stretch_alone() {
        let (a, f, sf) = sheet(0.0);
        for from in [0.25, 0.7, -0.45] {
            let (b, g, sg) = turned_sheet(from);
            let known = shared((&a, f, &sf), (&b, g, &sg)).expect("shared");
            assert_eq!(known.rows.len(), 2, "from {from}: one stretch of each rim");
            for row in &known.rows {
                let (t0, t1) = row.images[0].params();
                assert!(
                    ((t1 - t0) - (TURN - from.abs())).abs() < 1e-6,
                    "from {from}: {t0} to {t1}"
                );
            }
        }
    }

    /// The unit cylinder's whole turn about the axis through `(x, 0)`, over
    /// these heights, in four rational arcs from the azimuth `from`, where
    /// its two ends meet.
    fn closed_ring(x: f64, from: f64, (z0, z1): (f64, f64)) -> NurbsSurface<f64> {
        let quarter = std::f64::consts::FRAC_PI_2;
        let mut ku = vec![0.0; 3];
        for k in [0.25, 0.5, 0.75] {
            ku.extend([k; 2]);
        }
        ku.extend([1.0; 3]);
        let (mut control, mut weights) = (Vec::new(), Vec::new());
        for j in 0..=8 {
            let theta = from + f64::from(j % 8) * 0.5 * quarter;
            let (reach, w) = if j % 2 == 1 {
                (1.0 / (0.5 * quarter).cos(), (0.5 * quarter).cos())
            } else {
                (1.0, 1.0)
            };
            for z in [z0, z1] {
                control.push(Point3::new(x + reach * theta.cos(), reach * theta.sin(), z));
                weights.push(w);
            }
        }
        NurbsSurface::new(
            KnotVector::clamped(ku, 2).unwrap(),
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            control,
            weights,
        )
        .unwrap()
    }

    /// What `lower` and `upper`'s faces share, asked in each of four orders,
    /// and either operand first.
    fn gathered(
        lower: &[(Body<f64>, FaceKey, Surface<f64>)],
        upper: &[(Body<f64>, FaceKey, Surface<f64>)],
    ) -> Vec<geom_brep::KnownPair<f64>> {
        let mut out = Vec::new();
        for (first, second) in [(lower, upper), (upper, lower)] {
            let pairs: Vec<_> = (0..first.len())
                .flat_map(|i| (0..second.len()).map(move |k| (i, k)))
                .collect();
            for turn in 0..pairs.len() {
                let mut known = super::Known::default();
                for n in 0..pairs.len() {
                    let (i, k) = pairs[(n + turn) % pairs.len()];
                    let ((a, f, sf), (b, g, sg)) = (&first[i], &second[k]);
                    super::add_shared(&mut known, (a, *f, sf), (b, *g, sg), &[], band())
                        .expect("shared");
                }
                out.push(known.pair);
            }
        }
        out
    }

    /// **The two halves of a rim that closes are two rows**: two cylinders,
    /// one on the other, each one wall of a whole turn in two faces, the
    /// seams a half turn apart, so neither wall holds the rim whole. The
    /// halves run along one side of each wall between the same two points.
    /// Whatever face pair is asked first both are held, and the walls read
    /// as sharing the rim alone.
    ///
    /// Red where a run is told by its ends: one half is held, and the
    /// section is `Pinched` along the other.
    #[test]
    fn the_two_halves_of_a_closed_rim_are_two_rows() {
        use std::f64::consts::{PI, TAU};
        let half = |from: f64, wall: (f64, f64)| {
            [(0.0, PI), (PI, TAU)].map(|us| sheet_on(closed_ring(0.0, from, wall), us, wall))
        };
        let (low, high) = (half(0.0, (0.0, 1.0)), half(PI, (1.0, 2.0)));
        for (n, known) in gathered(&low, &high).into_iter().enumerate() {
            assert_eq!(known.rows.len(), 2, "asked {n}: {:?}", known.rows);
            let (first, second) = if n < 4 { (&low, &high) } else { (&high, &low) };
            let lane = Some(geom_brep::SsiLane::marched());
            let read =
                geom_brep::spline_pair_section(&first[0].2, &second[0].2, known, lane, band());
            let section = read.unwrap_or_else(|e| panic!("asked {n}: {e:?}"));
            let geom_brep::Components::Counted(parts) = section.components() else {
                panic!("asked {n}: read whole")
            };
            assert_eq!(parts.len(), 2, "asked {n}: {parts:?}");
        }
    }

    /// **A run along either of a seam's two sides is a run of its own**: the
    /// first wall closes at a line which the second has for a side, so an
    /// edge on it has an image along each of the first's two. Two edges of
    /// `A` that run along one each are two rows. An edge of `B` there is
    /// either's, since its image on the first wall is a pick of the two.
    ///
    /// Red where a run is told by its side of the second wall alone.
    #[test]
    fn a_run_along_either_side_of_a_seam_is_its_own() {
        let first = Surface::Nurbs(Arc::new(closed_ring(0.0, 0.0, (0.0, 1.0))));
        let second = Surface::Nurbs(Arc::new(ring_over(0.0, 0.0, (0.0, 1.0))));
        let line = geom::Curve3::Line(geom::Line {
            origin: Point3::new(1.0, 0.0, 0.0),
            dir: geom_core::UnitVec3::exact_z(),
        });
        let along = |of, u: f64| {
            let images = [(&first, u), (&second, 0.0)].map(|(wall, u)| {
                let image = geom_brep::Pcurve::iso_column(u, (0.0, 1.0), (0.0, 1.0));
                geom_brep::PcurveCache::certify(image, 0.0, 1.0, &line, wall, band())
                    .expect("on the wall")
            });
            super::Found::of(of, [&first, &second], &images)
        };
        let [low, high] = [0.0, 1.0].map(|u| along(crate::Operand::A, u));
        assert!(low.is(&low, band()) && high.is(&high, band()));
        assert!(!low.is(&high, band()) && !high.is(&low, band()));
        for u in [0.0, 1.0] {
            let picked = along(crate::Operand::B, u);
            assert!(picked.is(&low, band()) && picked.is(&high, band()));
        }
    }

    /// A sheet over the heights `face` whose wall is the ring over `wall`.
    fn sheet_over(face: (f64, f64), wall: (f64, f64)) -> (Body<f64>, FaceKey, Surface<f64>) {
        sheet_from(0.0, face, wall)
    }

    /// [`sheet_over`] from the azimuth `from`.
    fn sheet_from(
        from: f64,
        face: (f64, f64),
        wall: (f64, f64),
    ) -> (Body<f64>, FaceKey, Surface<f64>) {
        let mut body = Body::<f64>::new();
        let (key, cyl) = cyl_wall_sheet_keyed(
            &mut body,
            CylFrame::canonical(1.0),
            CylKey::Bare,
            (from, from + TURN),
            face,
            Tol::witness(),
        );
        let net = Surface::Nurbs(Arc::new(ring_over(from, 0.0, wall)));
        let mut body = body.with_surface_moved_for_tests(cyl, net.clone()).unwrap();
        // The rows a finished body stores, which a wall's corners are read off.
        crate::mint_pcurves_of(&mut body, &[key], Tol::witness()).expect("the wall's rows");
        (body, key, net)
    }

    /// **Both faces' edges are asked**: one face stops short of its wall's
    /// side, where the other's rim runs, so the row is an edge of the other
    /// alone, and it is found whichever of the two is `F`.
    #[test]
    fn a_row_that_is_an_edge_of_one_face_alone_is_found_from_either() {
        let (a, f, sf) = sheet_over((0.0, 0.5), (0.0, 1.0));
        let (b, g, sg) = sheet_over((1.0, 2.0), (1.0, 2.0));
        let ab = shared((&a, f, &sf), (&b, g, &sg)).expect("shared");
        let ba = shared((&b, g, &sg), (&a, f, &sf)).expect("shared");
        assert_eq!((ab.rows.len(), ba.rows.len()), (1, 1), "the rim at z = 1");
    }

    /// **The rows a pair of walls holds are the same whatever order its
    /// face pairs are asked in**: two faces on the ring over `[0, 1]`, one
    /// below the other, against two on a ring above it that starts farther
    /// round, so neither wall holds a whole side of the other. The faces'
    /// rim at `z = 1` is an edge of the lower wall's upper face and of the
    /// upper wall's lower face; the pairs that lack the one or the other
    /// find it from the edge they have. One row is held, on `A`'s edge.
    ///
    /// Red where a run handed in by one face pair is handed in again by the
    /// next, and where the first one found is the one kept.
    #[test]
    fn a_walls_rows_are_the_same_whatever_order_its_face_pairs_are_asked_in() {
        let low = ring_over(0.0, 0.0, (0.0, 1.0));
        let high = ring_over(0.3, 0.0, (1.0, 2.0));
        let below = [(0.0, 0.5), (0.5, 1.0)].map(|vs| sheet_on(low.clone(), (0.5, 0.9), vs));
        let above = [(1.0, 1.5), (1.5, 2.0)].map(|vs| sheet_on(high.clone(), (0.5, 0.9), vs));
        let pairs = [(0, 0), (0, 1), (1, 0), (1, 1)];
        let mut held = Vec::new();
        for turn in 0..4 {
            for back in [false, true] {
                let mut order: Vec<_> = (0..4).map(|k| pairs[(k + turn) % 4]).collect();
                if back {
                    order.reverse();
                }
                let mut known = super::Known::default();
                for &(i, k) in &order {
                    let ((a, f, sf), (b, g, sg)) = (&below[i], &above[k]);
                    super::add_shared(&mut known, (a, *f, sf), (b, *g, sg), &[], band())
                        .expect("shared");
                }
                assert_eq!(known.pair().rows.len(), 1, "{order:?}");
                assert_eq!(known.found[0].of, super::Operand::A, "{order:?}");
                held.push(format!("{:?}", known.pair().rows[0].images));
            }
        }
        assert!(held.windows(2).all(|w| w[0] == w[1]), "one row, one image");
    }

    /// **A side that two walls share whole is handed in once, whichever
    /// and however many face pairs ask**: the rings of the row above with no
    /// turn between them, whose rim at `z = 1` is a side of both.
    ///
    /// Red where each face pair hands the side in again.
    #[test]
    fn a_whole_side_is_one_row_over_every_face_pair() {
        let below = [(0.0, 0.5), (0.5, 1.0)].map(|face| sheet_over(face, (0.0, 1.0)));
        let above = [(1.0, 1.5), (1.5, 2.0)].map(|face| sheet_over(face, (1.0, 2.0)));
        let mut known = super::Known::default();
        for (a, f, sf) in &below {
            for (b, g, sg) in &above {
                super::add_shared(&mut known, (a, *f, sf), (b, *g, sg), &[], band())
                    .expect("shared");
            }
        }
        assert_eq!(known.pair().rows.len(), 1);
        assert_eq!(known.found.len(), 1, "with where it was found");
    }

    /// Two faces, one above the other over these heights, on the ring over
    /// `wall` from the azimuth `from`: the body, its faces, and the wall
    /// with its key.
    fn stacked(
        from: f64,
        heights: [(f64, f64); 2],
        wall: (f64, f64),
    ) -> (
        Body<f64>,
        [FaceKey; 2],
        crate::geometry::SurfaceKey,
        Surface<f64>,
    ) {
        let mut body = Body::<f64>::new();
        let mut on = CylKey::Bare;
        let made = heights.map(|heights| {
            let (face, key) = cyl_wall_sheet_keyed(
                &mut body,
                CylFrame::canonical(1.0),
                on,
                (from, from + TURN),
                heights,
                Tol::witness(),
            );
            on = CylKey::Shared(key);
            (face, key)
        });
        let (faces, key) = (made.map(|m| m.0), made[0].1);
        let net = Surface::Nurbs(Arc::new(ring_over(from, 0.0, wall)));
        let mut body = body.with_surface_moved_for_tests(key, net.clone()).unwrap();
        crate::mint_pcurves_of(&mut body, &faces, Tol::witness()).expect("the walls' rows");
        (body, faces, key, net)
    }

    /// **The corners that stand on a side are the walls', held once each
    /// whatever order anything is asked in**: two faces on each of two rings
    /// that meet along part of a rim, so each wall has a corner inside the
    /// other's side. Each is an edge and a vertex of one face pair of the
    /// four alone. Both are held whichever pair the door asks first and
    /// whichever landing is given first or twice, and are found by every face
    /// pair on the walls.
    ///
    /// Red where one face pair alone is asked for its landings, and where a
    /// landing given twice is held twice.
    #[test]
    fn corners_on_a_side_are_held_once_whatever_order_they_are_asked_in() {
        use crate::boolean::section_table::SectionTable;
        use crate::boolean::{Landed, Operand};
        let (a, low, ka, sa) = stacked(0.0, [(0.0, 0.5), (0.5, 1.0)], (0.0, 1.0));
        let (b, high, kb, sb) = stacked(0.25, [(1.0, 1.5), (1.5, 2.0)], (1.0, 2.0));
        // The vertex of `x` at `azimuth` on the rim, and the rim of `y`.
        let landing = |edge_of, x: &Body<f64>, y: &Body<f64>, azimuth: f64| {
            let at = Point3::new(azimuth.cos(), azimuth.sin(), 1.0);
            let (vertex, _) = (x.vertex_points())
                .find(|(_, p)| p.distance(at) < 1e-6)
                .expect("the corner");
            let (_, rim) = (y.half_edges())
                .find(|&(he, _)| {
                    let (c, t0, t1) = crate::pcurves::half_edge_carrier(y, he).expect("described");
                    [t0, 0.5 * (t0 + t1), t1]
                        .iter()
                        .all(|&t| (c.eval(t).z - 1.0).abs() < 1e-6)
                })
                .expect("the rim");
            Landed {
                edge_of,
                vertex,
                edge: rim.edge,
            }
        };
        let on_a = landing(Operand::A, &b, &a, 0.25);
        let on_b = landing(Operand::B, &a, &b, TURN);
        let pairs = [(0, 0), (0, 1), (1, 0), (1, 1)];
        let held = |order: &[(usize, usize)], landed: &[Landed]| {
            let mut reader = SectionTable::reader(None, None, band());
            for &(i, k) in order {
                let _ = reader.hold_splines((&a, low[i], ka, &sa), (&b, high[k], kb, &sb), &[]);
            }
            let mut table = reader.finish();
            table.hold_landings(&a, &b, landed);
            let all = pairs.map(|(i, k)| {
                let mut stands = table.stands((&a, low[i]), (&b, high[k])).to_vec();
                stands.sort_by_key(|p| p.of);
                stands
            });
            assert!(all.iter().all(|s| *s == all[0]), "{order:?}: {all:?}");
            all[0].clone()
        };
        let want = held(&pairs, &[on_a, on_b]);
        assert_eq!(want.len(), 2, "one each way: {want:?}");
        assert_ne!(want[0].of, want[1].of, "{want:?}");
        for turn in 0..4 {
            for back in [false, true] {
                let mut order: Vec<_> = (0..4).map(|k| pairs[(k + turn) % 4]).collect();
                if back {
                    order.reverse();
                }
                for landed in [vec![on_a, on_b], vec![on_b, on_a], vec![on_a, on_b, on_a]] {
                    let got = held(&order, &landed);
                    assert_eq!(got, want, "{order:?}, {landed:?}");
                }
            }
        }
        assert_eq!(held(&pairs, &[]), []);
    }

    /// `body`, a sheet, as the glue door reads it: a finished body has a
    /// surface on every face, so the one that is not `wall` is given the
    /// plane through the origin of `normal`.
    fn backed(body: Body<f64>, wall: FaceKey, normal: geom_core::Vec3<f64>) -> Body<f64> {
        let back = body.faces().map(|(key, _)| key).find(|&key| key != wall);
        let slot = body.get_face(back.unwrap()).unwrap().surface;
        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), normal, geom_core::Vec3::unit_z()),
        };
        body.with_surface_moved_for_tests(slot, plane).unwrap()
    }

    /// **What the glue door decides about two walls' faces stays on its
    /// record**, inside the pair's candidate: the section is read later, by
    /// the guard and the join, with the rows and corners handed in as facts,
    /// and nobody decides them again. The door leaves what
    /// [`super::add_shared`] decides alone, in order, and names the pair
    /// standing; one with a row that did not certify it names unread, with
    /// what was decided. Red where the door answers clear, where it gathers
    /// outside the candidate, where a refused row reads as standing, and
    /// where the guard does not return a refused row's finding.
    #[test]
    fn what_the_door_decides_of_two_walls_stays_on_its_record() {
        use crate::boolean::Glue;
        use crate::boolean::glue::section_door;
        use crate::face_boxes::Indexed;
        use geom_core::k_stats::{Bracket, CandidateRead, Verdict};
        let said = |verdicts: &[Verdict]| -> Vec<_> {
            verdicts.iter().map(|v| (v.predicate, v.sign)).collect()
        };
        for (push, certifies) in [(0.0, true), (in_band_push(), false)] {
            // The corners are read off the rows that a finished body stores,
            // so each sheet is minted, and `b` is bent after.
            let whole = (0.0, 1.0);
            let ((a, f, sf), (b, g, _)) = (sheet_over(whole, whole), sheet_over(whole, whole));
            let sg = Surface::Nurbs(Arc::new(ring(push)));
            let slot = b.get_face(g).unwrap().surface;
            let b = b.with_surface_moved_for_tests(slot, sg.clone()).unwrap();
            let a = backed(a, f, geom_core::Vec3::unit_x());
            let b = backed(b, g, geom_core::Vec3::unit_y());
            let bracket = Bracket::open();
            let alone = shared((&a, f, &sf), (&b, g, &sg));
            let want = bracket.finish();
            assert_eq!(alone.is_ok(), certifies, "the premise at {push:e}");
            let (ia, ib) = (Indexed::fresh(&a, band()), Indexed::fresh(&b, band()));
            let bracket = Bracket::open();
            let (table, _) = section_door(&ia, &ib, (&Glue::none(), &[]), None, band());
            let record = bracket.finish();
            assert_eq!(table.uncertified((&a, f), (&b, g)).is_none(), certifies);
            // The guard returns a refused row's finding before it reads the
            // walls' section, which that row was not handed to.
            let guard =
                crate::boolean::no_event_section_report(&a, &b, &[], Tol::witness()).map(|_| ());
            match guard {
                Ok(()) => assert!(certifies, "the refused row is let past"),
                Err(e) => assert!(
                    !certifies
                        && matches!(e, BooleanError::KnownRowUncertified { face, .. } if face == f),
                    "pushed {push:e}: {e:?}"
                ),
            }
            let named: Vec<_> = (record.marks.iter().filter_map(|m| m.candidate()))
                .map(|(read, _)| read)
                .collect();
            let read = if certifies {
                CandidateRead::Stands
            } else if record.escalations.is_empty() {
                CandidateRead::Unread
            } else {
                CandidateRead::Undecided
            };
            assert_eq!(named, [read], "pushed {push:e}");
            let from = record.marks[0].before;
            assert_eq!(said(&record.verdicts[from..]), said(&want.verdicts));
            assert_eq!(record.escalations.len(), want.escalations.len());
            let corner = super::SplineKnownRead::SharedCorner.erased();
            assert!(
                said(&want.verdicts).iter().any(|v| v.0 == corner),
                "pushed {push:e}: the walls' corners are decided"
            );
        }
    }

    /// **The guard meets no pair of walls that the glue door did not hold**,
    /// though their boxes part by a rounding: both ask one search of the
    /// same operands. The second sheet stands above the first, and its foot
    /// is moved by single roundings across the height where the two faces'
    /// boxes stop meeting. Red where the door holds fewer pairs than the
    /// walk meets, or more.
    #[test]
    fn the_guard_meets_the_walls_that_the_door_held() {
        use crate::boolean::Glue;
        use crate::boolean::glue::{doors_pairs, section_door};
        use crate::boolean::ops::{Exempt, SectionPath, section_pairs};
        use crate::face_boxes::Indexed;
        let (a, f, _) = sheet_over((0.0, 1.0), (0.0, 1.0));
        let a = backed(a, f, geom_core::Vec3::unit_x());
        let read = |foot: f64| {
            let (b, g, _) = sheet_over((foot, 2.0), (foot, 2.0));
            let b = backed(b, g, geom_core::Vec3::unit_y());
            let (ia, ib) = (Indexed::fresh(&a, band()), Indexed::fresh(&b, band()));
            let [met, ..] = doors_pairs(&ia, &ib);
            let none = Glue::none();
            let (table, _) = section_door(&ia, &ib, (&none, &[]), None, band());
            assert_eq!(
                table.held((&a, f), (&b, g)).is_some(),
                met.contains(&(f, g)),
                "at {foot}"
            );
            let walked = section_pairs(
                &ia,
                &ib,
                &table,
                band(),
                SectionPath::Fallback,
                Exempt::Glued(&[]),
                |_, _| false,
                false,
            );
            // A rim in band of the other's refuses its row; that is no pair
            // the door did not hold.
            assert!(
                !matches!(walked, Err(BooleanError::ClassificationInvariant { .. })),
                "at {foot}: {:?}",
                walked.err()
            );
            met.contains(&(f, g))
        };
        // The least foot found to part the boxes, to one rounding.
        let (mut meets, mut parts) = (1.0_f64, 1.5_f64);
        assert!(read(meets) && !read(parts));
        while meets.next_up() < parts {
            let mid = geom::mid_param(meets, parts);
            if read(mid) {
                meets = mid;
            } else {
                parts = mid;
            }
        }
        assert!(
            parts < 1.0 + 1e3 * band().zero(),
            "the boxes part at {parts}"
        );
        for foot in [meets.next_down(), parts.next_up()] {
            assert_eq!(read(foot), foot < parts);
        }
    }

    /// **A row that does not certify refuses the face pair that asked for
    /// it, and no other on the two walls**: `A`'s wall is cut in two faces,
    /// `B`'s is bent in band under its low side, and `B`'s face stops short
    /// of that side. The lower face's rim there does not certify, and its
    /// pair keeps the refusal for the guard to return. The upper face has
    /// no edge on that side and neither has `B`'s, so their pair asked for
    /// nothing. Red where one refusal is kept for the two walls, and where
    /// the row is left out with no word.
    #[test]
    fn a_row_that_does_not_certify_refuses_its_own_face_pair() {
        use crate::boolean::section_table::SectionTable;
        let mut a = Body::<f64>::new();
        let mut on = CylKey::Bare;
        let faces = [(0.0, 0.5), (0.5, 1.0)].map(|heights| {
            let (face, key) = cyl_wall_sheet_keyed(
                &mut a,
                CylFrame::canonical(1.0),
                on,
                (0.0, TURN),
                heights,
                Tol::witness(),
            );
            on = CylKey::Shared(key);
            (face, key)
        });
        let [(lower, ka), (upper, _)] = faces;
        let sa = Surface::Nurbs(Arc::new(ring(0.0)));
        let a = a.with_surface_moved_for_tests(ka, sa.clone()).unwrap();
        for (push, refused) in [(0.0, false), (in_band_push(), true)] {
            let (b, g, _) = sheet_over((0.5, 1.0), (0.0, 1.0));
            let kb = b.get_face(g).unwrap().surface;
            let sb = Surface::Nurbs(Arc::new(ring(push)));
            let b = b.with_surface_moved_for_tests(kb, sb.clone()).unwrap();
            for order in [[lower, upper], [upper, lower]] {
                let mut reader = SectionTable::reader(None, None, band());
                for f in order {
                    let _ = reader.hold_splines((&a, f, ka, &sa), (&b, g, kb, &sb), &[]);
                }
                let table = reader.finish();
                let kept = |f| table.uncertified((&a, f), (&b, g));
                assert_eq!(
                    matches!(kept(lower), Some(BooleanError::KnownRowUncertified { .. })),
                    refused,
                    "pushed {push:e}: {:?}",
                    kept(lower)
                );
                assert!(kept(upper).is_none(), "pushed {push:e}: {:?}", kept(upper));
            }
        }
    }

    /// How many corners are handed in on `F`'s sides, for `G`'s vertex at
    /// the azimuth 0.25 and the height `foot`, said to have landed on each
    /// of `F`'s edges in turn, in either order of the pair.
    fn stands(
        (a, f, sf): &(Body<f64>, FaceKey, Surface<f64>),
        (b, g, sg): &(Body<f64>, FaceKey, Surface<f64>),
        foot: f64,
    ) -> Vec<usize> {
        let at = Point3::new(0.25_f64.cos(), 0.25_f64.sin(), foot);
        let (vertex, _) = b
            .vertex_points()
            .find(|(_, p)| p.distance(at) < 1e-4)
            .expect("the sheet's corner");
        assert!(
            super::corners(b, *g, sg.spline_chart().expect("a spline wall"))
                .iter()
                .any(|(_, p)| p.distance(at) < 1e-4),
            "the vertex is at a corner of its wall"
        );
        let mut edges: Vec<_> = a.half_edges().map(|(_, he)| he.edge).collect();
        edges.sort_unstable();
        edges.dedup();
        let mut handed = Vec::new();
        for edge in edges {
            let landed = |edge_of| {
                [crate::boolean::Landed {
                    edge_of,
                    vertex,
                    edge,
                }]
            };
            let read =
                |x, y, landed: &[crate::boolean::Landed]| shared_landed(x, y, landed).stands.len();
            let ab = read((a, *f, sf), (b, *g, sg), &landed(super::Operand::A));
            let ba = read((b, *g, sg), (a, *f, sf), &landed(super::Operand::B));
            assert_eq!(ab, ba, "either order");
            handed.push(ab);
        }
        handed
    }

    /// **A corner is handed in on the one side it is proved to stand on**:
    /// on the rim it stands on to within the band's zero, and on no other
    /// edge it is said to have landed on. Off the rim in the band or past
    /// it, or on an edge that is no side of its wall, it is handed in
    /// nowhere.
    #[test]
    fn a_corner_is_handed_in_on_the_side_it_is_proved_on_alone() {
        let low = sheet_over((0.0, 1.0), (0.0, 1.0));
        let (zero, past) = (band().zero(), band().escalate());
        for (off, handed) in [
            (0.0, 1),
            (0.5 * zero, 1),
            (-0.5 * zero, 1),
            (2.0 * zero, 0),
            (-2.0 * zero, 0),
            (3.0 * past, 0),
        ] {
            let high = sheet_from(0.25, (1.0 + off, 2.0), (1.0 + off, 2.0));
            let got = stands(&low, &high, 1.0 + off);
            assert_eq!(got.iter().sum::<usize>(), handed, "{off:e} off: {got:?}");
        }
        let short = sheet_over((0.0, 0.5), (0.0, 1.0));
        let high = sheet_from(0.25, (0.5, 1.5), (0.5, 1.5));
        let got = stands(&short, &high, 0.5);
        assert_eq!(got.iter().sum::<usize>(), 0, "no side: {got:?}");
    }

    /// **Where on the side the corner stands is read along the side**: on the
    /// ring's rim, a row of its chart, and on its straight end, a column.
    #[test]
    fn a_corner_stands_where_it_is_on_a_row_and_on_a_column() {
        use geom_brep::ssi::{ChartAxis, ChartEnd};
        let (a, f, sf) = sheet_over((0.0, 1.0), (0.0, 1.0));
        for (fixed, from, foot, azimuth) in [
            (ChartAxis::V, 0.25, 1.0, 0.25_f64),
            (ChartAxis::U, -TURN, 0.4, 0.0),
        ] {
            let heights = (foot, foot + 1.0);
            let (b, g, sg) = sheet_from(from, heights, heights);
            let at = Point3::new(azimuth.cos(), azimuth.sin(), foot);
            let (vertex, _) = b
                .vertex_points()
                .find(|(_, p)| p.distance(at) < 1e-6)
                .expect("the sheet's corner");
            let landed: Vec<_> = a
                .half_edges()
                .map(|(_, he)| crate::boolean::Landed {
                    edge_of: super::Operand::A,
                    vertex,
                    edge: he.edge,
                })
                .collect();
            let known = shared_landed((&a, f, &sf), (&b, g, &sg), &landed);
            assert!(!known.stands.is_empty(), "{fixed:?}: handed in");
            let net = sf.spline_chart().unwrap();
            for stand in &known.stands {
                assert_eq!(stand.side.fixed, fixed);
                let held = |(lo, hi): (f64, f64)| match stand.side.end {
                    ChartEnd::Low => lo,
                    ChartEnd::High => hi,
                };
                let p = match fixed {
                    ChartAxis::U => sf.eval(held(net.knot_values_u().domain()), stand.at),
                    ChartAxis::V => sf.eval(stand.at, held(net.knot_values_v().domain())),
                };
                assert!(p.distance(at) < 1e-9, "{fixed:?}: {p:?}");
            }
        }
    }

    /// `net` with its two axes exchanged.
    fn transposed(net: &NurbsSurface<f64>) -> NurbsSurface<f64> {
        let (nu, nv) = net.control_counts();
        let order: Vec<usize> = (0..nv)
            .flat_map(|iv| (0..nu).map(move |iu| iu * nv + iv))
            .collect();
        NurbsSurface::new(
            net.knot_values_v().clone(),
            net.knot_values_u().clone(),
            order.iter().map(|&i| net.control()[i]).collect(),
            order.iter().map(|&i| net.weights()[i]).collect(),
        )
        .unwrap()
    }

    /// **It is the vertex that landed, on both walls**: a wall's corner on
    /// the side is not handed in for a vertex off it, whether the vertex
    /// stands past the band's zero from its own wall's corner or is another
    /// of the face's.
    #[test]
    fn a_corner_is_handed_in_for_the_vertex_that_stands_at_it_alone() {
        let low = sheet_over((0.0, 1.0), (0.0, 1.0));
        let zero = band().zero();
        for (off, handed) in [(0.5 * zero, 1), (2.0 * zero, 0), (-2.0 * zero, 0)] {
            let foot = 1.0 + off;
            let (body, face, _) = sheet_from(0.25, (foot, 2.0), (foot, 2.0));
            let on = Surface::Nurbs(Arc::new(ring_over(0.25, 0.0, (1.0, 2.0))));
            let key = body.get_face(face).unwrap().surface;
            let body = body.with_surface_moved_for_tests(key, on.clone()).unwrap();
            let got = stands(&low, &(body, face, on), foot);
            assert_eq!(got.iter().sum::<usize>(), handed, "{off:e} off: {got:?}");
        }
        let high = sheet_from(0.25, (1.0, 2.0), (1.0, 2.0));
        let got = stands(&low, &high, 2.0);
        assert_eq!(got.iter().sum::<usize>(), 0, "the vertex above: {got:?}");
    }

    /// **A line's image on part of a side is certified or it is no row**,
    /// whichever way the line runs and whether the side is a row or a column
    /// of the chart: on a side run at an even speed it is
    /// offered and certifies, and on one run unevenly it is not offered, or
    /// its certificate refuses.
    #[test]
    fn a_line_on_part_of_a_side_run_unevenly_gives_no_row() {
        let wall = |middle: f64| {
            let net = |v: f64| [0.0, middle, 1.0].map(|x| Point3::new(x, v, 0.3 * v * x));
            let control = (0..3).flat_map(|j| [net(0.0)[j], net(1.0)[j]]).collect();
            Surface::Nurbs(Arc::new(
                NurbsSurface::new(
                    KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
                    KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
                    control,
                    vec![1.0; 6],
                )
                .unwrap(),
            ))
        };
        for (from, to) in [(0.2, 0.6), (0.6, 0.2), (0.0, 0.6), (0.6, 0.0)] {
            let dir = geom_core::Vec3::new(f64::signum(to - from), 0.0, 0.0);
            let line = geom::Curve3::line(
                Point3::new(from, 0.0, 0.0),
                geom_core::UnitVec3::chord(dir).0,
            );
            let span = (0.0, f64::abs(to - from));
            let row = |middle: f64, columns: bool| {
                let wall = match wall(middle) {
                    Surface::Nurbs(net) if columns => Surface::Nurbs(Arc::new(transposed(&net))),
                    wall => wall,
                };
                let pcurve = crate::pcurves::side_image_of(&line, span, &wall, band())?;
                let (t0, t1) = span;
                let image = geom_brep::ChartImage::Image { pcurve, t0, t1 };
                geom_brep::certify_side_row(&wall, &image, (&line, span), band()).ok()
            };
            for columns in [false, true] {
                let what = format!("{from} to {to}, columns {columns}");
                assert!(row(0.5, columns).is_some(), "{what}: an even side");
                for middle in [0.3, 0.45, 0.5 + 1e-4] {
                    assert!(row(middle, columns).is_none(), "{what}: middle {middle}");
                }
            }
        }
    }

    /// A sheet over the azimuths `us` and the heights `vs`, on `net`.
    fn sheet_on(
        net: NurbsSurface<f64>,
        us: (f64, f64),
        vs: (f64, f64),
    ) -> (Body<f64>, FaceKey, Surface<f64>) {
        let mut body = Body::<f64>::new();
        let (key, cyl) = cyl_wall_sheet_keyed(
            &mut body,
            CylFrame::canonical(1.0),
            CylKey::Bare,
            us,
            vs,
            Tol::witness(),
        );
        let net = Surface::Nurbs(Arc::new(net));
        let body = body.with_surface_moved_for_tests(cyl, net.clone()).unwrap();
        (body, key, net)
    }

    /// `net` with its control points through `at`, its `u` run backwards
    /// where `back`.
    fn moved(
        net: &NurbsSurface<f64>,
        back: bool,
        at: impl Fn(Point3<f64>) -> Point3<f64>,
    ) -> NurbsSurface<f64> {
        let (nu, nv) = net.control_counts();
        let order: Vec<usize> = (0..nu)
            .map(|iu| if back { nu - 1 - iu } else { iu })
            .flat_map(|iu| (0..nv).map(move |iv| iu * nv + iv))
            .collect();
        NurbsSurface::new(
            net.knot_values_u().clone(),
            net.knot_values_v().clone(),
            order.iter().map(|&i| at(net.control()[i])).collect(),
            order.iter().map(|&i| net.weights()[i]).collect(),
        )
        .unwrap()
    }

    /// `net` scaled by `r` about the axis.
    fn scaled(net: &NurbsSurface<f64>, back: bool, r: f64) -> NurbsSurface<f64> {
        moved(net, back, |p| Point3::new(r * p.x, r * p.y, p.z))
    }

    /// **A side that two walls share is one row over its whole length**,
    /// where the faces' edges cover a part of it, one face's alone or part
    /// each, or none of it, and where the other wall runs the other way and
    /// stands half of ε off. So it is whichever face is asked first, and at
    /// every point of the row the two images are one point of the walls to
    /// that ε.
    #[test]
    fn a_side_two_walls_share_is_handed_in_whole_whatever_its_edges_cover() {
        let low = ring_over(0.0, 0.0, (0.0, 1.0));
        let high = ring_over(0.0, 0.0, (1.0, 2.0));
        let off = 0.5 * band().zero();
        let back = scaled(&high, true, 1.0 + off);
        for (what, wall, top, foot) in [
            ("part each", &high, 1.0, 1.0),
            ("one face's alone", &high, 0.5, 1.0),
            ("neither's", &high, 0.5, 1.5),
            ("run backwards", &back, 1.0, 1.0),
        ] {
            let (a, f, sf) = sheet_on(low.clone(), (0.0, 0.4), (0.0, top));
            let (b, g, sg) = sheet_on(wall.clone(), (0.4, 0.8), (foot, 2.0));
            let (fa, gb) = ((&a, f, &sf), (&b, g, &sg));
            for (first, second) in [(fa, gb), (gb, fa)] {
                let known = shared(first, second).expect("shared");
                let [row] = &known.rows[..] else {
                    panic!("{what}: {} rows", known.rows.len())
                };
                assert_eq!(row.images[0].params(), (0.0, 1.0), "{what}");
                for k in 0..=8 {
                    let t = f64::from(k) / 8.0;
                    let on = |i: usize, wall: &Surface<f64>| {
                        let c = row.images[i].pcurve().eval(t);
                        wall.eval(c.x, c.y)
                    };
                    let gap = (on(0, first.2) - on(1, second.2)).norm();
                    assert!(gap <= 1.01 * off + 1e-15, "{what} at {t}: {gap:e}");
                }
            }
        }
    }

    /// **A side is handed in whole on both certificates alone.** Where the
    /// other wall stands past ε off it, in the band or past the band, or
    /// holds a part of it, no whole side is handed in and the edges are
    /// asked, each for its own stretch.
    #[test]
    fn a_side_one_wall_does_not_hold_whole_is_not_handed_in() {
        let low = ring_over(0.0, 0.0, (0.0, 1.0));
        let high = ring_over(0.0, 0.0, (1.0, 2.0));
        let sf = Surface::Nurbs(Arc::new(low.clone()));
        let side = geom_brep::ssi::ChartSide {
            fixed: geom_brep::ssi::ChartAxis::V,
            end: geom_brep::ssi::ChartEnd::High,
        };
        let whole = |net: NurbsSurface<f64>| {
            super::whole_side(&sf, side, &Surface::Nurbs(Arc::new(net)), band()).is_some()
        };
        let zero = band().zero();
        for back in [false, true] {
            for (k, held) in [
                (0.0, true),
                (0.5, true),
                (-0.5, true),
                (2.0, false),
                (5.0, false),
                (20.0, false),
                (1e3, false),
            ] {
                assert_eq!(whole(scaled(&high, back, 1.0 + k * zero)), held, "{k} ε");
            }
        }
        // A wall bent off the side between the pick's points, so that the
        // certificate alone refuses it.
        let up = |p: Point3<f64>| Point3::new(p.x, p.y, p.z + 1.0);
        let (curve, span, _) = geom_brep::chart_side_curve(&sf, side).unwrap();
        for push in [in_band_push(), 1e-3] {
            let bent = moved(&ring(push), false, up);
            let wall = Surface::Nurbs(Arc::new(bent.clone()));
            assert!(
                crate::pcurves::side_image_of(&curve, span, &wall, band()).is_some(),
                "bent by {push:e}: the pick shows the side"
            );
            assert!(!whole(bent), "bent by {push:e}");
        }
        let turned = moved(&ring_from(0.3, 0.0), false, up);
        assert!(!whole(turned.clone()), "part of the side");
        let (a, f, sf) = sheet_on(low, (0.0, 0.4), (0.0, 1.0));
        let (b, g, sg) = sheet_on(turned, (0.8, 1.2), (1.0, 2.0));
        let known = shared((&a, f, &sf), (&b, g, &sg)).expect("shared");
        let [row] = &known.rows[..] else {
            panic!("{} rows", known.rows.len())
        };
        let span = row.images[0].params();
        assert_eq!(span, (0.8, 1.2), "`G`'s rim alone");
    }

    /// **A corner that two walls share is handed in once, whatever the cuts
    /// left of it**: by the faces' vertices where both have one there, and
    /// else by the walls, where the two are proved one point. Past the band's
    /// zero, in the band or past it, a corner with no vertex is not handed
    /// in. The pair clears by it from either side.
    #[test]
    fn a_corner_two_walls_share_is_handed_in_whatever_its_faces_cover() {
        let low = ring_over(0.0, 0.0, (0.0, 1.0));
        let up = |p: Point3<f64>| Point3::new(p.x, p.y, p.z + 1.0);
        let high = moved(&ring_from(TURN, 0.0), false, up);
        let whole = ((0.0, TURN), (0.0, 1.0));
        let next = ((TURN, 2.0 * TURN), (1.0, 2.0));
        let cut_low = ((0.2, 0.8), (0.2, 0.7));
        let cut_high = ((TURN + 0.2, TURN + 0.8), (1.3, 2.0));
        for (what, f, g, k, held, cut) in [
            ("both", whole, next, 0.0, 1, 0),
            ("the first cut", cut_low, next, 0.0, 0, 1),
            ("the second cut", whole, cut_high, 0.0, 0, 1),
            ("each cut", cut_low, cut_high, 0.0, 0, 1),
            ("half an ε off", cut_low, cut_high, 0.5, 0, 1),
            ("two ε off", cut_low, cut_high, 2.0, 0, 0),
            ("twenty ε off", cut_low, cut_high, 20.0, 0, 0),
        ] {
            let wall = scaled(&high, false, 1.0 + k * band().zero());
            let (mut a, fa, sf) = sheet_on(low.clone(), f.0, f.1);
            let (mut b, gb, sg) = sheet_on(wall, g.0, g.1);
            // The images a finished body stores, which a face's own corners
            // are read off.
            if k == 0.0 {
                crate::mint_pcurves_of(&mut a, &[fa], Tol::witness()).expect("rows");
                crate::mint_pcurves_of(&mut b, &[gb], Tol::witness()).expect("rows");
            }
            let (x, y) = ((&a, fa, &sf), (&b, gb, &sg));
            for (first, second) in [(x, y), (y, x)] {
                let known = shared(first, second).expect("shared");
                let handed = (known.corners.len(), known.cut_corners.len());
                assert_eq!(handed, (held, cut), "{what}");
                assert!(known.rows.is_empty(), "{what}");
                if held + cut == 1 {
                    let lane = Some(geom_brep::SsiLane::marched());
                    let got =
                        geom_brep::spline_pair_section(first.2, second.2, known, lane, band());
                    assert!(got.is_ok(), "{what}: {:?}", got.err());
                }
            }
        }
        // A wall in two faces, one of which has the corner.
        let sheet = |net: &NurbsSurface<f64>, (us, vs): ((f64, f64), (f64, f64))| {
            let (mut body, key, wall) = sheet_on(net.clone(), us, vs);
            crate::mint_pcurves_of(&mut body, &[key], Tol::witness()).expect("rows");
            (body, key, wall)
        };
        let faces = [sheet(&low, cut_low), sheet(&low, whole)];
        let (b, g, sg) = sheet(&high, next);
        for order in [[0, 1], [1, 0]] {
            let mut known = super::Known::default();
            for k in order {
                let (a, f, sf) = &faces[k];
                super::add_shared(&mut known, (a, *f, sf), (&b, g, &sg), &[], band())
                    .expect("reads");
            }
            let geom_brep::KnownPair {
                corners,
                cut_corners,
                ..
            } = known.pair;
            assert_eq!((corners.len(), cut_corners.len()), (1, 0), "{order:?}");
        }
    }

    /// The wall on [`ring_over`]'s rim at `z = 1`, quadratic in height,
    /// which leans outward as it rises, but about the net's columns `dips`
    /// turns down and back through the wall below that rim.
    fn dipping(dips: &[usize]) -> NurbsSurface<f64> {
        let ring = ring_over(0.0, 0.0, (1.0, 2.0));
        let (nu, nv) = ring.control_counts();
        let (mut control, mut weights) = (Vec::new(), Vec::new());
        for iu in 0..nu {
            let (p, w) = (ring.control()[nv * iu], ring.weights()[nv * iu]);
            let column = if dips.contains(&iu) {
                [(1.0, 1.0), (1.6, 0.6), (0.6, 0.2)]
            } else {
                [(1.0, 1.0), (1.3, 1.5), (1.6, 2.0)]
            };
            for (r, z) in column {
                control.push(Point3::new(r * p.x, r * p.y, z));
                weights.push(w);
            }
        }
        NurbsSurface::new(
            ring.knot_values_u().clone(),
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
            control,
            weights,
        )
        .unwrap()
    }

    /// The azimuths, over a grid of `wall`'s chart, at which it runs down
    /// through the unit cylinder between `z = 0` and `z = 1`, where
    /// [`ring_over`]'s wall stands.
    fn meets_below(wall: &NurbsSurface<f64>) -> Vec<f64> {
        let on = |i: u32, j: u32| wall.eval(f64::from(i) / 64.0, f64::from(j) / 64.0);
        let r = |p: Point3<f64>| p.x.hypot(p.y);
        (0..=64)
            .filter(|&i| {
                (1..64).any(|j| {
                    let (p, q) = (on(i, j), on(i, j + 1));
                    r(p) > 1.0 && r(q) <= 1.0 && p.z < 1.0 && q.z > 0.0
                })
            })
            .map(|i| on(i, 0))
            .map(|p| p.y.atan2(p.x))
            .collect()
    }

    /// **The whole side answers for the side alone**: two walls that share
    /// one and meet again below it are not cleared, where they meet at the
    /// faces and where they meet at azimuths past both faces alone. The
    /// same faces on walls that share the side and nothing else clear.
    #[test]
    fn walls_that_share_a_side_and_meet_again_are_not_cleared() {
        let read = |wall: &NurbsSurface<f64>| {
            let low = ring_over(0.0, 0.0, (0.0, 1.0));
            let (a, f, sf) = sheet_on(low, (0.0, 0.3), (0.0, 1.0));
            let (b, g, sg) = sheet_on(wall.clone(), (0.3, 0.6), (1.0, 2.0));
            let known = shared((&a, f, &sf), (&b, g, &sg)).expect("shared");
            assert_eq!(known.rows.len(), 1, "the side alone is handed in");
            let lane = Some(geom_brep::SsiLane::marched());
            geom_brep::spline_pair_section(&sf, &sg, known, lane, band())
        };
        let leans = dipping(&[]);
        assert!(meets_below(&leans).is_empty());
        let clear = read(&leans);
        assert!(clear.is_ok(), "the side alone: {:?}", clear.err());
        for (what, dips) in [("at the faces", [0, 1]), ("past the faces", [4, 4])] {
            let wall = dipping(&dips);
            let met = meets_below(&wall);
            assert!(!met.is_empty(), "{what}: the walls meet");
            assert_eq!(what == "past the faces", met.iter().all(|&a| a > 0.6));
            let refused = read(&wall).err();
            assert!(
                matches!(
                    refused,
                    Some(geom_brep::SectionError::Pinched { predicate })
                        if predicate == geom_brep::PairTangency::Boundary.erased()
                ),
                "{what}: {refused:?}"
            );
        }
    }

    /// The refusal's standing is its payload's: a certificate that read
    /// the rim in band ranks by its margin, which a tighter tolerance may
    /// decide, not a limit no tolerance moves.
    #[test]
    fn an_in_band_known_row_refusal_is_not_a_limit_no_tolerance_moves() {
        let (a, f, sf) = sheet(0.0);
        let (b, g, sg) = sheet(in_band_push());
        let Err(e) = shared((&a, f, &sf), (&b, g, &sg)) else {
            panic!("refuses")
        };
        assert!(
            matches!(
                e.refusal(),
                Ok(geom_core::ladder::Refusal::Margin(_) | geom_core::ladder::Refusal::InBand)
            ),
            "an in-band reading stands in band: {:?}: {e}",
            e.refusal()
        );
    }

    /// Bent past the band, the certificate reads the rim off `G`'s wall:
    /// a definite miss, whose class is not the in-band one.
    #[test]
    fn a_known_row_read_off_its_wall_is_no_margin_a_tolerance_decides() {
        let (a, f, sf) = sheet(0.0);
        let (b, g, sg) = sheet(1e-3);
        let Err(e) = shared((&a, f, &sf), (&b, g, &sg)) else {
            panic!("refuses")
        };
        assert!(
            !matches!(
                e.refusal(),
                Ok(geom_core::ladder::Refusal::Margin(_) | geom_core::ladder::Refusal::InBand)
            ),
            "a definite miss stands apart from a reading in band: {:?}: {e}",
            e.refusal()
        );
    }

    /// A dual on the same pair answers as its base: the row door runs its
    /// checks on the value channel and holds no record
    /// (`PcurveCache::through_the_door`), so the picked row's refusal is
    /// the base's finding, and site 1's derive refuses the bent rim.
    #[test]
    fn a_dual_reaches_the_known_rows_certificate() {
        use geom_core::Dual64;
        let (a, f, sf) = sheet_at::<Dual64>(0.0);
        let (b, g, sg) = sheet_at::<Dual64>(in_band_push());
        let got = shared((&a, f, &sf), (&b, g, &sg));
        assert!(
            matches!(got, Err(BooleanError::KnownRowUncertified { .. })),
            "the dual answers as its base: {:?}",
            got.map(|k| k.rows.len())
        );
        // Site 1 at a dual: the bent rim's own derive.
        let (a, f, _) = sheet_at::<Dual64>(in_band_push());
        let refusing = a
            .half_edges()
            .map(|(k, _)| k)
            .filter(|&h| a.face_of_half_edge(h) == Some(f))
            .filter(|&h| crate::pcurves::pcurve_of(&a, h, band()).is_err())
            .count();
        assert_eq!(refusing, 1, "the bent rim's derive refuses at the dual");
    }
}
