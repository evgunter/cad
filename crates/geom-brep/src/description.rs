//! U2's **collapsed edge description** (`docs/PCURVE-UNIFY-DESIGN.md`,
//! ratified 2026-08-15): the form `geom-brep` certifies and stores,
//! in which every conventional edge is ONE thing — a chart surface
//! and the edge's image in that chart.
//!
//! # The taxonomy, after the collapse
//!
//! [`EdgeDescription`] has five arms: two intrinsic, two conventional
//! and the scaffolding door (and [`EdgeDescriptionSpec`] is its
//! pre-mint twin, the form a CONSTRUCTION states — see that type for
//! why the input needs one):
//!
//! - the two INTRINSIC arms ([`EdgeDescription::Intersection`],
//!   [`EdgeDescription::TangentIntersection`]) are D2's, untouched —
//!   the surfaces determine the locus and the description names them;
//! - [`EdgeDescription::OnPair`] is a locus two DISTINCT surfaces
//!   under-determine (D2): the carrier is the defining data, certified
//!   by incidence on both surfaces. It names no chart, because a chart
//!   key there records nothing about the locus — each face's pcurve is
//!   its own derived cache;
//! - [`EdgeDescription::Chart`] is U2's one conventional form,
//!   `(surface, Pcurve)`, for a locus ONE chart defines (wraps, iso
//!   lines, splits whose two faces share one surface, stated spline
//!   isos). `Seam` and `IsoCurve` were not two classes
//!   of locus; they were two ways of writing a chart image down, and
//!   the certification lanes that DO differ survive where they belong
//!   — as [`Pcurve`]'s exactness variants;
//! - [`EdgeDescription::Scaffold`] is the fenced scaffolding door
//!   (D3, Ev 2026-08-27): a [`MappedCurve`] is legal as a
//!   description only while TRANSIENT. Tier 3 refuses it at rest.
//!
//! # The certified statement (D1)
//!
//! One meter: `|C(t) − S(P(t))| ≤ ε`, C4 verbatim, at the
//! certification schedule and on the carrier's OWN parameter (the
//! parameter [`Pcurve`] is defined on). A wrap edge
//! ([`ChartCurve::wrap`]) is not a second form either: it is a chart
//! image owing the same meter, whose flag says its two halves bound
//! one face across which the chart closes; where it sits is the
//! construction's, and what places its halves a period apart is the
//! loop walk's certified joint.
//!
//! The alternative that was rejected: keeping `Seam` a peer variant.
//! It is cheaper and it forfeits the headline — one conventional
//! form — the migration exists for.
//!
//! # The authority record (U2 Q3)
//!
//! [`EdgeAuthority`] is the per-edge kernel datum that records whether
//! a sketch entity declared the locus, and with what source: the
//! declaration doors carry and transport it (a split restricts it, an
//! offset or a rigid motion moves it). Sketch truth is recorded, not
//! derived. Tier 3's prefer-intrinsic rules (`topo`'s
//! `TransverseNotIntrinsic` / `TangentNotIntrinsic`) do not read it:
//! they key on the description's form (D2).

use geom_core::Real;

use crate::keys::SurfaceKey;
pub use crate::keys::SurfacePair;
use crate::mapped::MappedCurve;
use crate::pcurve_cache::Pcurve;

geom_core::decisions! {
    /// Whether a row's image is a plain chart line, channel by channel.
    pub enum RowChannel {
        /// The channel has no harmonic part.
        Harmonic,
        /// The channel does not move over the span.
        Slope,
    }
}

/// U2's ONE conventional description form: a chart surface and the
/// edge's image in that chart (module docs).
///
/// The certified statement is the unified meter `|C(t) − S(P(t))| ≤ ε`
/// (D1). `pcurve` is on the carrier's own parameter — the same
/// contract [`Pcurve`] carries everywhere else, so a description's
/// image and a stored cache's image are the same object under the
/// same parameterization, which is what makes the two comparable at
/// all.
#[derive(Clone, Debug)]
pub struct ChartCurve<T: Real> {
    /// The chart the edge's locus is described IN (a body-arena key,
    /// lineage-scoped per Q1 — see [`crate::keys`]).
    pub surface: SurfaceKey,
    /// The edge's image in that chart, on the carrier's parameter.
    /// Behind a box, as in [`EdgeDescriptionSpec::Chart`].
    pub pcurve: Box<Pcurve<T>>,
    /// D1's **wrap edge**: both halves of this edge bound one face,
    /// across which that face's chart closes in one of its periodic
    /// directions — read off the carrier's chart class (a meridian
    /// wraps `u`, a torus parallel wraps `v`, a closed spline net's
    /// boundary column wraps `u`). It sits wherever the construction
    /// cut the wall. The image is the one meter's like every other; the
    /// loop walk's certified joint places the two halves a period
    /// apart, and tier 3 holds the two halves to one face.
    ///
    /// It is a claim about THIS EDGE and its face, not about the
    /// surface.
    pub wrap: bool,
}

/// The **authority record** (U2 Q3): who determined this edge's
/// locus. Per-edge kernel data, because the doors that transport a
/// declaration must read it and the naming layer is invisible to the
/// kernel.
///
/// `Copy` — [`MappedCurve`] is plain sketch data with no heap payload,
/// so the record costs nothing to carry.
#[derive(Clone, Copy, Debug, geom_core::MapScalar)]
pub enum EdgeAuthority<T: Real> {
    /// Nothing was declared: the locus is whatever the geometry makes
    /// it. Every intrinsic description, and every conventional chart
    /// image the kernel derived for itself (seams, iso boundaries,
    /// cap rims).
    Derived,
    /// The locus was **declared** by a sketch entity under a sweep map
    /// — the pushforward `MappedCurve` used to say by BEING the
    /// description. The source is kept whole: provenance recorded, not
    /// re-derived.
    Declared(MappedCurve<T>),
}

impl<T: Real> EdgeAuthority<T> {
    /// Whether a modeler DECLARED this locus: provenance, which no ending
    /// reads (D3).
    pub fn is_declared(&self) -> bool {
        matches!(*self, EdgeAuthority::Declared(_))
    }

    /// The declaration a restated description carries
    /// ([`EdgeDescriptionSpec::declared_by`]), if a modeler made one.
    #[must_use]
    pub fn declared(self) -> Option<MappedCurve<T>> {
        match self {
            EdgeAuthority::Declared(mc) => Some(mc),
            EdgeAuthority::Derived => None,
        }
    }
}

/// **Which curve of a pair's intersection an edge is** (D2's selector).
///
/// D2 asks one question of the geometry: is the curve known in advance?
/// Where it must be derived numerically, the selector is a
/// [`CurveSelector::Witness`]: the branch through a point, admitted where its
/// transversality certifies, and owing C2's limb 3 (the branch is the only
/// one near the carrier). Where it is known, the selector is
/// [`CurveSelector::Structural`]: that closed form, certified through each
/// surface's chart-image certificate, owing no limb 3.
#[derive(Clone, Debug, geom_core::MapScalar)]
pub enum CurveSelector<T: Real> {
    /// The branch through this point, the carrier's mid-parameter point. A
    /// spec may say it of a line in two planes, which a construction that
    /// holds their keys alone can't tell from a curve to be found. The door
    /// stores that as the row it is, so no stored description holds one.
    Witness(geom_core::Point3<T>),
    /// A curve known in advance.
    Structural(Structural<T>),
}

impl<T: Real> CurveSelector<T> {
    /// This selector under `pair` re-keyed through `f`: the pair rebuilt
    /// in its new keys' order, and a structural selector's per-surface
    /// data re-ordered with it. The one way a pair is rebuilt under a
    /// selector, so per-surface data never answers for the other surface.
    /// `None` where `f` does.
    pub fn remapped(
        &self,
        pair: SurfacePair,
        mut f: impl FnMut(SurfaceKey) -> Option<SurfaceKey>,
    ) -> Option<(SurfacePair, Self)> {
        self.try_remapped(pair, |k| f(k).ok_or(())).ok()
    }

    /// [`CurveSelector::remapped`] through a total `f`.
    #[must_use]
    pub fn remapped_total(
        &self,
        pair: SurfacePair,
        mut f: impl FnMut(SurfaceKey) -> SurfaceKey,
    ) -> (SurfacePair, Self) {
        let Ok(remapped) = self.try_remapped(pair, |k| Ok::<_, core::convert::Infallible>(f(k)));
        remapped
    }

    pub(crate) fn try_remapped<E>(
        &self,
        pair: SurfacePair,
        mut f: impl FnMut(SurfaceKey) -> Result<SurfaceKey, E>,
    ) -> Result<(SurfacePair, Self), E> {
        let [lo, hi] = pair.keys();
        let (new_lo, new_hi) = (f(lo)?, f(hi)?);
        let new = SurfacePair::new(new_lo, new_hi);
        let selector = match self {
            CurveSelector::Witness(p) => CurveSelector::Witness(*p),
            CurveSelector::Structural(Structural::SharedRow(row)) => {
                let [a, b] = (*row.images).clone();
                let images = if new_lo <= new_hi { [a, b] } else { [b, a] };
                CurveSelector::Structural(Structural::SharedRow(SharedRow {
                    images: Box::new(images),
                }))
            }
            CurveSelector::Structural(Structural::BandRow(row)) => {
                let band = match row.band {
                    k if k == lo => new_lo,
                    k if k == hi => new_hi,
                    other => other,
                };
                CurveSelector::Structural(Structural::BandRow(BandRow { band, ..*row }))
            }
        };
        Ok((new, selector))
    }

    /// This selector, one of `pair`'s, with each image it states replaced
    /// by `f`'s, in the pair's key order, and the row of a band by `row`'s;
    /// a witness states neither and stands.
    ///
    /// **The one walk for a selector whose surfaces' charts or whose
    /// carrier's parameter changed**: an image is a function of both, so
    /// a door that changes either restates each image by its rule for the
    /// change ([`Pcurve::run_back`]). A band's row states no image, since
    /// the band's own description gives it, and says which way the carrier
    /// runs along it: a door that runs the carrier back answers
    /// [`BandRow::run_back`], and one that keeps the parameter the row.
    ///
    /// # Errors
    ///
    /// `f`'s, and `no_row`'s where a shared row's new image is no row
    /// ([`SharedRow::new`]).
    pub fn try_map_images<E>(
        &self,
        pair: SurfacePair,
        mut f: impl FnMut(SurfaceKey, &Pcurve<T>) -> Result<Pcurve<T>, E>,
        row: impl FnOnce(BandRow) -> BandRow,
        no_row: impl FnOnce() -> E,
    ) -> Result<Self, E> {
        Ok(match self {
            CurveSelector::Witness(p) => CurveSelector::Witness(*p),
            CurveSelector::Structural(Structural::SharedRow(shared)) => {
                let ([lo, hi], [a, b]) = (pair.keys(), shared.images());
                let (a, b) = (f(lo, a)?, f(hi, b)?);
                let row = SharedRow::new(pair, (lo, a), (hi, b)).ok_or_else(no_row)?;
                CurveSelector::Structural(Structural::SharedRow(row))
            }
            CurveSelector::Structural(Structural::BandRow(on)) => {
                CurveSelector::Structural(Structural::BandRow(row(*on)))
            }
        })
    }
}

impl<T: geom_core::SpanLocate> CurveSelector<T> {
    /// **This selector over `carrier`'s interval `(t0, t1)`**: the one door
    /// for an edge whose interval moved along its carrier's own parameter (a
    /// split child, a join, a re-anchored end, a mapped carrier). A witness is re-pinned at the
    /// carrier's mid-parameter point, the point its certificate's
    /// mid-parameter pin reads. A structural selector is kept: its images
    /// are functions of the carrier's own parameter, up to whole turns of
    /// their charts, which a door that moved the interval settles with
    /// [`crate::EdgeCurveSpec::placed`]; its certificate decides that the
    /// interval still lies in each wall's row. Where the parameter itself
    /// changed, [`CurveSelector::try_map_images`].
    #[must_use]
    pub fn repinned(&self, carrier: &geom::Curve3<T>, t0: T, t1: T) -> Self {
        match self {
            CurveSelector::Witness(_) => CurveSelector::Witness(carrier.mid_point(t0, t1)),
            structural @ CurveSelector::Structural(_) => structural.clone(),
        }
    }
}

/// **A curve known in advance** (D2's structural selector), by the form
/// that states it. Each form is certified through each surface's
/// chart-image certificate.
#[derive(Clone, Debug, geom_core::MapScalar)]
pub enum Structural<T: Real> {
    /// A row of each surface's chart.
    SharedRow(SharedRow<T>),
    /// The row along which a blend's band meets a support.
    BandRow(BandRow),
}

/// **Which support of a blend's band an edge runs along**: an index into
/// the band's description ([`geom::BlendDescription::supports`]). The
/// chart's convention makes it the edge's row on the band as well, the
/// foot on support `i` lying at `v = i`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BlendFoot {
    /// The foot on the first support, the row `v = 0`.
    First,
    /// The foot on the second, the row `v = 1`.
    Second,
}

impl BlendFoot {
    /// The support's place in the description.
    #[must_use]
    pub fn index(self) -> usize {
        match self {
            Self::First => 0,
            Self::Second => 1,
        }
    }

    /// The foot's row on the band's chart, on the band's own `u`: the
    /// image of a carrier that is the fit's boundary row.
    #[must_use]
    pub fn image<T: Real>(self) -> Pcurve<T> {
        self.image_run(T::one())
    }

    /// The foot's row at the parameter `rate·t`.
    fn image_run<T: Real>(self, rate: T) -> Pcurve<T> {
        Pcurve::IsoLine {
            line: crate::ChartLine::row(match self {
                Self::First => T::zero(),
                Self::Second => T::one(),
            }),
            at0: T::zero(),
            rate,
        }
    }
}

/// **The row along which a blend's band meets a support** (C7): the band,
/// and which of its description's supports the edge runs along. The edge's
/// carrier is the fit's boundary row there, on the chart's own `u`, or
/// that row run back ([`Self::run_back`]).
///
/// It holds neither the support nor how the faces meet along it: both are
/// the description's, read where they are asked
/// ([`crate::DescribedContact`]), so nothing here can be out of date when
/// the face across comes to wear another surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BandRow {
    band: SurfaceKey,
    foot: BlendFoot,
    /// Whether the carrier at `t` is the row at `−t`, not at `t`.
    back: bool,
}

impl BandRow {
    /// The row of `band` along its support `foot`. `None` where `band` is
    /// not one of two distinct surfaces of `pair`.
    #[must_use]
    pub fn new(pair: SurfacePair, band: SurfaceKey, foot: BlendFoot) -> Option<Self> {
        pair.other(band)
            .is_some_and(|other| other != band)
            .then_some(Self {
                band,
                foot,
                back: false,
            })
    }

    /// The band.
    #[must_use]
    pub fn band(&self) -> SurfaceKey {
        self.band
    }

    /// Which support the edge runs along.
    #[must_use]
    pub fn foot(&self) -> BlendFoot {
        self.foot
    }

    /// **The same row where the edge's carrier is the fit's boundary row
    /// run back**, at `t` the row's point at `u = −t`
    /// ([`geom::Curve3::reversed`]).
    ///
    /// The direction is stated because no maker of the edge is free to
    /// choose it. A trim is cut by a `mef` whose plus half stays in the
    /// face that keeps its key, the support, and a carrier runs with its
    /// edge's plus half; the two supports lie on the band's two sides, so
    /// of a band's two trims one runs with `u` and the other against it. A
    /// boolean's chord along an edge may also run it from its other end.
    /// A [`SharedRow`] says the same of each of its two images, by the sign
    /// of its rate.
    #[must_use]
    pub fn run_back(self) -> Self {
        Self {
            back: !self.back,
            ..self
        }
    }

    /// The edge's image on the band's chart, on its carrier's own
    /// parameter.
    #[must_use]
    pub fn image<T: Real>(&self) -> Pcurve<T> {
        self.foot
            .image_run(if self.back { -T::one() } else { T::one() })
    }
}

/// A key, an index and a direction: no number to walk.
impl geom_core::scalar_map::HoldsNoScalar for BandRow {}

/// **A row of each surface's chart that is the edge on both** — a rim
/// where two swept or skinned walls meet at a shared section, or a
/// blend's section where two bands meet. One closed form, symmetric in
/// the pair: each surface states its own row image.
///
/// The images are held in the pair's key order and are rows only: on a
/// spline chart an iso row ([`Pcurve::IsoLine`] or [`Pcurve::IsoArc`]
/// along one chart coordinate), on an analytic chart a closed-form image
/// with one coordinate fixed, or on a plane straight at any direction,
/// decided against the band where the row is read ([`harmonic_row`]).
/// [`SharedRow::new`] refuses anything else.
#[derive(Clone, Debug)]
pub struct SharedRow<T: Real> {
    images: Box<[Pcurve<T>; 2]>,
}

impl<T: Real> SharedRow<T> {
    /// The shared row of `pair`, `image_a` on `a` and `image_b` on `b`.
    /// `None` where `{a, b}` is not `pair`, or an image is not an iso row.
    pub fn new(
        pair: SurfacePair,
        (a, image_a): (SurfaceKey, Pcurve<T>),
        (b, image_b): (SurfaceKey, Pcurve<T>),
    ) -> Option<Self> {
        let (sorted, images) = SurfacePair::sorted(a, image_a, b, image_b);
        (sorted == pair && a != b && images.iter().all(is_row)).then(|| Self {
            images: Box::new(images),
        })
    }

    /// The row image on `surface`, a member of `pair` (the pair this row
    /// is stated under). `None` for a key not in the pair.
    pub fn image_on(&self, pair: SurfacePair, surface: SurfaceKey) -> Option<&Pcurve<T>> {
        let [lo, hi] = pair.keys();
        let [a, b] = &*self.images;
        if surface == lo {
            Some(a)
        } else if surface == hi {
            Some(b)
        } else {
            None
        }
    }

    /// Both images, in the pair's key order.
    pub fn images(&self) -> &[Pcurve<T>; 2] {
        &self.images
    }

    /// **The iso family this row runs along on `wall`**, a member of
    /// `pair` with its surface, over the edge's interval `span`: the
    /// coordinate its image there holds, read as the row's certificate reads
    /// it. `None` for a key not in the pair, for an image that is no row over
    /// `span`, and on a plane, where a straight row need hold neither
    /// coordinate: the row's other wall names its family.
    ///
    /// Two rows of one family through a regular point of the chart lie on
    /// one iso curve, whatever the other wall is and however the two meet.
    ///
    /// # Errors
    ///
    /// The [`Indeterminate`](geom_core::Indeterminate) of an analytic
    /// image's coefficient in the band.
    pub fn family_on(
        &self,
        pair: SurfacePair,
        (surface, wall): (SurfaceKey, &geom::Surface<T>),
        span: (T, T),
        band: geom_core::Band,
    ) -> Result<Option<crate::pcurve_cache::IsoFamily>, geom_core::Indeterminate>
    where
        T: geom_core::Decide,
    {
        use crate::pcurve_cache::IsoFamily;
        let Some(image) = self.image_on(pair, surface) else {
            return Ok(None);
        };
        let along_u = match row_of(image) {
            Some((along_u, _)) => Some(along_u),
            None => match harmonic_row(wall, image, span, band)? {
                Some(HarmonicRow::AlongU) => Some(true),
                Some(HarmonicRow::AlongV) => Some(false),
                Some(HarmonicRow::Across) | None => None,
            },
        };
        Ok(along_u.map(|along_u| if along_u { IsoFamily::V } else { IsoFamily::U }))
    }
}

/// A boxed pair of rows: each walked as a row ([`Pcurve::walk`]),
/// the box kept. A shared row holds rows alone ([`SharedRow::new`] admits
/// only what [`is_row`] reads, and its field is private), and a row is no
/// fit, so every image crosses.
impl<T: Real> geom_core::scalar_map::MapScalar<T> for SharedRow<T> {
    type At<U: Real> = SharedRow<U>;
    fn walked<W: geom_core::lift::Walk<T>>(&self, lift: &W) -> SharedRow<W::To> {
        let cross = |image: &Pcurve<T>| match image.walk(lift) {
            Some(image) => image,
            None => unreachable!("a shared row holds rows alone (`SharedRow::new`), and no fit"),
        };
        let [a, b] = &*self.images;
        SharedRow {
            images: Box::new([cross(a), cross(b)]),
        }
    }
}

/// A row image's reading: whether it moves along `u` (else along `v`),
/// and its fixed coordinate. `None` for anything else. **The guard the
/// shared row's crossing reading stands on**: each image it admits moves
/// along exactly one chart coordinate, strictly monotonically, so over a
/// piece it lies in the hull of its two ends' images and its tangent has
/// its coordinate's sign. An iso line is affine along the one axis it
/// does not hold; an arc rim moves along `u` (the only way an arc-rim
/// image is stated or certified), its chart parameter increasing with
/// the carrier's with a positive derivative on every sub-arc
/// ([`Pcurve::IsoArc`]'s map).
///
/// That the image MOVES is not read here: an iso line whose rate is zero
/// holds its line like any other, and this admits it. It is the image's
/// certificate that decides the moving channel moves over the span
/// (`IsoImageRead::AxisU`/`_v`, check 4), and refuses one that does not as
/// a degenerate iso line, so every stored row this reads has moved.
///
/// It is [`Pcurve::held_line`] with an arc rim held to rows: an arc rim
/// whose image holds `u` admits no crossing reading here.
pub(crate) fn row_of<T: Real>(image: &Pcurve<T>) -> Option<(bool, T)> {
    let line = image.held_line()?.line;
    let along_u = line.axis == crate::ssi::ChartAxis::V;
    (along_u || !matches!(image, Pcurve::IsoArc { .. })).then_some((along_u, line.value))
}

/// Whether `image` can be a row image at all: a spline chart's iso row
/// ([`row_of`]) or an analytic chart's closed form. Which coordinate an
/// analytic image holds fixed is decided against the band where the row is
/// read ([`harmonic_row`]).
fn is_row<T: Real>(image: &Pcurve<T>) -> bool {
    row_of(image).is_some() || matches!(image, Pcurve::Harmonic { .. })
}

/// How an analytic row image moves over its wall's chart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HarmonicRow {
    /// Along `u`, `v` held.
    AlongU,
    /// Along `v`, `u` held.
    AlongV,
    /// Straight across both coordinates of a plane.
    Across,
}

/// **An analytic row image's reading over the edge's interval `(t0, t1)`**:
/// a closed-form image ([`Pcurve::Harmonic`]) that holds one coordinate of
/// `wall`'s chart fixed and moves the other once around per carrier period
/// (an angle winding ±1) or linearly (a free coordinate). A plane's two
/// coordinates are free alike and which way they run is no part of the
/// plane, so on a plane a straight image is a row whatever its direction.
/// `None` for anything else.
///
/// An angle's winding is structure, read exactly. A free coordinate's
/// coefficients are values the derivation computed, so each is decided
/// against the band, a length: `a` and `b` as they stand, `l` over the
/// edge's interval. A coefficient decided zero is held fixed, at every
/// scalar alike; the row's own certificate then verifies the image
/// (`PcurveCache::certify`). What rests on the reading is the contact
/// reading's premise (`row_contact`), and a free coordinate carries none
/// of it: on a plane, cylinder (round or elliptic) or cone the normal depends on the azimuth
/// alone, never on a free coordinate.
///
/// # Errors
///
/// The [`Indeterminate`](geom_core::Indeterminate) of a coefficient in
/// the band. On a plane, whether a coordinate moves picks only the row's
/// kind, so a slope there is never one.
pub(crate) fn harmonic_row<T: geom_core::Decide>(
    wall: &geom::Surface<T>,
    image: &Pcurve<T>,
    (t0, t1): (T, T),
    band: geom_core::Band,
) -> Result<Option<HarmonicRow>, geom_core::Indeterminate> {
    use crate::pcurve_cache::Channel;
    /// A channel's reading: held, moving, or neither.
    #[derive(Clone, Copy, PartialEq)]
    enum Reads {
        Held,
        Moves,
        Neither,
    }
    let zero = |name: RowChannel, x: T| -> Result<bool, geom_core::Indeterminate> {
        let margin = geom_core::Margin::of(x);
        Ok(crate::dihedral::decide_reported(name, margin, band)
            .map_err(geom_core::decision::Escalation::erased)?
            .sign
            == geom_core::Sign::Zero)
    };
    let turns_not = |a: T, b: T| -> Result<bool, geom_core::Indeterminate> {
        Ok(zero(RowChannel::Harmonic, a)? && zero(RowChannel::Harmonic, b)?)
    };
    let Pcurve::Harmonic { u, v } = image else {
        return Ok(None);
    };
    if let (
        geom::Surface::Plane { .. },
        Channel::Free { a, b, .. },
        Channel::Free { a: c, b: d, .. },
    ) = (wall, u, v)
    {
        return Ok((turns_not(*a, *b)? && turns_not(*c, *d)?).then_some(HarmonicRow::Across));
    }
    let read = |c: &Channel<T>| -> Result<Reads, geom_core::Indeterminate> {
        Ok(match *c {
            Channel::Angle { winding: 0, .. } => Reads::Held,
            Channel::Angle { winding, .. } if winding.abs() == 1 => Reads::Moves,
            Channel::Angle { .. } => Reads::Neither,
            // A conic's coordinate moves with its harmonic: no row.
            Channel::Along(_) => Reads::Neither,
            Channel::Free { a, b, l, .. } => {
                if !turns_not(a, b)? {
                    Reads::Neither
                } else if zero(RowChannel::Slope, l * (t1 - t0))? {
                    Reads::Held
                } else {
                    Reads::Moves
                }
            }
        })
    };
    Ok(match (read(u)?, read(v)?) {
        (Reads::Moves, Reads::Held) => Some(HarmonicRow::AlongU),
        (Reads::Held, Reads::Moves) => Some(HarmonicRow::AlongV),
        _ => None,
    })
}

/// What kind of chart a shared row's image is a row of ([`wall_row`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WallRow {
    /// An iso row along a domain side of a spline chart.
    Spline,
    /// A closed-form image on an analytic wall's chart, its row read against
    /// the band ([`harmonic_row`]).
    Analytic,
}

/// Why an image is no shared row's on its wall ([`wall_row`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NotARow {
    /// A spline chart's image that is no iso row on a side of its domain.
    OffSide,
    /// Any other wall or image.
    Unadmitted,
}

/// **The shared row's admission rule, per wall, by structure**: on a
/// spline chart, an iso row along a domain side ([`on_domain_side`]); on a
/// plane's, cylinder's (round or elliptic), cone's, sphere's, spheroid's or
/// torus's chart, a closed-form image, whose row the band then reads
/// ([`harmonic_row`]). Read by the certificate, the drafts' readers and the
/// constructor alike. A spheroid's latitude is the angle its meridian ellipse
/// turns by, so a parallel and a meridian are rows there as on a sphere. A
/// spindle sheet's chart has no closed-form image
/// (`work/spiricarm/a-spindle-chart-has-no-pcurve-lane.md`).
pub(crate) fn wall_row<T: Real>(
    wall: &geom::Surface<T>,
    image: &Pcurve<T>,
) -> Result<WallRow, NotARow> {
    use geom::Surface;
    match wall.spline_chart() {
        Some(chart) if on_domain_side(chart, image) => Ok(WallRow::Spline),
        Some(_) => Err(NotARow::OffSide),
        // Every kind is named, so that a new one is placed here.
        None => match wall {
            Surface::Plane { .. }
            | Surface::Cylinder { .. }
            | Surface::EllipticCylinder { .. }
            | Surface::Cone(_)
            | Surface::Sphere { .. }
            | Surface::Spheroid { .. }
            | Surface::Torus { .. } => match image {
                Pcurve::Harmonic { .. } => Ok(WallRow::Analytic),
                _ => Err(NotARow::Unadmitted),
            },
            Surface::Spindle { .. } | Surface::Nurbs(_) | Surface::Approx(_) => {
                Err(NotARow::Unadmitted)
            }
        },
    }
}

/// **Whether `image` is a row along a domain side of `chart`**: a row
/// image ([`row_of`]) whose fixed coordinate is exactly one of that
/// coordinate's domain ends. The shared row's one admission rule, read by
/// the recovery and by the certificate alike. Exact, because a row image
/// states its side as data: the rows the walls' picks offer are read off
/// the domain ends themselves.
pub(crate) fn on_domain_side<T: Real>(chart: &geom::NurbsSurface<T>, image: &Pcurve<T>) -> bool {
    domain_side(chart, image).is_some()
}

/// **The side of `chart` a row image runs along**: [`on_domain_side`]'s
/// decision, with the side it found. `None` where it is no row on a
/// domain side.
pub(crate) fn domain_side<T: Real>(
    chart: &geom::NurbsSurface<T>,
    image: &Pcurve<T>,
) -> Option<crate::ssi::ChartSide> {
    use crate::ssi::{ChartAxis, ChartSide};
    let (along_u, fixed) = row_of(image)?;
    let domain = if along_u {
        chart.knot_values_v().domain()
    } else {
        chart.knot_values_u().domain()
    };
    let axis = if along_u { ChartAxis::V } else { ChartAxis::U };
    geom_core::period::domain_end(fixed, domain).map(|end| ChartSide { fixed: axis, end })
}

/// The canonical edge description (module docs): D2's two intrinsic
/// arms, U2's ONE conventional form, and the fenced scaffolding door.
///
/// **Not `Copy`** — [`Pcurve`] carries heap payloads on three of its
/// five variants. See [`crate::EdgeCurve::description`] for how the
/// certified product hands it out (by reference, never by copy: an
/// edge description is read, not moved around).
#[derive(Clone, Debug)]
pub enum EdgeDescription<T: Real> {
    /// Intrinsic: the transverse intersection curve `selector` picks
    /// (D2, verbatim).
    Intersection {
        /// The two surfaces, as a set.
        pair: SurfacePair,
        /// Which curve of the pair's intersection this edge is.
        selector: CurveSelector<T>,
    },
    /// Intrinsic, one differential order up: the tangential contact
    /// component selected by `witness` (D2 as sharpened by OQ7).
    TangentIntersection {
        /// The two surfaces, as a set.
        pair: SurfacePair,
        /// The mid-parameter witness point.
        witness: geom_core::Point3<T>,
    },
    /// Conventional, on two distinct surfaces (D2): a locus the pair
    /// under-determines. Certified by incidence on both surfaces; no
    /// witness and no smoothness claim — tier 3's must-carry predicate
    /// admits it exactly where it reads the join under-determined.
    OnPair {
        /// The two surfaces, as a set.
        pair: SurfacePair,
    },
    /// **Conventional — a locus one chart defines** (U2): a chart and
    /// the edge's image in it.
    Chart(ChartCurve<T>),
    /// The fenced scaffolding door (D3): a pushforward standing in as
    /// a description while the edge is TRANSIENT — Euler-op ring
    /// scaffolding whose surfaces do not exist yet. Legal here, and
    /// refused by tier 3 at rest.
    Scaffold(MappedCurve<T>),
}

impl<T: Real> EdgeDescription<T> {
    /// **Its stored numbers, each as its `Debug`**
    /// ([`geom_core::scalar_map::stored_numbers`]'s reading), a chart
    /// image's by [`Pcurve::stored_numbers`]: total as no map of a fit is.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn stored_numbers(&self) -> Vec<String> {
        use geom_core::scalar_map::stored_numbers as n;
        match self {
            EdgeDescription::Intersection { selector, .. } => n(selector),
            EdgeDescription::TangentIntersection { witness, .. } => n(witness),
            EdgeDescription::OnPair { .. } => Vec::new(),
            EdgeDescription::Chart(chart) => chart.pcurve.stored_numbers(),
            EdgeDescription::Scaffold(mapped) => n(mapped),
        }
    }

    /// The pair an `OnPair` edge rests on, whose spline side's stored
    /// image certification meters as it stands; `None` on every other
    /// description.
    #[must_use]
    pub fn resting_pair(&self) -> Option<SurfacePair> {
        match *self {
            EdgeDescription::OnPair { pair } => Some(pair),
            EdgeDescription::Intersection { .. }
            | EdgeDescription::TangentIntersection { .. }
            | EdgeDescription::Chart(_)
            | EdgeDescription::Scaffold(_) => None,
        }
    }

    /// The **shared row** this edge stores, under the pair it is stated
    /// for; `None` on every other description.
    #[must_use]
    pub fn shared_row(&self) -> Option<(SurfacePair, &SharedRow<T>)> {
        match self {
            EdgeDescription::Intersection {
                pair,
                selector: CurveSelector::Structural(Structural::SharedRow(row)),
            } => Some((*pair, row)),
            EdgeDescription::Intersection {
                selector:
                    CurveSelector::Witness(_) | CurveSelector::Structural(Structural::BandRow(_)),
                ..
            }
            | EdgeDescription::TangentIntersection { .. }
            | EdgeDescription::OnPair { .. }
            | EdgeDescription::Chart(_)
            | EdgeDescription::Scaffold(_) => None,
        }
    }

    /// Whether this is the scaffolding door: a description tier 3
    /// refuses at rest (`ScaffoldAtRest`).
    pub fn is_scaffold(&self) -> bool {
        matches!(self, EdgeDescription::Scaffold(_))
    }

    /// Whether this is a **conventional form** the must-carry rule
    /// judges (D2): an `OnPair`, or a chart image that is not a wrap.
    /// It claims the edge's two surfaces under-determine its locus,
    /// whoever stated it. A wrap edge (one surface) falls outside the
    /// rule, and a scaffold is no description at rest.
    pub fn is_conventional(&self) -> bool {
        match self {
            EdgeDescription::OnPair { .. } => true,
            EdgeDescription::Chart(c) => !c.wrap,
            EdgeDescription::Intersection { .. }
            | EdgeDescription::TangentIntersection { .. }
            | EdgeDescription::Scaffold(_) => false,
        }
    }

    /// Whether this is D1's **wrap edge** ([`ChartCurve::wrap`]): the
    /// one spelling every reader of the flag asks.
    pub fn is_wrap(&self) -> bool {
        matches!(self, EdgeDescription::Chart(c) if c.wrap)
    }

    /// The chart image, when this description has one — the accessor
    /// consumers read instead of matching two conventional variants.
    pub fn chart(&self) -> Option<&ChartCurve<T>> {
        match self {
            EdgeDescription::Chart(c) => Some(c),
            _ => None,
        }
    }

    /// **Every chart image this description states**, each with the
    /// surface whose chart it is stated in: a chart image's one, a shared
    /// row's two in the pair's key order, and none for the forms stated in
    /// space or by their pair alone.
    ///
    /// This and [`EdgeDescription::try_map_stated_images`] are the one
    /// reading of which forms state images. Both name every form, so a new
    /// one does not compile until it answers here, and a door that
    /// restates images by them omits none.
    pub fn stated_images(&self) -> impl Iterator<Item = (SurfaceKey, &Pcurve<T>)> {
        let images = match self {
            EdgeDescription::Intersection {
                pair,
                selector: CurveSelector::Structural(Structural::SharedRow(row)),
            } => {
                let ([lo, hi], [a, b]) = (pair.keys(), row.images());
                [Some((lo, a)), Some((hi, b))]
            }
            EdgeDescription::Chart(c) => [Some((c.surface, &*c.pcurve)), None],
            EdgeDescription::Intersection {
                selector:
                    CurveSelector::Witness(_) | CurveSelector::Structural(Structural::BandRow(_)),
                ..
            }
            | EdgeDescription::TangentIntersection { .. }
            | EdgeDescription::OnPair { .. }
            | EdgeDescription::Scaffold(_) => [None, None],
        };
        images.into_iter().flatten()
    }

    /// This description with each image [`EdgeDescription::stated_images`]
    /// lists replaced by `f`'s, in that order, and everything else as it
    /// stands: a form that states no image comes back as it is. So it is
    /// for a carrier that keeps its parameter: a band's row is kept.
    ///
    /// # Errors
    ///
    /// `f`'s, and `no_row`'s where a shared row's new image is no row
    /// ([`SharedRow::new`]).
    pub fn try_map_stated_images<E>(
        &self,
        mut f: impl FnMut(SurfaceKey, &Pcurve<T>) -> Result<Pcurve<T>, E>,
        no_row: impl FnOnce() -> E,
    ) -> Result<Self, E> {
        Ok(match self {
            EdgeDescription::Intersection { pair, selector } => EdgeDescription::Intersection {
                pair: *pair,
                selector: selector.try_map_images(*pair, f, |row| row, no_row)?,
            },
            EdgeDescription::Chart(c) => EdgeDescription::Chart(ChartCurve {
                surface: c.surface,
                pcurve: Box::new(f(c.surface, &c.pcurve)?),
                wrap: c.wrap,
            }),
            EdgeDescription::TangentIntersection { .. }
            | EdgeDescription::OnPair { .. }
            | EdgeDescription::Scaffold(_) => self.clone(),
        })
    }

    /// The band row this description picks, where it does ([`BandRow`]).
    #[must_use]
    pub fn band_row(&self) -> Option<BandRow> {
        match self {
            EdgeDescription::Intersection {
                selector: CurveSelector::Structural(Structural::BandRow(row)),
                ..
            } => Some(*row),
            EdgeDescription::Intersection { .. }
            | EdgeDescription::TangentIntersection { .. }
            | EdgeDescription::OnPair { .. }
            | EdgeDescription::Chart(_)
            | EdgeDescription::Scaffold(_) => None,
        }
    }

    /// The surface pair, when the description names two surfaces: an
    /// intrinsic one, or [`EdgeDescription::OnPair`].
    pub fn pair(&self) -> Option<SurfacePair> {
        match self {
            EdgeDescription::Intersection { pair, .. }
            | EdgeDescription::TangentIntersection { pair, .. }
            | EdgeDescription::OnPair { pair } => Some(*pair),
            EdgeDescription::Chart(_) | EdgeDescription::Scaffold(_) => None,
        }
    }
}

/// The description **as a construction states it** — the pre-mint form
/// of [`EdgeDescription`], carried by [`crate::EdgeCurveSpec`].
///
/// # Why the input needs its own type
///
/// **The taxonomy is NOT doubled here — read the next paragraph before
/// concluding the collapse left two of anything.** These arms are
/// [`EdgeDescription`]'s, one for one: two intrinsic, the two
/// conventional [`EdgeDescriptionSpec::OnPair`] and
/// [`EdgeDescriptionSpec::Chart`], the fenced scaffolding door. What
/// differs is not what an edge can BE; it is who derives the chart
/// image.
///
/// An analytic chart's image is minted from the carrier through
/// [`crate::chart_pcurve`], which needs the **resolved surface**. A
/// construction holds arena KEYS and hands certification the resolver
/// (`topo`'s `set_edge_curve` takes none), so a construction cannot
/// mint an image even in principle. Certification therefore mints it
/// at the door, inside the check sequence, where a degenerate interval
/// still refuses in its own order and no chart image is derived from
/// an interval the kernel has not yet accepted (D4/D9).
///
/// **`image: None` is a REQUEST — "derive this at the door" — and
/// never a second description form.** There is no edge whose
/// description is "a chart with no image": every certified
/// [`EdgeDescription::Chart`] carries a real [`Pcurve`], whether the
/// construction stated it or the door minted it. So the conventional
/// form is still singular, and these two types are one taxonomy
/// photographed on either side of the one place a chart image is
/// derived.
///
/// The alternative — one type, image always present — was measured and
/// rejected: it forces the mint out to the callers, which relocates
/// [`crate::CertifyError::ChartImageUnavailable`] and its ORDERING
/// against the interval checks, and that is a verdict change on every
/// degenerate-span row. A second input type is the cheaper honesty.
#[derive(Clone, Debug)]
pub enum EdgeDescriptionSpec<T: Real> {
    /// Intrinsic: the transverse intersection curve `selector` picks
    /// (D2).
    Intersection {
        /// The two surfaces, as a set.
        pair: SurfacePair,
        /// Which curve of the pair's intersection this edge is.
        selector: CurveSelector<T>,
    },
    /// Intrinsic, one differential order up: the tangential contact
    /// component selected by `witness` (D2 as sharpened by OQ7).
    TangentIntersection {
        /// The two surfaces, as a set.
        pair: SurfacePair,
        /// The mid-parameter witness point.
        witness: geom_core::Point3<T>,
    },
    /// Conventional, on two distinct surfaces (D2): a locus the pair
    /// under-determines, certified by incidence on both.
    OnPair {
        /// The two surfaces, as a set.
        pair: SurfacePair,
        /// The authority record this construction states (U2 Q3), as
        /// on [`EdgeDescriptionSpec::Chart`].
        declared: Option<MappedCurve<T>>,
    },
    /// **Conventional — a locus one chart defines** (U2): this edge's
    /// locus is the image of `image` in the chart `surface`.
    Chart {
        /// The chart the locus is described in.
        surface: SurfaceKey,
        /// The image, when the construction KNOWS it exactly — a
        /// spline chart's iso boundary, or a restatement of an image
        /// already certified.
        ///
        /// `None` is a REQUEST, not a description: it asks the
        /// certification door to derive the image from the carrier
        /// ([`crate::chart_pcurve`]), the one place chart images are
        /// derived anywhere in this kernel. The certified form that
        /// comes back carries an image either way.
        ///
        /// Behind a box: an image is larger than everything else an edge
        /// is described by together, and a spec is passed by value down
        /// the calls that mint an edge.
        image: Option<Box<crate::pcurve_cache::Pcurve<T>>>,
        /// D1's wrap edge ([`ChartCurve::wrap`]).
        wrap: bool,
        /// The authority record this construction states (U2 Q3):
        /// `Some` when a sketch entity under a sweep map DECLARED the
        /// locus that this chart image describes. Carried separately
        /// from the description precisely because a declared locus and
        /// a derived one can be the same chart image — the difference
        /// is who determined it, which is data, not shape.
        declared: Option<MappedCurve<T>>,
    },
    /// The fenced scaffolding door (D3): a pushforward standing in as
    /// a description while the edge is TRANSIENT.
    Scaffold(MappedCurve<T>),
}

/// **A spec at another scalar**, every number walked and every structure
/// kept. A chart image that is a fit crosses as no image (`image: None`):
/// what a fit's door admitted is no value at the target and nothing maps
/// it (DL5.3), so the target derives its own image of the edge, as it
/// does for a spec that states none. At its own scalar the description
/// door refuses a fit typed (`CertifyError::FitStated`).
impl<T: Real> geom_core::scalar_map::MapScalar<T> for EdgeDescriptionSpec<T> {
    type At<U: Real> = EdgeDescriptionSpec<U>;
    fn walked<W: geom_core::lift::Walk<T>>(&self, lift: &W) -> EdgeDescriptionSpec<W::To> {
        use geom_core::scalar_map::MapScalar as M;
        match self {
            Self::Intersection { pair, selector } => EdgeDescriptionSpec::Intersection {
                pair: *pair,
                selector: M::walked(selector, lift),
            },
            Self::TangentIntersection { pair, witness } => {
                EdgeDescriptionSpec::TangentIntersection {
                    pair: *pair,
                    witness: M::walked(witness, lift),
                }
            }
            Self::OnPair { pair, declared } => EdgeDescriptionSpec::OnPair {
                pair: *pair,
                declared: M::walked(declared, lift),
            },
            Self::Chart {
                surface,
                image,
                wrap,
                declared,
            } => EdgeDescriptionSpec::Chart {
                surface: *surface,
                // A described fit crosses as no image, so the target's
                // door derives one from the carrier. Its own scalar's door
                // refuses such a description (`CertifyError::FitStated`).
                // Where the target can derive none, its lane having no fit
                // of a spline carrier on a spline chart, the crossed one
                // ends `NoGeneralLane`, which names the lane and not the
                // stated fit.
                image: image
                    .as_ref()
                    .and_then(|image| image.walk(lift))
                    .map(Box::new),
                wrap: *wrap,
                declared: M::walked(declared, lift),
            },
            Self::Scaffold(m) => EdgeDescriptionSpec::Scaffold(M::walked(m, lift)),
        }
    }
}

impl<T: Real> EdgeDescriptionSpec<T> {
    /// [`EdgeDescription::resting_pair`] of a spec.
    #[must_use]
    pub fn resting_pair(&self) -> Option<SurfacePair> {
        match *self {
            EdgeDescriptionSpec::OnPair { pair, .. } => Some(pair),
            EdgeDescriptionSpec::Intersection { .. }
            | EdgeDescriptionSpec::TangentIntersection { .. }
            | EdgeDescriptionSpec::Chart { .. }
            | EdgeDescriptionSpec::Scaffold(_) => None,
        }
    }

    /// A locus the two distinct surfaces of `pair` under-determine.
    pub fn on_pair(pair: SurfacePair) -> Self {
        EdgeDescriptionSpec::OnPair {
            pair,
            declared: None,
        }
    }

    /// A chart image the door derives from the carrier, owed the one
    /// meter and nothing else.
    pub fn chart(surface: SurfaceKey) -> Self {
        EdgeDescriptionSpec::Chart {
            surface,
            image: None,
            wrap: false,
            declared: None,
        }
    }

    /// A wrap edge of a face on `surface` (D1): a derived image of a
    /// chart that closes across it.
    pub fn wrap(surface: SurfaceKey) -> Self {
        EdgeDescriptionSpec::Chart {
            surface,
            image: None,
            wrap: true,
            declared: None,
        }
    }

    /// A chart image the construction states exactly (spline charts,
    /// and restrictions of already-certified images).
    pub fn chart_image(surface: SurfaceKey, image: crate::pcurve_cache::Pcurve<T>) -> Self {
        EdgeDescriptionSpec::Chart {
            surface,
            image: Some(Box::new(image)),
            wrap: false,
            declared: None,
        }
    }

    /// The `u = const` iso image of `surface`, on the carrier's own
    /// parameter, from `v0` at `t0` to `v1` at `t1`
    /// ([`crate::Pcurve::iso_column`]) — the exact form every stored
    /// cache of this class carries, which is what makes a description's
    /// image and a cache's image the same object.
    pub fn iso(surface: SurfaceKey, u: T, v0: T, v1: T, t0: T, t1: T) -> Self {
        Self::chart_image(
            surface,
            crate::pcurve_cache::Pcurve::iso_column(u, (v0, v1), (t0, t1)),
        )
    }

    /// [`Self::iso`] as a wrap edge of `surface`: the iso boundary
    /// column a closed spline net's chart closes across (D1), stated on
    /// the carrier's own parameter.
    pub fn wrap_iso(surface: SurfaceKey, u: T, v0: T, v1: T, t0: T, t1: T) -> Self {
        let mut spec = Self::iso(surface, u, v0, v1, t0, t1);
        if let EdgeDescriptionSpec::Chart { ref mut wrap, .. } = spec {
            *wrap = true;
        }
        spec
    }

    /// The same description with `mc` recorded as the authority that
    /// declared the locus (U2 Q3). No-op on the arms that carry their
    /// own authority: an intrinsic locus is derived by definition, and
    /// a scaffold's pushforward IS its declaration.
    #[must_use]
    pub fn declared_by(self, mc: MappedCurve<T>) -> Self {
        match self {
            EdgeDescriptionSpec::Chart {
                surface,
                image,
                wrap,
                ..
            } => EdgeDescriptionSpec::Chart {
                surface,
                image,
                wrap,
                declared: Some(mc),
            },
            EdgeDescriptionSpec::OnPair { pair, .. } => EdgeDescriptionSpec::OnPair {
                pair,
                declared: Some(mc),
            },
            other @ (EdgeDescriptionSpec::Intersection { .. }
            | EdgeDescriptionSpec::TangentIntersection { .. }
            | EdgeDescriptionSpec::Scaffold(_)) => other,
        }
    }
}

/// The authority record a construction's description states (U2 Q3):
/// who determined this edge's locus.
///
/// A scaffold's pushforward IS the declaration; a chart image carries
/// its declaration beside itself when a sketch entity determined the
/// locus it draws; everything else is derived.
pub fn authority_of<T: Real>(description: &EdgeDescriptionSpec<T>) -> EdgeAuthority<T> {
    match *description {
        EdgeDescriptionSpec::Scaffold(mc) => EdgeAuthority::Declared(mc),
        EdgeDescriptionSpec::Chart {
            declared: Some(mc), ..
        }
        | EdgeDescriptionSpec::OnPair {
            declared: Some(mc), ..
        } => EdgeAuthority::Declared(mc),
        EdgeDescriptionSpec::Chart { declared: None, .. }
        | EdgeDescriptionSpec::OnPair { declared: None, .. }
        | EdgeDescriptionSpec::Intersection { .. }
        | EdgeDescriptionSpec::TangentIntersection { .. } => EdgeAuthority::Derived,
    }
}
