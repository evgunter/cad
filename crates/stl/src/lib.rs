//! STL export from certified tessellations: binary and
//! ASCII writers over [`mesh::Bounds`], a mesh whose every solid bounds a
//! region.
//!
//! # What is exported, and what is promised
//!
//! **The writers take only a mesh that passed `mesh::read_bounds`**
//! (`crates/mesh/README.md` `[mesh.boundary]`), and they take it by type:
//! a [`mesh::Bounds`] is made by that read and nothing else. Read on the
//! coordinates the file holds, each solid's mesh then bounds a region:
//! every edge used as often one way as the other, every point off it
//! winding 0 or 1, and 1 just behind each triangle and 0 just in front.
//! A mesh that fails is refused there, typed ([`mesh::Unbounded`]),
//! naming δ and what failed; no writer sees it. Solids are read apart,
//! so a body whose solids touch or overlap is written as it is.
//!
//! **A mesh with no triangles is refused by the writers**
//! ([`StlError::NoTriangles`]). It passes the read, since every point
//! winds 0 about it, but the format's keyword is `solid`, and a file
//! with no facets claims one that is not there. An empty body
//! tessellates to such a mesh.
//!
//! The writers consume the mesh's positions and each patch's triangles
//! and drop the back-reference keys (faces/edges/vertices mean nothing to
//! STL). Everything a file carries that is *not* triangles — the ASCII
//! solid name, the binary 80-byte header — comes from the caller,
//! through [`AsciiOptions`] and [`BinaryOptions`]: one options type per
//! writer, each carrying only what its own format reads, and each
//! field a validated newtype so an unwritable value cannot be built
//! (see [`options`]). Triangles are emitted in patch order, then
//! triangle order, exactly as stored: **no snapping, no deduplication,
//! no reordering** — the writer adds zero nondeterminism on top of the
//! mesh (no hash iteration anywhere on the write path), so the mesh's
//! bitwise determinism (verified across debug/release and the ε rows)
//! carries through: **same mesh value + same options ⇒ byte-identical
//! STL output** (D9).
//!
//! ```compile_fail,E0308
//! // A mesh that has not passed the read is not something a writer takes.
//! fn write(mesh: &mesh::Mesh) {
//!     let _ = stl::write_binary(mesh, &stl::BinaryOptions::default(), &mut Vec::new());
//! }
//! ```
//!
//! # The f32 narrowing is an honest display-layer loss
//!
//! STL stores f32. The certified δ+ε export promise (per-triangle
//! deviation certificates, `mesh::cert`) is about the **f64 mesh**;
//! casting each coordinate to f32 adds at most 1 ulp of relative
//! rounding per coordinate on top (about 6e-8 relative — far below
//! any practical δ, but not covered by the certificates). The cast is
//! `as f32` (round-to-nearest-even), deterministic.
//!
//! **The file states one zero**: a coordinate or normal component that is
//! `-0.0`, or narrows to it, is written `0`. The format has no vertex
//! table, so a reader joins triangles by their corners' coordinates, and
//! one that joins them by bytes would part a corner written `-0` from the
//! same corner written `0`.
//!
//! # Normals
//!
//! **A facet answers to the file**: its normal is computed from the f32
//! vertices written beside it (`(b−a)×(c−a)`, normalized, the arithmetic
//! in f64), so a reader that recomputes it from the file gets the same
//! one, and the read that made the [`mesh::Bounds`] took its winding from
//! the same coordinates. A triangle with no area there has no normal, and
//! is refused, typed ([`StlError::DegenerateTriangle`]), never given a
//! zeroed or a guessed one (fail loud, D4/D9). It cannot be dropped
//! instead: where its three corners are distinct its edges are its
//! neighbours' too, and the file's edges would no longer balance.
//!
//! A tessellated mesh has area at every triangle in f64
//! (`crates/mesh/README.md` `[mesh.winding]`), so it reaches the refusal
//! only where a triangle is as small as f32's spacing at its distance from
//! the origin (0.06 mm near a kilometre): a fine feature on a part far out.
//!
//! The normal's *direction* is therefore whatever the winding says,
//! and STL's own rule (facet normal ≈ outward, agreeing with the
//! right-hand vertex order) holds here **transitively**: it is
//! inherited from `mesh::FacePatch::triangles`, whose contract is
//! outward winding for either value of the face orientation sense.
//! This writer never reads `topo::Face::sense` — it has no access to
//! the body at all — and it must not: the sense is already baked into
//! the triangle order upstream, so applying it again would invert
//! every facet on a reversed face.
//!
//! # Choosing δ for export
//!
//! Tessellation wall-clock is ~quadratic in per-face point count (see
//! the performance note in `mesh`'s crate docs): each 100× tightening
//! of δ costs ~100× more triangles and ~10⁴× more CDT time. The
//! acceptance exports use moderate δ (≈ 1e-3 of the model scale);
//! consumers wanting fine δ should budget accordingly — the mesh's
//! `ResolutionOverflow` cap bounds allocation, not wall-clock.

#![cfg_attr(not(test), deny(clippy::disallowed_methods))]
mod ascii;
mod binary;
pub mod options;

pub use ascii::write_ascii;
pub use binary::write_binary;
pub use options::{
    AsciiOptions, BinaryHeader, BinaryHeaderError, BinaryOptions, SolidName, SolidNameError,
};

/// Typed export failure from the writers (closed enum, D4 ¶3).
///
/// **The mesh and the sink only.** Everything an option could get
/// wrong is refused at construction by [`SolidName::new`] and
/// [`BinaryHeader::new`], each with its own error type, so no arm here
/// is about a value the caller supplied through options.
#[derive(Debug)]
pub enum StlError {
    /// The mesh holds no triangle, so there is no solid to write (crate
    /// docs). `mesh::tessellate` returns such a mesh for a body with no
    /// faces.
    NoTriangles,
    /// A triangle has no area on the f32 coordinates the file holds, so no
    /// normal can be written (crate docs, "Normals").
    DegenerateTriangle {
        /// The triangle's position indices.
        triangle: [u32; 3],
    },
    /// The mesh holds more than `u32::MAX` triangles — unrepresentable
    /// in binary STL's 32-bit facet count.
    TooManyTriangles {
        /// The actual triangle count.
        count: usize,
    },
    /// An I/O failure from the output sink.
    Io(std::io::Error),
}

impl core::fmt::Display for StlError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NoTriangles => write!(
                f,
                "stl export: the mesh has no triangles, so there is no solid to write; \
                 a body with no faces meshes to nothing, so check that the body \
                 is not empty before you export it"
            ),
            Self::DegenerateTriangle { triangle } => write!(
                f,
                "stl export: triangle [{}, {}, {}] has no area in the f32 coordinates \
                 the file holds, so no normal can be written; mesh at a coarser δ, or \
                 place the body nearer the origin, where f32 is finer",
                triangle[0], triangle[1], triangle[2]
            ),
            Self::TooManyTriangles { count } => write!(
                f,
                "stl export: {count} triangles exceed binary STL's u32 facet count"
            ),
            Self::Io(e) => write!(f, "stl export: io error: {e}"),
        }
    }
}

impl std::error::Error for StlError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(e) => Some(e),
            _ => None,
        }
    }
}

impl From<std::io::Error> for StlError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

/// One facet as the file holds it: the unit normal and the three
/// vertices, each component [`written`]. Shared by the binary and ASCII
/// writers so both emit the identical triangle stream.
pub(crate) struct Facet {
    pub normal: [f32; 3],
    pub vertices: [[f32; 3]; 3],
}

/// A component as the file holds it: narrowed to f32, then its zero
/// unsigned (crate docs). The fold follows the narrowing, which itself
/// makes `-0.0` of a negative value too small for f32.
fn written(component: f64) -> f32 {
    #[allow(clippy::cast_possible_truncation)]
    let narrowed = component as f32;
    // Under round-to-nearest only `-0.0` changes: `-0.0 + 0.0` is `0.0`.
    narrowed + 0.0
}

/// Iterate the mesh's facets in the fixed export order, each with the
/// normal of its written vertices (crate docs). This is the single triangle
/// walk both writers share. Every index is in range: the read that made
/// the [`mesh::Bounds`] refuses one that is not.
pub(crate) fn facets(mesh: &mesh::Bounds<'_>) -> Result<Vec<Facet>, StlError> {
    let mesh = mesh.mesh();
    let mut out = Vec::new();
    for patch in &mesh.patches {
        for tri in &patch.triangles {
            // The normal's ORIENTATION comes from the triangle order and
            // nothing else: each triangle's winding is outward against its
            // own face, sense-correct (crate docs), and the read the
            // `Bounds` passed is what says the whole bounds a region.
            let vertices = tri.map(|i| mesh.positions[i as usize].to_array().map(written));
            let [a, b, c] = vertices.map(|p| p.map(f64::from));
            let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
            let cross = [
                u[1] * v[2] - u[2] * v[1],
                u[2] * v[0] - u[0] * v[2],
                u[0] * v[1] - u[1] * v[0],
            ];
            let len = (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt();
            // Finite: the read refuses a coordinate that is not, and no
            // f32 is large enough for the squares to leave f64's range.
            if len == 0.0 {
                return Err(StlError::DegenerateTriangle { triangle: *tri });
            }
            out.push(Facet {
                normal: cross.map(|n| written(n / len)),
                vertices,
            });
        }
    }
    if out.is_empty() {
        return Err(StlError::NoTriangles);
    }
    Ok(out)
}
