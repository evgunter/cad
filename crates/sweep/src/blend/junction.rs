//! **A junction between two links of a mixed or open chain** — where
//! the chain's band passes from one link's surface to the next one's:
//! along the section the two share where they lie on two support pairs
//! (predicate 4's band reading: the rolling ball's circle, or a
//! chamfer's generator between its two feet), or on over the cut between
//! two faces of one curved record where they lie on one, as one band
//! face. It is one shape in either carve that meets it, the closed mixed
//! rim ([`super::surgery`]'s `rim_phase_mixed`) and the open band
//! ([`super::open::planar`]'s `blank_phase`), and this module is the one
//! home of that shape and of its moves. Where two links of a chain meet
//! at all is the chain model's [`super::chain::Junction`]; whether its
//! two links lie on one support pair or two is the junction verdict
//! ([`super::battery::SupportPairs`]); the open band's admitted instance
//! of this shape is [`super::admit::HostJunction`].
//!
//! - the admission both carves share ([`admit`]): it reads the verdict,
//!   refuses a pinch (two links on the same two faces), and otherwise
//!   reads the shape ([`shape`]) and whether the band meets the next
//!   link's along a section or carries on across a cut ([`Passage`]);
//!   both doors admit a chain's every junction, and group its links into
//!   the [`Run`]s one band face each covers, through [`admit_chain`]
//!   (over [`runs`]);
//! - where its feet are, and the section between them ([`read`]);
//! - the split of the edge between its two mates at the mate foot
//!   ([`split_mate`], over [`split_at`]);
//! - the host strut ([`strut_foot`]);
//! - the `kev` that retires the strut and the junction vertex, re-basing
//!   the split's piece into the section ([`retire`]), and, across a cut,
//!   the crossing move that also kills that piece, so one band face runs
//!   on over it ([`carry_through`]);
//! - the one dispatch both carves make at a junction once its strips are
//!   merged ([`pass`]): the move by its passage and what it leaves,
//!   recorded ([`record`] at a section, [`record_crossing`] across a
//!   cut, each over [`record_feet`]); and the name of a run's band face
//!   ([`name_run`]);
//! - each link's trims ([`mixed_trims`], over the rim arc's own frame,
//!   [`rim_carrier`]) and band chart ([`band_chart`]);
//! - a straight link's feet in order beside one, and beside a mixed
//!   corner or a turn's foot, which stand off their vertex as a
//!   junction's do ([`feet_clear`]).
//!
//! The closed rims' other walks make the same moves at their crossings
//! and call these: the annulus splits a mate seam with [`split_at`],
//! carries its band through each crossing with [`carry_through`],
//! retires its closure with [`retire`] and records its feet with
//! [`record_feet`]; the ladder splits each meridian with
//! [`split_at`] and its closure is a [`retire`]. The ladder records its
//! feet as it mints them, a strut's foot at the strut and a meridian's
//! split at the split, since its two are minted in two passes.
//!
//! The HOST of a junction is the one support its two links share and
//! each link's MATE is its other support; the edge between the two
//! mates runs off the chain at the junction vertex. The three are the
//! [`Trihedron`] the two links make there.
//!
//! What it reads of [`super::surgery`] is the vocabulary every carve
//! shares — the refusal constructors, the body lookups, the split
//! provenance ([`split_fragment`]) and the description carriers — and
//! nothing junction-shaped lives there.

use geom::{Curve3, Surface};
use geom_brep::EdgeCurveSpec;
use geom_core::{Band, Bounds, Decide, Margin, Point3, Real, Size, Tol};
use topo::construction::{Construct, MevSite};
use topo::{Body, EdgeKey, EntityId, FaceKey, HalfEdgeKey, LoopKey, VertexKey};

use super::admit::{RequestedBoundary, StationKind};
use super::arms::{BallSection, EdgeBlend, frame_about};
use super::battery::{SupportPairs, junction_pairs};
use super::build::outward_of;
use super::chain::{Chain, ChainClosure, Link};
use super::naming::BlendNaming;
use super::open::end_face::feet_in_order;
use super::surgery::{
    ContactCarrier, Described, ExpectedSource, SourceFaces, SplitFragments, certified_curve,
    disagrees, halves_of, host_side_half, loop_of_half, op, point_of, retire_fragment,
    seam_split_param, split_fragment, stored_piece, unbuilt_chain, unbuilt_geometry, unresolved,
};
use super::trihedron::{Misread, Trihedron, VALENCE, off_edge, shared_face};
use super::{BlendError, BlendSite, carrier_frame_refused};

/// A junction's link is none of the bands with a section.
pub(super) const JUNCTION_UNSECTIONED: &str =
    "a chain's junction joins a link that is no plane–plane band, torus or frustum";
/// Two consecutive links on the same two faces: a pinch.
pub(super) const JUNCTION_PINCH: &str =
    "two consecutive chain links lie on the same two faces, and no carve fuses them";
/// The two links share no one face.
pub(super) const JUNCTION_NO_HOST: &str =
    "a chain's links meet at a junction on supports that share no one face";
/// The shared face is curved.
pub(super) const JUNCTION_HOST_CURVED: &str =
    "a chain's links meet at a junction where the face they share is not a plane";
/// Other than one edge off the chain.
pub(super) const JUNCTION_VALENCE: &str =
    "a chain's junction carries other than one edge off the chain";
/// The edge off the chain is not between the mates.
pub(super) const JUNCTION_EDGE_ASTRAY: &str =
    "a chain's junction edge does not separate the junction's two other supports";

/// **How a chain's band passes a junction.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Passage {
    /// The links lie on two support pairs: each keeps its own band face,
    /// and the two meet along the section they share.
    Section,
    /// The links lie on one support pair, across the cut between two
    /// faces of one curved record: one band face runs on over the cut,
    /// as an annulus does at its crossings ([`carry_through`]).
    Crossing,
}

/// **Admit the junction at `vertex` between `arriving` and `leaving`**
/// inside a mixed or open chain, by the junction verdict
/// ([`junction_pairs`]): on two support pairs, or on one across the cut
/// between two faces of one record, its [`shape`] and its [`Passage`].
/// On the same two faces, a pinch, the band would fold back over one
/// face pair, and it refuses [`JUNCTION_PINCH`]. `named` is the edge a
/// refusal names.
///
/// # Errors
///
/// Those above, and [`shape`]'s.
pub(super) fn admit<T: Decide, B>(
    body: &Body<T>,
    vertex: VertexKey,
    arriving: &Link<T, B>,
    leaving: &Link<T, B>,
    named: EdgeKey,
) -> Result<(Trihedron, Passage), BlendError> {
    let passage = match junction_pairs(body, arriving, leaving)? {
        SupportPairs::Two => Passage::Section,
        SupportPairs::AcrossCut => Passage::Crossing,
        SupportPairs::SameFaces => return Err(unbuilt_chain(named, JUNCTION_PINCH)),
    };
    Ok((shape(body, vertex, arriving, leaving, named)?, passage))
}

/// **A run of links one band face covers** ([`runs`]): its first link,
/// and the links after it across cuts, in walk order. Non-emptiness is
/// the shape, as on [`super::chain::Chain`]: the first link lives in its
/// own field, so no carve owes a refusal for a run of no links.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Run<L> {
    first: L,
    rest: Vec<L>,
}

impl<L> Run<L> {
    /// The run's first link — always present. A band chart and a run's
    /// face are read off it.
    pub(super) fn first(&self) -> &L {
        &self.first
    }

    /// Every link of the run, in walk order. Never empty.
    pub(super) fn iter(&self) -> impl Iterator<Item = &L> {
        core::iter::once(&self.first).chain(&self.rest)
    }

    /// Whether the run is one link, which keeps its own band face.
    pub(super) fn is_lone(&self) -> bool {
        self.rest.is_empty()
    }

    /// The same run, each link mapped by `f` in walk order.
    pub(super) fn map<M>(&self, mut f: impl FnMut(&L) -> M) -> Run<M> {
        let first = f(&self.first);
        Run {
            first,
            rest: self.rest.iter().map(f).collect(),
        }
    }
}

/// **A mixed or open chain's junctions, admitted**, as both doors read
/// them ([`admit_chain`]).
pub(super) struct ChainPassages {
    /// Each junction's vertex, shape and passage, in the chain's order.
    pub(super) junctions: Vec<(VertexKey, Trihedron, Passage)>,
    /// The runs of link positions one band face each covers ([`runs`]).
    pub(super) runs: Vec<Run<usize>>,
}

/// **Admit every junction of `chain`** ([`admit`]) and group its links
/// into runs ([`runs`]): the one reading the closed mixed door and the
/// open door make of a chain with junctions. `named` is the edge a
/// refusal names.
///
/// The chain model records each junction between consecutive links in
/// walk order, the wrap-around joining the last to the first
/// ([`super::chain::Chain::junctions`]), and the runs read it so. A
/// junction that does not is a kernel bug (`[failure.taxonomy]` row 4).
/// Row 0 does not apply: a junction stores both positions because
/// `Chain::junctions` is a public field consumers read pair by pair,
/// and deriving the leaving link from the arriving one needs the
/// chain's length, which would turn that field into a method of the
/// chain, a public API change no reader here otherwise asks for.
///
/// # Errors
///
/// [`admit`]'s, at the first junction that refuses.
pub(super) fn admit_chain<T: Decide, B>(
    body: &Body<T>,
    chain: &Chain<T, B>,
    named: EdgeKey,
) -> Result<ChainPassages, BlendError> {
    let links: Vec<&Link<T, B>> = chain.links().collect();
    let n = links.len();
    let mut junctions = Vec::with_capacity(chain.junctions.len());
    let mut crossing_after = vec![false; n];
    for j in &chain.junctions {
        let (a, l) = (j.arriving(), j.leaving());
        let (Some(arriving), Some(leaving)) = (links.get(a), links.get(l)) else {
            unreachable!(
                "a chain's junction names link positions {a} and {l} of its {n}: the walk \
                 records each at positions of the run it walked"
            )
        };
        if l != (a + 1) % n {
            unreachable!(
                "a chain's junction joins links {a} and {l} of its {n}, not consecutive in \
                 walk order: the walk records each between a link and the next"
            )
        }
        let (shape, passage) = admit(body, j.vertex, arriving, leaving, named)?;
        crossing_after[a] = passage == Passage::Crossing;
        junctions.push((j.vertex, shape, passage));
    }
    let closed = matches!(chain.closure, ChainClosure::Closed);
    Ok(ChainPassages {
        junctions,
        runs: runs(n, closed, |i| crossing_after[i]),
    })
}

/// **Read the junction at `vertex` between `arriving` and `leaving`**,
/// two links on different faces ([`admit`]), as the trihedron the two
/// make there: its HOST the shared face, the MATES its others, the edge
/// between them its third. The links are each a band with a section (a
/// cylinder or a strip over two planes, or a torus or a frustum about
/// its supports' axis); the two sharing exactly one face, a plane, on
/// which the carve spins its strut; the vertex carrying one edge besides
/// the two links, separating their other supports. Across a cut the
/// mates are two faces of one curved record and the third edge is the
/// cut between them. `named` is the edge a refusal names.
///
/// # Errors
///
/// [`BlendError::UnsupportedChain`] with one of the `JUNCTION_*` details;
/// [`BlendError::BodyNotIntact`] when the orbit or the edge does not
/// resolve.
fn shape<T: Decide, B>(
    body: &Body<T>,
    vertex: VertexKey,
    arriving: &Link<T, B>,
    leaving: &Link<T, B>,
    named: EdgeKey,
) -> Result<Trihedron, BlendError> {
    let sectioned = |l: &Link<T, B>| l.arm.is_plane_plane() || l.arm.is_coaxial();
    if !(sectioned(arriving) && sectioned(leaving)) {
        return Err(unbuilt_chain(named, JUNCTION_UNSECTIONED));
    }
    // The links' face pairs differ (the pinch refused above), so they
    // share one face or none, never both.
    let host = match shared_face(arriving.supports(), leaving.supports()) {
        Ok(host) => host,
        Err(Misread::NoShared) => return Err(unbuilt_chain(named, JUNCTION_NO_HOST)),
        Err(m) => unreachable!(
            "junction shape: links on two face pairs share at most one face, so the shared \
             face reads one or none, not {m:?}"
        ),
    };
    if outward_of(body, host).is_none() {
        return Err(unbuilt_chain(named, JUNCTION_HOST_CURVED));
    }
    Trihedron::read(body, vertex, [arriving, leaving])?.map_err(|m| match m {
        Misread::Valence => unbuilt_chain(named, JUNCTION_VALENCE),
        Misread::Astray => unbuilt_chain(named, JUNCTION_EDGE_ASTRAY),
        Misread::NoShared | Misread::BothShared => unreachable!(
            "junction shape: the links' one shared face was read above, and the trihedron \
             reads the same two face pairs, not {m:?}"
        ),
    })
}

/// One support's trimline of one link beside a junction, run the way
/// that support's loop runs along the link, and whether the band meets
/// that support tangentially (a rolling ball's) or crosses it (a
/// chamfer's).
#[derive(Clone)]
pub(super) struct MixedTrim<T: Real> {
    pub(super) curve: TrimCurve<T>,
    tangential: bool,
}

/// A [`MixedTrim`]'s carrier.
#[derive(Clone)]
pub(super) enum TrimCurve<T: Real> {
    /// A straight link's trim, between the feet the carve mints: the
    /// carrier is the line through them.
    Line(geom::Line<T>),
    /// A band of revolution's trim circle in the rim arc's own frame,
    /// scaled ([`scaled`]), over the arc's window.
    Arc(Curve3<T>, (T, T)),
}

impl<T: Decide> MixedTrim<T> {
    /// The foot on this trim at a junction `p`, read from the end of
    /// the run `at_start` names: a straight trim's foot of `p`, an arc's
    /// window end.
    pub(super) fn foot(&self, p: Point3<T>, at_start: bool) -> Point3<T> {
        match &self.curve {
            TrimCurve::Line(line) => line.foot(p),
            TrimCurve::Arc(c, (t0, t1)) => c.eval(if at_start { *t0 } else { *t1 }),
        }
    }

    /// The scaffolding the trim's `mef` stores between its two feet.
    pub(super) fn spec(&self, p0: Point3<T>, p1: Point3<T>) -> Option<EdgeCurveSpec<T>> {
        match &self.curve {
            TrimCurve::Line(_) => Some(EdgeCurveSpec::line_between(p0, p1)),
            TrimCurve::Arc(c, (t0, t1)) => {
                EdgeCurveSpec::arc_of_circle(geom_brep::StatedCurve::new(c.clone()), *t0, *t1)
            }
        }
    }

    /// **This trim run on to the turns it ends at**: an arc's end at a turn
    /// is where the two trims there cross, off the rim's own end, and is
    /// re-read there (`at`, start first); a line's ends are its chord's.
    pub(super) fn ending(&self, at: [Option<Point3<T>>; 2]) -> Option<Self> {
        let TrimCurve::Arc(c, (t0, t1)) = &self.curve else {
            return Some(self.clone());
        };
        let end = |p: Option<Point3<T>>, t: T| match p {
            Some(p) => c.param_near(p, t),
            None => Some(t),
        };
        Some(Self {
            curve: TrimCurve::Arc(c.clone(), (end(at[0], *t0)?, end(at[1], *t1)?)),
            tangential: self.tangential,
        })
    }

    /// The description the pass states it as: a tangential contact on
    /// its line or circle, or a crossing.
    pub(super) fn contact(&self) -> ContactCarrier<T> {
        match (&self.curve, self.tangential) {
            (TrimCurve::Line(line), true) => ContactCarrier::TrimLine(*line),
            (TrimCurve::Line(_), false) => ContactCarrier::Chord,
            (TrimCurve::Arc(c, (t0, t1)), true) => ContactCarrier::Exact(c.clone(), *t0, *t1),
            (TrimCurve::Arc(c, (t0, t1)), false) => ContactCarrier::Crossing(c.clone(), *t0, *t1),
        }
    }
}

/// A link's two trims, host then mate, each run with its own loop.
pub(super) fn mixed_trims<T: Decide>(
    body: &Body<T>,
    l: &Link<T>,
    host: FaceKey,
) -> Result<(MixedTrim<T>, MixedTrim<T>), BlendError> {
    let tangential = l.arm.meets_supports_tangentially();
    let trim = |curve| MixedTrim { curve, tangential };
    if l.arm.is_coaxial() {
        let ((ca, sa), (cb, sb)) = rim_trim_circles(l.edge(), &l.blend, l.face_a == host)?;
        let rc = rim_carrier(body, l, host)?;
        let (hc, h0, h1) = scaled(&rc, ca, sa, rc.plus_on_host);
        let (mc, m0, m1) = scaled(&rc, cb, sb, !rc.plus_on_host);
        return Ok((
            trim(TrimCurve::Arc(hc, (h0, h1))),
            trim(TrimCurve::Arc(mc, (m0, m1))),
        ));
    }
    let ((ht, _), (mt, _)) = l.blend.trims(l.face_a == host);
    let line = |c: &Curve3<T>| match c {
        Curve3::Line(line) => Ok(trim(TrimCurve::Line(*line))),
        _ => Err(unbuilt_geometry(
            EntityId::Edge(l.edge()),
            "a plane–plane band's trimline on a plane is not a line",
        )),
    };
    Ok((line(ht)?, line(mt)?))
}

/// **A junction as the plan reads it**: the band's foot on the host,
/// its foot on the edge between the mates, and the section between them.
#[derive(Clone, Copy)]
pub(super) struct JunctionReading<T: Real> {
    pub(super) host_foot: Point3<T>,
    pub(super) mate_foot: Point3<T>,
    pub(super) section: Section<T>,
}

/// **The section two bands share at a junction**: the rolling ball's
/// circle, or a chamfer's generator, the segment between its two feet,
/// which is the strip's and the frustum's alike since their feet there
/// coincide (predicate 4's band reading).
#[derive(Clone, Copy)]
pub(super) enum Section<T: Real> {
    Circle(BallSection<T>),
    Generator,
}

/// **Read the junction at `p`** off `reader`, the link whose host-side
/// traversal STARTS there, with its `trims` ([`mixed_trims`]), and the
/// other link. A ball's section's plane is stated from a cylinder band
/// where the junction has one, whose axis is the stored direction
/// itself; a chamfer's section is the generator between the two feet.
///
/// # Errors
///
/// [`BlendError::UnsupportedGeometry`] for a rolling-ball band with no
/// section.
pub(super) fn read<T: Decide>(
    p: Point3<T>,
    reader: &Link<T>,
    trims: &(MixedTrim<T>, MixedTrim<T>),
    other: &Link<T>,
) -> Result<JunctionReading<T>, BlendError> {
    let of = |l: &Link<T>| {
        BallSection::of(&l.blend.record.band, p).ok_or_else(|| {
            unbuilt_geometry(
                EntityId::Edge(l.edge()),
                "a junction's band has no rolling-ball section",
            )
        })
    };
    let section = if reader.arm.is_chamfer() {
        Section::Generator
    } else {
        let mut circle = of(reader)?;
        if matches!(other.blend.surface, Surface::Cylinder { .. }) {
            circle.normal = of(other)?.normal;
        }
        Section::Circle(circle)
    };
    Ok(JunctionReading {
        host_foot: trims.0.foot(p, true),
        mate_foot: trims.1.foot(p, false),
        section,
    })
}

/// **The surface a run's band face carries beside a junction** — a run
/// being the links one band face covers ([`runs`]): one link, or several
/// on one support pair across the cuts between them. The chart of a face about
/// a rim's axis is seamed opposite the middle of the run's arc
/// ([`run_middle`]), and a rolling cylinder's opposite the middle of its
/// section (`at`), so no face boundary runs along a chart seam; a
/// cylinder read at no junction keeps its arm's chart, and a strip has
/// no seam. The run's first link states the band.
///
/// # Errors
///
/// [`stored_piece`]'s, for a link about an axis; a seam that
/// does not mint ([`carrier_frame_refused`]).
pub(super) fn band_chart<T: Decide>(
    body: &Body<T>,
    run: &Run<&Link<T>>,
    at: Option<&JunctionReading<T>>,
    band: Band,
) -> Result<Surface<T>, BlendError> {
    let l = *run.first();
    let seamed = |origin: Point3<T>, axis, reference| {
        frame_about(origin, axis, reference, band).map_err(carrier_frame_refused(
            BlendSite::edge(l.edge()),
            EntityId::Edge(l.edge()),
        ))
    };
    Ok(match (&l.blend.surface, at) {
        (
            &Surface::Torus {
                frame: torus_frame,
                ring,
                ..
            },
            _,
        ) => {
            let center = torus_frame.origin();
            Surface::Torus {
                frame: seamed(
                    center,
                    torus_frame.axis_unit(),
                    -run_middle(body, run, center)?,
                )?,
                ring,
            }
        }
        (&Surface::Cone(cone), _) => {
            let held = cone.held_point();
            let middle = run_middle(body, run, held)?;
            Surface::Cone(cone.placed(seamed(held, cone.axis_unit(), -middle)?))
        }
        (&Surface::Cylinder { frame, radius }, _) if l.arm.is_coaxial() => {
            let center = frame.origin();
            Surface::Cylinder {
                frame: seamed(center, frame.axis_unit(), -run_middle(body, run, center)?)?,
                radius,
            }
        }
        (
            &Surface::Cylinder {
                frame: cylinder_frame,
                radius,
                ..
            },
            Some(JunctionReading {
                host_foot,
                mate_foot,
                section: Section::Circle(section),
            }),
        ) => {
            let mid = (*host_foot - section.centre) + (*mate_foot - section.centre);
            Surface::Cylinder {
                frame: seamed(cylinder_frame.origin(), cylinder_frame.axis_unit(), -mid)?,
                radius,
            }
        }
        (s, _) => s.clone(),
    })
}

/// **The middle of a run's arc, seen from `origin` on its axis**: one
/// link's own middle; over several, each link's middle weighted by its
/// chord. The links of a run are arcs of one circle, and an arc's
/// integral of its unit radial over its turn is its chord over the
/// radius along its middle, so the weighted sum is the run's own
/// integral, which points along the run's middle for any run short of a
/// whole turn. Each term carries the circle's offset along the axis,
/// which the frame's reference drops.
///
/// # Errors
///
/// [`stored_piece`]'s.
fn run_middle<T: Decide>(
    body: &Body<T>,
    run: &Run<&Link<T>>,
    origin: Point3<T>,
) -> Result<geom_core::Vec3<T>, BlendError> {
    let middle = |l: &Link<T>| -> Result<_, BlendError> {
        let (c, (t0, t1)) = stored_piece(body, l.edge())?;
        Ok((
            c.eval(geom::mid_param(t0, t1)) - origin,
            (c.eval(t1) - c.eval(t0)).norm(),
        ))
    };
    if run.is_lone() {
        return Ok(middle(run.first())?.0);
    }
    let mut sum = geom_core::Vec3::new(T::zero(), T::zero(), T::zero());
    for l in run.iter() {
        let (m, chord) = middle(l)?;
        sum = sum + m * chord;
    }
    Ok(sum)
}

/// **The runs of a chain's links that one band face each covers**, as
/// positions in walk order: a run opens at a link the chain enters
/// along a section (or at the first link of an open chain) and takes
/// every link after it across a cut ([`Passage::Crossing`]). `crossing`
/// answers for the junction a link `i` leaves by, toward link `i + 1`,
/// or toward the first link on a closed chain's wrap-around; a closed
/// chain with no section at all is the annulus, never a run.
pub(super) fn runs(n: usize, closed: bool, crossing: impl Fn(usize) -> bool) -> Vec<Run<usize>> {
    // The first link to open a run: on a closed chain the one after a
    // section, so a run wrapping past the last link stays whole.
    let start = if closed {
        (0..n)
            .find(|&i| !crossing((i + n - 1) % n))
            .unwrap_or_else(|| {
                unreachable!("a closed chain with junctions on no section is the annulus")
            })
    } else {
        0
    };
    let mut out: Vec<Run<usize>> = Vec::new();
    for k in 0..n {
        let i = (start + k) % n;
        let carried = k > 0 && crossing((i + n - 1) % n);
        match out.last_mut() {
            Some(run) if carried => run.rest.push(i),
            _ => out.push(Run {
                first: i,
                rest: Vec::new(),
            }),
        }
    }
    out
}

/// **Split `edge` beside `vertex` where the band's mate trim crosses it**,
/// at `target`, recording its pieces against the source the caller knows
/// (`expected`, where it knows one): the parameter is
/// [`seam_split_param`]'s, the split and its provenance
/// [`split_fragment`]'s. A junction's mate edge, an annulus crossing's
/// mate seam and a ladder vertex's meridian are split so. `named` is
/// the link a refusal names.
///
/// # Errors
///
/// [`seam_split_param`]'s and [`split_fragment`]'s.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: a junction
// move, reading brackets only through seam_split_param's window test or not at all
#[allow(clippy::too_many_arguments)] // the split's own inputs, at every carve.
pub(super) fn split_at<T: Decide + Bounds + topo::AtRestPolicy>(
    body: &mut Body<T>,
    edge: EdgeKey,
    vertex: VertexKey,
    named: EdgeKey,
    target: Point3<T>,
    expected: Option<ExpectedSource>,
    rec: &mut BlendNaming,
    site: &'static str,
    tol: Tol,
) -> Result<SplitFragments, BlendError> {
    let t = seam_split_param(body, edge, named, target)?;
    split_fragment(body, edge, vertex, t, expected, rec, site, tol)
}

/// **Split the edge between a junction's two mates at the mate foot**
/// ([`split_at`]), read LIVE off the vertex: another band of the same
/// call carving the same mates (the other rim of an extruded wall) has
/// split it already, and its fragment is what meets this junction.
/// `chain` is every edge of the chain at `vertex`, so the one other edge
/// there is the mate edge; `named` is the link a refusal names.
///
/// # Errors
///
/// [`BlendError::BodyNotIntact`] when the vertex carries other than one
/// edge off the chain; [`split_at`]'s.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: a junction
// move, reading brackets only through seam_split_param's window test or not at all
#[allow(clippy::too_many_arguments)] // the split's own inputs, at both carves.
pub(super) fn split_mate<T: Decide + Bounds + topo::AtRestPolicy>(
    body: &mut Body<T>,
    vertex: VertexKey,
    chain: &[EdgeKey],
    named: EdgeKey,
    mate_foot: Point3<T>,
    expected: ExpectedSource,
    rec: &mut BlendNaming,
    tol: Tol,
) -> Result<SplitFragments, BlendError> {
    let Some(live) = off_edge(body, vertex, chain)? else {
        return Err(disagrees(EntityId::Vertex(vertex), VALENCE));
    };
    split_at(
        body,
        live,
        vertex,
        named,
        mate_foot,
        Some(expected),
        rec,
        "junction split",
        tol,
    )
}

/// **Retire a crossing**: the vertex carries the edge `dying` from the
/// host foot and the split's `near` piece; `dying` is killed from the
/// foot, the vertex with it, and `near` re-bases onto the host foot,
/// where it spans the two feet ([`merged_chord_spec`]). At a junction,
/// once both links' strips are merged into their band faces, `dying` is
/// the strut and `near` becomes the section; at an annulus crossing or a
/// ladder's closure `dying` is the host's foot edge and `near` becomes
/// the mate's piece across the band, or its slit. `site` names the move
/// in an operator refusal.
///
/// # Errors
///
/// [`BlendError::Op`] from the `kev`.
pub(super) fn retire<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    dying: EdgeKey,
    vertex: VertexKey,
    near: EdgeKey,
    site: &'static str,
    tol: Tol,
) -> Result<(), BlendError> {
    let (sp, sm) = halves_of(body, dying)
        .ok_or_else(|| unresolved(EntityId::Edge(dying), "a crossing's foot edge"))?;
    let half = if body.half_edge_end(sm) == Some(vertex) {
        sm
    } else {
        sp
    };
    let chord = merged_chord_spec(body, near, half, site)?;
    body.kev_describing(half, &[(near, chord)], tol)
        .map_err(|e| op(site, e))?;
    Ok(())
}

/// **Carry a band through a crossing**: the move one band face makes
/// across the cut between two faces of its support's record, at an
/// annulus's crossing and at a mixed or open chain's
/// [`Passage::Crossing`] alike. The crossing is retired as any is
/// ([`retire`]); the re-based `near` piece then spans the two feet with
/// one of the band's two strips on each side, and killing it merges
/// them into one face ([`Carried`]).
///
/// # Errors
///
/// [`retire`]'s; [`SourceFaces::kef_minted`]'s.
pub(super) fn carry_through<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    dying: EdgeKey,
    vertex: VertexKey,
    near: EdgeKey,
    sources: &SourceFaces,
    tol: Tol,
) -> Result<Carried, BlendError> {
    retire(body, dying, vertex, near, "crossing kev", tol)?;
    let Some((plus, minus)) = halves_of(body, near) else {
        unreachable!(
            "carry through: the re-based piece came out of the carve's own split, and the \
             crossing's `kev` keeps it"
        )
    };
    let (Some(killed), Some(kept)) = (loop_of_half(body, plus), loop_of_half(body, minus)) else {
        return Err(unresolved(
            EntityId::Edge(near),
            "a crossing's re-based piece's two sides",
        ));
    };
    sources.kef_minted(body, plus, "crossing kef", tol)?;
    Ok(Carried { killed, kept })
}

/// **What a crossing's merge did to the band's loops**
/// ([`carry_through`]): a carve that keys its strips by loop moves each
/// key from `killed` to `kept`.
#[derive(Clone, Copy, Debug)]
pub(super) struct Carried {
    /// The loop that died with the merge.
    pub(super) killed: LoopKey,
    /// The loop that took the merged face.
    pub(super) kept: LoopKey,
}

/// **A junction's own inputs to its pass** ([`pass`]), as either carve
/// holds them once both links' strips are merged.
pub(super) struct AtJunction<'a, T: Real> {
    /// The junction vertex.
    pub(super) vertex: VertexKey,
    /// The host strut, from the host foot to the vertex.
    pub(super) strut: EdgeKey,
    /// The host foot.
    pub(super) host_foot: VertexKey,
    /// The mate edge's split at the mate foot ([`split_mate`]).
    pub(super) split: &'a SplitFragments,
    /// The section, read off `reader` ([`read`]).
    pub(super) section: Section<T>,
    /// The link that read the junction, under which a section is
    /// described.
    pub(super) reader: EdgeKey,
}

/// **Pass a junction by its passage**: the one dispatch both carves
/// make once its two links' strips are merged. On two support pairs the
/// strut retires ([`retire`]), its piece left as the section the two
/// band faces share ([`record`]); across a cut the band carries through
/// ([`carry_through`]), one face on over the cut ([`record_crossing`]),
/// and the merge is returned. `band` is the band's identity a split row
/// carries ([`record_feet`]).
///
/// # Errors
///
/// [`retire`]'s and [`carry_through`]'s.
#[allow(clippy::too_many_arguments)] // the carve's own state, at both carves.
pub(super) fn pass<T: Decide + topo::AtRestPolicy>(
    body: &mut Body<T>,
    passage: Passage,
    at: &AtJunction<'_, T>,
    band: &[EdgeKey],
    sources: &SourceFaces,
    described: &mut Described<T>,
    rec: &mut BlendNaming,
    tol: Tol,
) -> Result<Option<Carried>, BlendError> {
    let near = at.split.near;
    match passage {
        Passage::Section => {
            retire(body, at.strut, at.vertex, near, "junction kev", tol)?;
            record(described, rec, at, band);
            Ok(None)
        }
        Passage::Crossing => {
            let carried = carry_through(body, at.strut, at.vertex, near, sources, tol)?;
            record_crossing(rec, at.split, at.host_foot, at.vertex, band);
            Ok(Some(carried))
        }
    }
}

/// **Name a run's band face** `face`: a lone link's face is a `blends`
/// row, as any one-edge band's is; a run of several is a `bands` row, by
/// the run's source edges in walk order (emitted as `BandFace(set)`),
/// since a `blends` row maps one face to one edge.
pub(super) fn name_run(rec: &mut BlendNaming, face: FaceKey, run: &Run<EdgeKey>) {
    if run.is_lone() {
        rec.blends.push((face, *run.first()));
    } else {
        rec.bands.push((face, run.iter().copied().collect()));
    }
}

/// **What a carried crossing leaves, recorded**: its feet
/// ([`record_feet`]), the re-based piece's death as a fragment of its
/// source ([`retire_fragment`]) and the dead crossing vertex.
fn record_crossing(
    rec: &mut BlendNaming,
    split: &SplitFragments,
    host_foot: VertexKey,
    vertex: VertexKey,
    band: &[EdgeKey],
) {
    record_feet(rec, split, host_foot, vertex, band);
    retire_fragment(rec, split.near, split.source);
    rec.dead.vertices.push(vertex);
}

/// **A crossing's two feet, recorded**: the host foot (`RimFoot`) and
/// the mate split (a split of the source edge, under the band's identity
/// `band`).
pub(super) fn record_feet(
    rec: &mut BlendNaming,
    split: &SplitFragments,
    host_foot: VertexKey,
    vertex: VertexKey,
    band: &[EdgeKey],
) {
    rec.rim_feet.push((host_foot, vertex));
    rec.meridian_splits
        .push((split.vertex, split.source, band.to_vec(), split.sense));
}

/// **What a retired junction leaves, recorded**: the section described
/// as the shared row of its two bands' charts, under the link that read
/// it; its feet ([`record_feet`]); the section (`BandSection`); and the
/// dead junction vertex.
fn record<T: Real>(
    described: &mut Described<T>,
    rec: &mut BlendNaming,
    at: &AtJunction<'_, T>,
    band: &[EdgeKey],
) {
    let AtJunction {
        vertex,
        host_foot,
        split,
        section,
        reader: link,
        ..
    } = *at;
    let carrier = match section {
        Section::Circle(circle) => ContactCarrier::Section(circle),
        Section::Generator => ContactCarrier::Generator,
    };
    described.push((split.near, carrier, crate::blend::chain::LinkAt::edge(link)));
    record_feet(rec, split, host_foot, vertex, band);
    rec.sections.push((split.near, split.source, vertex));
    rec.dead.vertices.push(vertex);
}

/// **A straight link's feet in order, on each support, where one of its
/// ends is a junction, a mixed corner or a turn's foot** (`BlendDecision::CutOffFeet`,
/// decided by [`feet_in_order`], as two cut-offs' feet on a shared rim
/// are). The trimline chord the carve `mef`s runs from the foot at one
/// station to the foot at the other; the junction's foot sits square to
/// the junction, and the other end's (a cut-off's on an oblique end
/// face, a turn's, a corner's) may sit further along the edge, so on a
/// short link the two would cross. A mixed corner's feet stand off its
/// vertex too: a fillet's `r·cot(φ/2)` along a pair edge at the plan
/// angle `φ` its pair makes in `E`, and `r` up the odd edge; a chamfer's
/// host feet `(2 − √2)s` along a square corner's pair edges. A turn's
/// foot on a face of its third edge is, at an overrun on the near
/// band's face, the mitre's end, which at a mixed corner's odd edge
/// with one other stands `s(1 + tan(φ/2))` along the pair edge, past
/// the trimlines' crossing on the shared face. So they are read the same
/// way. A torus or frustum link's chords run between its two ends' feet, its own
/// trim's window ends, so it is not read here. Nor is a turn's `Mitre`
/// station, the trimlines' crossing on the shared face: a link too short
/// for it at one end lands that foot past its far end, which the cut-off's
/// foot door refuses (`UnbuiltEnd::FootInsideAFace`), and the trims that
/// end in corners at both are read with their whole face's
/// ([`super::closing`]), once the reach has been.
///
/// **It is what refuses a link too short for its ends.** Feet that
/// cross put the far end's foot behind the junction's, so the end face's
/// rim, which passes through that foot, runs within a setback of the
/// link on the junction's other side. Predicate 2's support screen does
/// not read that pair: the edge sits at the chain's end and is exempt
/// there, being metered in closed form by the plan (`battery::chain_apart`).
/// This meter is the plan's reading of it
/// (`band_open_mixed_chain_shapes::a_short_link_leaning_back_refuses_as_its_feet_cross`).
///
/// The two feet-order readings stay two: here the span is a distance
/// along a trimline, a line the plan holds; on a shared rim it is a
/// parameter span along a stored carrier, metered at its speed floor.
///
/// # Errors
///
/// [`BlendError::UnbuiltEnd`] ([`super::UnbuiltEnd::FeetCross`] on the link);
/// [`BlendError::Escalated`] in band.
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: a junction
// move, reading brackets only through seam_split_param's window test or not at all
pub(super) fn feet_clear<T: Decide + Bounds>(
    body: &Body<T>,
    supports: &[RequestedBoundary<T>],
    straight: impl Fn(EdgeKey) -> bool,
    band: Band,
) -> Result<(), BlendError> {
    let metered = |s: &RequestedBoundary<T>, v: VertexKey| {
        s.stations().iter().any(|st| {
            st.vertex == v
                && matches!(
                    st.kind,
                    StationKind::JunctionHost
                        | StationKind::JunctionMate
                        | StationKind::MixedFoot
                        | StationKind::MixedHost
                        | StationKind::TurnFoot
                )
            // Not `Mitre`: see the doc above.
        })
    };
    for support in supports {
        for chord in support.chords() {
            if !straight(chord.edge)
                || !(metered(support, chord.from) || metered(support, chord.to))
            {
                continue;
            }
            let at = |v: VertexKey| {
                point_of(body, v).ok_or_else(|| unresolved(EntityId::Vertex(v), "a station"))
            };
            let d = (at(chord.to)? - at(chord.from)?).normalize();
            let span = (chord.feet[1] - chord.feet[0]).dot(d);
            feet_in_order(chord.edge, Margin::of(span), band)?;
        }
    }
    Ok(())
}

/// A rim link's (host, mate) trim circles as `(center, radius)` pairs,
/// selected by SUPPORT FACE — `surgery::resolve_rim`'s discipline — never by
/// slot order. `classify_arm` keys `trim_a` to `face_a`, and `face_a` is
/// whichever support carries `he_plus`, which the request does not
/// choose; the `(Sphere, Plane)` arm swaps its own trims for exactly
/// this reason. Callers pass `first_is_a = (link.face_a == face)` for
/// the support `face` whose trim they want FIRST — the link's host for
/// the (host, mate) pair, or either support to read its own trim;
/// reading `trim_a` blind would take the mate's trim for the host's on
/// exactly the links where the two disagree. Pinned by
/// `surgery::tests::trim_selection_is_by_support_kind`.
#[allow(clippy::type_complexity)]
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
pub(super) fn rim_trim_circles<T: Real>(
    edge: EdgeKey,
    blend: &EdgeBlend<T>,
    first_is_a: bool,
) -> Result<((Point3<T>, Size<T>), (Point3<T>, Size<T>)), BlendError> {
    let ((first_trim, _), (other_trim, _)) = blend.trims(first_is_a);
    let Curve3::Circle(conic_k) = *first_trim else {
        return Err(unbuilt_geometry(
            EntityId::Edge(edge),
            "a rim blend's trimline on one of its supports is not a circle",
        ));
    };
    let carrier_frame = conic_k.frame();
    let pc = carrier_frame.origin();
    let pr = conic_k.radius_size();
    let Curve3::Circle(conic_k) = *other_trim else {
        return Err(unbuilt_geometry(
            EntityId::Edge(edge),
            "a rim blend's trimline on one of its supports is not a circle",
        ));
    };
    let carrier_frame = conic_k.frame();
    let sc = carrier_frame.origin();
    let sr = conic_k.radius_size();
    Ok(((pc, pr), (sc, sr)))
}

/// A rim edge's stored circle carrier, read once.
pub(super) struct RimCarrier<T: Real> {
    /// The stored circle, whose placement the band's arcs carry.
    pub(super) circle: geom::Circle<T>,
    pub(super) t0: T,
    pub(super) t1: T,
    /// Whether the host-side half is the edge's `he_plus`.
    pub(super) plus_on_host: bool,
}

/// One rim edge's stored circle carrier, plus which side its `he_plus`
/// lies on. The band inherits this circle rather than reconstructing it,
/// which is what keeps every arc's seam structure and parameter window
/// the rim's own.
pub(super) fn rim_carrier<T: Decide>(
    body: &Body<T>,
    link: &Link<T>,
    host: FaceKey,
) -> Result<RimCarrier<T>, BlendError> {
    let e = link.edge();
    let ed = body
        .get_edge(e)
        .ok_or_else(|| unresolved(EntityId::Edge(e), "a rim edge"))?;
    let c = certified_curve(body, e)?;
    let host_half = host_side_half(body, link, host)
        .ok_or_else(|| unresolved(EntityId::Edge(e), "a rim edge's host-side half"))?;
    let Curve3::Circle(circle_3 @ geom::Circle { .. }) = *c.carrier() else {
        return Err(unbuilt_geometry(
            EntityId::Edge(e),
            "a rim edge's carrier is not a circle, the only rim carrier the band is built \
             for",
        ));
    };
    let (t0, t1) = c.params();
    Ok(RimCarrier {
        circle: circle_3,
        t0,
        t1,
        plus_on_host: ed.he_plus == host_half,
    })
}

/// The scaled trim carrier for the arc REPLACING a rim edge on one
/// side: the rim's circle centred at `center` at `radius`, its axis and
/// seam kept, over the same parameter window, oriented so `he_plus` runs
/// with that side's loop — reversed by [`Curve3::reversed`] over the
/// negated window, never by an endpoint `atan2` (π-arc safe).
pub(super) fn scaled<T: Real>(
    rc: &RimCarrier<T>,
    center: Point3<T>,
    radius: Size<T>,
    forward: bool,
) -> (Curve3<T>, T, T) {
    let circle = Curve3::Circle(rc.circle.centred_at(center).concentric(radius));
    if forward {
        (circle, rc.t0, rc.t1)
    } else {
        (circle.reversed(), -rc.t1, -rc.t0)
    }
}

/// **The band's STRUT foot on a host support** — the `mev` from a rim
/// vertex out to that support's trimline, and the ONE home of the move:
/// the ladder's struts at every vertex of its ring, the annulus's at a
/// crossing whose host side has no seam to split
/// (`surgery::HostFoot::Strut`), the mixed rim's at every junction, and
/// the planar open band's at every corner, mitre and junction.
///
/// The foot `fp` is the SCALED rim carrier evaluated at the vertex's own
/// parameter, so the azimuth is inherited from the rim exactly rather
/// than reconstructed by an `atan2` — which is what makes the foot a
/// representation of the rim's own frame and not a measurement. It is
/// passed IN rather than evaluated here: the annulus phase already holds
/// it as the crossing's foot target, and evaluating it twice would let
/// the two copies drift apart under any later change to either site.
/// What is shared here is the MOVE, its site convention and its
/// scaffolding carrier.
///
/// **This `mev` leaves the body tier-2 INVALID until the caller's trim
/// `mef` lands** — the new foot is valence-1, which tier 2 bans as
/// scaffolding. The window is the ladder's own and both closed-rim
/// phases inherit it; validity is a claim about the body at REST, which
/// `surgery::blend_surgery`'s debug postcondition takes.
///
/// `MevSite::Fan { he1: he, he2: he }` splices both halves immediately
/// before `he`, so the host loop reads `strut(v→foot)`,
/// `strut(foot→v)`, `he` — a spur at the vertex. `he_minus` is
/// therefore the half STARTING at the foot, which is what both phases'
/// trim `mef` runs between.
///
/// The chord is scaffolding: a radial line between the two points,
/// upgraded to nothing later because a strut never survives the carve
/// (it dies at its crossing by `kef` or by the closure `kev`).
// bounds: blend — M5 PR 12 (orchestrator ruling 2026-08-03), the edge-blend battery: a junction
// move, reading brackets only through seam_split_param's window test or not at all
pub(super) fn strut_foot<T: Decide + Bounds + topo::AtRestPolicy>(
    body: &mut Body<T>,
    he: HalfEdgeKey,
    v: VertexKey,
    fp: Point3<T>,
    site: &'static str,
    tol: Tol,
) -> Result<topo::construction::MevCreated, BlendError> {
    let p = point_of(body, v).ok_or_else(|| unresolved(EntityId::Vertex(v), "a rim vertex"))?;
    let created = body
        .mev(
            MevSite::Fan { he1: he, he2: he },
            fp,
            EdgeCurveSpec::line_between(p, fp),
            tol,
        )
        .map_err(|e| op(site, e))?;
    Ok(created)
}

/// What a crossing's kill ([`retire`]) hands `Body::kev_describing` for the one
/// member its merge re-bases: the member as the chord between the
/// endpoints the merge gives it (`Body::kev_merged_members`) — the
/// scaffolding this surgery's struts and trims carry too, until the
/// description pass states the true carrier (`surgery::attach_contact`, over
/// the `described` list the member is on). The member spans two
/// distinct feet, so the chord is a line and never a closed circle.
/// A chord and not the meridian arc it will rest as: the arc's sweep
/// is an `atan2` over directions read off a centre that is itself
/// computed, and its scaffolding residual sets the carrier against a
/// rotation of its start point by that sweep, so the certified scalar
/// encloses the residual wider than the tightest band and the kill
/// escalates; the chord's carrier and its scaffold are one affine
/// expression each, and enclose it at a few units in the last place.
fn merged_chord_spec<T: Decide>(
    body: &Body<T>,
    member: EdgeKey,
    dying: HalfEdgeKey,
    site: &'static str,
) -> Result<EdgeCurveSpec<T>, BlendError> {
    let members = body.kev_merged_members(dying).map_err(|e| op(site, e))?;
    let merged = members.iter().find(|m| m.edge == member).ok_or_else(|| {
        disagrees(
            EntityId::Edge(member),
            "the meridian a closure kill's merge re-bases",
        )
    })?;
    Ok(EdgeCurveSpec::line_between(merged.start, merged.end))
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use core::f64::consts::FRAC_PI_2;

    use geom_core::{Band, Point2, Tol, Vec3};
    use profile::{SketchPlane, test_support::bulge_loop};

    use super::super::BlendError;
    use super::super::UnbuiltEnd;
    use super::super::admit::{
        AdmittedOpen, Foot, OpenBand, PlannedStation, RequestedBoundary, StationKind,
    };
    use super::super::battery::{BlendRequest, run_battery};
    use super::super::open::planar::{cut_off_plan, junction_plan};
    use super::feet_clear;

    /// **[`feet_clear`] reads a straight link's two feet in order.** The
    /// L-plate's run (a line along `y = 0` cut off square at `x = 0`, a
    /// quarter arc of radius `0.3`, a line along `x = 2`) admits its top
    /// as planned; moved past the cut-off's foot, the junction's foot on
    /// the top crosses it and the meter refuses. The crossing is built
    /// into the plan here because predicate 2's screen answers first on
    /// every prism tried: an end face whose foot lands behind a
    /// junction's runs its rim through the next link's strip.
    #[test]
    fn a_junctions_foot_past_its_links_other_end_refuses() {
        let tol = Tol::witness();
        let q = (FRAC_PI_2 / 4.0).tan();
        let body = crate::test_support::extruded(
            SketchPlane::xy(),
            vec![bulge_loop(vec![
                (Point2::new(0.0, 0.0), 0.0),
                (Point2::new(1.7, 0.0), q),
                (Point2::new(2.0, 0.3), 0.0),
                (Point2::new(2.0, 1.0), 0.0),
                (Point2::new(1.0, 1.0), 0.0),
                (Point2::new(1.0, 2.0), 0.0),
                (Point2::new(0.0, 2.0), 0.0),
            ])],
            0.5,
            tol,
        );
        let point = |v| *body.get_point(body.get_vertex(v).unwrap().point).unwrap();
        let mut edges: Vec<_> = topo::query::all_edges(&body)
            .into_iter()
            .filter(|&e| {
                let (a, b) = body.edge_vertices(e).unwrap();
                let (a, b) = (point(a), point(b));
                let (x, y) = (0.5 * (a.x + b.x), 0.5 * (a.y + b.y));
                a.z == 0.5 && b.z == 0.5 && (y == 0.0 || (x > 1.5 && y < 0.9))
            })
            .collect();
        edges.sort_unstable();
        assert_eq!(edges.len(), 3, "the line, the arc and the line");
        let band = Band::linear(tol).unwrap();
        let request = BlendRequest {
            body: &body,
            records: &topo::ContactRecords::default(),
            meets: crate::blend::Meet::edges(edges),
            size: geom_core::Size::fixture(0.1),
        };
        let verdict = run_battery(&request, band).expect("the run's verdict");
        let [chain] = &verdict.chains[..] else {
            panic!("one chain, got {}", verdict.chains.len());
        };
        let open = OpenBand::admit(
            &body,
            chain,
            &verdict.end_faces,
            (&verdict.turns, &verdict.round_corners),
        )
        .expect("the open door admits the run");
        let opens: Vec<AdmittedOpen<'_, f64>> = open.links().collect();
        let plans: Vec<_> = open
            .junctions()
            .iter()
            .map(|j| junction_plan(&body, j, &opens).unwrap())
            .collect();
        let cuts: Vec<_> = verdict
            .end_faces
            .iter()
            .map(|(e, v, section)| {
                let o = *opens.iter().find(|o| o.edge() == *e).unwrap();
                let c = cut_off_plan(
                    &body,
                    o,
                    *v,
                    section.clone(),
                    geom_core::Band::linear(geom_core::Tol::witness()).expect("the band"),
                )
                .unwrap();
                let l = o.link();
                PlannedStation {
                    vertex: *v,
                    on: vec![
                        (l.face_a, Foot::At(c.end.foot_a), StationKind::CutOff),
                        (l.face_b, Foot::At(c.end.foot_b), StationKind::CutOff),
                    ],
                }
            })
            .collect::<Vec<_>>();
        let host = open.junctions()[0].host();
        // The junction on the line along `y = 0`, at `x = 1.7`.
        let on_y0 = |p: &&super::super::open::planar::JunctionPlan<'_, f64>| {
            point(p.junction.vertex()).y == 0.0
        };
        let top = |shift: f64| {
            let mut planned: Vec<PlannedStation<f64>> = plans
                .iter()
                .map(|p| {
                    let mut foot = p.reading.host_foot;
                    if on_y0(&p) {
                        foot = foot - Vec3::new(shift, 0.0, 0.0);
                    }
                    let j = p.junction;
                    let mut on = vec![(j.host(), Foot::At(foot), StationKind::JunctionHost)];
                    on.extend(
                        j.mates()
                            .map(|f| (f, Foot::At(p.reading.mate_foot), StationKind::JunctionMate)),
                    );
                    PlannedStation {
                        vertex: j.vertex(),
                        on,
                    }
                })
                .collect();
            planned.extend(cuts.iter().map(|c| PlannedStation {
                vertex: c.vertex,
                on: c.on.clone(),
            }));
            RequestedBoundary::admit(&body, host, &opens, &planned)
                .expect("the top admits its stations")
        };
        let straight = |e| {
            opens
                .iter()
                .any(|o| o.edge() == e && !o.link().arm.is_coaxial())
        };
        assert!(
            feet_clear(&body, &[top(0.0)], straight, band).is_ok(),
            "the planned feet are in order"
        );
        let crossed = top(1.75);
        let got = feet_clear(&body, std::slice::from_ref(&crossed), straight, band);
        let Err(BlendError::UnbuiltEnd(UnbuiltEnd::FeetCross { edge, margin })) = got else {
            panic!("a junction's foot past the cut-off's refuses, got {got:?}")
        };
        // The margin is the feet's distance along the line, in metres,
        // negative as they cross: here a few centimetres, so a reading
        // scaled off the distance shows.
        let chord = crossed
            .chords()
            .iter()
            .find(|c| c.edge == edge)
            .expect("the refused link's chord");
        let apart = (chord.feet[1] - chord.feet[0]).norm();
        assert!(
            apart > 1e-2,
            "the feet cross by centimetres, got {apart:e} m"
        );
        assert_eq!(margin.sign, geom_core::Sign::Negative, "crossed feet");
        let reading = margin
            .reading
            .diagnostic_f64_for_error_text()
            .value()
            .expect("a point reading at f64");
        assert!(
            (reading + apart).abs() < 1e-12,
            "the margin is the crossed feet's distance {apart:e} m, got {reading:e} m"
        );
    }

    /// **A junction reads as its trihedron, and refuses in its order.**
    /// On the L-plate's top run, the junction where the line along
    /// `y = 0` meets the arc at `(1.7, 0)` has the top as its host, the
    /// wall and the arc's cylinder as its mates, and the edge down
    /// between them as its mate edge. Two links sharing no face refuse
    /// `JUNCTION_NO_HOST`; the two arcs, which share only the cylinder,
    /// refuse `JUNCTION_HOST_CURVED` although they leave the vertex other
    /// than one edge, the host's shape read before the vertex's edges;
    /// and the two top links read at another vertex refuse
    /// `JUNCTION_VALENCE`.
    #[test]
    fn a_junction_reads_its_trihedron_and_refuses_in_its_order() {
        use super::super::battery::{Resolved, resolve_link};
        use super::super::{BlendKind, chain::Link};
        use super::{JUNCTION_HOST_CURVED, JUNCTION_NO_HOST, JUNCTION_VALENCE, shape};
        let tol = Tol::witness();
        let q = (FRAC_PI_2 / 4.0).tan();
        let body = crate::test_support::extruded(
            SketchPlane::xy(),
            vec![bulge_loop(vec![
                (Point2::new(0.0, 0.0), 0.0),
                (Point2::new(1.7, 0.0), q),
                (Point2::new(2.0, 0.3), 0.0),
                (Point2::new(2.0, 1.0), 0.0),
                (Point2::new(1.0, 1.0), 0.0),
                (Point2::new(1.0, 2.0), 0.0),
                (Point2::new(0.0, 2.0), 0.0),
            ])],
            0.5,
            tol,
        );
        let point = |v| {
            let p = body.get_point(body.get_vertex(v).unwrap().point).unwrap();
            [p.x, p.y, p.z]
        };
        let edge = |a: [f64; 3], b: [f64; 3]| {
            topo::query::all_edges(&body)
                .into_iter()
                .find(|e| {
                    let (u, v) = body.edge_vertices(*e).unwrap();
                    let ends = [point(u), point(v)];
                    ends.contains(&a) && ends.contains(&b)
                })
                .expect("an L-plate edge")
        };
        let vertex = |q: [f64; 3]| {
            let (u, v) = body
                .edge_vertices(edge(q, [q[0], q[1], 0.5 - q[2]]))
                .unwrap();
            if point(u) == q { u } else { v }
        };
        let band = Band::linear(tol).unwrap();
        let link = |e| -> Link<f64, crate::blend::arms::ArmRecord<f64>> {
            match resolve_link(
                &body,
                e,
                geom_core::Size::fixture(0.1),
                band,
                BlendKind::Fillet,
            ) {
                Ok(Resolved::Link(l)) => l,
                _ => panic!("an L-plate edge resolves as a link"),
            }
        };
        let top_line = link(edge([0.0, 0.0, 0.5], [1.7, 0.0, 0.5]));
        let top_arc = link(edge([1.7, 0.0, 0.5], [2.0, 0.3, 0.5]));
        let bottom_arc = link(edge([1.7, 0.0, 0.0], [2.0, 0.3, 0.0]));
        let bottom_side = link(edge([2.0, 0.3, 0.0], [2.0, 1.0, 0.0]));
        let down = edge([1.7, 0.0, 0.5], [1.7, 0.0, 0.0]);
        let at = vertex([1.7, 0.0, 0.5]);
        let named = top_line.edge();

        let t = shape(&body, at, &top_line, &top_arc, named).expect("the junction reads");
        assert_eq!(
            t.edges,
            [top_line.edge(), top_arc.edge()],
            "arriving then leaving"
        );
        assert_eq!(t.third, down, "the mate edge is the one down");
        assert_eq!(
            t.others,
            [top_line.across(t.shared), top_arc.across(t.shared)],
            "each link's mate"
        );
        assert!(
            top_line.supports().contains(&t.shared) && top_arc.supports().contains(&t.shared),
            "the host is both links'"
        );

        let refusal = |a: &Link<f64, _>, b: &Link<f64, _>, v| match shape(&body, v, a, b, named) {
            Err(BlendError::UnsupportedChain { detail, .. }) => detail,
            other => panic!("an unsupported chain, got {other:?}"),
        };
        assert_eq!(
            refusal(&top_line, &bottom_side, at),
            JUNCTION_NO_HOST,
            "no shared face"
        );
        assert_eq!(
            refusal(&top_arc, &bottom_arc, at),
            JUNCTION_HOST_CURVED,
            "a curved host refuses before the vertex's edges are read"
        );
        assert_eq!(
            refusal(&top_line, &top_arc, vertex([0.0, 0.0, 0.5])),
            JUNCTION_VALENCE,
            "the two links read at a vertex that is not theirs"
        );
    }
}
