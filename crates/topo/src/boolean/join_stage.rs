//! **The join in the output stage**: the crate root's join
//! ([`crate::edge_join`]) over an operation's result, with the rows that say
//! what each joined edge took in, and the join's fault as the Boolean's.
// census-origin: crates/topo/src/boolean/edge_join.rs (`join_stage`, moved whole)

use std::collections::{BTreeMap, BTreeSet};

use geom_core::{Band, Decide, Tol};

use super::ops::{Descendants, of_describe, seam_refusal};
use super::{BooleanError, Cell};
use crate::body::Body;
use crate::edge_join::{ClassZero, EdgeJoin, Freed, JoinFault, free_vertices, join_all};
use crate::entity::{EdgeKey, VertexKey};

/// Joins every joinable vertex of `body` ([`Body::join_edges`](crate::construction::Construct::join_edges)) and
/// writes each join's substitution rows into `desc` (`w → kept`,
/// `gone → kept`, and where the join leaves a conventional vertex, that
/// vertex `→ kept`), so the op's one [`super::ops::carry`] takes every
/// record through its zips, its merge and its joins together. Runs
/// after the merge and its re-description, before the records are
/// carried.
///
/// Also writes into `lineage`, for each `gone` edge that held a record
/// in `split_from` (the output stage's one snapshot, taken before the
/// merge), the edge it was split from
/// ([`super::BooleanNaming::killed_lineage`]).
///
/// Returns the joins, and the class Zero of each one made on an
/// iso-family reading ([`ClassZero`]), which the op records.
///
/// # Errors
///
/// As [`Body::join_edges`](crate::construction::Construct::join_edges).
pub(super) fn join_stage<T: Decide + crate::props::AtRestPolicy>(
    body: &mut Body<T>,
    desc: &mut Descendants,
    (recorded, pairs): (&BTreeSet<VertexKey>, BTreeSet<[VertexKey; 2]>),
    split_from: &BTreeMap<EdgeKey, EdgeKey>,
    lineage: &mut BTreeMap<EdgeKey, EdgeKey>,
    band: Band,
    tol: Tol,
) -> Result<(Vec<EdgeJoin>, Vec<ClassZero>), BooleanError> {
    // The boolean's own surgery body, its rows completed at the gate
    // after the carry: no staging and no mint here.
    let freed = Freed {
        alone: free_vertices(body, recorded),
        pairs,
    };
    let (joined, _, zeros) = join_all(body, band, tol, &|_| true, &freed)?;
    for j in &joined {
        desc.substitute((Cell::Vertex(j.vertex), Cell::Edge(j.kept)))?;
        desc.substitute((Cell::Edge(j.gone), Cell::Edge(j.kept)))?;
        if let Some(v) = j.conventional {
            desc.substitute((Cell::Vertex(v), Cell::Edge(j.kept)))?;
        }
    }
    crate::lineage::record_killed_lineage(lineage, split_from, joined.iter().map(|j| j.gone));
    Ok((joined, zeros))
}

impl From<JoinFault> for BooleanError {
    fn from(fault: JoinFault) -> Self {
        match fault {
            JoinFault::Undecided(e) => Self::JoinUndecided(e),
            JoinFault::CarrierUnsupported {
                edge,
                carrier,
                closed,
            } => Self::JoinCarrierUnsupported {
                edge,
                carrier,
                closed,
            },
            JoinFault::Desync { what } => Self::JoinDesync { what },
            JoinFault::Euler(e) => Self::from(e),
            JoinFault::Seam(escalation) => seam_refusal(escalation),
            JoinFault::Mixed { edge, stations } => Self::MixedSeam { edge, stations },
            JoinFault::Described(refusal) => of_describe(refusal),
        }
    }
}
