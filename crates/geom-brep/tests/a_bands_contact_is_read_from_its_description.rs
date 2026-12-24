//! **A blend's band meets its supports as its description says** (C7):
//! the class along a [`BandRow`] is the description's while the face
//! across lies on the surface it names, and is measured otherwise.
//!
//! The band is a quarter round of radius 1 along `y` between the floor
//! `z = 0` and the wall `x = 0`, its net stated by hand. The control next
//! to each foot is moved off the round by a fraction of ε, as a fit's is:
//! the net stays within ε of the round, and its normals along the feet
//! turn by hundreds of times what the wedge resolves. So a reader that
//! measures finds a crease where the ball touches, and each row here tells
//! a class that was read from one that was measured. The kernel's own fits
//! have one segment across and no such control; no row here certifies the
//! net as a band.
//!
//! The last rows ask the same of the bands that the kernel fits between
//! two cylinders.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use crate::shared::tol::{band, eps};
use geom::{
    ApproxSurface, ApproxWindow, BlendDescription, BlendForm, BlendSupport, Curve3, NormalSide,
    NurbsSurface, Surface, SurfaceDescription, SurfaceSpec,
};
use geom_brep::keys::SurfaceKey;
use geom_brep::{
    BandRow, Bend, BlendFoot, CertifyError, Convexity, CurveSelector, DescribedContact, EdgeCurve,
    EdgeCurveSpec, EdgeDescription, EdgeDescriptionSpec, FaceSense, MixedStations, NurbsLane,
    RowRefusal, SideFace, SideImage, Structural, SurfacePair, WedgeEnd, WedgeRung, WedgeVerdict,
    WedgeWalk, edge_wedge_over,
};
use geom_core::spline::KnotVector;
use geom_core::{Point3, Vec3};
use slotmap::SlotMap;

/// How long the band runs along `y`.
const RUN: f64 = 2.0;

/// Where the net's first knot across the band stands: the control beside
/// a foot is about this far along the round from it.
const KNOT: f64 = 1.0e-3;

fn plane(origin: Point3<f64>, normal: Vec3<f64>, u: Vec3<f64>) -> Surface<f64> {
    Surface::Plane {
        frame: geom::Frame::new(origin, normal, u),
    }
}

fn floor() -> Surface<f64> {
    floor_at(0.0)
}

fn floor_at(z: f64) -> Surface<f64> {
    plane(
        Point3::new(0.0, 0.0, z),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(1.0, 0.0, 0.0),
    )
}

fn wall() -> Surface<f64> {
    plane(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
    )
}

/// A cylinder along `y` through the floor's foot, its axis at height `z`.
fn tube(z: f64) -> Surface<f64> {
    Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(1.0, 0.0, z),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(z.abs(), geom_core::Tol::witness()),
    }
}

/// The net of the quarter round from the floor to the wall, each control
/// beside a foot moved off it by `off`, and `u` the length along `y`. No
/// point of it is farther than that from the round.
fn round(off: f64) -> NurbsSurface<f64> {
    let w = std::f64::consts::FRAC_1_SQRT_2;
    let rows = [([1.0, 0.0], 1.0), ([0.0, 0.0], w), ([0.0, 1.0], 1.0)];
    // One knot put in at each end of the arc's one Bézier span, in
    // homogeneous form, which moves nothing.
    let lift = rows.map(|([x, z], w)| [x * w, z * w, w]);
    let mix = |a: [f64; 3], b: [f64; 3], s: f64| [0, 1, 2].map(|i| (1.0 - s) * a[i] + s * b[i]);
    let [p0, p1, p2] = lift;
    let left = [p0, mix(p0, p1, KNOT), mix(p1, p2, KNOT), p2];
    let s = (1.0 - KNOT - KNOT) / (1.0 - KNOT);
    let net = [
        left[0],
        left[1],
        mix(left[1], left[2], 1.0 - KNOT),
        mix(left[2], left[3], s),
        left[3],
    ];
    let (mut control, mut weights) = (Vec::new(), Vec::new());
    for y in [0.0, RUN] {
        for (i, [x, z, w]) in net.into_iter().enumerate() {
            let (dx, dz) = match i {
                1 => (0.0, off),
                3 => (off, 0.0),
                _ => (0.0, 0.0),
            };
            control.push(Point3::new(x / w + dx, y, z / w + dz));
            weights.push(w);
        }
    }
    let round = NurbsSurface::new(
        KnotVector::clamped(vec![0.0, 0.0, RUN, RUN], 1).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 0.0, KNOT, 1.0 - KNOT, 1.0, 1.0, 1.0], 2).unwrap(),
        control,
        weights,
    )
    .unwrap();
    for i in 0..=1000 {
        let t = f64::from(i) / 1000.0;
        for v in [t, 4.0 * KNOT * t, 1.0 - 4.0 * KNOT * t] {
            let p = round.eval(0.5 * RUN, v);
            let from = (p.x - 1.0).hypot(p.z - 1.0) - 1.0;
            assert!(from.abs() <= off + 1e-14, "{from:e} off the round at {v}");
        }
    }
    round
}

/// The flat between the two feet.
fn flat() -> NurbsSurface<f64> {
    NurbsSurface::new(
        KnotVector::clamped(vec![0.0, 0.0, RUN, RUN], 1).unwrap(),
        KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
        [0.0, RUN]
            .into_iter()
            .flat_map(|y| [Point3::new(1.0, y, 0.0), Point3::new(0.0, y, 1.0)])
            .collect(),
        vec![1.0; 4],
    )
    .unwrap()
}

fn along(surface: Surface<f64>) -> BlendSupport<f64> {
    BlendSupport {
        surface,
        side: NormalSide::Along,
    }
}

fn blend(
    form: BlendForm,
    supports: [BlendSupport<f64>; 2],
    fit: NurbsSurface<f64>,
) -> Surface<f64> {
    Surface::Approx(Arc::new(ApproxSurface::new(SurfaceSpec {
        description: SurfaceDescription::Blend(Arc::new(BlendDescription {
            form,
            supports,
            length: 1.0,
            witness: Point3::new(1.0, 1.0, 1.0),
        })),
        window: ApproxWindow::of(&fit),
        fit,
    })))
}

fn fillet() -> Surface<f64> {
    blend(
        BlendForm::Ball,
        [along(floor()), along(wall())],
        round(0.3 * eps()),
    )
}

fn chamfer() -> Surface<f64> {
    blend(BlendForm::Chamfer, [along(floor()), along(wall())], flat())
}

/// The fit's boundary row at `foot`, on the chart's own `u`.
fn row_of(foot: BlendFoot) -> Curve3<f64> {
    let (x, z) = match foot {
        BlendFoot::First => (1.0, 0.0),
        BlendFoot::Second => (0.0, 1.0),
    };
    Curve3::line(Point3::new(x, 0.0, z), geom_core::UnitVec3::exact_y())
}

/// A band and the surface across one of its feet, under keys.
struct Beside {
    arena: SlotMap<SurfaceKey, Surface<f64>>,
    band: SurfaceKey,
    across: SurfaceKey,
    foot: BlendFoot,
}

impl Beside {
    fn of(band: Surface<f64>, foot: BlendFoot, across: Surface<f64>) -> Self {
        let mut arena = SlotMap::with_key();
        let band = arena.insert(band);
        let across = arena.insert(across);
        Self {
            arena,
            band,
            across,
            foot,
        }
    }

    fn pair(&self) -> SurfacePair {
        SurfacePair::new(self.band, self.across)
    }

    fn row(&self) -> BandRow {
        BandRow::new(self.pair(), self.band, self.foot).unwrap()
    }

    fn described(&self) -> Option<DescribedContact<f64>> {
        let face = |k| (k, &self.arena[k]);
        DescribedContact::read(self.row(), [face(self.band), face(self.across)])
    }

    /// The wedge over `(t0, t1)` with the band the plus face, the senses
    /// the band's first, read from the description where `read`.
    fn wedge(&self, senses: [FaceSense; 2], (t0, t1): (f64, f64), read: bool) -> WedgeVerdict {
        let carrier = row_of(self.foot);
        let face = |k, sense| SideFace {
            surface: &self.arena[k],
            sense,
        };
        let walk = WedgeWalk::along_edge(
            face(self.band, senses[0]),
            face(self.across, senses[1]),
            &carrier,
            t0,
            t1,
        )
        .on_charts(Some(SideImage::of_edge(self.foot.image())), None)
        .bounded_by(Some(NurbsLane::certified()))
        .described_by(read.then(|| self.described()).flatten());
        edge_wedge_over(&walk, reach(), band())
    }

    fn whole(&self) -> WedgeVerdict {
        self.wedge([FaceSense::ALONG; 2], (0.0, RUN), true)
    }

    fn certify(&self, off: f64, span: (f64, f64)) -> Result<EdgeCurve<f64>, CertifyError> {
        let carrier = Curve3::line(
            row_of(self.foot).eval(0.0) + Vec3::new(off, 0.0, off),
            geom_core::UnitVec3::exact_y(),
        );
        self.certify_on(&carrier, span, reach())
    }

    /// The band's row certified over `carrier`.
    fn certify_on(
        &self,
        carrier: &Curve3<f64>,
        (t0, t1): (f64, f64),
        reach: geom_brep::ReachBounds<'_, f64>,
    ) -> Result<EdgeCurve<f64>, CertifyError> {
        EdgeCurve::certify(
            EdgeCurveSpec {
                description: EdgeDescriptionSpec::Intersection {
                    pair: self.pair(),
                    selector: CurveSelector::Structural(Structural::BandRow(self.row())),
                },
                carrier: carrier.clone(),
                param_start: t0,
                param_end: t1,
            },
            carrier.eval(t0),
            carrier.eval(t1),
            |k| {
                self.arena
                    .get(k)
                    .cloned()
                    .ok_or(geom_brep::SurfaceMiss::Stale)
            },
            reach,
            band(),
            NurbsLane::certified(),
        )
    }
}

fn reach() -> geom_brep::ReachBounds<'static, f64> {
    geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(1.0))
}

/// A foot, and how its support is made.
type Foot = (BlendFoot, fn() -> Surface<f64>);

const FEET: [Foot; 2] = [(BlendFoot::First, floor), (BlendFoot::Second, wall)];

/// **A fillet's edge is tangent over the whole edge and over a piece of
/// it, where its faces measure as a crease**, and its bend is determinate:
/// the round parts from a plane.
#[test]
fn a_fillets_edge_reads_tangent_where_it_measures_as_a_crease() {
    for (foot, support) in FEET {
        let edge = Beside::of(fillet(), foot, support());
        for span in [(0.0, RUN), (0.3, 0.9)] {
            let measured = edge.wedge([FaceSense::ALONG; 2], span, false);
            assert!(
                matches!(measured, WedgeVerdict::Crease { .. }),
                "{foot:?} {span:?}: the net's own normals are to cross: {measured:?}"
            );
            let read = edge.wedge([FaceSense::ALONG; 2], span, true);
            assert!(
                matches!(
                    read,
                    WedgeVerdict::Seam {
                        bend: Bend::Determinate,
                        ..
                    }
                ),
                "{foot:?} {span:?}: {read:?}"
            );
        }
    }
}

/// **A fillet whose faces' materials face each other is an end, by the
/// ball's side**: the ball stands on the floor's outer side, so where the
/// floor's material is below it the sliver is void (a slit), and where it
/// is above, material (a cusp).
#[test]
fn an_opposed_fillet_is_the_end_its_balls_side_gives() {
    let edge = Beside::of(fillet(), BlendFoot::First, floor());
    let end = |senses| match edge.wedge(senses, (0.0, RUN), true) {
        WedgeVerdict::End {
            end,
            bend: Bend::Determinate,
            ..
        } => end,
        other => panic!("{senses:?}: {other:?}"),
    };
    assert_eq!(
        end([FaceSense::AGAINST, FaceSense::ALONG]),
        WedgeEnd::Slit,
        "the floor's material is below it"
    );
    assert_eq!(
        end([FaceSense::ALONG, FaceSense::AGAINST]),
        WedgeEnd::Cusp,
        "the floor's material is above it"
    );
}

/// **The bend is determinate where the ball turns harder than the support
/// turns toward it.** A tube round the ball with twice its radius, and a
/// tube of a tenth its radius on the other side, part from it; a tube of
/// the ball's own radius does not, nor does one whose bend is within the
/// band of the ball's. The seam is a seam whatever its bend; an end is
/// one only where the bend decides it.
#[test]
fn the_bend_is_the_balls_against_the_supports_toward_it() {
    let read = |z: f64, own: FaceSense| {
        let side = if z > 0.0 {
            NormalSide::Against
        } else {
            NormalSide::Along
        };
        let support = BlendSupport {
            surface: tube(z),
            side,
        };
        let band = blend(
            BlendForm::Ball,
            [support, along(wall())],
            round(0.3 * eps()),
        );
        // The tube's outward normal at its foot is up only where its axis
        // is below, so each sense keeps the outward normals aligned.
        let sense = FaceSense::of_same_sense(z < 0.0);
        let edge = Beside::of(band, BlendFoot::First, tube(z));
        edge.wedge([own, sense], (0.0, RUN), true)
    };
    let beside = |z: f64| match read(z, FaceSense::ALONG) {
        WedgeVerdict::Seam { bend, .. } => bend,
        other => panic!("axis at {z}: {other:?}"),
    };
    assert_eq!(beside(2.0), Bend::Determinate);
    assert_eq!(beside(-0.1), Bend::Determinate);
    assert_eq!(
        beside(1.0),
        Bend::UnderDetermined,
        "the ball fills the tube"
    );
    for z in [1.0 - 5.0 * eps(), 1.0 + 5.0 * eps()] {
        assert_eq!(beside(z), Bend::UnderDetermined, "a bend in the band");
        let opposed = read(z, FaceSense::AGAINST);
        assert!(
            matches!(&opposed, WedgeVerdict::InBand(e) if e.rung() == WedgeRung::Bend),
            "{opposed:?}"
        );
    }
}

/// **A chamfer's edge is a crease of its stations' turn**, and one whose
/// faces the stations read tangent is refuted, never crossed on the
/// description's word.
#[test]
fn a_chamfers_edge_is_a_crease_unless_its_stations_refute_it() {
    let edge = Beside::of(chamfer(), BlendFoot::First, floor());
    let carrier = row_of(edge.foot);
    let face = |k, sense| SideFace {
        surface: &edge.arena[k],
        sense,
    };
    let turn = |walk: WedgeWalk<'_, f64>, faces: [SurfaceKey; 2]| {
        let described = DescribedContact::read(edge.row(), faces.map(|k| (k, &edge.arena[k])));
        assert!(described.is_some());
        let walk = walk
            .bounded_by(Some(NurbsLane::certified()))
            .described_by(described);
        match edge_wedge_over(&walk, reach(), band()) {
            WedgeVerdict::Crease { convexity, .. } => convexity,
            other => panic!("{other:?}"),
        }
    };
    let image = || Some(SideImage::of_edge(edge.foot.image()));
    // The ramp rises from the floor, material below both.
    let ramp = WedgeWalk::along_edge(
        face(edge.band, FaceSense::ALONG),
        face(edge.across, FaceSense::ALONG),
        &carrier,
        0.0,
        RUN,
    )
    .on_charts(image(), None);
    assert_eq!(turn(ramp, [edge.band, edge.across]), Convexity::Concave);
    // The reversed body: every sense flipped and the edge's halves swapped.
    let reversed = WedgeWalk::along_edge(
        face(edge.across, FaceSense::AGAINST),
        face(edge.band, FaceSense::AGAINST),
        &carrier,
        0.0,
        RUN,
    )
    .on_charts(None, image());
    assert_eq!(turn(reversed, [edge.across, edge.band]), Convexity::Convex);
    let touching = blend(
        BlendForm::Chamfer,
        [along(floor()), along(wall())],
        round(0.0),
    );
    let refuted = Beside::of(touching, BlendFoot::First, floor()).whole();
    assert!(
        matches!(
            refuted,
            WedgeVerdict::Mixed(MixedStations::Contrary { crossing: true })
        ),
        "{refuted:?}"
    );
}

/// **The description answers for the surface it names alone.** A floor a
/// hundredth of ε lower, and the same plane under another frame, are other
/// surfaces: the edge is measured beside each, and reads the crease it
/// measures.
#[test]
fn a_replaced_support_is_measured() {
    let turned = plane(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        Vec3::new(0.0, 1.0, 0.0),
    );
    for (name, across) in [
        ("a floor within ε", floor_at(-0.01 * eps())),
        ("another frame", turned),
    ] {
        let edge = Beside::of(fillet(), BlendFoot::First, across);
        assert!(edge.described().is_none(), "{name} is another surface");
        assert!(
            matches!(edge.whole(), WedgeVerdict::Crease { .. }),
            "{name}: {:?}",
            edge.whole()
        );
    }
    assert!(
        Beside::of(fillet(), BlendFoot::Second, floor())
            .described()
            .is_none(),
        "the floor is the other foot's support"
    );
}

/// **A support that no band is certified against is refused by name**, a
/// cone and a spline: the description still names it, a spline by its net
/// wherever the net is held, and its edge has no certificate.
#[test]
fn a_support_no_band_is_certified_against_is_refused_by_name() {
    let net = |z: f64| {
        let corner = |x, y| Point3::new(x, y, z);
        NurbsSurface::new(
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            vec![
                corner(0.0, 0.0),
                corner(0.0, RUN),
                corner(3.0, 0.0),
                corner(3.0, RUN),
            ],
            vec![1.0; 4],
        )
        .unwrap()
    };
    let spline = |z| Surface::Nurbs(Arc::new(net(z)));
    let band = |named| {
        blend(
            BlendForm::Ball,
            [along(named), along(wall())],
            round(0.3 * eps()),
        )
    };
    let answers = |named, worn| {
        Beside::of(band(named), BlendFoot::First, worn)
            .described()
            .is_some()
    };
    assert!(answers(spline(0.0), spline(0.0)));
    assert!(!answers(spline(0.0), spline(0.01 * eps())));
    assert!(!answers(spline(0.0), floor()), "a plane is no net");
    let cone = Surface::Cone {
        frame: geom::Frame::new(
            Point3::new(1.0, 0.0, -1.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        half_angle: geom::HalfAngle::fixture(0.5),
    };
    for support in [spline(0.0), cone] {
        let edge = Beside::of(band(support.clone()), BlendFoot::First, support.clone());
        assert!(edge.described().is_some());
        let refused = edge.certify(0.0, (0.0, RUN));
        assert!(
            matches!(
                refused,
                Err(CertifyError::Row { surface, refusal: RowRefusal::UnservedSupport(kind) })
                    if surface == edge.across && kind == support.kind()
            ),
            "{refused:?}"
        );
    }
}

/// **The row certifies beside its support, whole and in a piece**, stays
/// the row under a split, and is refused off the fit's own boundary.
#[test]
fn a_bands_row_certifies_beside_the_support_it_names() {
    for band_surface in [fillet(), chamfer()] {
        for (foot, support) in FEET {
            let edge = Beside::of(band_surface.clone(), foot, support());
            let whole = edge
                .certify(0.0, (0.0, RUN))
                .unwrap_or_else(|e| panic!("{foot:?}: {e}"));
            assert_eq!(whole.description().band_row(), Some(edge.row()));
            assert_eq!(whole.description().stated_images().count(), 0);
            let (first, second) = whole.split_specs(0.7);
            for (piece, span) in [(first, (0.0, 0.7)), (second, (0.7, RUN))] {
                assert!(
                    matches!(
                        &piece.description,
                        EdgeDescriptionSpec::Intersection {
                            selector: CurveSelector::Structural(Structural::BandRow(row)),
                            ..
                        } if *row == edge.row()
                    ),
                    "{piece:?}"
                );
                edge.certify(0.0, span)
                    .unwrap_or_else(|e| panic!("{foot:?} {span:?}: {e}"));
            }
            assert!(
                matches!(
                    edge.certify(100.0 * eps(), (0.0, RUN)),
                    Err(CertifyError::Row { surface, refusal: RowRefusal::Image(_) })
                        if surface == edge.band
                ),
                "a line off the fit's boundary is no row of it"
            );
        }
        let low = || floor_at(-100.0 * eps());
        let mut spec = band_surface.approx().unwrap().spec();
        let SurfaceDescription::Blend(blend) = &mut spec.description else {
            panic!("a blend")
        };
        Arc::make_mut(blend).supports[0].surface = low();
        let named = Surface::Approx(Arc::new(ApproxSurface::new(spec)));
        let edge = Beside::of(named, BlendFoot::First, low());
        assert!(edge.described().is_some());
        assert!(
            matches!(
                edge.certify(0.0, (0.0, RUN)),
                Err(CertifyError::Incidence(_))
            ),
            "the support is named, and the row is off it"
        );
    }
}

/// **Beside a replaced support the certificate reads the edge as any
/// other.** A chamfer still crosses a floor under another frame, and
/// certifies. A true round touches it, which nothing but the description
/// says of a spline face, and refuses. A floor the row does not lie on
/// refuses either.
#[test]
fn a_lapsed_row_is_certified_by_what_it_measures() {
    let turned = || {
        plane(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(0.0, 1.0, 0.0),
        )
    };
    let lapsed = Beside::of(chamfer(), BlendFoot::First, turned());
    assert!(lapsed.described().is_none());
    lapsed
        .certify(0.0, (0.0, RUN))
        .unwrap_or_else(|e| panic!("a chamfer's crease is read: {e}"));
    let true_round = blend(BlendForm::Ball, [along(floor()), along(wall())], round(0.0));
    let refused = Beside::of(true_round, BlendFoot::First, turned()).certify(0.0, (0.0, RUN));
    assert!(
        matches!(
            refused,
            Err(CertifyError::Escalated {
                check: geom_brep::CertCheck::Transversality,
                ..
            } | CertifyError::Row {
                refusal: RowRefusal::NotTheSupport,
                ..
            })
        ),
        "{refused:?}"
    );
    for band_surface in [fillet(), chamfer()] {
        let off = Beside::of(band_surface, BlendFoot::First, floor_at(-100.0 * eps()));
        assert!(
            matches!(
                off.certify(0.0, (0.0, RUN)),
                Err(CertifyError::Incidence(_))
            ),
            "the row is off that floor"
        );
    }
}

/// **A band row names a blend's band**, in a pair of two surfaces.
#[test]
fn a_band_row_names_a_blends_band() {
    let spline = Surface::Nurbs(Arc::new(round(0.0)));
    let edge = Beside::of(spline, BlendFoot::First, floor());
    assert!(matches!(
        edge.certify(0.0, (0.0, RUN)),
        Err(CertifyError::Row { surface, refusal: RowRefusal::NoBand }) if surface == edge.band
    ));
    let mut arena: SlotMap<SurfaceKey, ()> = SlotMap::with_key();
    let [a, b, c] = [(); 3].map(|()| arena.insert(()));
    assert!(BandRow::new(SurfacePair::new(a, b), c, BlendFoot::First).is_none());
    assert!(BandRow::new(SurfacePair::new(a, a), a, BlendFoot::First).is_none());
}

/// **The band's key goes where the pair's does**, whichever order the new
/// keys sort in, and the foot stays.
#[test]
fn a_remapped_row_keeps_its_band_and_its_foot() {
    let mut arena: SlotMap<SurfaceKey, ()> = SlotMap::with_key();
    let [a, b, c, d] = [(); 4].map(|()| arena.insert(()));
    let pair = SurfacePair::new(a, b);
    for (band, to) in [(a, [c, d]), (a, [d, c]), (b, [c, d]), (b, [d, c])] {
        let row = BandRow::new(pair, band, BlendFoot::Second).unwrap();
        let (new, selector) = CurveSelector::<f64>::Structural(Structural::BandRow(row))
            .remapped_total(pair, |k| if k == a { to[0] } else { to[1] });
        let want = if band == a { to[0] } else { to[1] };
        let description = EdgeDescription::Intersection {
            pair: new,
            selector,
        };
        assert_eq!(new, SurfacePair::new(c, d));
        assert_eq!(
            description.band_row(),
            BandRow::new(new, want, BlendFoot::Second)
        );
    }
}

/// Two cylinders about `z` and `x` of radii `big` and `small`.
fn crossing((big, small): (f64, f64)) -> [Surface<f64>; 2] {
    let origin = Point3::new(0.0, 0.0, 0.0);
    let (x, z) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
    [(z, x, big), (x, z, small)].map(|(axis, u_ref, radius)| Surface::Cylinder {
        frame: geom::Frame::new(origin, axis, u_ref),
        radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
    })
}

/// The kernel's own band all round where [`crossing`]'s cylinders meet on
/// the side `x > 0`, standing on their `sides`.
fn fitted(form: BlendForm, radii: (f64, f64), sides: [NormalSide; 2], length: f64) -> Surface<f64> {
    let [a, b] = crossing(radii);
    let out = |k: usize| match (form, sides[k]) {
        (BlendForm::Chamfer, _) => 0.0,
        (BlendForm::Ball, NormalSide::Along) => length,
        (BlendForm::Ball, NormalSide::Against) => -length,
    };
    let start = Point3::new(radii.0 + out(0), 0.0, radii.1 + out(1));
    let support = |surface, side| BlendSupport { surface, side };
    let description = BlendDescription {
        form,
        supports: [support(a, sides[0]), support(b, sides[1])],
        length,
        witness: start,
    };
    let stretch = geom_brep::SpineStretch {
        start,
        along: Vec3::new(0.0, 1.0, 0.0),
        end: geom_brep::StretchEnd::Closes,
    };
    let spec = geom_brep::OffsetFitLane::fit()
        .fit_blend_spec(Arc::new(description), stretch, geom_core::Tol::witness())
        .unwrap_or_else(|e| panic!("{form:?}: {e:?}"));
    Surface::Approx(Arc::new(ApproxSurface::new(spec)))
}

/// **The kernel's own bands read as their descriptions say**, on both feet,
/// over the whole closed edge and over a piece of it: a ball on a tee and
/// in the mouth of a cross-hole touches, a chamfer there crosses. Each
/// row certifies on the cylinder it names, and beside that cylinder under
/// another frame the description says nothing.
#[test]
fn a_fitted_bands_edges_read_as_described() {
    use NormalSide::{Against, Along};
    let (tee, hole) = ((0.010, 0.006), (0.010, 0.003));
    for (form, radii, sides, length) in [
        (BlendForm::Ball, tee, [Along, Along], 0.001),
        (BlendForm::Ball, hole, [Against, Along], 0.0005),
        (BlendForm::Chamfer, hole, [Against, Along], 0.0005),
    ] {
        let band_surface = fitted(form, radii, sides, length);
        let fit = band_surface.approx().unwrap().fit().clone();
        for (foot, support) in [BlendFoot::First, BlendFoot::Second]
            .into_iter()
            .zip(crossing(radii))
        {
            let edge = Beside::of(band_surface.clone(), foot, support.clone());
            let row = geom_brep::nurbs_iso::boundary_iso_v(&fit, foot == BlendFoot::Second);
            let row = Curve3::Nurbs(Arc::new(row.unwrap()));
            let v = foot.index() as f64;
            let jet = fit.ders(0.0, v);
            let up =
                geom_brep::implicit_outward_normal(&support, FaceSense::ALONG, fit.eval(0.0, v));
            // The band's face looks the way the support's does.
            let sense = FaceSense::of_same_sense(jet.du.cross(jet.dv).dot(up.vec()) > 0.0);
            for span in [(0.0, 1.0), (0.2, 0.45)] {
                let face = |k, sense| SideFace {
                    surface: &edge.arena[k],
                    sense,
                };
                let walk = WedgeWalk::along_edge(
                    face(edge.band, sense),
                    face(edge.across, FaceSense::ALONG),
                    &row,
                    span.0,
                    span.1,
                )
                .on_charts(Some(SideImage::of_edge(foot.image())), None)
                .bounded_by(Some(NurbsLane::certified()))
                .described_by(edge.described());
                let read = edge_wedge_over(&walk, small_reach(), band());
                let as_described = match form {
                    BlendForm::Ball => matches!(
                        read,
                        WedgeVerdict::Seam {
                            bend: Bend::Determinate,
                            ..
                        }
                    ),
                    BlendForm::Chamfer => matches!(read, WedgeVerdict::Crease { .. }),
                };
                assert!(
                    as_described,
                    "{form:?} {radii:?} {foot:?} {span:?}: {read:?}"
                );
                edge.certify_on(&row, span, small_reach())
                    .unwrap_or_else(|e| panic!("{form:?} {radii:?} {foot:?} {span:?}: {e}"));
            }
            let Surface::Cylinder { frame, radius } = support else {
                panic!("a cylinder")
            };
            let turned = Surface::Cylinder {
                frame: frame.quarter_turned(),
                radius,
            };
            assert!(
                Beside::of(band_surface.clone(), foot, turned)
                    .described()
                    .is_none()
            );
        }
    }
}

/// The reach of a body a few centimetres long.
fn small_reach() -> geom_brep::ReachBounds<'static, f64> {
    geom_brep::ReachBounds::exact(geom_core::test_support::fixture_lever(0.05))
}

mod mut_always {
    #[test]
    fn a_fillets_edge_reads_tangent_where_it_measures_as_a_crease() {
        super::a_fillets_edge_reads_tangent_where_it_measures_as_a_crease();
    }
    #[test]
    fn an_opposed_fillet_is_the_end_its_balls_side_gives() {
        super::an_opposed_fillet_is_the_end_its_balls_side_gives();
    }
    #[test]
    fn the_bend_is_the_balls_against_the_supports_toward_it() {
        super::the_bend_is_the_balls_against_the_supports_toward_it();
    }
    #[test]
    fn a_chamfers_edge_is_a_crease_unless_its_stations_refute_it() {
        super::a_chamfers_edge_is_a_crease_unless_its_stations_refute_it();
    }
    #[test]
    fn a_replaced_support_is_measured() {
        super::a_replaced_support_is_measured();
    }
    #[test]
    fn a_support_no_band_is_certified_against_is_refused_by_name() {
        super::a_support_no_band_is_certified_against_is_refused_by_name();
    }
    #[test]
    fn a_bands_row_certifies_beside_the_support_it_names() {
        super::a_bands_row_certifies_beside_the_support_it_names();
    }
    #[test]
    fn a_lapsed_row_is_certified_by_what_it_measures() {
        super::a_lapsed_row_is_certified_by_what_it_measures();
    }
    #[test]
    fn a_band_row_names_a_blends_band() {
        super::a_band_row_names_a_blends_band();
    }
    #[test]
    fn a_remapped_row_keeps_its_band_and_its_foot() {
        super::a_remapped_row_keeps_its_band_and_its_foot();
    }
    #[test]
    fn a_fitted_bands_edges_read_as_described() {
        super::a_fitted_bands_edges_read_as_described();
    }
}

mod mut_bend {
    #[test]
    fn a_fillets_edge_reads_tangent_where_it_measures_as_a_crease() {
        super::a_fillets_edge_reads_tangent_where_it_measures_as_a_crease();
    }
    #[test]
    fn an_opposed_fillet_is_the_end_its_balls_side_gives() {
        super::an_opposed_fillet_is_the_end_its_balls_side_gives();
    }
    #[test]
    fn the_bend_is_the_balls_against_the_supports_toward_it() {
        super::the_bend_is_the_balls_against_the_supports_toward_it();
    }
    #[test]
    fn a_chamfers_edge_is_a_crease_unless_its_stations_refute_it() {
        super::a_chamfers_edge_is_a_crease_unless_its_stations_refute_it();
    }
    #[test]
    fn a_replaced_support_is_measured() {
        super::a_replaced_support_is_measured();
    }
    #[test]
    fn a_support_no_band_is_certified_against_is_refused_by_name() {
        super::a_support_no_band_is_certified_against_is_refused_by_name();
    }
    #[test]
    fn a_bands_row_certifies_beside_the_support_it_names() {
        super::a_bands_row_certifies_beside_the_support_it_names();
    }
    #[test]
    fn a_lapsed_row_is_certified_by_what_it_measures() {
        super::a_lapsed_row_is_certified_by_what_it_measures();
    }
    #[test]
    fn a_band_row_names_a_blends_band() {
        super::a_band_row_names_a_blends_band();
    }
    #[test]
    fn a_remapped_row_keeps_its_band_and_its_foot() {
        super::a_remapped_row_keeps_its_band_and_its_foot();
    }
    #[test]
    fn a_fitted_bands_edges_read_as_described() {
        super::a_fitted_bands_edges_read_as_described();
    }
}

mod mut_incidence {
    #[test]
    fn a_fillets_edge_reads_tangent_where_it_measures_as_a_crease() {
        super::a_fillets_edge_reads_tangent_where_it_measures_as_a_crease();
    }
    #[test]
    fn an_opposed_fillet_is_the_end_its_balls_side_gives() {
        super::an_opposed_fillet_is_the_end_its_balls_side_gives();
    }
    #[test]
    fn the_bend_is_the_balls_against_the_supports_toward_it() {
        super::the_bend_is_the_balls_against_the_supports_toward_it();
    }
    #[test]
    fn a_chamfers_edge_is_a_crease_unless_its_stations_refute_it() {
        super::a_chamfers_edge_is_a_crease_unless_its_stations_refute_it();
    }
    #[test]
    fn a_replaced_support_is_measured() {
        super::a_replaced_support_is_measured();
    }
    #[test]
    fn a_support_no_band_is_certified_against_is_refused_by_name() {
        super::a_support_no_band_is_certified_against_is_refused_by_name();
    }
    #[test]
    fn a_bands_row_certifies_beside_the_support_it_names() {
        super::a_bands_row_certifies_beside_the_support_it_names();
    }
    #[test]
    fn a_lapsed_row_is_certified_by_what_it_measures() {
        super::a_lapsed_row_is_certified_by_what_it_measures();
    }
    #[test]
    fn a_band_row_names_a_blends_band() {
        super::a_band_row_names_a_blends_band();
    }
    #[test]
    fn a_remapped_row_keeps_its_band_and_its_foot() {
        super::a_remapped_row_keeps_its_band_and_its_foot();
    }
    #[test]
    fn a_fitted_bands_edges_read_as_described() {
        super::a_fitted_bands_edges_read_as_described();
    }
}

mod mut_serves {
    #[test]
    fn a_fillets_edge_reads_tangent_where_it_measures_as_a_crease() {
        super::a_fillets_edge_reads_tangent_where_it_measures_as_a_crease();
    }
    #[test]
    fn an_opposed_fillet_is_the_end_its_balls_side_gives() {
        super::an_opposed_fillet_is_the_end_its_balls_side_gives();
    }
    #[test]
    fn the_bend_is_the_balls_against_the_supports_toward_it() {
        super::the_bend_is_the_balls_against_the_supports_toward_it();
    }
    #[test]
    fn a_chamfers_edge_is_a_crease_unless_its_stations_refute_it() {
        super::a_chamfers_edge_is_a_crease_unless_its_stations_refute_it();
    }
    #[test]
    fn a_replaced_support_is_measured() {
        super::a_replaced_support_is_measured();
    }
    #[test]
    fn a_support_no_band_is_certified_against_is_refused_by_name() {
        super::a_support_no_band_is_certified_against_is_refused_by_name();
    }
    #[test]
    fn a_bands_row_certifies_beside_the_support_it_names() {
        super::a_bands_row_certifies_beside_the_support_it_names();
    }
    #[test]
    fn a_lapsed_row_is_certified_by_what_it_measures() {
        super::a_lapsed_row_is_certified_by_what_it_measures();
    }
    #[test]
    fn a_band_row_names_a_blends_band() {
        super::a_band_row_names_a_blends_band();
    }
    #[test]
    fn a_remapped_row_keeps_its_band_and_its_foot() {
        super::a_remapped_row_keeps_its_band_and_its_foot();
    }
    #[test]
    fn a_fitted_bands_edges_read_as_described() {
        super::a_fitted_bands_edges_read_as_described();
    }
}

mod mut_demand {
    #[test]
    fn a_fillets_edge_reads_tangent_where_it_measures_as_a_crease() {
        super::a_fillets_edge_reads_tangent_where_it_measures_as_a_crease();
    }
    #[test]
    fn an_opposed_fillet_is_the_end_its_balls_side_gives() {
        super::an_opposed_fillet_is_the_end_its_balls_side_gives();
    }
    #[test]
    fn the_bend_is_the_balls_against_the_supports_toward_it() {
        super::the_bend_is_the_balls_against_the_supports_toward_it();
    }
    #[test]
    fn a_chamfers_edge_is_a_crease_unless_its_stations_refute_it() {
        super::a_chamfers_edge_is_a_crease_unless_its_stations_refute_it();
    }
    #[test]
    fn a_replaced_support_is_measured() {
        super::a_replaced_support_is_measured();
    }
    #[test]
    fn a_support_no_band_is_certified_against_is_refused_by_name() {
        super::a_support_no_band_is_certified_against_is_refused_by_name();
    }
    #[test]
    fn a_bands_row_certifies_beside_the_support_it_names() {
        super::a_bands_row_certifies_beside_the_support_it_names();
    }
    #[test]
    fn a_lapsed_row_is_certified_by_what_it_measures() {
        super::a_lapsed_row_is_certified_by_what_it_measures();
    }
    #[test]
    fn a_band_row_names_a_blends_band() {
        super::a_band_row_names_a_blends_band();
    }
    #[test]
    fn a_remapped_row_keeps_its_band_and_its_foot() {
        super::a_remapped_row_keeps_its_band_and_its_foot();
    }
    #[test]
    fn a_fitted_bands_edges_read_as_described() {
        super::a_fitted_bands_edges_read_as_described();
    }
}
