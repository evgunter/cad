//! `MetaValue` — the format's own self-describing value tree (M4 PR 6
//! spec D7, Ev's #92 ask banked at the schema-v1 freeze).
//!
//! The appearance record carries `metadata: BTreeMap<String,
//! MetaValue>`; the kernel NEVER interprets it (black-box for
//! GUI/tooling), and any loader round-trips unknown metadata
//! structurally — pass-through interop. That is exactly why the tree
//! is the format's own vocabulary (null/bool/int/float/string/bytes/
//! list/map) and not a generic `M` parameter or a dyn registry: serde
//! needs the concrete type at decode time, so either of those would
//! make one tool's types part of the file format.
//!
//! Producer ergonomics are serde-native (D7 as RULED 2026-07-25,
//! superseding the earlier bytes ruling): a producer type derives
//! `Serialize`/`Deserialize` and converts at the store boundary with
//! [`to_value`]/[`from_value`] — typed where the type is known, erased
//! at the format boundary. Producer convention REQUIRED (enforced at
//! the edit door, [`MetaValue::require_versioned`]): each stored value
//! is a map carrying a `"v": <integer>` version field (the
//! `WitnessDatum.schema` discipline); typed views live in the layer
//! owning the key namespace.
//!
//! Equality is STRUCTURAL on the canonical tree ([`PartialEq`] below
//! compares floats BY BITS — F3 `bit_eq`); floats obey D2 (persisted
//! Ryu-canonical; NaN/inf refused at the doors, `-0.0` is data);
//! `BTreeMap` gives canonical key order.
//!
//! **A value nests at most [`MAX_NESTING`] levels**, and the bound is
//! the type's own: a list or a map is built only through
//! [`MetaValue::list`] and [`MetaValue::map`] (or [`to_value`], or a
//! deserializer), each of which refuses past it with
//! [`MetaError::NestedTooDeep`]. So every walk over a value that
//! recurses once per level, the derived ones and `Drop` included, fits
//! the smallest stack a door runs on, and the load door reads a body as
//! deep as a value at the bound saves (`persist::nesting`).

mod de;
mod ser;

pub use de::from_value;
pub use ser::to_value;

use std::collections::BTreeMap;

/// **How deep a [`MetaValue`] may nest**: the longest chain of values
/// from the root to a leaf, both ends included (a leaf, or an empty list
/// or map, is 1). Every door that builds a list or a map refuses past it
/// ([`MetaError::NestedTooDeep`]).
///
/// Equal to the expression bound ([`crate::expr::MAX_NESTING`]), not
/// tied to it: either may move alone, since the load door reads one
/// level past the deeper of the two (`persist::nesting::BODY_NESTING`).
pub const MAX_NESTING: usize = 128;

/// **How deep a producer may nest**, in the nested `serialize` calls
/// [`to_value`] reads it through or the `deserialize` calls
/// [`from_value`] answers, the root's included: a list, a map, an
/// option and a newtype each count one, so a producer wraps each level
/// of a value in up to three options or newtypes and still reaches
/// [`MAX_NESTING`]. Past it both refuse
/// ([`MetaError::ProducerTooDeep`]) before the producer reads deeper,
/// however little of it the value holds.
pub const MAX_PRODUCER_NESTING: usize = 4 * MAX_NESTING;

const _: () = assert!(
    MAX_NESTING <= u8::MAX as usize,
    "a value's nesting is stored in one byte"
);

/// The children of a list or a map, with how deep the value holding
/// them nests. Built only by `Nested::over`, which refuses past
/// [`MAX_NESTING`] and which [`MetaValue::list`], [`MetaValue::map`] and
/// the deserializer each build through, so the nesting it carries is
/// never above the bound. Read the children through `Deref`.
#[derive(Clone)]
pub struct Nested<C> {
    children: C,
    /// The holding value's nesting, itself included.
    nesting: u8,
}

/// A list's items.
pub type MetaList = Nested<Vec<MetaValue>>;

/// A map's entries.
pub type MetaMap = Nested<BTreeMap<String, MetaValue>>;

impl<C> Nested<C> {
    /// `children` one level below their holder, whose deepest child
    /// nests `below` levels; refused past [`MAX_NESTING`].
    fn over(children: C, below: usize) -> Result<Self, TooDeep> {
        match u8::try_from(below + 1) {
            Ok(nesting) if usize::from(nesting) <= MAX_NESTING => Ok(Self { children, nesting }),
            _ => Err(TooDeep(MAX_NESTING)),
        }
    }
}

/// The deepest nesting among `values`, 0 when there are none.
fn deepest<'a>(values: impl Iterator<Item = &'a MetaValue>) -> usize {
    values.map(MetaValue::nesting).max().unwrap_or(0)
}

impl<C> core::ops::Deref for Nested<C> {
    type Target = C;
    fn deref(&self) -> &C {
        &self.children
    }
}

/// The children alone: the nesting is a function of them.
impl<C: core::fmt::Debug> core::fmt::Debug for Nested<C> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let Self {
            children,
            nesting: _,
        } = self;
        children.fmt(f)
    }
}

/// The children alone: the nesting is a function of them.
impl<C: PartialEq> PartialEq for Nested<C> {
    fn eq(&self, other: &Self) -> bool {
        let Self {
            children,
            nesting: _,
        } = self;
        *children == other.children
    }
}

impl<C: serde::Serialize> serde::Serialize for Nested<C> {
    fn serialize<S: serde::Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        self.children.serialize(ser)
    }
}

thread_local! {
    /// How many lists and maps the reader on this thread is inside.
    static INSIDE: core::cell::Cell<usize> = const { core::cell::Cell::new(0) };
}

/// A list or a map `read` reads, refused before its children are read
/// when it would sit past [`MAX_NESTING`] (counted by
/// `persist::nesting::descend`, the expression reader's guard), and
/// after, when they nest it past. The refusal is the problem alone: the
/// door reading it states its own recourse.
///
/// Unlike the expression reader's, it records no typed refusal
/// (`persist::refusal`): the load door has an arm to carry a
/// `DimensionError` and none for a metadata value's, so this one
/// reaches it as `PersistError::Unreadable` prose.
fn read_nested<'de, D, C>(
    de: D,
    read: impl FnOnce(D) -> Result<C, D::Error>,
    below: impl FnOnce(&C) -> usize,
) -> Result<Nested<C>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    use serde::de::Error as _;
    let Some(_level) = crate::persist::nesting::descend(&INSIDE, MAX_NESTING) else {
        return Err(D::Error::custom(TooDeep(MAX_NESTING)));
    };
    let children = read(de)?;
    let below = below(&children);
    Nested::over(children, below).map_err(D::Error::custom)
}

impl<'de> serde::Deserialize<'de> for MetaList {
    fn deserialize<D: serde::Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        read_nested(de, Vec::<MetaValue>::deserialize, |items| {
            deepest(items.iter())
        })
    }
}

impl<'de> serde::Deserialize<'de> for MetaMap {
    /// Refuses a repeated key (`persist::strict`) as well as the bound.
    fn deserialize<D: serde::Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        read_nested(
            de,
            |de| crate::persist::strict::strict_map(de, "metadata map"),
            |entries: &BTreeMap<String, MetaValue>| deepest(entries.values()),
        )
    }
}

/// The self-describing metadata value tree (spec D7). See the module
/// docs for the contract; construct a leaf directly, a list or a map
/// through [`MetaValue::list`] and [`MetaValue::map`], or the whole
/// tree via [`to_value`].
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum MetaValue {
    /// Absence-as-data.
    Null,
    /// A boolean.
    Bool(bool),
    /// An exact integer, in the range of `i64` and `u64` together.
    Int(MetaInt),
    /// A float (D2 semantics: bit-exact, `-0.0` preserved; NaN/inf
    /// refused at the edit and persist doors — see
    /// [`MetaValue::first_non_finite`]).
    Float(f64),
    /// A UTF-8 string.
    Str(String),
    /// Opaque bytes; persists as a hex string.
    Bytes(#[serde(with = "crate::persist::hexbytes")] Vec<u8>),
    /// An ordered list.
    List(MetaList),
    /// A string-keyed map (canonical key order by construction;
    /// duplicate keys refuse typed on load — no silent last-wins).
    Map(MetaMap),
}

impl PartialEq for MetaValue {
    /// Structural equality on the canonical tree; floats compare BY
    /// BITS (`0.0 ≠ -0.0` — F3 `bit_eq`, spec D7).
    fn eq(&self, other: &Self) -> bool {
        use MetaValue::*;
        match (self, other) {
            (Null, Null) => true,
            (Bool(a), Bool(b)) => a == b,
            (Int(a), Int(b)) => a == b,
            (Float(a), Float(b)) => a.to_bits() == b.to_bits(),
            (Str(a), Str(b)) => a == b,
            (Bytes(a), Bytes(b)) => a == b,
            (List(a), List(b)) => a == b,
            (Map(a), Map(b)) => a == b,
            // Different variants are unequal — spelled over the whole
            // vocabulary rather than swept up by a catch-all, so a
            // value kind added to `MetaValue` must be given its own
            // arm above instead of silently comparing unequal to
            // itself, which would break the reflexivity `Eq` below
            // promises.
            (Null | Bool(_) | Int(_) | Float(_) | Str(_) | Bytes(_) | List(_) | Map(_), _) => false,
        }
    }
}

/// Bit-equality on floats is a true equivalence (NaN never compares —
/// by bits a NaN equals itself), so `Eq` holds.
impl Eq for MetaValue {}

impl MetaValue {
    /// A list of `items`.
    ///
    /// # Errors
    ///
    /// [`MetaError::NestedTooDeep`] when the list would nest past
    /// [`MAX_NESTING`].
    pub fn list(items: Vec<MetaValue>) -> Result<Self, MetaError> {
        let below = deepest(items.iter());
        Nested::over(items, below)
            .map(Self::List)
            .map_err(TooDeep::refusal)
    }

    /// A map of `entries`.
    ///
    /// # Errors
    ///
    /// [`MetaError::NestedTooDeep`] when the map would nest past
    /// [`MAX_NESTING`].
    pub fn map(entries: BTreeMap<String, MetaValue>) -> Result<Self, MetaError> {
        let below = deepest(entries.values());
        Nested::over(entries, below)
            .map(Self::Map)
            .map_err(TooDeep::refusal)
    }

    /// How many levels the value nests, itself included (a leaf is 1);
    /// never above [`MAX_NESTING`].
    #[must_use]
    pub fn nesting(&self) -> usize {
        match self {
            Self::List(Nested { nesting, .. }) | Self::Map(Nested { nesting, .. }) => {
                usize::from(*nesting)
            }
            Self::Null
            | Self::Bool(_)
            | Self::Int(_)
            | Self::Float(_)
            | Self::Str(_)
            | Self::Bytes(_) => 1,
        }
    }

    /// The path (dot/index notation from the value root) of the first
    /// non-finite float in the tree, or `None` when every float is
    /// finite — the D2 refusal door's diagnostic.
    pub fn first_non_finite(&self) -> Option<String> {
        fn walk(v: &MetaValue, path: &mut String) -> bool {
            match v {
                MetaValue::Float(f) => !f.is_finite(),
                MetaValue::List(items) => items.iter().enumerate().any(|(i, item)| {
                    let mark = path.len();
                    path.push_str(&format!("[{i}]"));
                    walk(item, path) || {
                        path.truncate(mark);
                        false
                    }
                }),
                MetaValue::Map(entries) => entries.iter().any(|(k, item)| {
                    let mark = path.len();
                    path.push_str(&format!(".{k}"));
                    walk(item, path) || {
                        path.truncate(mark);
                        false
                    }
                }),
                // The leaves that carry no float and nest no value.
                // Spelled out rather than swept up: a value kind
                // added to `MetaValue` that carries a float, or
                // nests values that might, would otherwise be
                // walked past and the D2 refusal door would admit
                // the non-finite it exists to refuse.
                MetaValue::Null
                | MetaValue::Bool(_)
                | MetaValue::Int(_)
                | MetaValue::Str(_)
                | MetaValue::Bytes(_) => false,
            }
        }
        let mut path = String::from("$");
        walk(self, &mut path).then_some(path)
    }

    /// Enforces the D7 producer convention at the store boundary: the
    /// stored value must be a map carrying an integer `"v"` field.
    /// Structural enforcement only — the kernel checks the SHAPE and
    /// never reads the version's meaning.
    pub fn require_versioned(&self) -> Result<(), MetaVersionError> {
        let MetaValue::Map(entries) = self else {
            return Err(MetaVersionError::NotAMap);
        };
        match entries.get("v") {
            Some(MetaValue::Int(_)) => Ok(()),
            Some(_) => Err(MetaVersionError::VersionNotInt),
            None => Err(MetaVersionError::MissingVersion),
        }
    }
}

/// **An integer a [`MetaValue`] holds**: any value of `i64` or of `u64`,
/// so every integer a 64-bit field serializes — a minted id included,
/// half of which sit above `i64::MAX` — becomes metadata exactly. The
/// range is the union of the two and no wider: it is what a JSON reader
/// with 64-bit integers holds (`serde_json`'s `u64` or `i64`), so such a
/// reader of a saved file reads every value exactly. One number has one
/// value, whichever type it came from, so equality is numeric.
/// It persists as the bare integer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MetaInt(Spelled);

/// A [`MetaInt`] as the `u64` it is when non-negative, else as the
/// negative `i64` — the type `serde_json` visits the same number with,
/// so a reader that takes only one of `u64` or `i64` reads it back from
/// [`from_value`] as it does from the saved text. Variant order is
/// numeric order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Spelled {
    /// Below zero.
    Negative(i64),
    NonNegative(u64),
}

impl MetaInt {
    /// The value as an `i64`, `None` above `i64::MAX`.
    #[must_use]
    pub fn as_i64(self) -> Option<i64> {
        match self.0 {
            Spelled::Negative(v) => Some(v),
            Spelled::NonNegative(v) => i64::try_from(v).ok(),
        }
    }

    /// The value as a `u64`, `None` below zero.
    #[must_use]
    pub fn as_u64(self) -> Option<u64> {
        match self.0 {
            Spelled::Negative(_) => None,
            Spelled::NonNegative(v) => Some(v),
        }
    }

    /// The value as an `i128`, which holds every value.
    #[must_use]
    pub fn as_i128(self) -> i128 {
        match self.0 {
            Spelled::Negative(v) => v.into(),
            Spelled::NonNegative(v) => v.into(),
        }
    }

    fn spelled(self) -> Spelled {
        self.0
    }
}

impl From<i64> for MetaInt {
    fn from(v: i64) -> Self {
        Self(u64::try_from(v).map_or(Spelled::Negative(v), Spelled::NonNegative))
    }
}

impl From<u64> for MetaInt {
    fn from(v: u64) -> Self {
        Self(Spelled::NonNegative(v))
    }
}

macro_rules! meta_int_from {
    ($wide:ty: $($t:ty),*) => {$(
        impl From<$t> for MetaInt {
            fn from(v: $t) -> Self {
                Self::from(<$wide>::from(v))
            }
        }
    )*};
}
meta_int_from!(i64: i8, i16, i32);
meta_int_from!(u64: u8, u16, u32);

impl TryFrom<i128> for MetaInt {
    type Error = MetaError;
    /// [`MetaError::IntOutOfRange`] outside `i64::MIN..=u64::MAX`.
    fn try_from(v: i128) -> Result<Self, MetaError> {
        match (u64::try_from(v), i64::try_from(v)) {
            (Ok(u), _) => Ok(u.into()),
            (Err(_), Ok(i)) => Ok(i.into()),
            (Err(_), Err(_)) => Err(MetaError::IntOutOfRange),
        }
    }
}

impl TryFrom<u128> for MetaInt {
    type Error = MetaError;
    /// [`MetaError::IntOutOfRange`] above `u64::MAX`.
    fn try_from(v: u128) -> Result<Self, MetaError> {
        u64::try_from(v)
            .map(Self::from)
            .map_err(|_| MetaError::IntOutOfRange)
    }
}

impl std::fmt::Display for MetaInt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.0 {
            Spelled::Negative(v) => v.fmt(f),
            Spelled::NonNegative(v) => v.fmt(f),
        }
    }
}

impl serde::Serialize for MetaInt {
    fn serialize<S: serde::Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        match self.0 {
            Spelled::Negative(v) => ser.serialize_i64(v),
            Spelled::NonNegative(v) => ser.serialize_u64(v),
        }
    }
}

impl<'de> serde::Deserialize<'de> for MetaInt {
    fn deserialize<D: serde::Deserializer<'de>>(de: D) -> Result<Self, D::Error> {
        struct Visit;
        impl serde::de::Visitor<'_> for Visit {
            type Value = MetaInt;
            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("an integer in the range of i64 or u64")
            }
            fn visit_i64<E: serde::de::Error>(self, v: i64) -> Result<MetaInt, E> {
                Ok(v.into())
            }
            fn visit_u64<E: serde::de::Error>(self, v: u64) -> Result<MetaInt, E> {
                Ok(v.into())
            }
            /// `serde_json` reads an integer past both ends as a float,
            /// so an integral float out of range is refused for its
            /// range; any other float is not an integer. The range is
            /// open at `i64::MIN` because the integer just below it
            /// rounds to it as a float.
            fn visit_f64<E: serde::de::Error>(self, v: f64) -> Result<MetaInt, E> {
                let inside = v > -(2f64.powi(63)) && v < 2f64.powi(64);
                if v.trunc() == v && !inside {
                    Err(E::custom(MetaError::IntOutOfRange))
                } else {
                    Err(E::invalid_type(serde::de::Unexpected::Float(v), &self))
                }
            }
        }
        de.deserialize_any(Visit)
    }
}

/// Typed refusal of the D7 producer convention (`"v"` field).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MetaVersionError {
    /// The stored value is not a map.
    NotAMap,
    /// The map has no `"v"` entry.
    MissingVersion,
    /// The `"v"` entry is not an integer.
    VersionNotInt,
}

impl std::fmt::Display for MetaVersionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotAMap => f.write_str("the stored value is not a map"),
            Self::MissingVersion => f.write_str("the map has no \"v\" entry"),
            Self::VersionNotInt => f.write_str("the \"v\" entry is not an integer"),
        }
    }
}

impl std::error::Error for MetaVersionError {}

/// Typed refusal of a door that builds or reads a [`MetaValue`]: the
/// constructors ([`MetaValue::list`], [`MetaValue::map`]) and the
/// producer boundary ([`to_value`], [`from_value`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MetaError {
    /// The producer value serialized an integer outside the range of
    /// `i64` and `u64` together (a wide `i128` or `u128`) — see
    /// [`MetaInt`].
    IntOutOfRange,
    /// The producer value contained a non-finite float (D2: NaN/inf
    /// refused at the boundary, never stored).
    NonFinite,
    /// A map key was not a string — `Map` keys are strings.
    NonStringKey,
    /// A producer map serialized the same key twice — refused (the
    /// erased tree is canonical; silent last-wins would drop data).
    DuplicateKey(String),
    /// The value would nest deeper than a value may
    /// ([`MAX_NESTING`]).
    NestedTooDeep {
        /// The deepest a value may nest, in levels.
        bound: usize,
    },
    /// A producer type's `Serialize` ([`to_value`]) or `Deserialize`
    /// ([`from_value`]) nests deeper than [`MAX_PRODUCER_NESTING`]
    /// nested calls, counting its options and newtypes as well as its
    /// lists and maps, or never ends, however shallow the value it
    /// writes or reads (a leaf, it may be). [`Self::NestedTooDeep`] is
    /// the value's own depth.
    ProducerTooDeep {
        /// The deepest a producer may nest, in nested calls.
        bound: usize,
    },
    /// A serde-reported error (producer `Serialize`/`Deserialize`
    /// impls surface their own messages here).
    Message(String),
}

impl std::fmt::Display for MetaError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::IntOutOfRange => write!(
                f,
                "integer outside the range of i64 and u64 refused at the metadata boundary"
            ),
            Self::NonFinite => write!(f, "non-finite float refused at the metadata boundary"),
            Self::NonStringKey => write!(f, "non-string map key refused at the metadata boundary"),
            Self::DuplicateKey(k) => {
                write!(
                    f,
                    "duplicate map key {k} refused at the metadata boundary",
                    k = geom_core::prose::Quoted(k)
                )
            }
            Self::NestedTooDeep { bound } => write!(
                f,
                "{}. Recourse: store it flatter, keeping a deep part as a string or as bytes",
                TooDeep(*bound)
            ),
            Self::ProducerTooDeep { bound } => write!(
                f,
                "converting a Rust value to or from metadata took more than {bound} nested \
                 serde calls (each list, map, option and newtype is one), so its type reads or \
                 writes itself deeper than that, or without end. Recourse: change the type's \
                 Serialize or Deserialize impl so it ends sooner, wrapping each level in fewer \
                 options or newtypes, or keeping a deep part as a string or as bytes"
            ),
            Self::Message(m) => write!(f, "{m}"),
        }
    }
}

impl std::error::Error for MetaError {}

/// [`MetaError::NestedTooDeep`]'s problem without its recourse: what the
/// load door reads, which states a recourse of its own.
struct TooDeep(usize);

impl TooDeep {
    /// The refusal a constructor answers with: the problem and its
    /// recourse.
    fn refusal(self) -> MetaError {
        MetaError::NestedTooDeep { bound: self.0 }
    }
}

impl std::fmt::Display for TooDeep {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "the metadata value nests deeper than {} levels of lists and maps",
            self.0
        )
    }
}

impl serde::ser::Error for MetaError {
    fn custom<T: std::fmt::Display>(msg: T) -> Self {
        Self::Message(msg.to_string())
    }
}

impl serde::de::Error for MetaError {
    fn custom<T: std::fmt::Display>(msg: T) -> Self {
        Self::Message(msg.to_string())
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;

    /// A stand-in GUI/tooling producer type (D7's serde-native
    /// ergonomics): derives Serialize/Deserialize, converts at the
    /// store boundary, carries its own "v".
    #[derive(Debug, PartialEq, serde::Serialize, serde::Deserialize)]
    struct Annotation {
        v: i64,
        label: String,
        offset: [f64; 2],
        pinned: bool,
        color: Option<u8>,
        #[serde(with = "serde_bytes_shim")]
        raw: Vec<u8>,
    }

    /// Minimal serialize_bytes shim (serde derives Vec<u8> as a seq;
    /// the BYTES path needs an explicit call — same as serde_bytes).
    mod serde_bytes_shim {
        pub(super) fn serialize<S: serde::Serializer>(b: &[u8], s: S) -> Result<S::Ok, S::Error> {
            s.serialize_bytes(b)
        }
        pub(super) fn deserialize<'de, D: serde::Deserializer<'de>>(
            d: D,
        ) -> Result<Vec<u8>, D::Error> {
            struct V;
            impl serde::de::Visitor<'_> for V {
                type Value = Vec<u8>;
                fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
                    f.write_str("bytes")
                }
                fn visit_bytes<E>(self, v: &[u8]) -> Result<Vec<u8>, E> {
                    Ok(v.to_vec())
                }
            }
            d.deserialize_bytes(V)
        }
    }

    fn ann() -> Annotation {
        Annotation {
            v: 3,
            label: "hole ⌀".into(),
            offset: [-0.0, 1.5e-300],
            pinned: true,
            color: None,
            raw: vec![0, 255, 7],
        }
    }

    #[test]
    fn producer_round_trips_through_the_erased_tree() {
        let tree = to_value(&ann()).expect("to_value");
        // The erased shape is the canonical vocabulary: a Map with
        // exact ints, bit-exact floats, real Bytes, Null for None.
        let MetaValue::Map(m) = &tree else {
            panic!("struct erases to Map")
        };
        assert_eq!(m["v"], MetaValue::Int(3.into()));
        assert_eq!(m["color"], MetaValue::Null);
        assert_eq!(m["raw"], MetaValue::Bytes(vec![0, 255, 7]));
        let MetaValue::List(off) = &m["offset"] else {
            panic!("array erases to List")
        };
        assert_eq!(off[0], MetaValue::Float(-0.0)); // bit-eq: sign kept
        tree.require_versioned().expect("carries v");
        let back: Annotation = from_value(&tree).expect("from_value");
        assert_eq!(back, ann());
    }

    #[test]
    fn boundary_refusals_are_typed() {
        assert_eq!(to_value(&f64::NAN), Err(MetaError::NonFinite));
        assert_eq!(to_value(&u128::MAX), Err(MetaError::IntOutOfRange));
        assert_eq!(to_value(&i128::MIN), Err(MetaError::IntOutOfRange));
        let int_keys: std::collections::BTreeMap<u32, u32> = [(1, 2)].into();
        assert_eq!(to_value(&int_keys), Err(MetaError::NonStringKey));
        // Duplicate producer map keys refuse (save/load symmetry at
        // the producer boundary — from_value's tree cannot even
        // represent a duplicate).
        let dup_keys: Vec<(&str, u8)> = vec![("k", 1), ("k", 2)];
        struct AsMap(Vec<(&'static str, u8)>);
        impl serde::Serialize for AsMap {
            fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
                use serde::ser::SerializeMap as _;
                let mut m = s.serialize_map(Some(self.0.len()))?;
                for (k, v) in &self.0 {
                    m.serialize_entry(k, v)?;
                }
                m.end()
            }
        }
        let dup_keys = AsMap(dup_keys);
        assert_eq!(
            to_value(&dup_keys),
            Err(MetaError::DuplicateKey("k".into()))
        );
        assert!(MetaValue::Int(1.into()).require_versioned().is_err());
        assert!(
            MetaValue::map([("v".to_owned(), MetaValue::Str("x".into()))].into())
                .unwrap()
                .require_versioned()
                .is_err()
        );
    }

    /// The integers at each end of `i64` and `u64` and either side of
    /// where they meet are metadata, through the producer boundary and
    /// through the persisted text, which spells each as its bare
    /// number; one past either end is refused at both, on load for its
    /// range, and a float on load as not an integer.
    #[test]
    fn every_i64_and_u64_is_metadata_and_nothing_past_them() {
        let ends: [(i128, &str); 6] = [
            (i64::MIN.into(), "-9223372036854775808"),
            (-1, "-1"),
            (0, "0"),
            (i64::MAX.into(), "9223372036854775807"),
            (i128::from(i64::MAX) + 1, "9223372036854775808"),
            (u64::MAX.into(), "18446744073709551615"),
        ];
        for (n, text) in ends {
            let int = MetaInt::try_from(n).expect("in range");
            assert_eq!(int.as_i128(), n, "{n} is held as itself");
            let tree = to_value(&n).expect("to_value");
            assert_eq!(tree, MetaValue::Int(int), "{n} erases to Int");
            assert_eq!(from_value::<i128>(&tree), Ok(n), "{n} comes back");
            let json = serde_json::to_string(&tree).expect("persists");
            assert_eq!(json, format!("{{\"Int\":{text}}}"), "{n} persists bare");
            let back: MetaValue = serde_json::from_str(&json).expect("reads back");
            assert_eq!(back, tree, "{n} reads back as itself");
        }
        assert_eq!(
            from_value::<u64>(&to_value(&u64::MAX).unwrap()),
            Ok(u64::MAX),
            "a u64 above i64::MAX comes back as a u64"
        );
        assert!(
            from_value::<i64>(&to_value(&u64::MAX).unwrap()).is_err(),
            "and is refused as an i64"
        );
        for past in [i128::from(i64::MIN) - 1, i128::from(u64::MAX) + 1] {
            assert_eq!(MetaInt::try_from(past), Err(MetaError::IntOutOfRange));
            assert_eq!(to_value(&past), Err(MetaError::IntOutOfRange));
            let json = format!("{{\"Int\":{past}}}");
            let refusal = serde_json::from_str::<MetaValue>(&json)
                .expect_err("one past the range is refused on load")
                .to_string();
            assert!(
                refusal.contains(&MetaError::IntOutOfRange.to_string()),
                "{past} is refused on load for its range: {refusal}"
            );
        }
        for not_int in ["5.5", "5.0", "-0", "1e3"] {
            let json = format!("{{\"Int\":{not_int}}}");
            let refusal = serde_json::from_str::<MetaValue>(&json)
                .expect_err("a float is not an integer")
                .to_string();
            assert!(
                refusal.starts_with("invalid type: floating point"),
                "{not_int} is refused as not an integer: {refusal}"
            );
        }
    }

    #[test]
    fn enums_erase_with_external_tags_and_come_back() {
        #[derive(Debug, PartialEq, serde::Serialize, serde::Deserialize)]
        enum Marker {
            Plain,
            At(f64),
            Rect { w: f64, h: f64 },
        }
        for m in [
            Marker::Plain,
            Marker::At(2.5),
            Marker::Rect { w: 1.0, h: -0.0 },
        ] {
            let tree = to_value(&m).expect("to_value");
            let back: Marker = from_value(&tree).expect("from_value");
            assert_eq!(back, m);
        }
        assert_eq!(
            to_value(&Marker::Plain).unwrap(),
            MetaValue::Str("Plain".into())
        );
    }

    #[test]
    fn first_non_finite_names_the_path() {
        let inner =
            MetaValue::map([("b".to_owned(), MetaValue::Float(f64::INFINITY))].into()).unwrap();
        let list = MetaValue::list(vec![MetaValue::Float(1.0), inner]).unwrap();
        let tree = MetaValue::map([("a".to_owned(), list)].into()).unwrap();
        assert_eq!(tree.first_non_finite().as_deref(), Some("$.a[1].b"));
        assert_eq!(MetaValue::Float(1.0).first_non_finite(), None);
    }
}
