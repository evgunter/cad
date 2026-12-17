//! **Whether each solid's mesh bounds a region** (`crates/mesh/README.md`
//! `[mesh.boundary]`): the read a reader that needs a solid's boundary
//! asks, and the only door to the STL writers.
//!
//! Per solid, on the coordinates a file holds (each position narrowed to
//! `f32`, corners matched by coordinate): every edge is used as often one
//! way as the other, every point off the mesh winds 0 or 1 about it, and
//! along each triangle the mesh winds 1 just behind and 0 just in front.
//! Exact: no ε, no body, no shell's role, no volume's sign. Triangles may
//! touch along a line or at a point, an edge may carry more than two, and
//! two corners of a triangle may share a coordinate; none of that is a
//! failure. Solids are read apart, and nothing is said between them.

mod arith;
mod pred;
mod solid;

use std::collections::{HashMap, HashSet};

use topo::{FaceKey, SolidKey};

use crate::types::Mesh;

/// **This mesh, as given, was read and each of its solids bounds a
/// region** ([`read_bounds`]). Only that read makes one, and it holds the
/// mesh borrowed, so the mesh cannot change while it is held.
///
/// It proves what the read read and no more: [`Mesh::chordal`] and
/// [`crate::FacePatch::solid`] are public, so it does not prove the δ a
/// body was meshed at, nor that the solids read apart are the body's (a
/// mesh whose patches each name their own solid reads every face apart).
#[derive(Clone, Copy, Debug)]
pub struct Bounds<'m> {
    mesh: &'m Mesh,
}

impl<'m> Bounds<'m> {
    /// The mesh that passed.
    #[must_use]
    pub const fn mesh(&self) -> &'m Mesh {
        self.mesh
    }
}

/// **A solid whose mesh bounds no region**: the refusal of
/// [`read_bounds`], naming δ and what failed.
#[derive(Clone, Debug, PartialEq)]
pub struct Unbounded {
    /// δ, the mesh's chordal tolerance.
    pub chordal: f64,
    /// The solid whose patches failed.
    pub solid: SolidKey,
    /// What failed.
    pub failure: BoundaryFailure,
}

/// **What failed** in one solid's mesh. Coordinates are the file's, as
/// `f32` holds them. An `at` is a float reading of an exact point the read
/// built on the mesh, to within an ulp or two at every magnitude; nothing
/// is decided on it.
///
/// [`Self::Edge`], [`Self::Winding`] and [`Self::Side`] are the clause's
/// refusals, which name δ and say a finer δ may separate the faces
/// (`crates/mesh/README.md` `[mesh.boundary]`). [`Self::IndexOutOfRange`]
/// and [`Self::NotFinite`] are a triangle no file can hold, which no δ
/// changes, so they say neither.
#[derive(Clone, Debug, PartialEq)]
pub enum BoundaryFailure {
    /// A triangle names a position the mesh does not hold: the mesh is
    /// corrupt, and nothing about it is read.
    IndexOutOfRange {
        /// The index.
        index: u32,
    },
    /// A position some triangle names has a coordinate that is not finite
    /// once narrowed to `f32`: a NaN or an infinity, or a finite `f64`
    /// beyond `f32`'s range. What a file of `f32` coordinates would hold
    /// for it is then not a point. A position no triangle names is
    /// ignored, and reaches no file.
    NotFinite {
        /// The position's index.
        index: u32,
    },
    /// An edge between two coordinates is used more often one way than
    /// the other.
    Edge {
        /// One end.
        from: [f32; 3],
        /// The other end.
        to: [f32; 3],
        /// How many triangles traverse it from `from` to `to`.
        forward: u32,
        /// How many traverse it from `to` to `from`.
        backward: u32,
        /// The faces of the triangles that use it, each once, in the order
        /// of its first triangle in the mesh.
        faces: Vec<FaceKey>,
    },
    /// Points off the mesh as near `at` as one likes wind `winding`
    /// about it, which is neither 0 nor 1.
    Winding {
        /// The point of the mesh where it was read.
        at: [f64; 3],
        /// The winding.
        winding: i64,
        /// The faces of the triangles through the exact point `at` reads,
        /// each once, in the order of its first triangle in the mesh: the faces around
        /// it. Where the winding is a class's, read in front of a point the
        /// read chose on one triangle alone, that is the one triangle's
        /// face.
        faces: Vec<FaceKey>,
    },
    /// Just behind and just in front of a triangle of `face` near `at`,
    /// the mesh winds `behind` and `front`, where a region's boundary
    /// winds 1 and 0.
    Side {
        /// The point of the mesh where it was read.
        at: [f64; 3],
        /// The face of the triangle.
        face: FaceKey,
        /// The winding just behind it.
        behind: i64,
        /// The winding just in front of it.
        front: i64,
        /// The faces of the triangles through the exact point `at` reads,
        /// each once, in the order of its first triangle in the mesh.
        faces: Vec<FaceKey>,
    },
}

impl core::fmt::Display for Unbounded {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let (solid, delta) = (self.solid, self.chordal);
        match &self.failure {
            BoundaryFailure::IndexOutOfRange { index } => {
                return write!(
                    f,
                    "mesh of solid {solid}: position index {index} out of range"
                );
            }
            BoundaryFailure::NotFinite { index } => {
                return write!(
                    f,
                    "mesh of solid {solid}: position {index} has no finite f32 coordinates"
                );
            }
            BoundaryFailure::Edge {
                from,
                to,
                forward,
                backward,
                faces,
            } => write!(
                f,
                "the mesh of solid {solid} at δ = {delta} bounds no region: the edge \
                 {from} → {to} is used {forward} times one way and {backward} the \
                 other (faces {faces})",
                faces = geom_core::prose::List(faces),
                from = geom_core::prose::List(&from.map(|x| geom_core::Readable(f64::from(x)))),
                to = geom_core::prose::List(&to.map(|x| geom_core::Readable(f64::from(x))))
            )?,
            BoundaryFailure::Winding { at, winding, faces } => write!(
                f,
                "the mesh of solid {solid} at δ = {delta} bounds no region: points \
                 beside {at} wind {winding} about it (faces {faces})",
                faces = geom_core::prose::List(faces),
                at = geom_core::prose::List(&at.map(geom_core::Readable))
            )?,
            BoundaryFailure::Side {
                at,
                face,
                behind,
                front,
                faces,
            } => write!(
                f,
                "the mesh of solid {solid} at δ = {delta} bounds no region: at {at} it \
                 winds {behind} behind a triangle of face {face} and {front} in front of \
                 it (faces {faces})",
                faces = geom_core::prose::List(faces),
                at = geom_core::prose::List(&at.map(geom_core::Readable))
            )?,
        }
        write!(f, "; a finer δ may separate the faces")
    }
}

impl std::error::Error for Unbounded {}

/// **Whether each solid's mesh bounds a region**
/// (`crates/mesh/README.md` `[mesh.boundary]`), read on the coordinates
/// a file holds: each position narrowed to `f32`, corners matched by
/// coordinate. Each solid's patches are read apart.
///
/// # Errors
///
/// [`Unbounded`]. First, over every patch in order before any solid is
/// read, the first triangle corner naming a position the mesh does not
/// hold, or a position whose `f32` narrowing is not finite. The read is
/// of the triangles: a position no triangle names is ignored, finite or
/// not. Then the solids, in the order their first patches come, each
/// refused at its first failure: of its unbalanced edges, the one whose
/// two corner ids (numbered in triangle order) are least; else two
/// triangles overlapping in a plane, the first pair in triangle order;
/// else the first stretch of line, in triangle order, whose windings
/// fail; else the first class whose winding in front is not 0. So the
/// failure named follows the triangles' order, and the verdict does not.
/// At an overlap the winding named is the one on the side the first
/// usable ray leaves by: both sides' are true, and which is named follows
/// the order the rays are tried in, the axes first.
pub fn read_bounds(mesh: &Mesh) -> Result<Bounds<'_>, Unbounded> {
    let refuse = |solid, failure| Unbounded {
        chordal: mesh.chordal,
        solid,
        failure,
    };
    let narrowed: Vec<[f32; 3]> = mesh
        .positions
        .iter()
        .map(|p| {
            #[allow(clippy::cast_possible_truncation)]
            p.to_array().map(|c| c as f32)
        })
        .collect();
    let mut solids: Vec<SolidKey> = Vec::new();
    let mut patches_of: HashMap<SolidKey, Vec<usize>> = HashMap::new();
    for (patch_index, patch) in mesh.patches.iter().enumerate() {
        for &i in patch.triangles.iter().flatten() {
            let Some(p) = narrowed.get(i as usize) else {
                return Err(refuse(
                    patch.solid,
                    BoundaryFailure::IndexOutOfRange { index: i },
                ));
            };
            if !p.iter().all(|c| c.is_finite()) {
                return Err(refuse(patch.solid, BoundaryFailure::NotFinite { index: i }));
            }
        }
        let of = patches_of.entry(patch.solid).or_default();
        if of.is_empty() {
            solids.push(patch.solid);
        }
        of.push(patch_index);
    }
    for solid in solids {
        let mut ids: HashMap<[u32; 3], u32> = HashMap::new();
        let mut coords: Vec<[f64; 3]> = Vec::new();
        let mut tris = Vec::new();
        for &patch_index in &patches_of[&solid] {
            for tri in &mesh.patches[patch_index].triangles {
                let mut v = [0; 3];
                let mut p = [[0.0; 3]; 3];
                for k in 0..3 {
                    // `+ 0.0` matches −0 with 0, as a reader of the file does.
                    let c = narrowed[tri[k] as usize].map(|x| x + 0.0);
                    v[k] = *ids.entry(c.map(f32::to_bits)).or_insert_with(|| {
                        let next = u32::try_from(coords.len()).unwrap_or_else(|_| {
                            unreachable!("no more coordinates than u32 positions")
                        });
                        coords.push(c.map(f64::from));
                        next
                    });
                    p[k] = c.map(f64::from);
                }
                tris.push(solid::Tri {
                    p,
                    v,
                    patch: patch_index,
                });
            }
        }
        solid::read(&tris, &coords).map_err(|found| {
            let face = |t: usize| mesh.patches[tris[t].patch].face;
            let faces = |mut ts: Vec<usize>| {
                ts.sort_unstable();
                let mut seen = HashSet::new();
                ts.into_iter()
                    .map(face)
                    .filter(|f| seen.insert(*f))
                    .collect::<Vec<FaceKey>>()
            };
            #[allow(clippy::cast_possible_truncation)]
            let narrow = |p: [f64; 3]| p.map(|c| c as f32);
            refuse(
                solid,
                match found {
                    solid::Found::Edge {
                        from,
                        to,
                        forward,
                        backward,
                        tris,
                    } => BoundaryFailure::Edge {
                        from: narrow(from),
                        to: narrow(to),
                        forward,
                        backward,
                        faces: faces(tris),
                    },
                    solid::Found::Winding { at, winding, tris } => BoundaryFailure::Winding {
                        at,
                        winding,
                        faces: faces(tris),
                    },
                    solid::Found::Side {
                        at,
                        tri,
                        behind,
                        front,
                        tris,
                    } => BoundaryFailure::Side {
                        at,
                        face: face(tri),
                        behind,
                        front,
                        faces: faces(tris),
                    },
                },
            )
        })?;
    }
    Ok(Bounds { mesh })
}
