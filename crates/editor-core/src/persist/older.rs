//! **A saved node as an older build spelled it**: what the reading half
//! of the wire accepts beside a node's own spelling, and the document it
//! stands for now.
//!
//! One node has an older spelling: a revolve whose axis was three
//! numbers of the node, a point and a heading in its profile's
//! coordinates. It is the profile's x axis moved by those numbers
//! ([`Pose2Def::Moved`]), the same line, so a document holding one opens
//! to the same solid.
//!
//! The line's variable is minted from the document's own mint, in node
//! order, so a file opens to the same document every time it is read.
//! A save writes the document in this build's spelling.

use std::collections::BTreeMap;

use serde::de::value::MapAccessDeserializer;
use serde::de::{Error as _, IntoDeserializer, MapAccess, Visitor};
use serde::{Deserialize, Deserializer};

use crate::mint::Mint;
use crate::node::{Node, RecipeNodeId};
use crate::operand::Prepended;
use crate::pose2::{Pose2Def, SketchAxis};
use crate::program::ProfileProgram;
use crate::var::{Var, VarId, WrittenDef};

/// A node as a file spells it.
pub(super) enum NodeWire {
    /// In this build's spelling.
    Now(Box<Node<ProfileProgram>>),
    /// A revolve holding its axis as numbers of its own.
    RevolveAboutNumbers {
        profile: VarId,
        through: [VarId; 2],
        heading: VarId,
        angle: VarId,
    },
}

/// A revolve's fields in either spelling: `axis`, or `axis_through` with
/// `axis_heading`.
#[derive(Deserialize)]
#[serde(deny_unknown_fields, expecting = "struct variant Node::Revolve")]
struct RevolveWire {
    profile: VarId,
    axis: Option<VarId>,
    axis_through: Option<[VarId; 2]>,
    axis_heading: Option<VarId>,
    angle: VarId,
}

impl RevolveWire {
    fn read<E: serde::de::Error>(self) -> Result<NodeWire, E> {
        let Self {
            profile,
            axis,
            axis_through,
            axis_heading,
            angle,
        } = self;
        match (axis, axis_through, axis_heading) {
            (Some(axis), None, None) => Ok(NodeWire::Now(Box::new(Node::Revolve {
                profile,
                axis,
                angle,
            }))),
            (None, Some(through), Some(heading)) => Ok(NodeWire::RevolveAboutNumbers {
                profile,
                through,
                heading,
                angle,
            }),
            (None, None, None) => Err(E::missing_field("axis")),
            (None, Some(_), None) => Err(E::missing_field("axis_heading")),
            (None, None, Some(_)) => Err(E::missing_field("axis_through")),
            (Some(_), Some(_), _) => Err(E::unknown_field(
                "axis_through",
                &["profile", "axis", "angle"],
            )),
            (Some(_), None, Some(_)) => Err(E::unknown_field(
                "axis_heading",
                &["profile", "axis", "angle"],
            )),
        }
    }
}

/// One forward pass, no retry (`persist::refusal`'s premise): a map
/// whose first key is `Revolve` is read in either spelling, and anything
/// else is handed whole to the node's own reader.
impl<'de> Deserialize<'de> for NodeWire {
    fn deserialize<D: Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        struct Entry;

        impl<'de> Visitor<'de> for Entry {
            type Value = NodeWire;
            fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.write_str("enum Node")
            }
            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Self::Value, E> {
                Node::deserialize(v.into_deserializer()).map(|node| NodeWire::Now(Box::new(node)))
            }
            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let Some(first) = map.next_key::<String>()? else {
                    return Err(A::Error::invalid_value(
                        serde::de::Unexpected::Map,
                        &"a map with a single key",
                    ));
                };
                if first == "Revolve" {
                    return map.next_value::<RevolveWire>()?.read();
                }
                let rest = Prepended {
                    first: Some(first),
                    rest: map,
                };
                Node::deserialize(MapAccessDeserializer::new(rest))
                    .map(|node| NodeWire::Now(Box::new(node)))
            }
        }

        de.deserialize_any(Entry)
    }
}

/// **The nodes `read` stands for**, each line an older spelling held as
/// numbers minted into `mint` and `vars`.
pub(super) fn nodes(
    read: BTreeMap<RecipeNodeId, NodeWire>,
    mint: &mut Mint,
    vars: &mut BTreeMap<VarId, Var>,
) -> BTreeMap<RecipeNodeId, Node<ProfileProgram>> {
    read.into_iter()
        .map(|(id, node)| {
            let node = match node {
                NodeWire::Now(node) => *node,
                NodeWire::RevolveAboutNumbers {
                    profile,
                    through,
                    heading,
                    angle,
                } => {
                    let line = WrittenDef::Pose2(Pose2Def::moved(SketchAxis::X, through, heading));
                    let axis = mint.declare_anonymous(&line);
                    vars.insert(axis, Var::written(line));
                    Node::Revolve {
                        profile,
                        axis,
                        angle,
                    }
                }
            };
            (id, node)
        })
        .collect()
}
