//! Mesh validity: the watertightness/orientation checker and the
//! divergence-theorem signed volume (the acceptance oracles; PR 7's
//! STL exporter and mass properties consume the same triangle data).

use std::collections::BTreeMap;

use crate::cert;
use crate::types::Mesh;
use geom::Surface;
use geom_core::{Point3, Vec3};
use topo::FaceKey;

/// Typed mesh-validity failure (closed enum).
#[derive(Clone, Debug, PartialEq)]
pub enum MeshError {
    /// The mesh carries no triangles at all — no patch, or every patch
    /// empty. Not the mesh of a solid: a solid has surface, and every
    /// closure condition below is universal over edges, so a mesh of
    /// nothing satisfies all of them by having none, [`signed_volume`]
    /// zero beside it.
    ///
    /// **Reachable by input, and invalid (D2 addendum row 1).**
    /// [`Mesh`]'s fields are public, so a caller may hold any triangle
    /// set at all; `tessellate` reaches the state too, most plainly on
    /// a body with no faces (`topo::validate`'s own doc says the empty
    /// body validates vacuously, and this lane has no face-count
    /// guard), and on a curved face whose walk collapses to a
    /// degenerate domain where debug assertions are off. Not row 4: a
    /// validator is handed meshes of unknown provenance by contract, so
    /// it answers typed rather than panics.
    ///
    /// **Invalid AGAINST THIS CONTRACT**, and that is the whole of what
    /// it says — an empty body is a valid body, exactly as a single
    /// triangle is a fine triangle, and neither is a solid's boundary.
    /// A caller who needs to tell "nothing to show" from "a hole"
    /// cannot learn it here: asked of the mesh alone the two are the
    /// same bytes.
    ///
    /// Row 0 (can the state be made unrepresentable?) is answered no:
    /// a non-emptiness guarantee on [`Mesh`] means a private triangle
    /// buffer and a fallible constructor, which costs exactly the
    /// hand-built broken mesh this validator exists to catch — and the
    /// per-face emptiness below cannot be typed away at all without a
    /// non-empty vector in [`crate::FacePatch`], whose whole public
    /// surface is that vector.
    ///
    /// Rows: `survives_checkmesh_refuses_the_empty_mesh` and
    /// `survives_the_empty_body_meshes_to_nothing_and_the_validator_says_so`.
    NoTriangles,
    /// One face's patch carries no triangles beside patches that do —
    /// a hole where a face is. Also not the mesh of a solid, and the
    /// same state as [`Self::NoTriangles`] one level down.
    ///
    /// **Why this validator names it, and `tessellate` does not.** A
    /// REFUSAL is decided on structure and reads no count: TESS-1
    /// ruled that (`work/tesslane/TESS-1.md`, `## Closed` — "no float
    /// decides it"; the spec itself is deleted) and
    /// [`crate::TessellateError::MeridianFreeCurvedFace`] is built that
    /// way. This is the other thing: a property RE-DERIVED from the
    /// emitted mesh, where the count is the only evidence there is.
    /// `tessellate` re-derives it too, in the cross-face census, which
    /// is `debug_assertions`-only; in release this arm is the whole of
    /// what sees a hole whose structural fact no guard in front of the
    /// walk has found yet.
    ///
    /// The state is not otherwise unnamed — an empty patch leaves its
    /// face's chord segments used once by each neighbour, so the edge
    /// census below reports [`Self::BoundaryEdge`] on one of them (a
    /// rim-only sphere cap closed by a disc measured exactly that).
    /// That names an edge and blames the wrong side; this arm names the
    /// face that emitted nothing, which is the fact. Row:
    /// `survives_checkmesh_names_the_face_of_an_empty_patch`.
    EmptyPatch {
        /// The face whose patch is empty.
        face: FaceKey,
    },
    /// A triangle references a position index out of range.
    IndexOutOfRange {
        /// The offending index.
        index: u32,
    },
    /// A triangle repeats a vertex (degenerate in 3-D).
    DegenerateTriangle {
        /// The offending triangle.
        triangle: [u32; 3],
    },
    /// An undirected edge is used by more than two triangles.
    NonManifoldEdge {
        /// Edge endpoints (ascending).
        edge: (u32, u32),
        /// How many triangles use it.
        count: u32,
    },
    /// An undirected edge is used by exactly one triangle — the mesh
    /// has a boundary (a closed body's mesh must not).
    BoundaryEdge {
        /// Edge endpoints (ascending).
        edge: (u32, u32),
    },
    /// An undirected edge is used twice **with the same direction** —
    /// its two triangles disagree on winding.
    MismatchedWinding {
        /// Edge endpoints (ascending).
        edge: (u32, u32),
    },
}

/// Checks that the mesh is **the mesh of a solid**: a closed,
/// consistently wound 2-manifold with surface — every patch carrying
/// triangles, every triangle index valid and non-degenerate, every
/// undirected edge shared by exactly two triangles traversing it in
/// opposite directions.
///
/// **Surface is part of the contract, not a consequence of it.** The
/// 2-manifold conditions are all universal over edges, so a mesh of no
/// triangles satisfies every one of them vacuously; read as "closed
/// 2-manifold" this function would therefore accept a mesh of nothing,
/// and so would every caller, each of which asks it whether it is
/// holding a solid's boundary ([`MeshError::NoTriangles`] lists the
/// producers). An empty patch beside filled ones is the same state per
/// face ([`MeshError::EmptyPatch`]). Both are refused before the edge
/// census runs, so the report names the emptiness rather than a
/// neighbour's dangling edge, and before the per-triangle checks, so
/// an empty patch outranks a bad index in another one.
///
/// The check is **combinatorial only** — it inspects indices and
/// counts, never positions: geometrically-zero-area slivers (distinct
/// indices, coincident points) and globally-inverted shells both pass;
/// [`signed_volume`] is the orientation backstop.
///
/// # Errors
///
/// The first failure in deterministic order (the whole mesh's
/// emptiness, then the first empty patch in patch order, then
/// triangles in patch order, then edges in ascending index order), as
/// a typed [`MeshError`].
pub fn check_mesh(mesh: &Mesh) -> Result<(), MeshError> {
    if triangle_count(mesh) == 0 {
        return Err(MeshError::NoTriangles);
    }
    if let Some(patch) = mesh.patches.iter().find(|p| p.triangles.is_empty()) {
        return Err(MeshError::EmptyPatch { face: patch.face });
    }
    let n = mesh.positions.len();
    // (min, max) -> (uses, direction balance: +1 for min->max).
    let mut edges: BTreeMap<(u32, u32), (u32, i64)> = BTreeMap::new();
    for patch in &mesh.patches {
        for tri in &patch.triangles {
            for &i in tri {
                if (i as usize) >= n {
                    return Err(MeshError::IndexOutOfRange { index: i });
                }
            }
            if tri[0] == tri[1] || tri[1] == tri[2] || tri[0] == tri[2] {
                return Err(MeshError::DegenerateTriangle { triangle: *tri });
            }
            for k in 0..3 {
                let (a, b) = (tri[k], tri[(k + 1) % 3]);
                let key = crate::walk::edge_key(a, b);
                let entry = edges.entry(key).or_insert((0, 0));
                entry.0 += 1;
                entry.1 += if a < b { 1 } else { -1 };
            }
        }
    }
    for (edge, (count, balance)) in edges {
        match count {
            1 => return Err(MeshError::BoundaryEdge { edge }),
            2 => {
                if balance != 0 {
                    return Err(MeshError::MismatchedWinding { edge });
                }
            }
            _ => return Err(MeshError::NonManifoldEdge { edge, count }),
        }
    }
    Ok(())
}

/// The mesh's signed volume by the divergence theorem,
/// `V = (1/6)·Σ det[a−o, b−o, c−o]` over all triangles, with `o` the
/// positions' bbox centre — positive for outward-wound closed meshes
/// (the global orientation invariant).
///
/// Two distinct properties, with distinct premises:
///
/// * **Translation invariance holds unconditionally** — open or
///   closed: `o` is derived from the positions, so translating the
///   mesh translates `o` with it and every operand `p − o` is
///   unchanged (equivariance).
/// * **Equality to the enclosed volume needs a CLOSED mesh.** Over ℝ
///   the sum is anchor-independent exactly when the anchor's extra
///   terms assemble the surface's total area vector — zero iff the
///   mesh is closed — so for a closed mesh any `o` measures the
///   enclosed volume. For an OPEN mesh the value is the signed volume
///   of the cone from `o` over the triangles: placement-stable (see
///   above) but anchor-dependent, and NOT an enclosed volume.
///
/// Numerically, the position-derived anchor keeps the fold's operands
/// at the body's own scale (body-SCALE, not necessarily interior — a
/// non-convex body's bbox centre can sit outside the material), where
/// a world-origin anchor pays cancellation proportional to the
/// placement distance. The bbox folds over ALL positions rather than
/// only triangle-referenced ones: in meshes this crate mints every
/// position lies on the body's surface (topology vertices, edge chord
/// points, face grid points), so the two sets share a bbox — and any
/// body-scale anchor serves regardless.
///
/// Validity is [`check_mesh`]'s contract, not this fold's: a corrupt
/// mesh whose triangles reference a missing position gets
/// `IndexOutOfRange` there, while here it panics on the index — except
/// the empty cases, which return a quiet 0.0: no position (the `else`
/// below) and no triangle over positions that exist (the fold runs
/// over nothing). Both are [`MeshError::NoTriangles`] at the
/// validator.
pub fn signed_volume(mesh: &Mesh) -> f64 {
    let Some(&first) = mesh.positions.first() else {
        return 0.0;
    };
    let (lo, hi) = mesh
        .positions
        .iter()
        .fold((first, first), |(lo, hi), &p| (lo.min(p), hi.max(p)));
    let o = lo.mid(hi);
    let mut six_v = 0.0;
    for patch in &mesh.patches {
        for tri in &patch.triangles {
            let a = mesh.positions[tri[0] as usize] - o;
            let b = mesh.positions[tri[1] as usize] - o;
            let c = mesh.positions[tri[2] as usize] - o;
            six_v += a.dot(b.cross(c));
        }
    }
    six_v / 6.0
}

/// A mesh whose enclosed volume misses the body's ([`check_volume`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VolumeMismatch {
    /// The mesh's [`signed_volume`].
    pub mesh: f64,
    /// The body's volume the mesh was checked against.
    pub expected: f64,
    /// The largest miss the chordal deficit allows: `δ ·` the body's
    /// surface area.
    pub bound: f64,
}

/// Whether the mesh encloses `volume`, the body's own, to within its
/// chordal deficit, read off the body's own surface `area` (both from
/// its mass properties, never from the mesh).
///
/// THE ARGUMENT. Every triangle of a mesh tessellated at `delta` is
/// certified within `delta` of the surface it stands for, so along each
/// surface normal the mesh and the surface are at most `delta` apart,
/// on one side or the other. The region between them is therefore no
/// thicker than `delta` over the surface, and the enclosed volumes
/// differ by at most `delta · area` (to first order in `delta` times the
/// surface's curvature, which the certified meshes here keep far below
/// one). The bound is the body's area, not the mesh's: a mesh with
/// spurious area (a folded or doubled face) must not loosen its own
/// check.
///
/// What this sees that [`check_mesh`] cannot is GEOMETRY: a face meshed
/// as its complement, or wound inward, is a closed manifold mesh whose
/// volume misses by a face's worth.
pub fn check_volume(mesh: &Mesh, volume: f64, area: f64, delta: f64) -> Result<(), VolumeMismatch> {
    let got = signed_volume(mesh);
    let bound = delta * area;
    if (got - volume).abs() <= bound {
        Ok(())
    } else {
        Err(VolumeMismatch {
            mesh: got,
            expected: volume,
            bound,
        })
    }
}

/// **A triangle whose winding is inside the rounding of its own
/// positions** ([`resolved_normal`]): what it is, in the numbers the one
/// definition reads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Unresolved {
    /// The triangle's corners, as wound, each `[x, y, z]`.
    pub corners: [[f64; 3]; 3],
    /// Its height over its longest side: its cross product over that
    /// side's length.
    pub height: f64,
    /// The height it would have to exceed: [`cert::ROUNDING_ULPS`] f64
    /// epsilons of the largest of its corners' norms.
    pub allowance: f64,
}

/// **A triangle's normal as wound, `(b − a) × (c − a)`, where its
/// winding is resolved above the rounding of its own positions**
/// (`crates/mesh/README.md` `[mesh.winding]`, the one definition): its
/// cross product exceeds [`cert::rounding_allowance`] at its coordinate
/// scale ([`cert::coordinate_scale`]) times its longest side. The cross
/// product is the longest side times the height over it, so this holds
/// the height against the allowance.
///
/// It reads no ε and no δ: a triangle may be thin, and small beside
/// either, and be resolved.
///
/// # Errors
///
/// [`Unresolved`] otherwise, and for a triangle with a corner that is
/// not finite.
pub(crate) fn resolved_normal(tri: [Point3<f64>; 3]) -> Result<Vec3<f64>, Unresolved> {
    let [a, b, c] = tri;
    let normal = (b - a).cross(c - a);
    let longest = (b - a).norm().max((c - b).norm()).max((a - c).norm());
    let allowance = cert::rounding_allowance(cert::coordinate_scale(tri));
    if normal.norm() > allowance * longest {
        Ok(normal)
    } else {
        Err(Unresolved {
            corners: tri.map(Point3::to_array),
            height: normal.norm() / longest,
            allowance,
        })
    }
}

/// **Whether a triangle with `normal` is folded against its face**, the
/// face on `surface` under `sense`: folded unless the normal is outward
/// at each sample of the triangle's own patch, its corners' chart points
/// `uv` off the chart's singular points (`singular`, a pole or an apex)
/// and the image of its chart centroid. The centroid's `v` is the mean of
/// all three corners', its `u` the mean of the corners' off the singular
/// points: a singular point has no azimuth (`crate::chart_table`), and the
/// `u` a lane labels one with need not be the triangle's (the ruled walk
/// labels its apex with the face's far end ruling's). Every other
/// corner's `u` is the copy the triangle holds, a seam corner's a period
/// from its other copies. Each sample lies on the surface, so no reader
/// hands the carrier a point off it, whose foot can be the far side of a
/// tube thinner than the triangle's sag. A zero dot, or a NaN where a
/// normal is poison, is a fold. The one reading of a fold every lane and
/// the join's split make.
///
/// The corners hold what the centre alone misses: a pole's fan triangle
/// whose other corners stand more than π apart faces away from the face
/// at every corner, while the sector's middle reads it outward. The
/// centre holds what the corners alone miss on a patch that bends between
/// them.
///
/// It samples the patch and does not bound the normal over it: a sliver
/// beside a sphere's pole within one step of the lattice (`u` 3.410,
/// 3.222, 2.974 at `v` −1.461, −1.392, −0.771) is outward at its four
/// samples and opposes the face inside its patch, by a dot of −0.008.
/// The step cap does not bound the span of a triangle the CDT joins, so
/// nothing keeps a patch from turning past square between the samples.
///
/// A triangle with fewer than two corners off the singular points holds
/// the axis (a sphere's two poles, a spindle sheet's two apexes): it lies
/// in the plane of its other corner's meridian, edge-on to the face along
/// it, and is folded.
pub(crate) fn folded(
    surface: &Surface<f64>,
    sense: bool,
    normal: Vec3<f64>,
    uv: [[f64; 2]; 3],
    singular: [bool; 3],
) -> bool {
    let azimuths: Vec<f64> = (0..3).filter(|&k| !singular[k]).map(|k| uv[k][0]).collect();
    if azimuths.len() < 2 {
        return true;
    }
    #[allow(clippy::cast_precision_loss)] // two or three
    let u = azimuths.iter().sum::<f64>() / azimuths.len() as f64;
    let v = (uv[0][1] + uv[1][1] + uv[2][1]) / 3.0;
    let against = |p| {
        wound_against(
            normal,
            geom_brep::implicit_outward_normal(surface, sense, p).vec(),
        )
    };
    against(surface.eval(u, v))
        || (0..3)
            .filter(|&k| !singular[k])
            .any(|k| against(surface.eval(uv[k][0], uv[k][1])))
}

/// **Whether a triangle with `normal` is folded against `outward`**, its
/// face's outward normal at a point of its patch ([`folded`]): a zero
/// dot, or a NaN where either is poison, is a fold.
fn wound_against(normal: Vec3<f64>, outward: Vec3<f64>) -> bool {
    normal.dot(outward).partial_cmp(&0.0) != Some(core::cmp::Ordering::Greater)
}

/// The first of `triangles`, indices into `positions`, whose winding is
/// not resolved ([`resolved_normal`]), with what it is.
pub(crate) fn first_unresolved(
    positions: &[Point3<f64>],
    triangles: &[[u32; 3]],
) -> Option<([u32; 3], Unresolved)> {
    triangles.iter().find_map(|&t| {
        resolved_normal(t.map(|i| positions[i as usize]))
            .err()
            .map(|unresolved| (t, unresolved))
    })
}

/// A triangle whose winding f64 does not resolve ([`check_winding`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UnresolvedWinding {
    /// The face whose patch holds the triangle.
    pub face: FaceKey,
    /// The triangle, as indices into [`Mesh::positions`].
    pub triangle: [u32; 3],
    /// Its corners, its height and the allowance it does not exceed.
    pub unresolved: Unresolved,
}

/// Whether **every triangle's winding is resolved above the rounding of
/// its own positions** (`crates/mesh/README.md` `[mesh.winding]`): its
/// height over its longest side exceeds [`cert::ROUNDING_ULPS`] f64
/// epsilons of the largest of its corners' norms (its cross product
/// exceeds that allowance times the side). Shape is not otherwise read:
/// a thin triangle passes, and so does one small beside the kernel's ε.
///
/// [`fn@crate::tessellate`] refuses a face with a triangle that fails
/// this ([`crate::TessellateError::UnresolvedWinding`]), by the same
/// definition, so a mesh it returns passes; this re-derives it from the
/// mesh alone, for a mesh of any provenance. That each winding is
/// *outward* is not read here: it needs the body, and [`check_volume`]
/// is the check that has it.
///
/// As [`signed_volume`], it indexes [`Mesh::positions`] unchecked:
/// [`check_mesh`] is what refuses an index out of range.
///
/// # Errors
///
/// The first unresolved triangle in patch order, with its face.
pub fn check_winding(mesh: &Mesh) -> Result<(), UnresolvedWinding> {
    mesh.patches.iter().try_for_each(|patch| {
        first_unresolved(&mesh.positions, &patch.triangles).map_or(
            Ok(()),
            |(triangle, unresolved)| {
                Err(UnresolvedWinding {
                    face: patch.face,
                    triangle,
                    unresolved,
                })
            },
        )
    })
}

/// Total triangle count across all patches.
pub fn triangle_count(mesh: &Mesh) -> usize {
    mesh.patches.iter().map(|p| p.triangles.len()).sum()
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::types::FacePatch;

    /// A triangle of longest side `scale/4` and height `h` over it, its
    /// farthest corner at distance `scale` from the origin exactly.
    fn sliver(scale: f64, h: f64) -> [Point3<f64>; 3] {
        let l = scale / 4.0;
        [
            Point3::new(scale - l, 0.0, 0.0),
            Point3::new(scale, 0.0, 0.0),
            Point3::new(scale - l / 2.0, h, 0.0),
        ]
    }

    /// **The one definition's edge** ([`resolved_normal`]): the height
    /// over the longest side is held against eight f64 epsilons of the
    /// largest corner norm, written out here and not read from `cert`.
    /// One and a half allowances resolve and three quarters of one do
    /// not, at every scale, so an allowance or a scale off by a factor of
    /// two either way reds a cell; the longest side is a quarter of the
    /// scale, so a threshold read at the side's length does too. The same
    /// triangle a thousand times farther out is unresolved: the verdict
    /// depends on where the body sits.
    #[test]
    fn a_winding_is_resolved_above_eight_epsilons_of_its_coordinate_scale() {
        for scale in [1e-3, 1.0, 1e3] {
            let allowance = 8.0 * f64::EPSILON * scale;
            assert!(
                resolved_normal(sliver(scale, 1.5 * allowance)).is_ok(),
                "scale {scale:e}: a height of 1.5 allowances resolves"
            );
            assert!(
                resolved_normal(sliver(scale, 0.75 * allowance)).is_err(),
                "scale {scale:e}: a height of 0.75 allowances does not"
            );
        }
        let near = sliver(1.0, 12.0 * f64::EPSILON);
        let far = near.map(|p| p + Vec3::new(0.0, 0.0, 1e3));
        assert!(resolved_normal(near).is_ok() && resolved_normal(far).is_err());
        let none = [Point3::new(1.0, 2.0, 3.0); 3];
        assert!(resolved_normal(none).is_err(), "three corners at one point");
        let mut poison = sliver(1.0, 0.5);
        poison[2].y = f64::NAN;
        assert!(
            resolved_normal(poison).is_err(),
            "a corner that is not finite"
        );
    }

    /// **The public check names the first unresolved triangle and its
    /// face** ([`check_winding`]), in patch order, and passes a mesh
    /// whose triangles are thin and resolved.
    #[test]
    fn check_winding_names_the_first_unresolved_triangle() {
        let positions: Vec<Point3<f64>> = sliver(1.0, 0.1)
            .into_iter()
            .chain([Point3::new(0.875, 4.0 * f64::EPSILON, 0.0)])
            .chain([Point3::new(0.875, 1e-9, 0.0)])
            .collect();
        let patch = |triangles: Vec<[u32; 3]>| FacePatch {
            face: FaceKey::default(),
            triangles,
        };
        let mut mesh = Mesh {
            positions,
            patches: vec![patch(vec![[0, 1, 2]]), patch(vec![[0, 1, 4]])],
            boundaries: Vec::new(),
        };
        assert_eq!(check_winding(&mesh), Ok(()), "thin, and resolved");
        mesh.patches[1].triangles.push([0, 1, 3]);
        let found = check_winding(&mesh).expect_err("the last triangle is unresolved");
        assert_eq!(
            (found.face, found.triangle),
            (FaceKey::default(), [0, 1, 3])
        );
        // The numbers it names: the triangle's own height, half the
        // allowance at its scale, written out here.
        assert_eq!(found.unresolved.height, 4.0 * f64::EPSILON);
        assert_eq!(found.unresolved.allowance, 8.0 * f64::EPSILON);
        assert_eq!(found.unresolved.corners[2], mesh.positions[3].to_array());
    }

    /// **A fold reads at the triangle's own patch, on every analytic
    /// chart, under either face sense.** Each triangle is laid in its
    /// chart and wound both ways; exactly the way against the face reads
    /// folded, where "against" is the triangle normal's side of the
    /// carrier read in closed form at a point of its patch (the image of
    /// its chart centroid, a singular corner's `u` left out): away from
    /// the axis's foot (a cylinder, a cone), from the centre (a sphere),
    /// from the core circle at its azimuth (a torus, a spindle sheet).
    ///
    /// The triangles: one inside the chart; one with a corner at each
    /// pole or apex; one across the seam, its corners' `u` (and on a
    /// torus its `v`) copies a period apart, which are the triangle's own
    /// and are read (a read that wrapped each corner first would place it
    /// half a turn away); and on a torus whose tube (0.05) is thinner than
    /// the triangles' sag, two whose flat centroid lies past the core
    /// circle, so a read at its foot on the carrier answers the far side
    /// of the tube. On a 20° cone and the sphere a singular corner also
    /// carries a far copy of its `u`, as the ruled walk labels its apex
    /// with the face's far end ruling's: a read of that `u` misreads each,
    /// so the row holds that the flag is read.
    #[test]
    fn a_fold_reads_at_its_own_patch_on_every_chart_under_either_sense() {
        use core::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};
        let tol = geom_core::Tol::witness();
        let frame = geom::Frame::new(
            Point3::new(0.3, -0.2, 0.1),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let (o, axis) = (frame.origin(), frame.axis());
        let foot = move |p: Point3<f64>| o + axis * (p - o).dot(axis);
        let core = move |major: f64| move |p: Point3<f64>| o + (p - foot(p)).normalize() * major;
        let apex_v = geom::sheet_apex(0.5, 1.0).v;
        let (none, first) = ([false; 3], [true, false, false]);
        // A singular corner labelled with a copy of its `u` 3π away.
        let far = |[[u, v], b, c]: [[f64; 2]; 3]| [[u + 3.0 * PI, v], b, c];
        type Triangle = (&'static str, [[f64; 2]; 3], [bool; 3]);
        type Case = (
            &'static str,
            Surface<f64>,
            Box<dyn Fn(Point3<f64>) -> Point3<f64>>,
            Vec<Triangle>,
        );
        let cone_apex = [[1.0, 0.0], [0.8, 1.0], [1.2, 1.0]];
        let north = [[1.0, FRAC_PI_2], [0.8, -0.5], [1.2, -0.5]];
        let south = [[1.0, -FRAC_PI_2], [0.8, 0.5], [1.2, 0.5]];
        let cases: Vec<Case> = vec![
            (
                "cylinder",
                Surface::Cylinder {
                    frame,
                    radius: geom::Radius::fixture(1.0, tol),
                },
                Box::new(foot),
                vec![
                    ("inside", [[0.2, 0.1], [0.5, 0.1], [0.3, 0.6]], none),
                    (
                        "seam",
                        [[TAU - 0.2, 0.0], [TAU + 0.2, 0.0], [TAU, 0.5]],
                        none,
                    ),
                ],
            ),
            (
                "cone",
                Surface::Cone {
                    frame,
                    half_angle: geom::HalfAngle::fixture(FRAC_PI_4),
                },
                Box::new(foot),
                vec![
                    ("inside", [[1.0, 1.0], [1.4, 1.0], [1.2, 1.5]], none),
                    ("apex", cone_apex, first),
                    (
                        "seam",
                        [[TAU - 0.2, 1.0], [TAU + 0.2, 1.0], [TAU, 1.5]],
                        none,
                    ),
                ],
            ),
            (
                "20° cone",
                Surface::Cone {
                    frame,
                    half_angle: geom::HalfAngle::fixture(20f64.to_radians()),
                },
                Box::new(foot),
                vec![
                    ("apex", cone_apex, first),
                    ("apex at a far copy", far(cone_apex), first),
                ],
            ),
            (
                "sphere",
                Surface::Sphere {
                    frame,
                    radius: geom::Radius::fixture(1.0, tol),
                },
                Box::new(move |_| o),
                vec![
                    ("inside", [[1.0, 0.1], [1.4, 0.1], [1.2, 0.5]], none),
                    ("north pole", north, first),
                    ("south pole", south, first),
                    ("north pole at a far copy", far(north), first),
                    ("south pole at a far copy", far(south), first),
                    (
                        "seam",
                        [[TAU - 0.2, 0.1], [TAU + 0.2, 0.1], [TAU, 0.5]],
                        none,
                    ),
                ],
            ),
            (
                "torus",
                Surface::Torus {
                    frame,
                    ring: geom::RingTorus::fixture(1.0, 0.5, tol),
                },
                Box::new(core(1.0)),
                vec![
                    ("inside", [[0.2, 0.1], [0.5, 0.1], [0.3, 0.6]], none),
                    (
                        "seam",
                        [
                            [TAU - 0.2, TAU - 0.2],
                            [TAU + 0.2, TAU - 0.2],
                            [TAU, TAU + 0.2],
                        ],
                        none,
                    ),
                ],
            ),
            (
                "thin torus",
                Surface::Torus {
                    frame,
                    ring: geom::RingTorus::fixture(10.0, 0.05, tol),
                },
                Box::new(core(10.0)),
                vec![
                    (
                        "upper, past the core",
                        [[0.0, 0.5], [1.0, 0.5], [0.0, 1.2]],
                        none,
                    ),
                    (
                        "lower, past the core",
                        [[0.0, -1.2], [1.0, -1.2], [0.0, -0.5]],
                        none,
                    ),
                ],
            ),
            (
                "spindle",
                Surface::Spindle {
                    frame,
                    sheet: geom::SpindleSheet::fixture(0.5, 1.0, tol),
                },
                Box::new(core(0.5)),
                vec![
                    ("inside", [[0.2, 0.1], [0.5, 0.1], [0.3, 0.6]], none),
                    (
                        "upper apex",
                        [[1.0, apex_v], [0.8, apex_v - 0.5], [1.2, apex_v - 0.5]],
                        first,
                    ),
                    (
                        "lower apex",
                        [[1.0, -apex_v], [0.8, 0.5 - apex_v], [1.2, 0.5 - apex_v]],
                        first,
                    ),
                    (
                        "seam",
                        [[TAU - 0.2, 0.1], [TAU + 0.2, 0.1], [TAU, 0.5]],
                        none,
                    ),
                ],
            ),
        ];
        let (mut flat_misreads, mut unflagged) = (0, Vec::new());
        for (name, surface, centre, triangles) in &cases {
            for (which, uv, singular) in triangles {
                let own: Vec<f64> = (0..3).filter(|&k| !singular[k]).map(|k| uv[k][0]).collect();
                #[allow(clippy::cast_precision_loss)]
                let u = own.iter().sum::<f64>() / own.len() as f64;
                let at = surface.eval(u, (uv[0][1] + uv[1][1] + uv[2][1]) / 3.0);
                for (uv, singular) in [
                    (*uv, *singular),
                    (
                        [uv[0], uv[2], uv[1]],
                        [singular[0], singular[2], singular[1]],
                    ),
                ] {
                    let tri = uv.map(|[u, v]| surface.eval(u, v));
                    let normal = resolved_normal(tri).expect("a resolved triangle");
                    let away = normal.dot(at - centre(at)) > 0.0;
                    for sense in [true, false] {
                        assert_eq!(
                            folded(surface, sense, normal, uv, singular),
                            away != sense,
                            "{name}, {which}, sense {sense}, chart corners {uv:?}: folded exactly \
                             when wound against the face"
                        );
                        if folded(surface, sense, normal, uv, [false; 3]) != (away != sense) {
                            unflagged.push(format!("{name}, {which}"));
                        }
                    }
                    let flat = Point3::new(
                        (tri[0].x + tri[1].x + tri[2].x) / 3.0,
                        (tri[0].y + tri[1].y + tri[2].y) / 3.0,
                        (tri[0].z + tri[1].z + tri[2].z) / 3.0,
                    );
                    let carrier = geom_brep::implicit_outward_normal(surface, true, flat).vec();
                    flat_misreads += usize::from((normal.dot(carrier) > 0.0) != away);
                }
            }
        }
        assert_eq!(
            flat_misreads, 4,
            "the thin torus's two triangles, each wound both ways, and no other, are ones a read \
             at the flat centroid's foot gets wrong, so the row tells the two reads apart"
        );
        for far in [
            "20° cone, apex at a far copy",
            "sphere, north pole at a far copy",
            "sphere, south pole at a far copy",
        ] {
            assert!(
                unflagged.iter().any(|m| m == far),
                "{far}: a read of the singular corner's `u` gets it wrong, so the row holds \
                 that the flag is read"
            );
        }
    }

    /// **A pole's fan triangle reads folded once it turns past square.**
    /// On the unit sphere, the north pole and two corners at latitude
    /// 1.178 whose azimuths stand θ apart, wound so that below θ = π the
    /// triangle faces up with the cap. At θ = π the triangle holds the
    /// axis and is edge-on at every corner (the tie, measured on the
    /// tilted ball pair: its corners are the lattice's, at `−3π/2` and
    /// `−π/2`, and their dots are exactly zero); past π it faces down at
    /// every corner. Under the face's sense, then reversed:
    ///
    /// - θ = π − 10⁻³: not folded, then folded; every read agrees;
    /// - θ = π: folded both ways, the tie; the chart-centroid image alone
    ///   reads it outward under one sense (it samples the sector's
    ///   middle, square to the triangle's plane);
    /// - θ = π + 10⁻³: folded both ways, since its corners and its
    ///   centre disagree; the chart-centroid image alone reads it
    ///   outward;
    /// - θ = 3.5: folded, then not; every read agrees.
    ///
    /// Beside them the thin tube's triangle (radii 10 and 0.05) is not
    /// folded, then folded, which a read at the flat centroid's foot gets
    /// wrong.
    #[test]
    fn a_pole_fan_triangle_reads_folded_once_it_turns_past_square() {
        use core::f64::consts::{FRAC_PI_2, PI};
        let tol = geom_core::Tol::witness();
        let frame = geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let sphere = Surface::Sphere {
            frame,
            radius: geom::Radius::fixture(1.0, tol),
        };
        let lat = 1.178_272_400_451_276_8;
        let fan = |a: f64, b: f64| [[a, lat], [b, lat], [0.5 * (a + b), FRAC_PI_2]];
        let a = -4.712_388_980_384_69;
        let tube = Surface::Torus {
            frame,
            ring: geom::RingTorus::fixture(10.0, 0.05, tol),
        };
        let pole = [false, false, true];
        type Case<'a> = (
            &'a str,
            &'a Surface<f64>,
            [[f64; 2]; 3],
            [bool; 3],
            [bool; 2],
        );
        let cases: [Case<'_>; 5] = [
            (
                "θ = π − 1e-3",
                &sphere,
                fan(a, a + PI - 1e-3),
                pole,
                [false, true],
            ),
            (
                "θ = π, the tie",
                &sphere,
                fan(a, -FRAC_PI_2),
                pole,
                [true, true],
            ),
            (
                "θ = π + 1e-3",
                &sphere,
                fan(a, a + PI + 1e-3),
                pole,
                [true, true],
            ),
            ("θ = 3.5", &sphere, fan(a, a + 3.5), pole, [true, false]),
            (
                "the thin tube",
                &tube,
                [[0.0, 0.5], [1.0, 0.5], [0.0, 1.2]],
                [false; 3],
                [false, true],
            ),
        ];
        for (name, surface, uv, singular, verdicts) in cases {
            let tri = uv.map(|[u, v]| surface.eval(u, v));
            let normal = (tri[1] - tri[0]).cross(tri[2] - tri[0]);
            for (sense, verdict) in [true, false].into_iter().zip(verdicts) {
                assert_eq!(
                    folded(surface, sense, normal, uv, singular),
                    verdict,
                    "{name}, sense {sense}"
                );
            }
        }
    }

    /// **A triangle with fewer than two corners off the singular points
    /// reads folded**, under either sense and winding: the sphere's two
    /// poles and a point on its equator, and the spindle sheet's two
    /// apexes and a point on its widest parallel, each lie in that
    /// point's meridian plane, edge-on to the face; and one with every
    /// corner flagged has no azimuth to read at all.
    #[test]
    fn a_triangle_holding_the_axis_reads_folded() {
        use core::f64::consts::FRAC_PI_2;
        let tol = geom_core::Tol::witness();
        let frame = geom::Frame::new(
            Point3::new(0.3, -0.2, 0.1),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        );
        let apex_v = geom::sheet_apex(0.5, 1.0).v;
        let cases = [
            (
                "sphere",
                Surface::Sphere {
                    frame,
                    radius: geom::Radius::fixture(1.0, tol),
                },
                [[0.4, FRAC_PI_2], [2.0, -FRAC_PI_2], [1.0, 0.0]],
            ),
            (
                "spindle",
                Surface::Spindle {
                    frame,
                    sheet: geom::SpindleSheet::fixture(0.5, 1.0, tol),
                },
                [[0.4, apex_v], [2.0, -apex_v], [1.0, 0.0]],
            ),
        ];
        for (name, surface, uv) in &cases {
            for uv in [*uv, [uv[0], uv[2], uv[1]]] {
                let tri = uv.map(|[u, v]| surface.eval(u, v));
                let normal = (tri[1] - tri[0]).cross(tri[2] - tri[0]);
                let singular = uv.map(|[_, v]| v != 0.0);
                for sense in [true, false] {
                    assert!(
                        folded(surface, sense, normal, uv, singular),
                        "{name}, sense {sense}, corners {uv:?}: two singular corners, folded"
                    );
                    assert!(
                        folded(surface, sense, normal, uv, [true; 3]),
                        "{name}, sense {sense}: no corner off the singular points, folded"
                    );
                }
            }
        }
    }
}
