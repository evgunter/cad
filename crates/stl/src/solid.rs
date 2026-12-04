//! The export path's one question of a mesh before it is written as a
//! solid's boundary: does each shell of the body have an inside in it.

use mesh::Mesh;
use mesh::validate::{ShellSignError, check_shell_signs};
use topo::AtRestBody;

/// **The mesh is not the boundary of its body's solids at this δ**
/// ([`solid_boundary`]): a shell of the body has no inside in it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NoInside {
    /// The chordal budget the mesh was tessellated at: the lever. A
    /// body thinner than δ may mesh as one sheet counted twice, and a
    /// finer δ opens it.
    pub delta: f64,
    /// What the check found, naming the shell.
    pub found: ShellSignError,
}

impl core::fmt::Display for NoInside {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let delta = self.delta;
        match self.found {
            ShellSignError::Unresolved { shell } => write!(
                f,
                "stl export: at δ = {delta:e} the mesh of shell {:?} encloses no volume f64                  resolves ({:e}, inside its rounding {:e}), so it is no solid's boundary; a                  body thinner than δ meshes so, and a finer δ is the lever",
                shell.shell, shell.volume, shell.allowance
            ),
            ShellSignError::Inverted { shell, outer } => write!(
                f,
                "stl export: at δ = {delta:e} the mesh of shell {:?} encloses a volume of {:e},                  where {} is owed a {} one, so it is no solid's boundary; a body thinner than                  δ meshes so, and a finer δ is the lever",
                shell.shell,
                shell.volume,
                if outer {
                    "a solid's outer shell"
                } else {
                    "a cavity's shell"
                },
                if outer { "positive" } else { "negative" },
            ),
            ShellSignError::ForeignFace { face } => write!(
                f,
                "stl export: the mesh has a patch of face {face:?}, which the body does not                  hold: it is not this body's mesh"
            ),
        }
    }
}

impl std::error::Error for NoInside {}

/// **`mesh` as the boundary of `body`'s solids**: the mesh, where each
/// shell of the body has in it a signed volume of the shell's sign,
/// resolved above its own rounding (`mesh::validate::check_shell_signs`,
/// `crates/mesh/README.md` `[mesh.winding]`). `delta` is the chordal
/// budget `mesh` was tessellated at; it is not read, and is carried to
/// the refusal as the caller's lever.
///
/// The body is at rest, so its own shells are wound as a solid's are
/// (the at-rest gate's check 7), and what is read here is the mesh's.
///
/// This is where an export of a solid asks: `mesh::tessellate` owes
/// distance and a closed manifold and may return, for a body thinner
/// than δ, a mesh that encloses nothing. [`crate::write_binary`] and
/// [`crate::write_ascii`] hold no body and write whatever mesh they are
/// handed.
///
/// # Errors
///
/// [`NoInside`], with δ and the shell.
pub fn solid_boundary<'m>(
    body: &AtRestBody<f64>,
    mesh: &'m Mesh,
    delta: f64,
) -> Result<&'m Mesh, NoInside> {
    check_shell_signs(body, mesh)
        .map(|()| mesh)
        .map_err(|found| NoInside { delta, found })
}
