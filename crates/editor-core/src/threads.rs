//! **Threads by their standard's sizes** (DESIGN `[variables.threads]`):
//! a table of them that a document holds as a variable's value, and a
//! size, which is one of its rows by name or a diameter and a pitch
//! written out.
//!
//! The table's numbers stand in the table alone. A size holds the name of
//! a row and none of its lengths, and a formula reads a length of the
//! size (`size.pitch`), so an edit of the size, or of the row that it
//! names, moves everything that follows from it.
//!
//! Every thread here is ISO metric: its flanks stand at 60 degrees to
//! each other.

use quantity::WrittenLength;

use crate::expr::{Dimension, DimensionError, Expr, UnitSym};

/// **A thread's name in its table**, `M6`: the designation that its
/// standard gives it. Any text of one line with no space around it; a
/// table compares it letter for letter.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct ThreadName(String);

impl ThreadName {
    /// The name `text`.
    ///
    /// # Errors
    ///
    /// [`ThreadTableFault::Name`] for a text that is empty, that opens or
    /// ends with a space, or that holds a control character.
    pub fn new(text: impl Into<String>) -> Result<Self, ThreadTableFault> {
        let text = text.into();
        if text.is_empty() || text.trim() != text || text.contains(char::is_control) {
            return Err(ThreadTableFault::Name { offered: text });
        }
        Ok(Self(text))
    }

    /// Its text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// **The letters that the name opens with and the number after them**,
    /// as `M6` is M and 6, and what follows the number. `None` for a name
    /// of another pattern, such as an inch thread's: one with no letters,
    /// or whose number is half of a fraction (`G1/4`) or none that can be
    /// held.
    fn pattern(&self) -> Option<(&str, f64, &str)> {
        let letters = self.0.find(|c: char| !c.is_ascii_alphabetic())?;
        let (letters, after) = self.0.split_at(letters);
        let after = after.trim_start();
        let end = after
            .find(|c: char| !c.is_ascii_digit() && c != '.')
            .unwrap_or(after.len());
        let (number, after) = after.split_at(end);
        let number: f64 = number.parse().ok()?;
        let whole = !letters.is_empty() && number.is_finite() && !after.starts_with('/');
        whole.then_some((letters, number, after))
    }
}

impl TryFrom<String> for ThreadName {
    type Error = ThreadTableFault;
    fn try_from(text: String) -> Result<Self, ThreadTableFault> {
        Self::new(text)
    }
}

impl From<ThreadName> for String {
    fn from(name: ThreadName) -> Self {
        name.0
    }
}

impl core::fmt::Display for ThreadName {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(&self.0)
    }
}

/// **A length of a thread's size**, as a formula names it.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize,
)]
pub enum ThreadLength {
    /// The nominal diameter, over the crests of a shank's thread.
    Diameter,
    /// How far along the axis one turn climbs.
    Pitch,
}

impl ThreadLength {
    /// Every length that a size has.
    pub const ALL: [Self; 2] = [Self::Diameter, Self::Pitch];

    /// Its word in a formula, after the size and a point.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Self::Diameter => "diameter",
            Self::Pitch => "pitch",
        }
    }

    /// The length that a formula writes `word` for.
    #[must_use]
    pub fn of_word(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|length| length.word() == word)
    }
}

impl core::fmt::Display for ThreadLength {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.word())
    }
}

/// **The lengths of one size**, at the scalar of a run.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThreadLengths<T> {
    /// [`ThreadLength::Diameter`].
    pub diameter: T,
    /// [`ThreadLength::Pitch`].
    pub pitch: T,
}

impl<T: Copy> ThreadLengths<T> {
    /// The length `which`.
    pub fn get(&self, which: ThreadLength) -> T {
        match which {
            ThreadLength::Diameter => self.diameter,
            ThreadLength::Pitch => self.pitch,
        }
    }
}

/// **One thread of a table**: its name, and its lengths as the table's
/// source writes them.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ThreadRow {
    /// The name.
    pub name: ThreadName,
    /// The nominal diameter.
    #[serde(with = "written")]
    pub diameter: WrittenLength,
    /// The pitch.
    #[serde(with = "written")]
    pub pitch: WrittenLength,
}

/// A written length in a file: its value in metres and its unit's symbol,
/// as a free variable's ([`crate::FreeVar::Continuous`]).
mod written {
    use super::{UnitSym, WrittenLength};

    #[derive(serde::Serialize, serde::Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Stored {
        value: f64,
        display_unit: UnitSym,
    }

    pub(super) fn serialize<S: serde::Serializer>(
        length: &WrittenLength,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        let stored = Stored {
            value: length.meters(),
            display_unit: UnitSym::from_def(&length.unit().def()),
        };
        serde::Serialize::serialize(&stored, serializer)
    }

    pub(super) fn deserialize<'de, D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<WrittenLength, D::Error> {
        let Stored {
            value,
            display_unit,
        } = serde::Deserialize::deserialize(deserializer)?;
        let unit = display_unit.def();
        let Some(unit) = unit.as_length() else {
            return Err(serde::de::Error::custom(format!(
                "a thread's length is written in {}, which is no unit of length",
                unit.symbol()
            )));
        };
        Ok(WrittenLength::canonical_in(value, unit))
    }
}

/// **A table of threads**: what its numbers were taken from, and its rows
/// in the order written. No two rows have one name, and every length is
/// positive.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "Unchecked")]
pub struct ThreadTable {
    source: String,
    rows: Vec<ThreadRow>,
}

/// A table as a file spells it.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct Unchecked {
    source: String,
    rows: Vec<ThreadRow>,
}

impl TryFrom<Unchecked> for ThreadTable {
    type Error = ThreadTableFault;
    fn try_from(Unchecked { source, rows }: Unchecked) -> Result<Self, ThreadTableFault> {
        Self::new(source, rows)
    }
}

/// How many threads a refusal names beside the one that a table lacks.
const NEAR: usize = 3;

impl ThreadTable {
    /// The table of `rows`, whose numbers are `source`'s.
    ///
    /// # Errors
    ///
    /// [`ThreadTableFault`]: no source, a name that two rows have, or a
    /// length that is not a positive number.
    pub fn new(source: impl Into<String>, rows: Vec<ThreadRow>) -> Result<Self, ThreadTableFault> {
        let source = source.into();
        if source.trim().is_empty() {
            return Err(ThreadTableFault::NoSource);
        }
        for (at, row) in rows.iter().enumerate() {
            if rows[..at].iter().any(|before| before.name == row.name) {
                return Err(ThreadTableFault::Twice {
                    name: row.name.clone(),
                });
            }
            for (length, written) in [
                (ThreadLength::Diameter, row.diameter),
                (ThreadLength::Pitch, row.pitch),
            ] {
                let meters = written.meters();
                if !(meters.is_finite() && meters > 0.0) {
                    return Err(ThreadTableFault::NotPositive {
                        name: row.name.clone(),
                        length,
                    });
                }
            }
        }
        Ok(Self { source, rows })
    }

    /// **The ISO metric coarse threads, M1.6 to M24.**
    ///
    /// Each row is one that two tables which do not copy each other agree
    /// on; `work/newverbs/a-thread-is-written-by-its-standard-size.md`
    /// lists them, row by row.
    #[must_use]
    pub fn iso_metric_coarse() -> Self {
        let mm = |value| WrittenLength::in_unit(value, quantity::MM);
        let rows = [
            (1.6, 0.35),
            (1.8, 0.35),
            (2.0, 0.4),
            (2.2, 0.45),
            (2.5, 0.45),
            (3.0, 0.5),
            (3.5, 0.6),
            (4.0, 0.7),
            (4.5, 0.75),
            (5.0, 0.8),
            (6.0, 1.0),
            (7.0, 1.0),
            (8.0, 1.25),
            (9.0, 1.25),
            (10.0, 1.5),
            (11.0, 1.5),
            (12.0, 1.75),
            (14.0, 2.0),
            (16.0, 2.0),
            (18.0, 2.5),
            (20.0, 2.5),
            (22.0, 2.5),
            (24.0, 3.0),
        ]
        .map(|(diameter, pitch)| ThreadRow {
            name: ThreadName(format!("M{diameter}")),
            diameter: mm(diameter),
            pitch: mm(pitch),
        });
        let source = "ISO metric coarse threads, as the tables of jscad-fastener 3.0.5 and \
                      bd-warehouse 0.4.0 or screw_thread_lib 0.0.6 agree on them";
        Self::new(source, rows.into())
            .unwrap_or_else(|fault| unreachable!("the rows above are a table: {fault}"))
    }

    /// What its numbers were taken from.
    #[must_use]
    pub fn source(&self) -> &str {
        &self.source
    }

    /// Its rows, in the order written.
    #[must_use]
    pub fn rows(&self) -> &[ThreadRow] {
        &self.rows
    }

    /// The row named `name`.
    #[must_use]
    pub fn row(&self, name: &ThreadName) -> Option<&ThreadRow> {
        self.rows.iter().find(|row| row.name == *name)
    }

    /// **The threads nearest to `name`**, at most three, nearest first:
    /// of those that open with the same letters as `name`, in either case,
    /// the ones whose number is nearest to its own. None for a name that is
    /// not letters and then a number.
    #[must_use]
    pub fn near(&self, name: &ThreadName) -> Vec<ThreadName> {
        let Some((letters, sought, _)) = name.pattern() else {
            return Vec::new();
        };
        let mut far: Vec<(f64, &ThreadRow)> = self
            .rows
            .iter()
            .filter_map(|row| {
                let (own, number, _) = row.name.pattern()?;
                let alike = own.eq_ignore_ascii_case(letters);
                alike.then(|| ((number - sought).abs(), row))
            })
            .collect();
        far.sort_by(|(a, _), (b, _)| a.total_cmp(b));
        far.into_iter()
            .take(NEAR)
            .map(|(_, row)| row.name.clone())
            .collect()
    }

    /// **The thread that `name` asks for at a pitch of its own**, as `M6x0.75`
    /// asks for the M6: the row of its letters and its number, where `name`
    /// goes on with an `x` and a pitch that is not the row's.
    #[must_use]
    pub fn of_another_pitch(&self, name: &ThreadName) -> Option<&ThreadName> {
        let (letters, sought, after) = name.pattern()?;
        let pitch = after.trim_start().strip_prefix(['x', 'X', '×'])?;
        let pitch: f64 = pitch.trim_start().parse().ok()?;
        let row = self.rows.iter().find(|row| {
            row.name.pattern().is_some_and(|(own, number, after)| {
                own.eq_ignore_ascii_case(letters) && number == sought && after.is_empty()
            })
        })?;
        let held = row.pitch.unit().def().quotient(row.pitch.meters());
        (held != pitch).then_some(&row.name)
    }
}

/// **A length that a table holds, by its identity**: the table, the name
/// of the row and which length. Every size that names the row reads this
/// one length, and two rows that list one number hold two.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RowLength<'e> {
    /// The table.
    pub(crate) table: crate::VarId,
    /// The name of the row.
    pub(crate) row: &'e ThreadName,
    /// Which length of it.
    pub(crate) which: ThreadLength,
}

impl RowLength<'_> {
    /// Its identity as bytes, which a content key and a symbol both read:
    /// of one length after the table and the word, and so read back in one
    /// way.
    pub(crate) fn bytes(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&self.table.0.ordinal().to_be_bytes());
        out.extend_from_slice(&self.table.0.digest().to_be_bytes());
        out.push(match self.which {
            ThreadLength::Diameter => 0,
            ThreadLength::Pitch => 1,
        });
        let name = self.row.as_str().as_bytes();
        out.extend_from_slice(&(name.len() as u64).to_be_bytes());
        out.extend_from_slice(name);
        out
    }

    /// The symbol it enters a run as, in the document version that `scope`
    /// names ([`crate::analysis::symbol_scope`]).
    pub(crate) fn symbol_in(&self, scope: u64) -> geom_core::ParamSymbol {
        use sha2::{Digest, Sha256};
        let digest = Sha256::new()
            .chain_update(b"a thread's length")
            .chain_update(scope.to_be_bytes())
            .chain_update(self.bytes())
            .finalize();
        let mut head = [0u8; 8];
        head.copy_from_slice(&digest[..8]);
        geom_core::ParamSymbol::new(u64::from_be_bytes(head))
    }
}

/// **A name that a table does not have** ([`crate::EvalError::NoThread`]),
/// with what the table has beside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoThread {
    /// The table.
    pub table: crate::VarId,
    /// The name.
    pub name: ThreadName,
    /// The threads nearest to it that the table has
    /// ([`ThreadTable::near`]).
    pub near: Vec<ThreadName>,
    /// The thread that the name asks for at a pitch of its own
    /// ([`ThreadTable::of_another_pitch`]).
    pub of_another_pitch: Option<ThreadName>,
}

/// **Why a table of threads is refused** ([`ThreadTable::new`],
/// [`ThreadName::new`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ThreadTableFault {
    /// A thread's name is empty, has a space around it, or holds a control
    /// character.
    Name {
        /// The text offered.
        offered: String,
    },
    /// The table does not say what its numbers were taken from.
    NoSource,
    /// Two rows have one name.
    Twice {
        /// The name.
        name: ThreadName,
    },
    /// A length is not a positive number.
    NotPositive {
        /// The row.
        name: ThreadName,
        /// The length.
        length: ThreadLength,
    },
}

impl core::fmt::Display for ThreadTableFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Name { offered } => write!(
                f,
                "a thread's name is one line of text with no space around it, and {} is not one",
                geom_core::prose::Quoted(offered)
            ),
            Self::NoSource => {
                f.write_str("a table of threads names the source of its numbers, and this has none")
            }
            Self::Twice { name } => write!(f, "the table of threads has two rows named {name}"),
            Self::NotPositive { name, length } => {
                write!(
                    f,
                    "the {length} of the thread {name} is not a positive length"
                )
            }
        }
    }
}

impl core::error::Error for ThreadTableFault {}

/// **A thread's size**: a row of a table by its name, or a diameter and a
/// pitch, each an `S`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum ThreadSize<S> {
    /// The row that has this name.
    Row(ThreadName),
    /// A diameter and a pitch written out.
    Written {
        /// The nominal diameter, a `Length`.
        diameter: S,
        /// The pitch, a `Length`.
        pitch: S,
    },
}

impl<S> ThreadSize<S> {
    /// The written form of the length `which`; `None` for a row's, which
    /// the table holds.
    #[must_use]
    pub fn written(&self, which: ThreadLength) -> Option<&S> {
        match (self, which) {
            (Self::Row(_), _) => None,
            (Self::Written { diameter, .. }, ThreadLength::Diameter) => Some(diameter),
            (Self::Written { pitch, .. }, ThreadLength::Pitch) => Some(pitch),
        }
    }

    /// This size with each written length mapped.
    ///
    /// # Errors
    ///
    /// The first refusal of `map`, the diameter's before the pitch's.
    pub fn try_map<R, E>(
        &self,
        mut map: impl FnMut(&S) -> Result<R, E>,
    ) -> Result<ThreadSize<R>, E> {
        Ok(match self {
            Self::Row(name) => ThreadSize::Row(name.clone()),
            Self::Written { diameter, pitch } => ThreadSize::Written {
                diameter: map(diameter)?,
                pitch: map(pitch)?,
            },
        })
    }
}

/// **A size's definition as a document stores it** ([`crate::VarDef::Size`]):
/// the table that it is a size of, and the size, whose written diameter
/// and pitch are each a `Length`.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(try_from = "UncheckedSize")]
pub struct SizeDef {
    table: crate::VarId,
    size: ThreadSize<Expr>,
}

/// A size's definition as a file spells it.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct UncheckedSize {
    table: crate::VarId,
    size: ThreadSize<Expr>,
}

impl TryFrom<UncheckedSize> for SizeDef {
    type Error = DimensionError;
    fn try_from(UncheckedSize { table, size }: UncheckedSize) -> Result<Self, DimensionError> {
        Self::new(table, size)
    }
}

impl SizeDef {
    /// The size `size` of the table `table`.
    ///
    /// # Errors
    ///
    /// [`DimensionError::ThreadLengthOther`] for a written diameter or
    /// pitch that is no length.
    pub fn new(table: crate::VarId, size: ThreadSize<Expr>) -> Result<Self, DimensionError> {
        for which in ThreadLength::ALL {
            if let Some(expr) = size.written(which)
                && expr.dim() != Dimension::Length
            {
                return Err(DimensionError::ThreadLengthOther {
                    which,
                    found: expr.dim(),
                });
            }
        }
        Ok(Self { table, size })
    }

    /// The table, a `ThreadTable`.
    #[must_use]
    pub fn table(&self) -> crate::VarId {
        self.table
    }

    /// The length `which` as a length of the table: `None` for a written
    /// size's, which its own expression is.
    pub(crate) fn row_length(&self, which: ThreadLength) -> Option<RowLength<'_>> {
        match &self.size {
            ThreadSize::Row(row) => Some(RowLength {
                table: self.table,
                row,
                which,
            }),
            ThreadSize::Written { .. } => None,
        }
    }

    /// The size in it.
    #[must_use]
    pub fn size(&self) -> &ThreadSize<Expr> {
        &self.size
    }

    /// Bit-semantic equality.
    #[must_use]
    pub fn bit_eq(&self, other: &Self) -> bool {
        let pairs =
            ThreadLength::ALL.map(|which| (self.size.written(which), other.size.written(which)));
        self == other
            && pairs.into_iter().all(|(a, b)| match (a, b) {
                (Some(a), Some(b)) => a.bit_eq(b),
                (a, b) => a.is_none() && b.is_none(),
            })
    }
}

#[cfg(test)]
mod tests {
    use super::{RowLength, ThreadLength, ThreadName};

    /// **A row's symbol is one document's**: a part and the host that began
    /// as its copy hold tables of one id, and a length of each is its own.
    #[test]
    fn a_rows_symbol_is_of_one_document_and_one_length() {
        let name = ThreadName::new("M6").unwrap_or_else(|_| unreachable!("a name"));
        let of = |ordinal, which| RowLength {
            table: crate::VarId::new(ordinal, 1),
            row: &name,
            which,
        };
        let pitch = of(0, ThreadLength::Pitch);
        assert_eq!(pitch.symbol_in(7), pitch.symbol_in(7));
        assert_ne!(pitch.symbol_in(7), pitch.symbol_in(8));
        assert_ne!(
            pitch.symbol_in(7),
            of(0, ThreadLength::Diameter).symbol_in(7)
        );
        assert_ne!(pitch.symbol_in(7), of(1, ThreadLength::Pitch).symbol_in(7));
    }
}
