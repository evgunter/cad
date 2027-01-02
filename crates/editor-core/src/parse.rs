//! The expression TEXT door (LIB-U8a): `&str` → [`Formula`], checking.
//!
//! This is the wire.rs strict-door philosophy at the text door: every
//! reduction goes through [`Formula`]'s fallible smart constructors, so
//! the parser can never mint a tree the constructors refuse — an
//! ill-dimensioned SOURCE STRING is a typed [`ParseError`] carrying
//! the [`DimensionError`] that caused it, never a mis-built tree.
//!
//! GRAMMAR — exactly the AST's span, nothing more (no `^`, no
//! comparisons, no conditionals; F7 totality is the AST's, and the
//! text door adds no vocabulary):
//!
//! ```text
//! expr    := term (('+' | '-') term)*                 left-assoc
//! term    := unary (('*' | '/') unary)*               left-assoc
//! unary   := '-' NUMBER [UNIT] | '-' unary | primary  first match
//! primary := NUMBER [UNIT]                            numbers
//!          | INT '/' INT                              ratios, unspaced
//!          | 'turn'                                   one full rotation
//!          | IDENT '(' expr (',' expr)* ')'           calls
//!          | IDENT                                    param refs
//!          | IDENT '.' ('diameter' | 'pitch')         a thread's size
//!          | '(' expr ')'
//! ```
//!
//! NUMBER SEMANTICS (VARIABLES-DESIGN VR5, VR6; quantity's `fmt` module
//! docs carry the other half): a unit-suffixed number (`25 mm`, unit
//! symbols from quantity's closed [`quantity::UNITS`] table) is a
//! WRITTEN QUANTITY, the decimal times the unit's exact factor rounded
//! once ([`quantity::UnitDef::canonical`]), landing in canonical kernel
//! units (meters/radians); the edit door mints a variable for it.
//! A UNIT is one or TWO identifier tokens, longest match against the
//! closed table (`pi rad` is a two-word symbol), and nothing but a
//! unit can follow a number here.
//! A bare number is an exact CONSTANT: a bare integer is a
//! [`Dimension::Count`] (exact `i64`), a bare real (`2.0`, `1e3`) the
//! `Scalar` rational it spells exactly (`0.1` is 1/10), and two
//! integers joined by a slash with no space around it (`1/3`) the
//! rational they spell — except as the right operand of `/`, where the
//! slashes divide left to right (`w/2/3` is `(w/2)/3`); a ratio's parts
//! are integers, so `2/3.5` refuses
//! ([`ParseError::RatioPartNotInteger`]). `turn` is the `Angle` constant one full
//! rotation, so a right angle is `turn/4`; it is a keyword, so no
//! parameter is named `turn`. A count of integer constants alone
//! beside an operand that is no count reads as the scalar it equals,
//! where a count could not stand (`turn/4`, `w * 2`, `2 * 3 * w`); a
//! count reading a variable is promoted only by `scalar(n)`. A `0`
//! beside an operand of another dimension is that dimension's zero,
//! where it can stand there (`w + 0`; VR5), and a lone `0` at a slot
//! is the slot's (`DocEdit::SetParam`). A decimal no constant in range spells
//! exactly (a reduced numerator or denominator past 2^53: `1e-20`,
//! `0.30000000000000004`) refuses
//! [`DimensionError::ConstantOutOfRange`] inside a formula; the whole
//! text one such decimal is a value, the written `Scalar` its
//! correctly-rounded double is. A unit suffix is the only way a number
//! acquires a continuous dimension other than `Scalar`. Count→Scalar
//! promotion is spelled `scalar(n)` — the one call not in the trig/
//! minmax family, chosen as the round-trip fixed point for
//! [`Expr::count_to_scalar`](crate::expr::ExprTree::count_to_scalar).
//!
//! A minus sign directly before a number is that number's own sign:
//! `-25 mm` is the quantity −25 mm, and the negation of 25 mm is
//! spelled `-(25 mm)`. Every leaf the constructors admit therefore has
//! a spelling, and [`crate::unparse`]'s text reads back as the tree it
//! came from, node for node.
//!
//! Functions are `sin cos tan` (Angle→Scalar), `atan2 min max`
//! (binary), `scalar` (Count→Scalar). `-` is both unary and binary
//! with standard precedence; child order is argument order, matching
//! [`Expr::child`](crate::expr::ExprTree::child)'s indices (persisted `ExprPath`s depend on it —
//! pinned by descend tests).
//!
//! A length of a thread's size is the size and the length's word, joined
//! by a point (`size.pitch`; DESIGN `[variables.threads]`). A size is no
//! number, so it is in no table of dimensions: whether the name is one's
//! is asked where the formula is lowered.
//!
//! Param refs resolve against the caller's name→dimension table (the
//! doc's params, at the call site's discretion); an unresolved name
//! refuses typed. Names shadow nothing: `sin` followed by `(` is
//! always the call, any other ident position is always a param.

use std::collections::BTreeMap;

use quantity::{UnitDef, unit_by_symbol};

use crate::doc::VarName;
use crate::expr::{Dimension, DimensionError, UnitSym};
use crate::formula::Formula;
use crate::threads::ThreadLength;

/// Typed refusal from the text door. Positions are byte offsets into
/// the source string.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// A character outside the grammar's alphabet.
    UnexpectedChar {
        /// Byte offset of the character.
        pos: usize,
        /// The character itself.
        ch: char,
    },
    /// The source ended where the grammar required more.
    UnexpectedEnd {
        /// Byte offset of the end of input.
        pos: usize,
        /// What the grammar wanted next.
        expected: &'static str,
    },
    /// A token where the grammar required a different one.
    UnexpectedToken {
        /// Byte offset of the offending token.
        pos: usize,
        /// A rendering of what was found.
        found: String,
        /// What the grammar wanted.
        expected: &'static str,
    },
    /// Input remained after a complete expression.
    TrailingInput {
        /// Byte offset of the first unconsumed token.
        pos: usize,
        /// A rendering of it.
        found: String,
    },
    /// A numeric token `f64`/`i64` refused to read (malformed shape).
    MalformedNumber {
        /// Byte offset of the number.
        pos: usize,
        /// Its text.
        text: String,
    },
    /// Two numbers joined by an unspaced slash, one of them not an
    /// integer (`2/3.5`): an unspaced slash between numbers spells a
    /// ratio, whose parts are integers.
    RatioPartNotInteger {
        /// Byte offset of the first number.
        pos: usize,
        /// The text, both numbers and the slash.
        text: String,
    },
    /// A bare integer literal outside `i64`, read with its sign — Count
    /// literals are exact, so an unrepresentable count refuses rather
    /// than rounds.
    IntegerOverflow {
        /// Byte offset of the number.
        pos: usize,
        /// Its text.
        text: String,
    },
    /// An identifier directly after a number that begins no unit
    /// symbol of the closed table, at either suffix length
    /// (juxtaposition means nothing else in this grammar).
    UnknownUnit {
        /// Byte offset of the identifier.
        pos: usize,
        /// The identifier — the first token of the refused suffix,
        /// which is the one the reader has to change.
        symbol: String,
    },
    /// A call to a name outside the AST's function vocabulary.
    UnknownFunction {
        /// Byte offset of the identifier.
        pos: usize,
        /// The identifier.
        name: String,
    },
    /// A function called with the wrong number of arguments.
    WrongArity {
        /// Byte offset of the function name.
        pos: usize,
        /// The function.
        name: &'static str,
        /// Its arity.
        expected: usize,
        /// The argument count found.
        found: usize,
    },
    /// A word after a name and a point that is no length of a thread's
    /// size.
    UnknownSizeLength {
        /// Byte offset of the word.
        pos: usize,
        /// The word.
        word: String,
    },
    /// An identifier that is not a declared parameter.
    UnknownParam {
        /// Byte offset of the identifier.
        pos: usize,
        /// The identifier.
        name: String,
    },
    /// An identifier that names a variable which is no number, such as a
    /// thread's size ([`crate::Doc::parse_formula`]).
    NoNumber {
        /// Byte offset of the identifier.
        pos: usize,
        /// The identifier.
        name: VarName,
        /// What the variable is.
        kind: crate::VarKind,
    },
    /// A reduction the dimension checker refused — the smart
    /// constructors are the only door, so the text door surfaces
    /// their refusal verbatim, [`DimensionError::NestedTooDeep`]
    /// included: the operator, sign or call whose node would nest past
    /// the bound is the one named.
    Dimension {
        /// Byte offset of the token whose reduction was refused (the
        /// operator, function name, or literal).
        pos: usize,
        /// The constructor's refusal.
        error: DimensionError,
    },
}

// The human-readable rendering (LIB-DOORS F6 shape): each arm states
// the PROBLEM in the text door's own vocabulary — the byte offset,
// what the grammar wanted, what it found — which for a parser IS the
// recourse: the position plus the expectation is what tells an author
// where to edit. The `Dimension` arm adds position and forwards the
// smart constructor's own refusal rather than re-stating it, because
// the constructors are the only door and their words are the ones that
// hold.
//
// **The quotes are this door's, and they mean "the exact bytes you
// wrote".** Every `{:?}` below renders a `String` lifted verbatim out
// of the author's text — a character, a token, a number, a unit
// symbol, a parameter name — and the delimiter is what says where that
// text began and ended, which matters most when the reason it failed
// is a typo or a stray space. A parameter name is bare everywhere else
// in this crate (`VarName`'s `Display`), because every other door
// names a parameter the DOCUMENT holds rather than bytes it was handed.
impl core::fmt::Display for ParseError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::UnexpectedChar { pos, ch } => write!(
                f,
                "parse: byte {pos}: {ch} is outside this grammar's alphabet",
                ch = geom_core::prose::Quoted(ch)
            ),
            Self::UnexpectedEnd { pos, expected } => write!(
                f,
                "parse: byte {pos}: the expression ends where {expected} was required"
            ),
            Self::UnexpectedToken {
                pos,
                found,
                expected,
            } => write!(
                f,
                "parse: byte {pos}: found {found} where {expected} was required",
                found = geom_core::prose::Quoted(found)
            ),
            Self::TrailingInput { pos, found } => write!(
                f,
                "parse: byte {pos}: {found} follows a complete expression — the whole text \
                 has to be one expression",
                found = geom_core::prose::Quoted(found)
            ),
            Self::MalformedNumber { pos, text } => write!(
                f,
                "parse: byte {pos}: the number {text} is malformed and does not read",
                text = geom_core::prose::Quoted(text)
            ),
            Self::RatioPartNotInteger { pos, text } => write!(
                f,
                "parse: byte {pos}: {text} is a ratio, whose parts are integers. {}",
                crate::sentence::Recourse(
                    "write the decimal it means, or space the slash to divide"
                ),
                text = geom_core::prose::Quoted(text)
            ),
            Self::IntegerOverflow { pos, text } => write!(
                f,
                "parse: byte {pos}: the count {text} does not fit a 64-bit integer — counts \
                 are exact, so an unrepresentable one refuses rather than rounds",
                text = geom_core::prose::Quoted(text)
            ),
            Self::UnknownUnit { pos, symbol } => write!(
                f,
                "parse: byte {pos}: {symbol} is not a unit symbol, and an identifier directly \
                 after a number means nothing else in this grammar — the unit table is closed",
                symbol = geom_core::prose::Quoted(symbol)
            ),
            Self::UnknownFunction { pos, name } => write!(
                f,
                "parse: byte {pos}: {name} is not a function this expression vocabulary has",
                name = geom_core::prose::Quoted(name)
            ),
            Self::WrongArity {
                pos,
                name,
                expected,
                found,
            } => write!(
                f,
                "parse: byte {pos}: {name} takes {expected} argument(s), called with {found}"
            ),
            Self::UnknownSizeLength { pos, word } => write!(
                f,
                "parse: byte {pos}: {word} is no length of a thread's size, which has a \
                 diameter and a pitch",
                word = geom_core::prose::Quoted(word)
            ),
            Self::NoNumber { pos, name, kind } => {
                write!(
                    f,
                    "parse: byte {pos}: {name} is {}, and a formula reads numbers",
                    kind.described()
                )?;
                if *kind == crate::VarKind::ThreadSize {
                    write!(f, ": read {name}.diameter or {name}.pitch")?;
                }
                Ok(())
            }
            Self::UnknownParam { pos, name } => write!(
                f,
                "parse: byte {pos}: {name} is not a parameter this document declares",
                name = geom_core::prose::Quoted(name)
            ),
            Self::Dimension { pos, error } => {
                write!(f, "parse: byte {pos}: {error}")
            }
        }
    }
}

impl core::error::Error for ParseError {}

/// One lexed token.
#[derive(Debug, Clone, PartialEq)]
enum Tok {
    /// A numeric literal, kept as text until the parser knows whether
    /// a unit suffix follows (`integral` = pure digits: no point, no
    /// exponent — the lexer's integer-vs-real decision).
    Number {
        text: String,
        integral: bool,
    },
    /// Two integers joined by an unspaced slash, `p/q`: one rational.
    Fraction(String),
    /// Two numbers joined by an unspaced slash, one of them not an
    /// integer (`2/3.5`): the parser refuses it
    /// ([`ParseError::RatioPartNotInteger`]).
    NotARatio(String),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    LParen,
    RParen,
    Comma,
    /// A point between a name and a word.
    Dot,
}

impl Tok {
    /// A short rendering for error text.
    fn describe(&self) -> String {
        match self {
            Self::Number { text, .. }
            | Self::Fraction(text)
            | Self::NotARatio(text)
            | Self::Ident(text) => text.clone(),
            Self::Plus => "+".to_string(),
            Self::Minus => "-".to_string(),
            Self::Star => "*".to_string(),
            Self::Slash => "/".to_string(),
            Self::LParen => "(".to_string(),
            Self::RParen => ")".to_string(),
            Self::Comma => ",".to_string(),
            Self::Dot => ".".to_string(),
        }
    }
}

/// One number's text from `it`: digits, an optional fraction and an
/// optional exponent, and whether it is pure digits (the lexer's
/// integer-vs-real decision).
fn lex_number(it: &mut core::iter::Peekable<core::str::CharIndices<'_>>) -> (String, bool) {
    let mut text = String::new();
    let mut integral = true;
    let digits = |it: &mut core::iter::Peekable<core::str::CharIndices<'_>>, text: &mut String| {
        while let Some(&(_, d)) = it.peek() {
            if d.is_ascii_digit() {
                text.push(d);
                it.next();
            } else {
                break;
            }
        }
    };
    digits(it, &mut text);
    if let Some(&(_, '.')) = it.peek() {
        integral = false;
        text.push('.');
        it.next();
        digits(it, &mut text);
    }
    // An exponent marker only counts when digits (or a signed digit)
    // actually follow — otherwise the `e` starts an identifier token
    // (e.g. a unit suffix).
    let mut ahead = it.clone();
    if let Some((_, 'e' | 'E')) = ahead.next() {
        let mut exp = String::from("e");
        if let Some(&(_, s @ ('+' | '-'))) = ahead.peek() {
            exp.push(s);
            ahead.next();
        }
        if matches!(ahead.peek(), Some(&(_, d)) if d.is_ascii_digit()) {
            integral = false;
            text.push_str(&exp);
            *it = ahead;
            digits(it, &mut text);
        }
    }
    (text, integral)
}

/// Lex the whole source (byte positions retained per token). The one
/// way it refuses is a character outside the alphabet, returned as
/// the offset and the character: [`parse_formula`] words it as
/// [`ParseError::UnexpectedChar`] and [`param_name_reason`] as
/// [`VarNameReason::OutsideAlphabet`], each in its own vocabulary
/// over the same fact.
fn lex(src: &str) -> Result<Vec<(usize, Tok)>, (usize, char)> {
    let mut out = Vec::new();
    let mut it = src.char_indices().peekable();
    while let Some(&(pos, ch)) = it.peek() {
        match ch {
            c if c.is_whitespace() => {
                it.next();
            }
            '+' | '-' | '*' | '/' | '(' | ')' | ',' => {
                it.next();
                out.push((
                    pos,
                    match ch {
                        '+' => Tok::Plus,
                        '-' => Tok::Minus,
                        '*' => Tok::Star,
                        '/' => Tok::Slash,
                        '(' => Tok::LParen,
                        ')' => Tok::RParen,
                        _ => Tok::Comma,
                    },
                ));
            }
            // A point that no number holds stands after a name alone: any
            // other is outside the alphabet.
            '.' if matches!(out.last(), Some((_, Tok::Ident(_)))) => {
                it.next();
                out.push((pos, Tok::Dot));
            }
            c if c.is_ascii_digit() => {
                let (text, integral) = lex_number(&mut it);
                // Two numbers joined by an unspaced slash are one
                // rational constant (`1/3`), the text `unparse` writes a
                // constant whose decimal does not terminate as — except
                // as the right operand of `/`, signed or not, so `w/2/3`
                // is `(w/2)/3` (left-associative). A ratio's parts are
                // integers.
                let mut ahead = it.clone();
                let divisor = matches!(
                    out.iter().rev().find(|(_, t)| *t != Tok::Minus),
                    Some((_, Tok::Slash))
                );
                if !divisor
                    && let Some((_, '/')) = ahead.next()
                    && matches!(ahead.peek(), Some(&(_, d)) if d.is_ascii_digit())
                {
                    it = ahead;
                    let (den, den_integral) = lex_number(&mut it);
                    let text = format!("{text}/{den}");
                    out.push((
                        pos,
                        if integral && den_integral {
                            Tok::Fraction(text)
                        } else {
                            Tok::NotARatio(text)
                        },
                    ));
                    continue;
                }
                out.push((pos, Tok::Number { text, integral }));
            }
            c if c.is_alphabetic() || c == '_' => {
                let mut name = String::new();
                while let Some(&(_, d)) = it.peek() {
                    if d.is_alphanumeric() || d == '_' {
                        name.push(d);
                        it.next();
                    } else {
                        break;
                    }
                }
                out.push((pos, Tok::Ident(name)));
            }
            _ => return Err((pos, ch)),
        }
    }
    Ok(out)
}

/// Why a text is not a parameter name, with the text that was offered.
///
/// What [`VarName::new`] answers. The rule is the parser's, asked
/// once by `var_name_fault`: a parameter exists to be referenced
/// from an expression, so a name is admissible exactly when the
/// expression parser reads the text back as a reference to that same
/// parameter — one identifier token covering the whole text, and
/// nothing else. Every door that turns text into a name renders this
/// one sentence: the constructor, the load door (through
/// `VarName`'s `Deserialize`, which is the same constructor) and
/// the bindings above them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VarNameFault {
    /// The text offered as a name, verbatim.
    pub offered: String,
    /// What the lexer found in it.
    pub reason: VarNameReason,
}

impl core::fmt::Display for VarNameFault {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        // Quoted, because this is the one class of sentence that echoes
        // bytes an author typed rather than framing a name the document
        // holds — `ParseError`'s reason, at the constructor.
        write!(
            f,
            "parameter name {} {}",
            geom_core::prose::Quoted(&self.offered),
            self.reason
        )
    }
}

impl core::error::Error for VarNameFault {}

/// The lexer's finding in a text that is not a parameter name: each
/// arm names what was read and where, so a reader knows what to
/// change. Rendered as a predicate phrase after the quoted text
/// ([`VarNameFault`]'s `Display`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VarNameReason {
    /// No token at all: the text is empty or whitespace.
    Blank,
    /// A character the expression alphabet has no token for.
    OutsideAlphabet {
        /// Byte offset of the character.
        pos: usize,
        /// The character itself.
        ch: char,
    },
    /// The text opens with a token that is not an identifier — a
    /// number, an operator, a bracket — so no expression could read it
    /// as a reference.
    NotAnIdentifier {
        /// Byte offset of the token.
        pos: usize,
        /// A rendering of the token.
        found: String,
    },
    /// An identifier, and then more: a second token follows it.
    NotOneToken {
        /// Byte offset of the second token.
        pos: usize,
        /// A rendering of that token.
        found: String,
    },
    /// One identifier, padded with whitespace: the lexer would read the
    /// text back as the trimmed name, which is a different key from
    /// the one offered.
    Padded,
    /// A keyword of the grammar (`turn`), which an expression reads as
    /// itself, never as a reference.
    Keyword,
}

impl core::fmt::Display for VarNameReason {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Blank => f.write_str("is blank — a parameter name is one identifier"),
            Self::OutsideAlphabet { pos, ch } => write!(
                f,
                "has {ch} at byte {pos}, outside the expression alphabet — no expression \
                 could spell this name",
                ch = geom_core::prose::Quoted(ch)
            ),
            Self::NotAnIdentifier { pos, found } => write!(
                f,
                "opens with {found} at byte {pos}, which is not an identifier — a parameter \
                 name is one identifier, so an expression can refer to it",
                found = geom_core::prose::Quoted(found)
            ),
            Self::NotOneToken { pos, found } => write!(
                f,
                "carries {found} at byte {pos} after the identifier — a parameter name is \
                 one identifier, so an expression can refer to it",
                found = geom_core::prose::Quoted(found)
            ),
            Self::Padded => f.write_str(
                "is padded with whitespace, which an expression would not read back as part \
                 of the name",
            ),
            Self::Keyword => f.write_str(
                "is a keyword, which an expression reads as itself rather than as a parameter",
            ),
        }
    }
}

/// **The one admissibility rule for a parameter name**, asked of the
/// parser itself: `None` exactly when [`parse_formula`] over an empty
/// table reads the whole text as one unresolved reference to that
/// same text, otherwise what the lexer finds wrong with it
/// ([`param_name_reason`]).
///
/// The parser has one reserved word, the constant `turn`; `sin` is a
/// call only when `(` follows it, and a bare `sin` is looked up as a
/// parameter, so a function word or a unit symbol is admissible
/// because this is the parser's own reading, not a second grammar.
/// No name is minted to ask: the table is empty, and the parser looks
/// an identifier up by its lexed text.
pub(crate) fn var_name_fault(text: &str) -> Option<VarNameReason> {
    match parse_formula(text, &BTreeMap::new()) {
        Err(ParseError::UnknownParam { name, .. }) if name == text => None,
        _ => Some(param_name_reason(text)),
    }
}

/// Why a text the parser does not read back as a reference to itself
/// is not a name, as the lexer sees it: the first thing that breaks
/// "one identifier token covering the whole text".
fn param_name_reason(text: &str) -> VarNameReason {
    let toks = match lex(text) {
        Ok(toks) => toks,
        Err((pos, ch)) => return VarNameReason::OutsideAlphabet { pos, ch },
    };
    let mut it = toks.into_iter();
    let Some((pos, first)) = it.next() else {
        return VarNameReason::Blank;
    };
    let Tok::Ident(_) = first else {
        return VarNameReason::NotAnIdentifier {
            pos,
            found: first.describe(),
        };
    };
    if let Some((pos, second)) = it.next() {
        return VarNameReason::NotOneToken {
            pos,
            found: second.describe(),
        };
    }
    if text == TURN {
        return VarNameReason::Keyword;
    }
    // One identifier the parser did not read back as the whole text:
    // an identifier carries no whitespace of its own, so the rest of
    // the text is whitespace around it.
    VarNameReason::Padded
}

/// The keyword for one full rotation (module docs).
const TURN: &str = "turn";

/// The infix remainder of a `Count` by a positive `Count`, at a
/// product's precedence: `(k + 1) mod n`.
const MOD: &str = "mod";

/// Parse `src` into a dimension-checked [`Formula`] (module docs: the
/// grammar, the literal semantics, the checking discipline). `params`
/// is the declared parameter table refs resolve against — a document's
/// would be its params' names and dimensions.
///
/// **An expression nests at most 128 levels** (`expr::MAX_NESTING`),
/// counted along the longest chain from the root to a leaf. Operators
/// associate to the left, so a flat chain of more than 128 terms
/// (`a + b + … `, 129 of them) refuses; the same terms grouped
/// (`(a + b) + (c + d)`) nest less, and a sum of 10⁵ terms grouped as a
/// balanced tree nests 18 levels. Brackets alone nest nothing.
///
/// # Errors
///
/// [`ParseError`], including [`ParseError::Dimension`] wrapping the
/// smart constructor's [`DimensionError`] whenever the refusal is
/// dimensional rather than syntactic, and
/// [`DimensionError::NestedTooDeep`] for an expression nested past the
/// bound.
pub fn parse_formula(
    src: &str,
    params: &BTreeMap<VarName, Dimension>,
) -> Result<Formula, ParseError> {
    let toks = lex(src).map_err(|(pos, ch)| ParseError::UnexpectedChar { pos, ch })?;
    let lone = matches!(
        toks.as_slice(),
        [(
            _,
            Tok::Number {
                integral: false,
                ..
            }
        )] | [
            (_, Tok::Minus),
            (
                _,
                Tok::Number {
                    integral: false,
                    ..
                }
            )
        ]
    );
    Parser {
        toks,
        i: 0,
        end: src.len(),
        params,
        lone,
    }
    .expr()
}

struct Parser<'a> {
    toks: Vec<(usize, Tok)>,
    i: usize,
    end: usize,
    params: &'a BTreeMap<VarName, Dimension>,
    /// Whether the whole text is one bare decimal: a value (VR6), so
    /// one no constant spells exactly is the written value it reads.
    lone: bool,
}

/// A binary smart constructor, as the grammar's operators name them.
type Make = fn(Formula, Formula) -> Result<Formula, DimensionError>;

/// A function of the vocabulary by its constructor, whose arity is the
/// function's.
#[derive(Clone, Copy)]
enum Function {
    Unary(fn(Formula) -> Result<Formula, DimensionError>),
    Binary(Make),
}

impl Function {
    fn arity(self) -> usize {
        match self {
            Self::Unary(_) => 1,
            Self::Binary(_) => 2,
        }
    }
}

/// What closes a bracket level.
enum Close {
    /// The whole text: the end of input.
    End,
    /// A parenthesis: its `)`.
    Paren,
    /// A call's argument: `,` for the next one or `)`, and then the
    /// function (`canonical`, named at `pos`) applies to `args`.
    Call {
        pos: usize,
        canonical: &'static str,
        function: Function,
        args: Vec<Formula>,
    },
}

/// One bracket level's `expr` in progress: the grammar's recursion
/// (`sum` → `term` → `unary` → `primary` → a bracket → `sum`) kept on
/// an explicit stack of these, so how deep the text nests costs the
/// thread's stack nothing.
struct Level {
    close: Close,
    /// The sum so far, with the `+`/`-` (and its offset) that waits for
    /// the next term.
    sum: Option<(Formula, usize, Make)>,
    /// The term so far, with the `*`/`/` that waits for the next unary.
    term: Option<(Formula, usize, Make)>,
    /// The tokens of the minus signs before the operand in progress.
    signs: core::ops::Range<usize>,
}

impl Level {
    fn new(close: Close) -> Self {
        Self {
            close,
            sum: None,
            term: None,
            signs: 0..0,
        }
    }
}

/// The scalar a count built of integer constants alone equals, node
/// for node (each integer the rational it is); `None` for any other
/// formula.
fn constant_scalar(f: &Formula) -> Option<Formula> {
    use crate::expr::ExprKind as K;
    if f.dim() != Dimension::Count {
        return None;
    }
    match f.kind() {
        &K::Integer(n) => Formula::ratio(n, 1).ok(),
        K::Neg(a) => Formula::neg(constant_scalar(a)?).ok(),
        K::Add(a, b) => Formula::add(constant_scalar(a)?, constant_scalar(b)?).ok(),
        K::Sub(a, b) => Formula::sub(constant_scalar(a)?, constant_scalar(b)?).ok(),
        K::Mul(a, b) => Formula::mul(constant_scalar(a)?, constant_scalar(b)?).ok(),
        K::Min(a, b) => Formula::min(constant_scalar(a)?, constant_scalar(b)?).ok(),
        K::Max(a, b) => Formula::max(constant_scalar(a)?, constant_scalar(b)?).ok(),
        _ => None,
    }
}

/// Folds a pending operator's left side into `rhs`, refusing at the
/// operator's offset.
fn fold(pending: Option<(Formula, usize, Make)>, rhs: Formula) -> Result<Formula, ParseError> {
    let Some((lhs, pos, make)) = pending else {
        return Ok(rhs);
    };
    // A count of integer constants alone beside an operand that is no
    // count reads as the scalar it equals, where a count could not
    // stand: `turn/4` is a right angle, and `w * 2 * 3` and `2 * 3 * w`
    // are both six `w`, whichever side the constants fold on. A count
    // that reads a variable is promoted only explicitly (`scalar(n)`).
    // Where the scalar cannot stand either, the refusal is the one the
    // text as written earns.
    // A lone `0` beside a length or an angle is that dimension's zero,
    // where it can stand there (VR5): `w + 0` adds nothing to a length,
    // and `w * 0` keeps its scalar.
    let zero = |f: &Formula, other: &Formula| {
        (f.as_integer() == Some(0) && matches!(other.dim(), Dimension::Length | Dimension::Angle))
            .then(|| Formula::zero(other.dim()))
    };
    if let (l @ Some(_), r) | (l, r @ Some(_)) = (zero(&lhs, &rhs), zero(&rhs, &lhs))
        && let Ok(built) = make(
            l.unwrap_or_else(|| lhs.clone()),
            r.unwrap_or_else(|| rhs.clone()),
        )
    {
        return Ok(built);
    }
    let scalar = |f: &Formula, other: &Formula| {
        (other.dim() != Dimension::Count)
            .then(|| constant_scalar(f))
            .flatten()
    };
    let coerced = match (scalar(&lhs, &rhs), scalar(&rhs, &lhs)) {
        (None, None) => None,
        (l, r) => make(
            l.unwrap_or_else(|| lhs.clone()),
            r.unwrap_or_else(|| rhs.clone()),
        )
        .ok(),
    };
    match coerced {
        Some(built) => Ok(built),
        None => make(lhs, rhs).map_err(|error| ParseError::Dimension { pos, error }),
    }
}

impl Parser<'_> {
    fn peek(&self) -> Option<&(usize, Tok)> {
        self.toks.get(self.i)
    }

    fn next(&mut self) -> Option<(usize, Tok)> {
        let t = self.toks.get(self.i).cloned();
        if t.is_some() {
            self.i += 1;
        }
        t
    }
    fn expect(&mut self, want: &Tok, expected: &'static str) -> Result<usize, ParseError> {
        match self.next() {
            Some((pos, tok)) if tok == *want => Ok(pos),
            Some((pos, tok)) => Err(ParseError::UnexpectedToken {
                pos,
                found: tok.describe(),
                expected,
            }),
            None => Err(ParseError::UnexpectedEnd {
                pos: self.end,
                expected,
            }),
        }
    }

    /// The whole text, by the module docs' grammar:
    ///
    /// ```text
    /// expr    := term (('+' | '-') term)*     left-assoc
    /// term    := unary (('*' | '/') unary)*   left-assoc
    /// unary   := '-' NUMBER [UNIT] | '-' unary | primary
    /// ```
    ///
    /// Each operator reduces through its smart constructor the moment
    /// its right side is complete, in the order a recursive descent
    /// reduces them, so every refusal is the one it would raise, at the
    /// same offset. Minus signs apply innermost first, after their
    /// operand and before any `*` or `/` takes it; the innermost one is
    /// the literal's own sign when a number follows it.
    fn expr(&mut self) -> Result<Formula, ParseError> {
        let mut levels = vec![Level::new(Close::End)];
        loop {
            let first = self.i;
            while let Some((_, Tok::Minus)) = self.peek() {
                self.i += 1;
            }
            let signed = self.i > first
                && matches!(
                    self.peek(),
                    Some((_, Tok::Number { .. } | Tok::Fraction(_)))
                );
            let Some(level) = levels.last_mut() else {
                unreachable!("the text's own level stays open until the text is read")
            };
            level.signs = first..self.i - usize::from(signed);
            let mut value = match self.primary(&mut levels, signed)? {
                Some(value) => value,
                // A bracket opened: its first operand comes next.
                None => continue,
            };
            // A complete operand folds into the level holding it, and a
            // complete level into the one below, until an operator
            // continues a level or the text is read.
            loop {
                let Some(level) = levels.last_mut() else {
                    unreachable!("the text's own level stays open until the text is read")
                };
                for at in level.signs.clone().rev() {
                    let pos = self.toks[at].0;
                    value = Formula::neg(value)
                        .map_err(|error| ParseError::Dimension { pos, error })?;
                }
                level.signs = 0..0;
                value = fold(level.term.take(), value)?;
                let make: Option<Make> = match self.peek() {
                    Some((_, Tok::Star)) => Some(Formula::mul),
                    Some((_, Tok::Slash)) => Some(Formula::div),
                    Some((_, Tok::Ident(word))) if word == MOD => Some(Formula::modulo),
                    _ => None,
                };
                if let Some(make) = make {
                    level.term = Some((value, self.toks[self.i].0, make));
                    self.i += 1;
                    break;
                }
                value = fold(level.sum.take(), value)?;
                let make: Option<Make> = match self.peek() {
                    Some((_, Tok::Plus)) => Some(Formula::add),
                    Some((_, Tok::Minus)) => Some(Formula::sub),
                    _ => None,
                };
                if let Some(make) = make {
                    level.sum = Some((value, self.toks[self.i].0, make));
                    self.i += 1;
                    break;
                }
                let Some(level) = levels.pop() else {
                    unreachable!("the level just read is open")
                };
                match level.close {
                    Close::End => {
                        return match self.peek() {
                            None => Ok(value),
                            Some((pos, tok)) => Err(ParseError::TrailingInput {
                                pos: *pos,
                                found: tok.describe(),
                            }),
                        };
                    }
                    Close::Paren => {
                        self.expect(&Tok::RParen, "`)`")?;
                    }
                    Close::Call {
                        pos,
                        canonical,
                        function,
                        mut args,
                    } => {
                        args.push(value);
                        if let Some((_, Tok::Comma)) = self.peek() {
                            self.i += 1;
                            levels.push(Level::new(Close::Call {
                                pos,
                                canonical,
                                function,
                                args,
                            }));
                            break;
                        }
                        self.expect(&Tok::RParen, "`)` or `,`")?;
                        value = Self::apply(pos, canonical, function, args)?;
                    }
                }
            }
        }
    }

    /// `primary := NUMBER [UNIT] | IDENT '(' expr (',' expr)* ')' |
    /// IDENT | '(' expr ')'`: the operand at the cursor, or `None` once
    /// a bracket opens (its contents are the next operands read). A
    /// number is `negative` when the sign before it is its own.
    fn primary(
        &mut self,
        levels: &mut Vec<Level>,
        negative: bool,
    ) -> Result<Option<Formula>, ParseError> {
        match self.next() {
            Some((pos, Tok::Number { text, integral })) => {
                self.literal(pos, &text, integral, negative).map(Some)
            }
            Some((pos, Tok::Fraction(text))) => self.fraction(pos, &text, negative).map(Some),
            Some((pos, Tok::NotARatio(text))) => Err(ParseError::RatioPartNotInteger { pos, text }),
            Some((_, Tok::Ident(name)))
                if name == TURN && !matches!(self.peek(), Some((_, Tok::LParen))) =>
            {
                Ok(Some(Formula::turn()))
            }
            Some((pos, Tok::Ident(name))) => {
                if let Some((_, Tok::LParen)) = self.peek() {
                    let (canonical, function) = function(pos, &name)?;
                    self.expect(&Tok::LParen, "`(`")?;
                    levels.push(Level::new(Close::Call {
                        pos,
                        canonical,
                        function,
                        args: Vec::new(),
                    }));
                    Ok(None)
                } else if let Some((_, Tok::Dot)) = self.peek() {
                    self.expect(&Tok::Dot, "`.`")?;
                    let Some((at, word)) = self.peeked_ident() else {
                        return Err(self.unexpected("a length of a thread's size"));
                    };
                    self.i += 1;
                    let Some(which) = ThreadLength::of_word(&word) else {
                        return Err(ParseError::UnknownSizeLength { pos: at, word });
                    };
                    // `turn` is taken above, so an identifier here is a name.
                    let size = VarName::new(name.clone())
                        .map_err(|_| ParseError::UnknownParam { pos, name })?;
                    Ok(Some(Formula::named_size_length(size, which)))
                } else {
                    // Looked up by the lexed text (`VarName:
                    // Borrow<str>`), so the parser never mints a name
                    // of its own: the reference it builds is the
                    // table's key, and an identifier the table lacks
                    // is echoed as the bytes read.
                    match self.params.get_key_value(name.as_str()) {
                        Some((key, &dim)) => Ok(Some(Formula::named(key.clone(), dim))),
                        None => Err(ParseError::UnknownParam { pos, name }),
                    }
                }
            }
            Some((_, Tok::LParen)) => {
                levels.push(Level::new(Close::Paren));
                Ok(None)
            }
            Some((pos, tok)) => Err(ParseError::UnexpectedToken {
                pos,
                found: tok.describe(),
                expected: "a literal, parameter, call, or `(`",
            }),
            None => Err(ParseError::UnexpectedEnd {
                pos: self.end,
                expected: "a literal, parameter, call, or `(`",
            }),
        }
    }

    /// The refusal of the token at the cursor, where `expected` was
    /// required.
    fn unexpected(&self, expected: &'static str) -> ParseError {
        match self.peek() {
            Some((pos, tok)) => ParseError::UnexpectedToken {
                pos: *pos,
                found: tok.describe(),
                expected,
            },
            None => ParseError::UnexpectedEnd {
                pos: self.end,
                expected,
            },
        }
    }

    /// The identifier at the cursor, with its byte offset.
    fn peeked_ident(&self) -> Option<(usize, String)> {
        match self.peek() {
            Some((pos, Tok::Ident(name))) => Some((*pos, name.clone())),
            _ => None,
        }
    }

    /// The unit suffix at the cursor: the table row it names and how
    /// many tokens it spans.
    ///
    /// **LONGEST MATCH over consecutive identifier tokens** — two
    /// tokens joined by one space first, then one. The table carries a
    /// two-word symbol (`pi rad`), and a suffix is lexed as
    /// identifiers, so a suffix is a PHRASE and the longest spelling
    /// the closed table has wins.
    ///
    /// There is nothing to disambiguate: juxtaposition after a number
    /// means a unit and nothing else in this grammar, so a second
    /// identifier is never a param reference or a call that the long
    /// match could steal. The fallback exists for the shape `1 rad x`,
    /// where the two-word phrase is not a row and the one-word one is;
    /// `x` then refuses as an unexpected token, which is what it is.
    fn unit_suffix(&self) -> Option<(UnitDef, usize)> {
        let (_, first) = self.peeked_ident()?;
        if let Some((_, Tok::Ident(second))) = self.toks.get(self.i + 1)
            && let Some(unit) = unit_by_symbol(&format!("{first} {second}"))
        {
            return Some((unit, 2));
        }
        unit_by_symbol(&first).map(|unit| (unit, 1))
    }
    /// `NUMBER [UNIT]` (module docs' literal semantics): suffixed →
    /// continuous literal in canonical units (the unit's one door); bare
    /// integral → exact Count; bare real → Scalar. `negative` is the
    /// sign written before the number; a refusal names the number's own
    /// offset and text.
    fn literal(
        &mut self,
        pos: usize,
        text: &str,
        integral: bool,
        negative: bool,
    ) -> Result<Formula, ParseError> {
        // An identifier DIRECTLY after a number can only be a unit
        // suffix — juxtaposition means nothing else in this grammar.
        if let Some((upos, first)) = self.peeked_ident() {
            let Some((unit, consumed)) = self.unit_suffix() else {
                // Nothing matched at either length. The refusal names
                // the FIRST identifier and its own byte offset — the
                // token the reader has to change — rather than a
                // two-word phrase the table was merely asked about.
                return Err(ParseError::UnknownUnit {
                    pos: upos,
                    symbol: first,
                });
            };
            self.i += consumed;
            let number =
                quantity::Decimal::parse(text).ok_or_else(|| ParseError::MalformedNumber {
                    pos,
                    text: text.to_string(),
                })?;
            let number = if negative { number.negated() } else { number };
            // What the suffix MEASURES is one fact, asked once
            // (`UnitSym::measures`) rather than re-laddered here: the
            // literal door re-derives it from the same unit to check
            // the pairing, so a second ladder could only ever agree
            // with the first or make the check refuse a literal the
            // parser had already decided was well-dimensioned.
            //
            // The dimensionless row cannot come back through THIS
            // path — its symbol is the EMPTY string and a suffix here
            // is a parsed IDENTIFIER, never empty — so `Scalar` is an
            // answer only the bare-number path below produces, which
            // reaches it without a lookup.
            let dim = UnitSym::from_def(&unit).measures();
            // The literal REMEMBERS its authored unit (LIB-SWITCH §4g,
            // U8b): canonical value from the unit's one door, display
            // unit stored as presentation metadata for the formatter.
            return Formula::literal_with_unit(unit.canonical(&number), dim, unit)
                .map_err(|error| ParseError::Dimension { pos, error });
        }
        if integral {
            // Read with its sign, so `-9223372036854775808` is `i64::MIN`.
            let digits = if negative {
                format!("-{text}")
            } else {
                text.to_string()
            };
            let value: i64 = digits.parse().map_err(|_| ParseError::IntegerOverflow {
                pos,
                text: text.to_string(),
            })?;
            return Ok(Formula::count(value));
        }
        let written = if negative {
            format!("-{text}")
        } else {
            text.to_string()
        };
        let value: f64 = written.parse().map_err(|_| ParseError::MalformedNumber {
            pos,
            text: text.to_string(),
        })?;
        // The constant the decimal spells exactly ([`Ratio::from_decimal`],
        // the one copy of the rule), refused where it is out of range —
        // a number inside a formula is a constant (VR6). A bare decimal
        // alone is a value, so there the refusal is the written value
        // the decimal reads, its correctly-rounded double.
        //
        // [`Ratio::from_decimal`]: crate::expr::Ratio::from_decimal
        match crate::expr::Ratio::from_decimal(&written) {
            Ok(ratio) => Ok(Formula::ratio_leaf(ratio)),
            Err(_) if self.lone => {
                Formula::scalar(value).map_err(|error| ParseError::Dimension { pos, error })
            }
            Err(error) => Err(ParseError::Dimension { pos, error }),
        }
    }

    /// `INT '/' INT`: the rational constant, `negative` the sign
    /// written before it. A unit cannot follow a constant.
    fn fraction(&mut self, pos: usize, text: &str, negative: bool) -> Result<Formula, ParseError> {
        if let Some((upos, unit)) = self.peeked_ident() {
            return Err(ParseError::UnexpectedToken {
                pos: upos,
                found: unit,
                expected: "an operator after a constant (a unit suffixes a decimal, not a ratio)",
            });
        }
        let out = || ParseError::Dimension {
            pos,
            error: DimensionError::ConstantOutOfRange {
                text: text.to_string(),
            },
        };
        let (num, den) = text.split_once('/').ok_or_else(out)?;
        let num: i64 = if negative {
            format!("-{num}").parse()
        } else {
            num.parse()
        }
        .map_err(|_| out())?;
        let den: u64 = den.parse().map_err(|_| out())?;
        Formula::ratio(num, den).map_err(|error| ParseError::Dimension { pos, error })
    }

    /// A call's function applied to the arguments read inside its
    /// brackets, each through the corresponding fallible constructor.
    fn apply(
        pos: usize,
        canonical: &'static str,
        function: Function,
        args: Vec<Formula>,
    ) -> Result<Formula, ParseError> {
        let found = args.len();
        let mut it = args.into_iter();
        let built = match (function, it.next(), it.next(), it.next()) {
            (Function::Unary(make), Some(a), None, _) => make(a),
            (Function::Binary(make), Some(a), Some(b), None) => make(a, b),
            _ => {
                return Err(ParseError::WrongArity {
                    pos,
                    name: canonical,
                    expected: function.arity(),
                    found,
                });
            }
        };
        built.map_err(|error| ParseError::Dimension { pos, error })
    }
}

/// The AST's closed function vocabulary: the canonical name and
/// constructor of the function `name` calls.
fn function(pos: usize, name: &str) -> Result<(&'static str, Function), ParseError> {
    Ok(match name {
        "sin" => ("sin", Function::Unary(Formula::sin)),
        "cos" => ("cos", Function::Unary(Formula::cos)),
        "tan" => ("tan", Function::Unary(Formula::tan)),
        "scalar" => ("scalar", Function::Unary(Formula::count_to_scalar)),
        "atan2" => ("atan2", Function::Binary(Formula::atan2)),
        "min" => ("min", Function::Binary(Formula::min)),
        "max" => ("max", Function::Binary(Formula::max)),
        _ => {
            return Err(ParseError::UnknownFunction {
                pos,
                name: name.to_string(),
            });
        }
    })
}

#[cfg(test)]
mod tests {
    #![allow(clippy::expect_used)]

    use super::*;
    use crate::expr::MAX_NESTING;

    /// The parser keeps its own stack: text nested to the bound in calls
    /// and signs, and brackets nested far past it, read on a quarter of
    /// the wasm32 stack, which a frame per grammar level would exhaust
    /// several times over. Brackets nest no expression, so `1` in 10⁵ of
    /// them is the literal.
    #[test]
    fn the_parser_keeps_its_own_stack() {
        std::thread::Builder::new()
            .stack_size(test_utils::own_thread::WASM_STACK / 4)
            .spawn(|| {
                let open = MAX_NESTING - 1;
                let deep = 100_000;
                for (text, nesting) in [
                    (format!("{}1{}", "(".repeat(deep), ")".repeat(deep)), 1),
                    (
                        format!("{}1{}", "max(1, ".repeat(open), ")".repeat(open)),
                        MAX_NESTING,
                    ),
                    // The innermost sign is the literal's own.
                    (format!("{}1", "-".repeat(MAX_NESTING)), MAX_NESTING),
                ] {
                    let parsed = parse_formula(&text, &BTreeMap::new());
                    assert_eq!(parsed.map(|e| crate::Slot::nesting(&e)), Ok(nesting));
                }
            })
            .expect("the thread starts")
            .join()
            .expect("text nested to the bound parses on a small stack");
    }
}
