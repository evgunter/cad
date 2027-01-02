//! **Where a node's refusal stands**, in the names its operands carry:
//! the kernel's cited keys ([`topo::BooleanError::site`],
//! [`topo::NaryRefusal::site`], [`sweep::blend::BlendError::site`]),
//! each read in the table of the body it indexes.
//!
//! A key the kernel cites names an entity of the operand's working
//! copy. A face, edge or vertex is looked up as it is; a half-edge is
//! its edge, a loop its edges (an empty loop its vertex), a shell its
//! faces and a solid its shells' faces. A key of the fold's body before
//! a step is the member entities its name is made of
//! ([`names::member_cells`]): a seam edge its two member faces, a
//! crossing vertex its member edge and face, a closed edge's
//! conventional vertex that edge's. A key that cannot be read so is
//! said, with why ([`NotNamed`]), never dropped, and nothing on this
//! path panics on the name it reads.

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

/// **One place a node's refusal cites**: the entity, the body it lies
/// in, and a point on it in the operands' computing frame where the
/// entity alone does not say where.
#[derive(Clone, Debug)]
pub struct SiteEntry {
    /// The body the entity lies in.
    pub on: SiteOn,
    /// The entity by its name in that body's table, or why it has none.
    pub cited: SiteName,
    /// A point on the entity, in the operands' computing frame.
    pub point: Option<Point3<f64>>,
}

/// **The body a site entry lies in.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SiteOn {
    /// An operand the node read, or a member a fold's name reads back to.
    Operand(SiteOperand),
    /// The fold's body before it joined member `before`, for a key of
    /// it whose name does not read back to member entities: its
    /// [`SiteName::NotNamed`] says why.
    Accumulated {
        /// The member the refusing step joins.
        before: u32,
    },
    /// A body the node was building rather than one it read: an
    /// aggregate a copy was grafted into, or a piece of the node's own
    /// result. Its entries are [`NotNamed::Built`].
    Built,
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
    /// Its name in the table of the body it lies in.
    Named(StableName),
    /// It has no name that table holds.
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
    /// The body holds no entity at the key: the run minted it (a vertex
    /// the sweep put on an edge, a null edge).
    Minted,
    /// The key is the null key, which names no entity: a cell of a
    /// subtract's fused tool material that is several of the tool's
    /// cells, or none.
    NullKey,
    /// The body holds the loop or solid, and its walk to the edges or
    /// faces that name it did not close.
    Unwalked,
    /// The body holds the entity and its table names it not.
    Unnamed,
    /// The key indexes a body the node was building ([`SiteOn::Built`]).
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
    /// The read of a class of faces the judgements glue across members,
    /// before any fold step: `kept`, the member whose face wears the
    /// description read against, and `member`, the member whose cell or
    /// face refused.
    Class {
        /// The member whose face the refusal reads against.
        kept: u32,
        /// The member whose cell or face refused.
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
    /// The fold's body before the step joining member `before`, its
    /// table in the fold's own space.
    Accumulated {
        /// The combine node.
        node: RecipeNodeId,
        /// The member the step joins.
        before: u32,
        /// The fold's table.
        table: &'a NameTable,
        /// The fold's body.
        body: &'a Body<T>,
        /// Every member, in list order.
        members: &'a [FoldMember],
    },
    /// A body the node was building.
    Built,
}

/// One member of a fold, as a refusal's site reads the fold's names back
/// to it.
#[derive(Clone, Copy, Debug)]
pub(crate) struct FoldMember {
    /// What the fold keys its names by: its read, or
    /// [`names::FOLD_KEPT`].
    pub keyed: crate::VarId,
    /// Its read.
    pub read: crate::VarId,
    /// Its place as spelled.
    pub place: u32,
}

impl<T: geom_core::Real> Clone for Side<'_, T> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<T: geom_core::Real> Copy for Side<'_, T> {}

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
pub(crate) fn read<'a, S, T: geom_core::Real>(
    site: Vec<topo::SiteEntry<S>>,
    side: impl Fn(S) -> Side<'a, T>,
) -> Vec<SiteEntry> {
    site.into_iter()
        .flat_map(|e| entries(side(e.side), e.key, e.point))
        .collect()
}

/// [`read`] over a pair's site, `a` and `b` its two operands.
pub(crate) fn of_pair<T: geom_core::Real>(
    error: &topo::BooleanError,
    a: Side<'_, T>,
    b: Side<'_, T>,
) -> Vec<SiteEntry> {
    read(error.site(), |operand| match operand {
        topo::Operand::A => a,
        topo::Operand::B => b,
    })
}

fn entries<T: geom_core::Real>(
    side: Side<'_, T>,
    key: EntityId,
    point: Option<Point3<f64>>,
) -> Vec<SiteEntry> {
    let said = |on, key, why| SiteEntry {
        on,
        cited: SiteName::NotNamed { key, why },
        point,
    };
    match side {
        Side::Built => vec![said(SiteOn::Built, key, NotNamed::Built)],
        Side::Operand {
            at,
            table,
            output,
            body,
        } => {
            let on = SiteOn::Operand(at);
            match named_keys(body, key) {
                Err(why) => vec![said(on, key, why)],
                Ok(keys) => keys
                    .into_iter()
                    .map(|k| {
                        match table.name_of(&EntityRef {
                            body: output,
                            key: k,
                        }) {
                            Some(name) => SiteEntry {
                                on,
                                cited: SiteName::Named(name.clone()),
                                point,
                            },
                            None => said(on, of_key(k), NotNamed::Unnamed),
                        }
                    })
                    .collect(),
            }
        }
        Side::Accumulated {
            node,
            before,
            table,
            body,
            members,
        } => {
            let on = SiteOn::Accumulated { before };
            // A fold name's member cells carry their reads; a read one
            // member alone is read through is that member's place.
            let operand = |keyed: crate::VarId| {
                let mut at = members.iter().filter(|m| m.keyed == keyed);
                let first = at.next();
                SiteOperand {
                    read: first.map_or(keyed, |m| m.read),
                    member: first.filter(|_| at.next().is_none()).map(|m| m.place),
                }
            };
            let keys = match named_keys(body, key) {
                Ok(keys) => keys,
                Err(why) => return vec![said(on, key, why)],
            };
            keys.into_iter()
                .flat_map(|k| {
                    let Some(name) = table.name_of(&EntityRef { body: 0, key: k }) else {
                        return vec![said(on, of_key(k), NotNamed::Unnamed)];
                    };
                    let cells = names::collapse_name(node, name)
                        .ok()
                        .and_then(|collapsed| names::try_member_cells(&collapsed).ok());
                    let Some(cells) = cells else {
                        return vec![said(on, of_key(k), NotNamed::FoldName)];
                    };
                    cells
                        .into_iter()
                        .map(|(keyed, name)| SiteEntry {
                            on: SiteOn::Operand(operand(keyed)),
                            cited: SiteName::Named(name),
                            point,
                        })
                        .collect()
                })
                .collect()
        }
    }
}

/// The named entities `key` is in `body`, or why there are none.
fn named_keys<T: geom_core::Real>(
    body: &Body<T>,
    key: EntityId,
) -> Result<Vec<EntityKey>, NotNamed> {
    let absent = || {
        if is_null(key) {
            NotNamed::NullKey
        } else {
            NotNamed::Minted
        }
    };
    let faces = |faces: &[topo::FaceKey]| faces.iter().map(|&f| EntityKey::Face(f)).collect();
    match key {
        EntityId::Face(f) => body.get_face(f).map(|_| vec![EntityKey::Face(f)]),
        EntityId::Edge(e) => body.get_edge(e).map(|_| vec![EntityKey::Edge(e)]),
        EntityId::Vertex(v) => body.get_vertex(v).map(|_| vec![EntityKey::Vertex(v)]),
        EntityId::HalfEdge(h) => body
            .get_half_edge(h)
            .map(|he| vec![EntityKey::Edge(he.edge)]),
        EntityId::Loop(l) => {
            let Some(lp) = body.get_loop(l) else {
                return Err(absent());
            };
            return match lp.boundary {
                topo::LoopBoundary::Empty { vertex } => Ok(vec![EntityKey::Vertex(vertex)]),
                topo::LoopBoundary::Cycle { first } => {
                    let cycle = body.loop_cycle(first).ok_or(NotNamed::Unwalked)?;
                    let mut edges = Vec::new();
                    for he in cycle {
                        let edge = body.get_half_edge(he).ok_or(NotNamed::Unwalked)?.edge;
                        if !edges.contains(&EntityKey::Edge(edge)) {
                            edges.push(EntityKey::Edge(edge));
                        }
                    }
                    Ok(edges)
                }
            };
        }
        EntityId::Shell(s) => body.get_shell(s).map(|sh| faces(&sh.faces)),
        EntityId::Solid(s) => {
            let Some(solid) = body.get_solid(s) else {
                return Err(absent());
            };
            let mut out = Vec::new();
            for &shell in &solid.shells {
                let shell = body.get_shell(shell).ok_or(NotNamed::Unwalked)?;
                out.extend(shell.faces.iter().map(|&f| EntityKey::Face(f)));
            }
            return Ok(out);
        }
    }
    .ok_or_else(absent)
}

/// Whether `key` is its kind's null key, which names no entity.
fn is_null(key: EntityId) -> bool {
    match key {
        EntityId::Solid(k) => k == topo::SolidKey::default(),
        EntityId::Shell(k) => k == topo::ShellKey::default(),
        EntityId::Face(k) => k == topo::FaceKey::default(),
        EntityId::Loop(k) => k == topo::LoopKey::default(),
        EntityId::HalfEdge(k) => k == topo::HalfEdgeKey::default(),
        EntityId::Edge(k) => k == topo::EdgeKey::default(),
        EntityId::Vertex(k) => k == topo::VertexKey::default(),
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

#[cfg(test)]
mod tests {
    //! Each way a cited key is read, on a real body: by name, said on
    //! the side it lies in, and through the fold's names to member cells.
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;
    use crate::names::{CapEnd, EntityKind, FOLD_A, FOLD_B, RoleSeg};
    use geom_core::Tol;

    fn brick() -> Body<f64> {
        topo::test_support::brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), Tol::witness())
    }

    fn name(kind: EntityKind, node: RecipeNodeId, path: Vec<RoleSeg>) -> StableName {
        StableName { kind, node, path }
    }

    fn cited(e: &SiteEntry) -> (SiteOn, SiteName) {
        (e.on, e.cited.clone())
    }

    /// Member `m`'s start cap, as the fold keys it under `union` on side
    /// `fold`.
    fn folded_cap(union: RecipeNodeId, fold: crate::VarId, m: u64) -> StableName {
        let member = name(
            EntityKind::Face,
            union,
            vec![RoleSeg::From {
                read: crate::VarId::new(1, m),
                of: name(
                    EntityKind::Face,
                    RecipeNodeId::new(0, m),
                    vec![RoleSeg::Cap(CapEnd::Start, crate::RegionRef::Section)],
                )
                .into(),
            }],
        );
        name(
            EntityKind::Face,
            union,
            vec![RoleSeg::From {
                read: fold,
                of: member.into(),
            }],
        )
    }

    /// **An operand's key is its name, or said on the operand**: a
    /// named face by its name; a held face its table does not name
    /// `Unnamed`; the null key `NullKey`; a key the body does not hold
    /// `Minted`; and any key of a body the node was building `Built`.
    #[test]
    fn an_operands_key_is_its_name_or_said_with_why() {
        let body = brick();
        let read = crate::VarId::new(1, 7);
        let mut faces = body.faces().map(|(f, _)| f);
        let (named, unnamed) = (faces.next().unwrap(), faces.next().unwrap());
        let top = name(
            EntityKind::Face,
            RecipeNodeId::new(0, 7),
            vec![RoleSeg::Cap(CapEnd::End, crate::RegionRef::Section)],
        );
        let mut table = NameTable::new();
        table
            .insert(
                top.clone(),
                EntityRef {
                    body: 0,
                    key: EntityKey::Face(named),
                },
            )
            .unwrap();
        // A vertex of a brick built at later slot versions: a key this
        // brick does not hold.
        let past = topo::test_support::brick_with_fresh_keys::<f64>(
            (0.0, 1.0),
            (0.0, 1.0),
            (0.0, 1.0),
            Tol::witness(),
        )
        .vertices()
        .map(|(v, _)| v)
        .next()
        .unwrap();
        assert!(
            body.get_vertex(past).is_none(),
            "the brick holds no such vertex"
        );
        let on = SiteOn::Operand(SiteOperand {
            read,
            member: Some(1),
        });
        let side = Side::of_input(read, 1, &table, &body);
        let one = |key| {
            let got = entries(side, key, None);
            assert_eq!(got.len(), 1, "{key:?}: one entry");
            cited(&got[0])
        };
        assert_eq!(
            one(EntityId::Face(named)),
            (on, SiteName::Named(top)),
            "a named face"
        );
        let said = |key, why| (on, SiteName::NotNamed { key, why });
        assert_eq!(
            one(EntityId::Face(unnamed)),
            said(EntityId::Face(unnamed), NotNamed::Unnamed)
        );
        let null = EntityId::Face(topo::FaceKey::default());
        assert_eq!(one(null), said(null, NotNamed::NullKey));
        assert_eq!(
            one(EntityId::Vertex(past)),
            said(EntityId::Vertex(past), NotNamed::Minted)
        );
        let built = entries(Side::<f64>::Built, EntityId::Face(named), None);
        assert_eq!(
            built.iter().map(cited).collect::<Vec<_>>(),
            [(
                SiteOn::Built,
                SiteName::NotNamed {
                    key: EntityId::Face(named),
                    why: NotNamed::Built
                }
            )],
            "a built body's key"
        );
    }

    /// **The fold's body reads back to member cells, or is said on the
    /// step**: the conventional vertex of a closed seam the fold minted
    /// is the seam's two member faces, each at its member's place (where
    /// `member_cells` used to panic); a fold name no walk reads is said
    /// `FoldName` on the accumulation before the refusing step.
    #[test]
    fn the_folds_key_reads_back_to_member_cells_or_is_said_on_its_step() {
        let union = RecipeNodeId::new(0, 9);
        let body = brick();
        let mut vertices = body.vertices().map(|(v, _)| v);
        let (conventional, unread) = (vertices.next().unwrap(), vertices.next().unwrap());
        let seam = name(
            EntityKind::Edge,
            union,
            vec![RoleSeg::Seam {
                a: folded_cap(union, FOLD_A, 1).into(),
                b: folded_cap(union, FOLD_B, 2).into(),
            }],
        );
        let mut table = NameTable::new();
        for (path, v) in [
            (vec![RoleSeg::ConventionalVertex(seam.into())], conventional),
            (vec![RoleSeg::OutputBody], unread),
        ] {
            table
                .insert(
                    name(EntityKind::Vertex, union, path),
                    EntityRef {
                        body: 0,
                        key: EntityKey::Vertex(v),
                    },
                )
                .unwrap();
        }
        let members = [
            (crate::VarId::new(1, 1), 0),
            (crate::VarId::new(1, 2), 1),
            (crate::VarId::new(1, 3), 2),
        ]
        .map(|(read, place)| FoldMember {
            keyed: read,
            read,
            place,
        });
        let side = Side::Accumulated {
            node: union,
            before: 2,
            table: &table,
            body: &body,
            members: &members,
        };
        let read_back = entries(side, EntityId::Vertex(conventional), None);
        let places: Vec<(SiteOn, EntityKind)> = read_back
            .iter()
            .map(|e| match &e.cited {
                SiteName::Named(n) => (e.on, n.kind),
                other => panic!("the seam's faces are named: {other:?}"),
            })
            .collect();
        assert_eq!(
            places,
            [0, 1].map(|i| (
                SiteOn::Operand(SiteOperand {
                    read: members[i].read,
                    member: Some(members[i].place)
                }),
                EntityKind::Face
            )),
            "member 1's and member 2's faces, at their places"
        );
        let said = entries(side, EntityId::Vertex(unread), None);
        assert_eq!(
            said.iter().map(cited).collect::<Vec<_>>(),
            [(
                SiteOn::Accumulated { before: 2 },
                SiteName::NotNamed {
                    key: EntityId::Vertex(unread),
                    why: NotNamed::FoldName
                }
            )],
            "a fold name no walk reads"
        );
    }
    /// **A graft's refusal is read with its aggregate built and its copy
    /// an operand**: a key the refusal cites on `A` is said `Built`, one
    /// on `B` is the copy's name.
    #[test]
    fn a_grafts_refusal_reads_the_aggregate_as_built_and_the_copy_by_name() {
        let body = brick();
        let read = crate::VarId::new(1, 4);
        let face = body.faces().map(|(f, _)| f).next().unwrap();
        let cap = name(
            EntityKind::Face,
            RecipeNodeId::new(0, 4),
            vec![RoleSeg::Cap(CapEnd::Start, crate::RegionRef::Section)],
        );
        let mut table = NameTable::new();
        table
            .insert(
                cap.clone(),
                EntityRef {
                    body: 0,
                    key: EntityKey::Face(face),
                },
            )
            .unwrap();
        let refused = |operand| {
            let error = topo::BooleanError::FallbackExtentUnsupported {
                operand,
                face,
                what: "an uncertifiable pose",
            };
            match super::super::GraftIn::Graft(Box::new(error))
                .refused(Side::of_input(read, 3, &table, &body))
            {
                crate::eval::NodeErrorKind::Boolean { site, .. } => {
                    assert_eq!(site.at, None, "a graft is no combine's run");
                    site.entries.iter().map(cited).collect::<Vec<_>>()
                }
                other => panic!("a graft's refusal is a boolean's: {other:?}"),
            }
        };
        assert_eq!(
            refused(topo::Operand::A),
            [(
                SiteOn::Built,
                SiteName::NotNamed {
                    key: EntityId::Face(face),
                    why: NotNamed::Built
                }
            )],
            "the aggregate the copy grafts into"
        );
        assert_eq!(
            refused(topo::Operand::B),
            [(
                SiteOn::Operand(SiteOperand {
                    read,
                    member: Some(3)
                }),
                SiteName::Named(cap)
            )],
            "the copy, at its place"
        );
    }
}
