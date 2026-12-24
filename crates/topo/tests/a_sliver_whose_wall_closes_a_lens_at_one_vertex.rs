//! **A sliver whose wall closes a lens at one vertex**, read through the
//! verdict door ([`topo::clearance::embedded`]) at both scalars.
//!
//! The seamless drum of radius 0.53 and height 1.1
//! ([`topo::test_support::seamless_drum`]), its one vertex `V` on its top
//! rim, cut by the plane through `V` that holds the rim's tangent there
//! and leans 0.2 rad into the drum: the piece above is a sliver of one
//! vertex, two edges and three faces. The rim circle and the wall's
//! section ellipse are each closed at `V` and tangent there, so the
//! wall's crescent between them is a lens closed at one vertex, each end
//! tied by tier 3 to its own end of the other edge (`injective`'s
//! `closed_lens`). The cap and the section meet at `V` alone, tangent
//! there.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, CertifiedBounds, Point3, Tol, Vec3};
use topo::clearance::{Budgets, CertificateArm, Embedding, EngineRefusal, SharedCell, embedded};
use topo::test_support::lens::{Pose, Posed, every_pose, sliver};
use topo::{AtRestPolicy, Body, FaceKey, FinishedBody as _};

fn tol() -> Tol {
    Tol::witness()
}

/// The piece of `drum` above the plane through `origin` square to `normal`.
fn above<T: AtRestPolicy>(
    drum: &T::Finished,
    origin: Point3<T>,
    normal: Vec3<T>,
) -> Result<Body<T>, String> {
    let plane = topo::test_support::split_plane(origin, normal, Tol::witness());
    let cut = topo::split(drum, &plane, Tol::witness()).map_err(|e| format!("{e:?}"))?;
    let body = cut.above.body().expect("material above");
    Ok(body.clone().into_body())
}

/// The CONIC row whose `Interval` width [`the_sections_interval_width`]
/// pins.
const CONIC: &str =
    "work/conic/an-arc-held-sections-anchor-carries-its-frames-enclosure-at-interval.md";

/// The half-width the minted section edge's residual on the drum's wall
/// reaches at `Interval`, in the poses that turn the drum's axis off `z`
/// ([`the_sections_interval_width`]).
fn section_width(pose: Pose) -> Option<f64> {
    match pose {
        Pose::Turned => Some(1.178e-12),
        Pose::Mirrored => Some(2.72e-12),
        _ => None,
    }
}

/// Whether the pose's split is pinned refusing on the section's
/// `Interval` width: at `Interval`, where that width ([`section_width`])
/// is past the band's zero. Everywhere else the row reads the fixture's
/// [`sliver`], which excuses only the ring path's turn.
fn pinned<T: AtRestPolicy>(p: &Posed<T>, interval: bool) -> bool {
    interval && section_width(p.pose).is_some_and(|width| width > tol().eps())
}

/// **The pin**: the split of a [`pinned`] pose must refuse on the
/// section's width ([`the_sections_interval_width`]); if it builds
/// or refuses any other way, the row reds, naming [`CONIC`].
fn requires_the_pinned_refusal<T: AtRestPolicy>(p: &Posed<T>) {
    let read = above(&p.drum, p.origin, p.normal).err();
    assert!(
        read.as_deref()
            .is_some_and(|read| the_sections_interval_width(p, read)),
        "{}: the split is pinned refusing on the section's Interval width \
         ({CONIC}); the pinned loss is gone or has changed, re-measure the pin: {}",
        p.what,
        read.as_deref().unwrap_or("the split builds")
    );
}

/// **The section's `Interval` width, pinned where it passes ε**: whether
/// `read`, the split's refusal in the turned or mirrored pose at
/// `Interval`, is the minted section edge's carrier residual on the
/// drum's own wall, its predicate `CertifyRead::OnSurface1`, escalating
/// on an enclosure that holds zero (`lo ≤ 0 ≤ hi`, both finite) and is
/// not a terminal sliver, the kernel's word that the enclosure lies
/// wholly inside one sliver band, off zero: a residual read off the
/// wall is not this loss.
///
/// The minted section ellipse (the wall against the split plane, held on
/// its arc) is on the wall: every sampled residual is centred within
/// `2e-16` of zero. Its enclosure is wide in these two poses, where the
/// turn's rounding reaches the axis: the arc-held anchor carries its
/// principal frame's width, and the span's ends read off it carry about
/// ten times more. The turned pose's first refused sample encloses
/// `±1.178e-12` (sample 6); the mirrored pose's run to `±2.72e-12`
/// (sample 6), so its refusal starts near `ε = 2.7·10⁻¹²`. Where ε is
/// past a pose's width the same residuals sit inside the band (the
/// turned pose's at the least ε, both at `ε ≥ 10⁻⁹`), and the split
/// refuses later, at its ring path's turn, where the fixture's
/// [`sliver`] excuses it; neither pose builds at `Interval` at any `ε`,
/// so this pin costs no `Embedded` reading. The width is the construction's ([`CONIC`], traced for
/// `work/embedcorner/main-red-the-lens-slivers-interval-row-is-red-at-1e-12-since-it-landed.md`).
/// [`requires_the_pinned_refusal`] requires this refusal of each pose
/// whose width is past ε and reds when it builds or refuses otherwise; the
/// row then skips the pose, as the fixture's [`sliver`] skips a refusal.
///
/// **Remove this pin when that row lands** (with [`pinned`],
/// [`requires_the_pinned_refusal`], [`enclosure`] and [`CONIC`]; the
/// fixture is untouched): once it narrows the anchor
/// and the parameter read off it, the turned pose reaches the ring
/// path's turn at every ε; the mirrored one needs the parameter read narrowed too,
/// since it carries a second width past the band on the split plane
/// `4v1` (`CertifyRead::OnSurface2`, `±1.02e-12` once the wall's narrows).
fn the_sections_interval_width<T: AtRestPolicy>(p: &Posed<T>, read: &str) -> bool {
    let walls: Vec<_> = p
        .drum
        .described_surfaces()
        .filter(|(_, s)| matches!(s, topo::Surface::Cylinder { .. }))
        .map(|(k, _)| k)
        .collect();
    let &[wall] = walls.as_slice() else {
        panic!("{}: the drum has one wall", p.what);
    };
    read.starts_with(&format!(
        "Join(Euler(DescriptionUncertified {{ edge: Minted, error: Escalated {{ \
         check: SurfaceResidual {{ surface: {wall:?} }}, sample: "
    )) && read.contains(geom_brep::CertifyRead::OnSurface1.key())
        && read.contains("terminal_sliver: false")
        && enclosure(read)
            .is_some_and(|(lo, hi)| lo.is_finite() && hi.is_finite() && lo <= 0.0 && 0.0 <= hi)
}

/// The bounds of the one margin enclosure `read` reports, as its `Debug`
/// form prints them: `margin: MarginDiag(Enclosure { lo: …, hi: …, `.
fn enclosure(read: &str) -> Option<(f64, f64)> {
    let (_, rest) = read.split_once("margin: MarginDiag(Enclosure { lo: ")?;
    let (lo, rest) = rest.split_once(", hi: ")?;
    let (hi, _) = rest.split_once(", ")?;
    Some((lo.parse().ok()?, hi.parse().ok()?))
}

/// The verdict on `faces` of `body`.
fn verdict<T: AtRestPolicy + CertifiedBounds>(body: &Body<T>, faces: [FaceKey; 2]) -> Embedding {
    let geometric = topo::geometric(body, tol()).expect("tier 3 holds the sliver");
    embedded(
        &geometric,
        faces.to_vec(),
        Band::linear(tol()).unwrap(),
        Budgets {
            max_cell_pairs: 1 << 16,
            ..Budgets::MIN_SEPARATION
        },
    )
    .verdict
}

/// **A sliver whose wall closes a lens at one vertex reads its wall
/// against both its neighbours in every pose**: the crescent against the
/// cap and against the section is embedded, as built, turned, a hundred
/// units out and mirrored at `f64`, and as built and a hundred units out
/// at `Interval`, where the turned and mirrored drums refuse the split
/// itself ([`sliver`]; pinned on the section's width where that is past
/// ε, [`requires_the_pinned_refusal`]). The cap against the section,
/// tangent at the vertex they share alone, is refused there at once
/// (`work/embedcorner/a-closed-curve-touching-a-face-at-a-vertex-shared-alone-is-read-by-no-corner.md`).
///
/// What it holds is the body's own: that the split builds the sliver of
/// one vertex, two edges and three faces in every pose but the two named,
/// and the door's three verdicts on it. It does not hold the crescent's
/// lens reading, which neither crescent pair needs: in each the other
/// face is read at the vertex and the pair is parted with the crescent
/// unread there. The reading is pinned by `injective`'s
/// `lens_reading_rows`.
///
/// With the at-rest gate in the split, the split refuses the sliver as
/// built, at both scalars: its result is not at rest, the cap against the
/// section refused at their vertex as this row's third verdict is
/// (`work/embedcorner/the-gated-split-of-a-sliver-refuses-on-its-cap-and-section-tangent-at-their-one-vertex.md`).
fn reads_it_in_every_pose<T: AtRestPolicy + CertifiedBounds>(scalar: &str, interval: bool) {
    for p in every_pose::<T>(scalar, tol()) {
        if pinned(&p, interval) {
            requires_the_pinned_refusal(&p);
            continue;
        }
        let Some(body) = sliver(&p, interval, above) else {
            continue;
        };
        let (walls, planes): (Vec<FaceKey>, Vec<FaceKey>) = body
            .faces()
            .map(|(f, _)| f)
            .partition(|&f| matches!(body.face_surface(f), Ok(topo::Surface::Cylinder { .. })));
        let (&[wall], &[a, b]) = (walls.as_slice(), planes.as_slice()) else {
            panic!("{}: one wall and two planes", p.what);
        };
        for plane in [a, b] {
            let got = verdict(&body, [wall, plane]);
            assert!(
                matches!(got, Embedding::Embedded),
                "{}: the wall against a plane: {got:?}",
                p.what
            );
        }
        let got = verdict(&body, [a, b]);
        assert!(
            matches!(
                got,
                Embedding::Refused(EngineRefusal::Uncertified {
                    shared: SharedCell::Vertex(_),
                    arm: CertificateArm::Departure,
                    ..
                })
            ),
            "{}: the cap against the section: {got:?}",
            p.what
        );
    }
}

mod at_f64 {
    #[test]
    fn a_sliver_whose_wall_closes_a_lens_at_one_vertex_reads_it_in_every_pose() {
        super::reads_it_in_every_pose::<f64>("f64", false);
    }
}

mod at_interval {
    #[test]
    fn a_sliver_whose_wall_closes_a_lens_at_one_vertex_reads_it_in_every_pose() {
        super::reads_it_in_every_pose::<geom_core::Interval>("Interval", true);
    }
}
