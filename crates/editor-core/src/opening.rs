//! **What a shell node opens** ([`crate::Node::Shell`]): nothing, or some
//! faces of its body with the mode its walls end in beside them.

use topo::{OpenFaces, Opening, OpeningMode};

use crate::expr::Slot;
use crate::operand::{BodyRead, KeyCount, KeySeat, OperandSlot};

/// **What a shell opens of its body.** The mode is the opening's own
/// ([`topo::Opening`]), so faces opened with no mode cannot be stated, and
/// neither can a closed shell with one.
#[derive(Debug, Clone, PartialEq)]
pub enum ShellOpen<S: Slot = crate::VarId> {
    /// No face: a closed shell of the body read
    /// ([`OperandSlot::Target`]).
    Closed {
        /// The body hollowed.
        target: BodyRead<S>,
    },
    /// The faces one `Faces` read selects ([`OperandSlot::Open`]), whose
    /// body is the one hollowed, and the mode. A `Faces` selection holds at
    /// least one name ([`crate::SelectionCount`]).
    Faces(Opening<S::Read>),
}

impl<S: Slot> ShellOpen<S> {
    /// The body read of a closed shell.
    #[must_use]
    pub fn target(&self) -> Option<&BodyRead<S>> {
        match self {
            Self::Closed { target } => Some(target),
            Self::Faces(_) => None,
        }
    }

    /// The faces opened, and the mode.
    #[must_use]
    pub fn opening(&self) -> Option<&Opening<S::Read>> {
        match self {
            Self::Closed { .. } => None,
            Self::Faces(opening) => Some(opening),
        }
    }

    /// This in another slot form: the reads by `read`, each count by `f` and
    /// the index that it is of by `keys`.
    ///
    /// # Errors
    ///
    /// The first refusal of `read`, `f` or `keys`.
    pub fn try_map<S2: Slot, E>(
        &self,
        f: &mut impl FnMut(&S) -> Result<S2, E>,
        read: &mut impl FnMut(OperandSlot, &S::Read) -> Result<S2::Read, E>,
        keys: &mut impl FnMut(KeySeat, &S2::Read, &[KeyCount<S>]) -> Result<Vec<S2::Index>, E>,
    ) -> Result<ShellOpen<S2>, E> {
        Ok(match self {
            Self::Closed { target } => ShellOpen::Closed {
                target: target.try_map(OperandSlot::Target, f, read, keys)?,
            },
            Self::Faces(Opening { faces, mode }) => ShellOpen::Faces(Opening {
                faces: read(OperandSlot::Open, faces)?,
                mode: *mode,
            }),
        })
    }
}

impl ShellOpen<crate::Formula> {
    /// The body `target` reads, closed, or with the faces `open` names in
    /// it opened: what [`crate::Node::shell`] writes.
    #[must_use]
    pub fn authored(
        target: impl Into<BodyRead<crate::Formula>>,
        open: Option<Opening<OpenFaces<crate::StableName>>>,
    ) -> Self {
        match open {
            None => Self::Closed {
                target: target.into(),
            },
            Some(Opening { faces, mode }) => Self::Faces(Opening {
                faces: crate::Operand::select(
                    target,
                    crate::var::Select::canonical(crate::VarKind::Faces, faces.into_vec()),
                ),
                mode,
            }),
        }
    }
}

/// The mode as a file holds it: its [`token`].
struct Mode(OpeningMode);

/// **What a file writes for `mode`.** The format's own, apart from the word
/// that a sentence or a panel says it by ([`OpeningMode::word`]), which may
/// be put another way with no file changing.
const fn token(mode: OpeningMode) -> &'static str {
    match mode {
        OpeningMode::Flat => "flat",
        OpeningMode::Square => "square",
        OpeningMode::Mitred => "mitred",
    }
}

impl serde::Serialize for Mode {
    fn serialize<Z: serde::Serializer>(&self, serializer: Z) -> Result<Z::Ok, Z::Error> {
        serializer.serialize_str(token(self.0))
    }
}

impl<'de> serde::Deserialize<'de> for Mode {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let found = <String as serde::Deserialize>::deserialize(deserializer)?;
        let mode = OpeningMode::ALL
            .into_iter()
            .find(|&mode| token(mode) == found);
        mode.map(Self).ok_or_else(|| {
            let modes = OpeningMode::ALL.map(token).join(", ");
            serde::de::Error::custom(format!(
                "no shell's walls end \"{found}\": the mode is one of {modes}"
            ))
        })
    }
}

/// [`ShellOpen`] as a file holds it.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
#[serde(rename = "ShellOpen", bound(serialize = "", deserialize = ""))]
enum Wire<S: Slot> {
    Closed {
        target: BodyRead<S>,
    },
    Faces {
        faces: S::Read,
        /// Absent only on the way in, where it refuses in this module's
        /// words.
        mode: Option<Mode>,
    },
}

/// What the author of a file with no mode in it is told to write. Such a
/// file holds a closed shell as the read of a selection of no names, which
/// no selection is, so its entry goes as well.
fn no_mode(faces: &dyn core::fmt::Display) -> String {
    format!(
        "a shell that opens faces says how its walls end beside them, and this one does not. \
         Every shell saved without saying so ends flat, so write \
         \"open\": {{\"Faces\": {{\"faces\": {faces}, \"mode\": \"{flat}\"}}}}. Where the entry \
         {faces} of \"vars\" holds no \"names\", the shell is closed: write \
         \"open\": {{\"Closed\": {{\"target\": …}}}} with the \"body\" of that entry, and \
         delete the entry",
        flat = token(OpeningMode::Flat)
    )
}

impl<S: Slot> serde::Serialize for ShellOpen<S> {
    fn serialize<Z: serde::Serializer>(&self, serializer: Z) -> Result<Z::Ok, Z::Error> {
        match self.clone() {
            Self::Closed { target } => Wire::<S>::Closed { target },
            Self::Faces(Opening { faces, mode }) => Wire::Faces {
                faces,
                mode: Some(Mode(mode)),
            },
        }
        .serialize(serializer)
    }
}

impl<'de, S: Slot> serde::Deserialize<'de> for ShellOpen<S> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Read<S>(core::marker::PhantomData<S>);
        impl<'de, S: Slot> serde::de::Visitor<'de> for Read<S> {
            type Value = ShellOpen<S>;

            fn expecting(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
                f.write_str("the faces a shell opens and its mode, or the body of a closed one")
            }

            /// The bare read of the faces, which says no mode.
            fn visit_str<E: serde::de::Error>(self, faces: &str) -> Result<Self::Value, E> {
                Err(E::custom(no_mode(&format_args!("\"{faces}\""))))
            }

            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                map: A,
            ) -> Result<Self::Value, A::Error> {
                let map = serde::de::value::MapAccessDeserializer::new(map);
                match serde::Deserialize::deserialize(map)? {
                    Wire::Closed { target } => Ok(ShellOpen::Closed { target }),
                    Wire::Faces {
                        faces,
                        mode: Some(Mode(mode)),
                    } => Ok(ShellOpen::Faces(Opening { faces, mode })),
                    Wire::Faces { mode: None, .. } => Err(serde::de::Error::custom(no_mode(&"…"))),
                }
            }
        }
        deserializer.deserialize_any(Read(core::marker::PhantomData))
    }
}
