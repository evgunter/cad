//! **Where a node's refusal stands**, in the names its operands carry:
//! the kernel's cited keys ([`topo::BooleanError::site`],
//! [`topo::NaryRefusal::site`], [`sweep::blend::BlendError::edge`]),
//! each read in the table of the body it indexes.
//!
//! A key the kernel cites names an entity of the operand's working
//! copy. A face, edge or vertex is looked up as it is; a half-edge is
//! its edge, a loop its edges (an empty loop its vertex), a shell its
//! faces and a solid its shells' faces. A key of the fold's body before
//! a step is the member entities its name is made of
//! ([`names::member_cells`]): a seam edge its two member faces, a
//! crossing vertex its member edge and face. A key that cannot be read
//! so is said, with why ([`NotNamed`]), never dropped.

use geom_core::Point3;
use topo::{Body, EntityId};

use crate::names::{self, EntityKey, EntityRef, NameTable, StableName};
use crate::node::RecipeNodeId;

/// **Where a node's refusal stands**: the entities it cites, in citing
/// order, and which of a combine's runs refused. Boxed in the arms that
/// carry one, so it widens a refusal by one pointer.
#[derive(Clone, Debug, Default)]
pub struct Site {
    /// The cited entities.
    pub entries: Vec<SiteEntry>,
    /// Which of a combine's runs refused, where one other than its fold
    /// refused (a fold step's refusal is named by the step it is in);
    /// `None` for a pair's own run and a blend's.
    pub at: Option<NaryAt>,
}

impl Site {
    /// `entries`, of no combine's run in particular.
    #[must_use]
    pub(crate) fn of(entries: Vec<SiteEntry>) -> Box<Self> {
        Box::new(Self { entries, at: None })
    }

    /// `entries`, of the combine's run `at`.
    #[must_use]
    pub(crate) fn at(entries: Vec<SiteEntry>, at: NaryAt) -> Box<Self> {
        Box::new(Self {
            entries,
            at: Some(at),
        })
    }
}

/// **One place a node's refusal cites**: the entity, the operand whose
/// body it lies in, and a point on it in the operands' computing frame
/// where the entity alone does not say where.
#[derive(Clone, Debug)]
pub struct SiteEntry {
    /// The operand the entity lies in; `None` for a body the node was
    /// building rather than one it read ([`NotNamed::Built`]).
    pub operand: Option<SiteOperand>,
    /// The entity by its name in that operand's table, or why it has
    /// none.
    pub cited: SiteName,
    /// A point on the entity, in the operands' computing frame.
    pub point: Option<Point3<f64>>,
}

/// **The operand a site entry lies in.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SiteOperand {
    /// Its read.
    pub read: crate::VarId,
    /// Its place in the node's operand list: a pair's `A` is 0 and its
    /// `B` 1, a fold's members are in list order, a blend's target is 0.
    /// `None` where the entity was read back through the fold's names,
    /// which key a member by its read alone, and more than one member
    /// is read through it (members of one family share a read).
    pub member: Option<u32>,
}

/// **A cited entity**, by name or said unnamed.
#[derive(Clone, Debug, PartialEq)]
pub enum SiteName {
    /// Its name in the operand's table.
    Named(StableName),
    /// It has no name the operand's table holds.
    NotNamed {
        /// The key, as the kernel cited it or as it was read through
        /// (a half-edge's edge, a shell's face).
        key: EntityId,
        /// Why.
        why: NotNamed,
    },
}

/// **Why a cited entity has no name.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotNamed {
    /// The operand holds no entity at the key: the run minted it (a
    /// vertex the sweep put on an edge, a null edge).
    NotHeld,
    /// The operand holds the entity and its table names it not.
    Unnamed,
    /// The key indexes a body the node was building, which no operand
    /// table names: an aggregate a copy was grafted into, or a piece of
    /// the node's own result.
    Built,
    /// The fold's body before the step names the entity, and that name
    /// does not read back to the member entities it is made of.
    FoldName,
}

/// **Which of a combine's runs refused**, by its members' places in
/// the node's operand list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NaryAt {
    /// The judgement of member `a` (operand A) with member `b`.
    Judgement {
        /// Operand A's member.
        a: u32,
        /// Operand B's member.
        b: u32,
    },
    /// The box read of one member.
    Hull {
        /// The member.
        member: u32,
    },
}

/// **A body a cited key indexes**, as the node read it.
pub(crate) enum Side<'a, T: geom_core::Real> {
    /// An operand: its read, its place, its table and its body.
    Operand {
        /// Its read and place.
        at: SiteOperand,
        /// Its table.
        table: &'a NameTable,
        /// The output body of that table the body is: a family's member
        /// index, else 0.
        output: u32,
        /// Its body.
        body: &'a Body<T>,
    },
    /// The fold's body before a step, its table in the fold's own
    /// space.
    Accumulated {
        /// The combine node.
        node: RecipeNodeId,
        /// The fold's table.
        table: &'a NameTable,
        /// The fold's body.
        body: &'a Body<T>,
        /// Every member's read, in list order.
        reads: &'a [crate::VarId],
    },
    /// A body the node was building.
    Built,
}

impl<'a, T: geom_core::Real> Side<'a, T> {
    /// An operand that is one body of its read's table.
    pub(crate) fn of_input(
        read: crate::VarId,
        member: u32,
        table: &'a NameTable,
        body: &'a Body<T>,
    ) -> Self {
        Self::Operand {
            at: SiteOperand {
                read,
                member: Some(member),
            },
            table,
            output: 0,
            body,
        }
    }
}

/// **The kernel's site, read in the node's names**: each entry through
/// the side `side` says its key indexes, in citing order.
pub(crate) fn read<'a, S, T: geom_core::Real + 'a>(
    site: Vec<topo::SiteEntry<S>>,
    side: impl Fn(S) -> Side<'a, T>,
) -> Vec<SiteEntry> {
    site.into_iter()
        .flat_map(|e| entries(&side(e.side), e.key, e.point))
        .collect()
}

/// [`read`] over a pair's site, `a` and `b` its two operands.
pub(crate) fn of_pair<T: geom_core::Real>(
    error: &topo::BooleanError,
    a: Side<'_, T>,
    b: Side<'_, T>,
) -> Vec<SiteEntry> {
    let site = error.site();
    let (a, b) = (&a, &b);
    site.into_iter()
        .flat_map(|e| {
            let side = match e.side {
                topo::Operand::A => a,
                topo::Operand::B => b,
            };
            entries(side, e.key, e.point)
        })
        .collect()
}

fn entries<T: geom_core::Real>(
    side: &Side<'_, T>,
    key: EntityId,
    point: Option<Point3<f64>>,
) -> Vec<SiteEntry> {
    let said = |operand, key, why| SiteEntry {
        operand,
        cited: SiteName::NotNamed { key, why },
        point,
    };
    match side {
        Side::Built => vec![said(None, key, NotNamed::Built)],
        Side::Operand {
            at,
            table,
            output,
            body,
        } => match named_keys(body, key) {
            None => vec![said(Some(*at), key, NotNamed::NotHeld)],
            Some(keys) => keys
                .into_iter()
                .map(|k| {
                    match table.name_of(&EntityRef {
                        body: *output,
                        key: k,
                    }) {
                        Some(name) => SiteEntry {
                            operand: Some(*at),
                            cited: SiteName::Named(name.clone()),
                            point,
                        },
                        None => said(Some(*at), of_key(k), NotNamed::Unnamed),
                    }
                })
                .collect(),
        },
        Side::Accumulated {
            node,
            table,
            body,
            reads,
        } => {
            // A fold name's member cells carry their reads; a read one
            // member alone is read through is that member's place.
            let place = |read: crate::VarId| {
                let mut at = reads.iter().enumerate().filter(|(_, r)| **r == read);
                match (at.next(), at.next()) {
                    (Some((i, _)), None) => u32::try_from(i).ok(),
                    _ => None,
                }
            };
            let Some(keys) = named_keys(body, key) else {
                return vec![said(None, key, NotNamed::NotHeld)];
            };
            keys.into_iter()
                .flat_map(|k| {
                    let Some(name) = table.name_of(&EntityRef { body: 0, key: k }) else {
                        return vec![said(None, of_key(k), NotNamed::Unnamed)];
                    };
                    let Ok(collapsed) = names::collapse_name(*node, name) else {
                        return vec![said(None, of_key(k), NotNamed::FoldName)];
                    };
                    names::member_cells(&collapsed)
                        .into_iter()
                        .map(|(read, name)| SiteEntry {
                            operand: Some(SiteOperand {
                                read,
                                member: place(read),
                            }),
                            cited: SiteName::Named(name),
                            point,
                        })
                        .collect()
                })
                .collect()
        }
    }
}

/// The named entities `key` is in `body`, or `None` where `body` holds
/// no entity at it.
fn named_keys<T: geom_core::Real>(body: &Body<T>, key: EntityId) -> Option<Vec<EntityKey>> {
    let faces = |faces: &[topo::FaceKey]| faces.iter().map(|&f| EntityKey::Face(f)).collect();
    match key {
        EntityId::Face(f) => body.get_face(f).map(|_| vec![EntityKey::Face(f)]),
        EntityId::Edge(e) => body.get_edge(e).map(|_| vec![EntityKey::Edge(e)]),
        EntityId::Vertex(v) => body.get_vertex(v).map(|_| vec![EntityKey::Vertex(v)]),
        EntityId::HalfEdge(h) => body
            .get_half_edge(h)
            .map(|he| vec![EntityKey::Edge(he.edge)]),
        EntityId::Loop(l) => match body.get_loop(l)?.boundary {
            topo::LoopBoundary::Empty { vertex } => Some(vec![EntityKey::Vertex(vertex)]),
            topo::LoopBoundary::Cycle { first } => {
                let mut edges = Vec::new();
                for he in body.loop_cycle(first)? {
                    let edge = EntityKey::Edge(body.get_half_edge(he)?.edge);
                    if !edges.contains(&edge) {
                        edges.push(edge);
                    }
                }
                Some(edges)
            }
        },
        EntityId::Shell(s) => body.get_shell(s).map(|sh| faces(&sh.faces)),
        EntityId::Solid(s) => {
            let solid = body.get_solid(s)?;
            let mut out = Vec::new();
            for &shell in &solid.shells {
                out.extend(
                    body.get_shell(shell)?
                        .faces
                        .iter()
                        .map(|&f| EntityKey::Face(f)),
                );
            }
            Some(out)
        }
    }
}

fn of_key(key: EntityKey) -> EntityId {
    match key {
        EntityKey::Face(f) => EntityId::Face(f),
        EntityKey::Edge(e) => EntityId::Edge(e),
        EntityKey::Vertex(v) => EntityId::Vertex(v),
        EntityKey::Body => unreachable!("a cited key reads as a face, an edge or a vertex"),
    }
}
