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

use geom_core::{Band, CertifiedBounds, Point3, RigidMotion, Tol, UnitVec3, Vec3};
use topo::clearance::{Budgets, CertificateArm, Embedding, EngineRefusal, SharedCell, embedded};
use topo::{AtRestPolicy, Body, FaceKey, FinishedBody as _, Reflection};

const RADIUS: f64 = 0.53;
const HEIGHT: f64 = 1.1;
const LEAN: f64 = 0.2;

fn tol() -> Tol {
    Tol::witness()
}

fn vec<T: AtRestPolicy>(x: [f64; 3]) -> Vec3<T> {
    Vec3::new(x[0], x[1], x[2]).map(T::from_f64)
}

fn point<T: AtRestPolicy>(x: [f64; 3]) -> Point3<T> {
    Point3::new(T::from_f64(x[0]), T::from_f64(x[1]), T::from_f64(x[2]))
}

/// The drum and its cutting plane, each mapped as one pose maps them.
struct Posed<T: AtRestPolicy> {
    what: String,
    drum: T::Finished,
    origin: Point3<T>,
    normal: Vec3<T>,
}

/// The drum and its plane as built, turned 0.7 rad about `(1, 2, 3)`
/// through the origin, moved a hundred units out along `(1, 2, 3)`, and
/// mirrored across the plane through `(0.1, −0.2, 0.3)` square to
/// `(1, 2, 3)`; its radius and height non-dyadic in every pose.
fn every_pose<T: AtRestPolicy>(scalar: &str) -> Vec<Posed<T>> {
    let band = Band::linear(tol()).unwrap();
    let axis = UnitVec3::new(vec::<T>([1.0, 2.0, 3.0]), "the turn's axis", band).unwrap();
    let motions = [
        ("as built", None),
        (
            "turned",
            Some(RigidMotion::rotation(axis, T::from_f64(0.7)).unwrap()),
        ),
        (
            "a hundred units out",
            Some(
                RigidMotion::translation(vec::<T>(
                    [1.0, 2.0, 3.0].map(|x| 100.0 * x / 14.0_f64.sqrt()),
                ))
                .unwrap(),
            ),
        ),
    ];
    let built = || topo::test_support::seamless_drum::<T>(RADIUS, HEIGHT, tol());
    let (origin, normal) = (
        point::<T>([RADIUS, 0.0, HEIGHT]),
        vec::<T>([-LEAN.sin(), 0.0, LEAN.cos()]),
    );
    let mut posed: Vec<Posed<T>> = motions
        .into_iter()
        .map(|(name, motion)| {
            let what = format!("the sliver {name}, at {scalar}");
            let (body, origin, normal) = match motion {
                None => (built(), origin, normal),
                Some(m) => (
                    topo::transform_rigid(&built(), &m).unwrap(),
                    m.transform_point(origin),
                    m.transform_vec(normal),
                ),
            };
            Posed {
                drum: topo::test_support::finished(&what, body, tol()),
                what,
                origin,
                normal,
            }
        })
        .collect();
    let reflection =
        Reflection::across(point([0.1, -0.2, 0.3]), vec([1.0, 2.0, 3.0]), tol()).expect("a mirror");
    let mirror = reflection.to_affine();
    let what = format!("the sliver mirrored, at {scalar}");
    let drum = posed[0]
        .drum
        .mirrored(&reflection, tol())
        .expect("a mirror keeps it finished");
    posed.push(Posed {
        what,
        drum,
        origin: mirror.transform_point(origin),
        normal: mirror.transform_vec(normal),
    });
    posed
}

/// The CONIC row whose `Interval` width [`the_sections_interval_width`]
/// pins.
const CONIC: &str =
    "work/conic/an-arc-held-sections-anchor-carries-its-frames-enclosure-at-interval.md";

/// The piece of the drum on the normal's side of the plane through the
/// pose's origin: the sliver. `None` where the split refuses at
/// `Interval` in a pose that turns the drum's axis off `z`: at `ε = 10⁻¹²`
/// on the section's width, as pinned ([`the_sections_interval_width`]),
/// and at every other `ε` at its ring path's turn
/// (`work/germ/a-turned-seamless-drum-refuses-its-tangent-split-at-interval.md`);
/// every other pose splits.
fn sliver<T: AtRestPolicy>(p: &Posed<T>, interval: bool) -> Option<Body<T>> {
    let plane = topo::test_support::split_plane(p.origin, p.normal, tol());
    let turned_or_mirrored = p.what.contains("turned") || p.what.contains("mirrored");
    let split = topo::split(&p.drum, &plane, tol());
    if interval && turned_or_mirrored && tol().eps() == 1e-12 {
        let read = split
            .as_ref()
            .err()
            .map_or_else(|| "the split builds".to_owned(), |e| format!("{e:?}"));
        assert!(
            split.is_err() && the_sections_interval_width(p, &read),
            "{}: at ε 1e-12 the split is pinned refusing on the section's Interval width \
             ({CONIC}); the pinned loss is gone or has changed, re-measure the pin: {read}",
            p.what
        );
        return None;
    }
    let cut = match split {
        Ok(cut) => cut,
        Err(e) => {
            let read = format!("{e:?}");
            assert!(
                interval
                    && turned_or_mirrored
                    && read.starts_with("Join(Escalated")
                    && read.contains("split_ring_path_turn"),
                "{}: splits: {read}",
                p.what
            );
            return None;
        }
    };
    let body = cut
        .above
        .body()
        .unwrap_or_else(|| panic!("{}: material above", p.what))
        .clone()
        .into_body();
    assert_eq!(
        (
            body.vertices().count(),
            body.edges().count(),
            body.faces().count()
        ),
        (1, 2, 3),
        "{}: one vertex, two edges, three faces",
        p.what
    );
    Some(body)
}

/// **The section's `Interval` width, pinned at `ε = 10⁻¹²`**: whether
/// `read`, the split's refusal in the turned or mirrored pose at
/// `Interval`, is the minted section edge's carrier residual on the
/// drum's own wall, its predicate a `carrier_on_surface` one, escalating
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
/// (sample 6), so its refusal starts near `ε = 2.7·10⁻¹²`. At the
/// ladder's `ε ≥ 10⁻⁹` the same residuals sit inside the band, and the
/// split refuses later, at its ring path's turn ([`sliver`]); neither
/// pose builds at `Interval` at any `ε`, so this pin costs no `Embedded`
/// reading. The width is the construction's ([`CONIC`], traced for
/// `work/embedcorner/main-red-the-lens-slivers-interval-row-is-red-at-1e-12-since-it-landed.md`).
/// [`sliver`] requires this refusal of both poses at `ε = 10⁻¹²`, and
/// reds when either builds or refuses otherwise.
///
/// **Remove this pin when that row lands**: once it narrows the anchor
/// and the parameter read off it, the turned pose reaches the ring
/// path's turn; the mirrored one needs the parameter read narrowed too,
/// since it carries a second width past the band on the split plane
/// `4v1` (`carrier_on_surface_2`, `±1.02e-12` once the wall's narrows).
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
    )) && read.contains("predicate: Some(\"carrier_on_surface_")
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
/// itself ([`sliver`]). The cap against the section, tangent at the
/// vertex they share alone, is refused there at once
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
    for p in every_pose::<T>(scalar) {
        let Some(body) = sliver(&p, interval) else {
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
