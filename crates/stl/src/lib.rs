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
//! # Normals
//!
//! Each facet normal is computed in f64 from the triangle's vertex
//! winding (`(b−a)×(c−a)`, normalized), then cast to f32. That the
//! normal means anything is the mesh's promise, not this writer's, and
//! it is a promise about the **f64 mesh**: every triangle
//! `mesh::tessellate` returns has a winding resolved above the f64
//! rounding of its own positions (`crates/mesh/README.md`
//! `[mesh.winding]`), and `mesh::validate::check_winding` re-derives
//! that for a mesh of any other provenance. The writer does not
//! re-derive it. The file carries that normal, computed in f64, beside
//! vertices narrowed to f32: a triangle resolved in f64 can be far
//! inside f32's rounding (the allowance is a few f64 epsilons of the
//! coordinate scale, and one f32 ulp is about 5·10⁸ f64 epsilons), so a
//! reader that recomputes a normal from the file's own vertices may get
//! zero or the other sign. What the file can carry is the f64 normal;
//! what it cannot is vertices that reproduce it. What it refuses is the one case in which it could
//! not write a normal at all, a cross product of length exactly zero or
//! not finite: a typed [`StlError::DegenerateTriangle`], never a
//! silently zeroed or guessed normal (fail loud, D4/D9). `Mesh`'s
//! fields are public, so a hand-built mesh reaches it; a tessellated one
//! does not.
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
    /// A triangle's winding cross product is exactly zero or not finite:
    /// no normal can be written. A mesh `mesh::tessellate` returned does
    /// not reach it (`crates/mesh/README.md` `[mesh.winding]`).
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
            Self::DegenerateTriangle { triangle } => write!(
                f,
                "stl export: triangle [{}, {}, {}] has a zero or non-finite winding \
                 cross product, so no normal can be written (a tessellated mesh's \
                 windings are resolved; this mesh is not one)",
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

/// One facet as both writers see it: the f64 unit normal and the three
/// f64 vertices, in patch-then-triangle order. Shared by the binary
/// and ASCII writers so both emit the identical triangle stream.
pub(crate) struct Facet {
    pub normal: [f64; 3],
    pub vertices: [[f64; 3]; 3],
}

/// Iterate the mesh's facets in the fixed export order, computing each
/// winding normal in f64 (module docs). This is the single triangle
/// walk both writers share. Every index is in range: the read that made
/// the [`mesh::Bounds`] refuses one that is not.
pub(crate) fn facets(mesh: &mesh::Bounds<'_>) -> Result<Vec<Facet>, StlError> {
    let mesh = mesh.mesh();
    let mut out = Vec::new();
    for patch in &mesh.patches {
        for tri in &patch.triangles {
            // The normal is computed from the f64 vertices — the
            // honest normal of the certified tessellation. Its
            // ORIENTATION comes from the triangle order and nothing
            // else: each triangle's winding is outward against its own
            // face, sense-correct (module docs), and the read the
            // `Bounds` passed is what says the whole bounds a region.
            // (Not computed from the f32-narrowed vertices:
            // apex-fan slivers become EXACTLY collinear
            // under f32 rounding at every practical δ, so an
            // "as-written" normal doesn't exist for them; external
            // checkers recomputing normals from the file's f32
            // vertices may report small disagreements on such slivers
            // — a narrowing artifact, not an orientation defect.)
            let vertex = |i: u32| mesh.positions[i as usize].to_array();
            let [a, b, c] = [vertex(tri[0]), vertex(tri[1]), vertex(tri[2])];
            let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
            let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
            let cross = [
                u[1] * v[2] - u[2] * v[1],
                u[2] * v[0] - u[0] * v[2],
                u[0] * v[1] - u[1] * v[0],
            ];
            let len = (cross[0] * cross[0] + cross[1] * cross[1] + cross[2] * cross[2]).sqrt();
            if len == 0.0 || !len.is_finite() {
                return Err(StlError::DegenerateTriangle { triangle: *tri });
            }
            out.push(Facet {
                normal: [cross[0] / len, cross[1] / len, cross[2] / len],
                vertices: [a, b, c],
            });
        }
    }
    Ok(out)
}
