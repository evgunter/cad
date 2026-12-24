//! The Part 21 substrate (Leg A): tokenizer and exchange-structure
//! parser for the subset the writer emits — HEADER and DATA sections,
//! simple entity instances, and complex (multi-record) instances (the
//! writer's rational B-spline complexes, `SI_UNIT` records, and the
//! `GEOMETRIC_REPRESENTATION_CONTEXT`).
//!
//! Values stay close to the wire: numbers keep their raw token (reals
//! parse downstream with `str::parse::<f64>`, which round-trips the
//! writer's printer to identical bits, `-0.0` aside, which it prints as
//! `0.0`), strings are unescaped, and
//! typed parameters (`LENGTH_MEASURE(1e-9)`) are their own variant.
//! Errors are typed and carry the 1-based line number. A parameter
//! nested more than [`MAX_NESTING`] lists deep refuses as a syntax
//! error at the line where it crosses the bound.

use std::collections::BTreeMap;

use crate::error::StepImportError;

/// One parsed Part 21 parameter value.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Value {
    /// `$` — the unset parameter.
    Null,
    /// `*` — the derived/redeclared parameter.
    Star,
    /// `#id` — an entity instance reference.
    Ref(u64),
    /// A numeric token, kept raw (parsed on demand — integer slots
    /// and real slots read the same token differently).
    Number(String),
    /// A string literal, unescaped (`''` → `'`, `\\` → `\`).
    Str(String),
    /// An enumeration value: `.METRE.` → `METRE`.
    Enum(String),
    /// A parenthesized list.
    List(Vec<Value>),
    /// A typed parameter: `LENGTH_MEASURE(1e-9)`.
    Typed(String, Vec<Value>),
}

/// One record of an instance: keyword + argument list. A simple
/// instance has one; a complex instance has one per component, in
/// file order.
pub(crate) type Record = (String, Vec<Value>);

/// One `#id = …;` entity instance.
#[derive(Clone, Debug)]
pub(crate) struct Instance {
    /// The records: `len() == 1` for a simple instance, one per
    /// component for a complex `( A(..) B(..) … )` instance.
    pub(crate) records: Vec<Record>,
    /// Where the instance stands in the DATA section: its order among the
    /// section's instances, from 0. An entity id says nothing about
    /// where its instance is written.
    pub(crate) position: usize,
}

/// A parsed exchange file: header records (in file order) and the
/// data section keyed by instance id (deterministic B-tree order).
#[derive(Debug)]
pub(crate) struct StepFile {
    /// HEADER section records, in file order.
    pub(crate) header: Vec<Record>,
    /// DATA section instances by id.
    pub(crate) data: BTreeMap<u64, Instance>,
}

/// How many parameter lists may nest, a record's own argument list
/// counting as the first. The deepest aggregate a STEP schema declares
/// (a B-spline volume's `LIST OF LIST OF LIST` of points) is four with
/// its record's list; the bound keeps the parse, and every walk over a
/// [`Value`] (its derived `Drop`, `Clone`, `PartialEq`, `Debug`),
/// within the smallest stack an import runs on: about 5 KiB per level,
/// measured on a debug x86_64 build (wasm32 not measured).
pub(crate) const MAX_NESTING: usize = 32;

/// The refusal past [`MAX_NESTING`], whose number it states.
const NESTING_REFUSAL: &str = "a parameter nested at most 32 lists deep (this one nests \
     deeper, which no STEP schema does: the file is damaged or was not \
     written by a STEP exporter — re-export it from its source)";

/// Character cursor with 1-based line tracking.
struct Cursor<'a> {
    text: &'a [u8],
    pos: usize,
    line: usize,
}

impl<'a> Cursor<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            text: text.as_bytes(),
            pos: 0,
            line: 1,
        }
    }

    fn syntax(&self, expected: &'static str) -> StepImportError {
        StepImportError::Syntax {
            line: self.line,
            expected,
        }
    }

    /// Skips whitespace and `/* … */` comments.
    fn skip_ws(&mut self) {
        loop {
            match self.text.get(self.pos) {
                Some(b'\n') => {
                    self.line += 1;
                    self.pos += 1;
                }
                Some(c) if c.is_ascii_whitespace() => self.pos += 1,
                Some(b'/') if self.text.get(self.pos + 1) == Some(&b'*') => {
                    self.pos += 2;
                    while self.pos < self.text.len() {
                        if self.text[self.pos] == b'\n' {
                            self.line += 1;
                        }
                        if self.text[self.pos] == b'*' && self.text.get(self.pos + 1) == Some(&b'/')
                        {
                            self.pos += 2;
                            break;
                        }
                        self.pos += 1;
                    }
                }
                _ => break,
            }
        }
    }

    fn peek(&self) -> Option<u8> {
        self.text.get(self.pos).copied()
    }

    /// Consumes `token` (exact bytes) after whitespace, or errors.
    fn expect(&mut self, token: &str, expected: &'static str) -> Result<(), StepImportError> {
        self.skip_ws();
        if self.text[self.pos..].starts_with(token.as_bytes()) {
            self.pos += token.len();
            Ok(())
        } else {
            Err(self.syntax(expected))
        }
    }

    /// A standard keyword: `[A-Z_][A-Z0-9_-]*` (the writer emits only
    /// standard keywords; user-defined `!` keywords are out of subset
    /// and fail as syntax).
    fn keyword(&mut self) -> Result<String, StepImportError> {
        self.skip_ws();
        let start = self.pos;
        while let Some(c) = self.peek() {
            if c.is_ascii_uppercase()
                || c == b'_'
                || c == b'-'
                || (c.is_ascii_digit() && self.pos > start)
            {
                self.pos += 1;
            } else {
                break;
            }
        }
        if self.pos == start {
            return Err(self.syntax("an entity keyword"));
        }
        // The byte range is ASCII by construction.
        Ok(String::from_utf8_lossy(&self.text[start..self.pos]).into_owned())
    }

    /// An unsigned decimal integer (entity ids).
    fn integer(&mut self, expected: &'static str) -> Result<u64, StepImportError> {
        self.skip_ws();
        let start = self.pos;
        while self.peek().is_some_and(|c| c.is_ascii_digit()) {
            self.pos += 1;
        }
        if self.pos == start {
            return Err(self.syntax(expected));
        }
        String::from_utf8_lossy(&self.text[start..self.pos])
            .parse()
            .map_err(|_| self.syntax(expected))
    }

    /// A string literal (after the opening `'`): `''` unescapes to
    /// `'`, `\\` to `\`. Content is the Part 21 basic alphabet only —
    /// a raw byte outside it, or an undecoded control directive
    /// (`\S\`, `\X2\…`), refuses typed rather than mangling.
    ///
    /// **The match arm below is where the reader's band is decided.**
    /// The crate states it in exactly two other places — the refusal
    /// word a caller reads, twenty lines down, and the row that pins
    /// both bounds (`tests/parser.rs`'s
    /// `part21_basic_alphabet_bounds_on_the_read_path`). This doc
    /// names the alphabet without repeating its numbers.
    ///
    /// **The band is a DISCLOSED COPY of one rule.** `step_export`'s
    /// `quoted` is the mirror of this reader on the write path, over
    /// the same paragraph of the same standard. They are stated
    /// separately because the two crates share no dependency but the
    /// kernel, which is no home for a text-format constant
    /// (`docs/DESIGN.md`'s `## Layering`); the edge that does exist
    /// is this crate's DEV-dependency on `step-export` for the
    /// round-trip oracle, which cannot carry a shipped constant. A
    /// leaf crate below both would be the workspace's own precedent
    /// (`test-utils`) and is a heavy answer for one range. If Part
    /// 21's alphabet is ever read differently, both sites move. The
    /// identical band in `stl`'s `SolidName` is NOT this rule and
    /// does not move with it (that site says so).
    ///
    /// **Wrapped literals (M7-4 Leg A).** ST-Developer folds its output
    /// at column ~72 wherever it happens to be, including the middle of
    /// a string, with no continuation character: the record is one
    /// logical line the writer physically broke. A raw `\n` (or
    /// `\r\n`) inside a literal is therefore *spliced out* — the two
    /// halves are one word (`…batt` ⁄ `ery…` is `battery`) — while the
    /// line counter still advances so later errors keep their true
    /// line. This is a lexical un-fold, not a decode: no character is
    /// invented, and every other non-basic byte (a lone `\r`, a raw
    /// tab, a UTF-8 lead byte) still refuses typed.
    fn string_body(&mut self) -> Result<String, StepImportError> {
        let mut out = String::new();
        loop {
            match self.peek() {
                Some(b'\'') => {
                    self.pos += 1;
                    if self.peek() == Some(b'\'') {
                        out.push('\'');
                        self.pos += 1;
                    } else {
                        return Ok(out);
                    }
                }
                Some(b'\\') if self.text.get(self.pos + 1) == Some(&b'\\') => {
                    out.push('\\');
                    self.pos += 2;
                }
                Some(b'\\') => {
                    return Err(self.syntax(
                        "a doubled backslash (a Part 21 string control directive — \
                         \\X2\\ / \\X\\ / \\S\\ — is outside the imported subset: \
                         these encode annotation text the import never consumes, and \
                         decoding one would put invented characters in a name)",
                    ));
                }
                // The writer's physical fold: spliced out, line counted.
                Some(b'\r') if self.text.get(self.pos + 1) == Some(&b'\n') => {
                    self.line += 1;
                    self.pos += 2;
                }
                Some(b'\n') => {
                    self.line += 1;
                    self.pos += 1;
                }
                Some(c) if (0x20..=0x7E).contains(&c) => {
                    out.push(c as char);
                    self.pos += 1;
                }
                Some(_) => {
                    return Err(
                        self.syntax("a Part 21 basic-alphabet string character (0x20..=0x7E)")
                    );
                }
                None => return Err(self.syntax("a terminated string literal")),
            }
        }
    }

    /// One parameter value, inside `depth` enclosing parameter lists.
    fn value(&mut self, depth: usize) -> Result<Value, StepImportError> {
        self.skip_ws();
        match self.peek() {
            Some(b'$') => {
                self.pos += 1;
                Ok(Value::Null)
            }
            Some(b'*') => {
                self.pos += 1;
                Ok(Value::Star)
            }
            Some(b'#') => {
                self.pos += 1;
                Ok(Value::Ref(self.integer("an entity id after '#'")?))
            }
            Some(b'\'') => {
                self.pos += 1;
                Ok(Value::Str(self.string_body()?))
            }
            Some(b'.') => {
                // Enumeration: .NAME. (LOGICALs .T./.F./.U. included).
                self.pos += 1;
                let start = self.pos;
                while self
                    .peek()
                    .is_some_and(|c| c.is_ascii_alphanumeric() || c == b'_')
                {
                    self.pos += 1;
                }
                let name = String::from_utf8_lossy(&self.text[start..self.pos]).into_owned();
                if name.is_empty() || self.peek() != Some(b'.') {
                    return Err(self.syntax("an enumeration value '.NAME.'"));
                }
                self.pos += 1;
                Ok(Value::Enum(name))
            }
            Some(b'(') => {
                self.pos += 1;
                Ok(Value::List(self.value_list(depth)?))
            }
            Some(c) if c == b'+' || c == b'-' || c.is_ascii_digit() => {
                let start = self.pos;
                self.pos += 1;
                while self.peek().is_some_and(|c| {
                    c.is_ascii_digit()
                        || c == b'.'
                        || c == b'E'
                        || c == b'e'
                        || c == b'+'
                        || c == b'-'
                }) {
                    self.pos += 1;
                }
                Ok(Value::Number(
                    String::from_utf8_lossy(&self.text[start..self.pos]).into_owned(),
                ))
            }
            Some(c) if c.is_ascii_uppercase() => {
                // Typed parameter: KEYWORD(args).
                let kw = self.keyword()?;
                self.expect("(", "'(' after a typed parameter keyword")?;
                Ok(Value::Typed(kw, self.value_list(depth)?))
            }
            _ => Err(self.syntax("a parameter value")),
        }
    }

    /// The remainder of a `( … )` list after the opening parenthesis,
    /// inside `outer` enclosing lists: entering it is the one place the
    /// depth grows and is checked.
    fn value_list(&mut self, outer: usize) -> Result<Vec<Value>, StepImportError> {
        let depth = outer + 1;
        if depth > MAX_NESTING {
            return Err(self.syntax(NESTING_REFUSAL));
        }
        let mut out = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b')') {
            self.pos += 1;
            return Ok(out);
        }
        loop {
            out.push(self.value(depth)?);
            self.skip_ws();
            match self.peek() {
                Some(b',') => self.pos += 1,
                Some(b')') => {
                    self.pos += 1;
                    return Ok(out);
                }
                _ => return Err(self.syntax("',' or ')' in a parameter list")),
            }
        }
    }

    /// One record: `KEYWORD(args)`.
    fn record(&mut self) -> Result<Record, StepImportError> {
        let kw = self.keyword()?;
        self.expect("(", "'(' after an entity keyword")?;
        Ok((kw, self.value_list(0)?))
    }
}

/// Parses a whole exchange file (module docs).
pub(crate) fn parse_file(text: &str) -> Result<StepFile, StepImportError> {
    let mut c = Cursor::new(text);
    c.expect("ISO-10303-21;", "the 'ISO-10303-21;' exchange-file magic")?;
    c.expect("HEADER;", "the HEADER section")?;
    let mut header = Vec::new();
    loop {
        c.skip_ws();
        if c.text[c.pos..].starts_with(b"ENDSEC;") {
            c.pos += "ENDSEC;".len();
            break;
        }
        let record = c.record()?;
        c.expect(";", "';' after a header record")?;
        header.push(record);
    }
    c.expect("DATA;", "the DATA section")?;
    let mut data = BTreeMap::new();
    loop {
        c.skip_ws();
        if c.text[c.pos..].starts_with(b"ENDSEC;") {
            c.pos += "ENDSEC;".len();
            break;
        }
        let line = c.line;
        c.expect("#", "'#id = …;' or 'ENDSEC;' in the DATA section")?;
        let id = c.integer("an entity id after '#'")?;
        c.expect("=", "'=' after the entity id")?;
        c.skip_ws();
        let records = if c.peek() == Some(b'(') {
            // Complex (multi-record) instance.
            c.pos += 1;
            let mut records = Vec::new();
            loop {
                c.skip_ws();
                if c.peek() == Some(b')') {
                    c.pos += 1;
                    break;
                }
                records.push(c.record()?);
            }
            records
        } else {
            vec![c.record()?]
        };
        c.expect(";", "';' after an entity instance")?;
        let position = data.len();
        if data.insert(id, Instance { records, position }).is_some() {
            return Err(StepImportError::Syntax {
                line,
                expected: "a unique entity id (this id is defined twice)",
            });
        }
    }
    c.expect("END-ISO-10303-21;", "the 'END-ISO-10303-21;' trailer")?;
    Ok(StepFile { header, data })
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::{MAX_NESTING, NESTING_REFUSAL, Value, parse_file};
    use crate::{ImportOptions, StepImportError, import_step};
    use test_utils::own_thread::on_the_smallest_stack;

    /// The three ways a parameter nests: a plain list, a typed
    /// parameter, and a list inside one record of a complex instance.
    const SHAPES: [&str; 3] = ["list", "typed", "complex"];

    /// A file whose one entity, on line 8, nests `nesting` lists deep in
    /// `shape`, its record's own list included.
    fn nested(shape: &str, nesting: usize) -> String {
        let levels = nesting - 1;
        let close = ")".repeat(levels);
        let entity = match shape {
            "list" => format!("#1=CARTESIAN_POINT('',{}1{close});", "(".repeat(levels)),
            "typed" => format!("#1=X('',{}1{close});", "LENGTH_MEASURE(".repeat(levels)),
            "complex" => format!("#1=(A(1) B({}1{close}));", "(".repeat(levels)),
            _ => panic!("unknown shape {shape}"),
        };
        format!(
            "ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION((''),'2;1');\n\
             FILE_NAME('','',(''),(''),'','','');\nFILE_SCHEMA(('AUTOMOTIVE_DESIGN'));\n\
             ENDSEC;\nDATA;\n{entity}\nENDSEC;\nEND-ISO-10303-21;\n"
        )
    }

    /// One list past the bound, and the item's hundred-thousand-deep
    /// crash shape, refuse typed through the import door on the smallest
    /// stack an import runs on, in every shape. The line is the one
    /// where the nesting crosses the bound, here the entity's own.
    #[test]
    fn a_nesting_past_the_bound_refuses_typed_on_the_smallest_stack() {
        for shape in SHAPES {
            for nesting in [MAX_NESTING + 1, 100_000] {
                let refused = on_the_smallest_stack(move || {
                    import_step(
                        &nested(shape, nesting),
                        &ImportOptions::default(),
                        geom_core::Tol::witness(),
                    )
                    .err()
                });
                let Some(StepImportError::Syntax { line, expected }) = refused else {
                    panic!(
                        "{shape} nesting {nesting}: expected the typed syntax refusal, \
                         got {refused:?}"
                    );
                };
                assert_eq!(
                    (line, expected),
                    (8, NESTING_REFUSAL),
                    "{shape} nesting {nesting}: the refusal names the crossing line and the bound"
                );
            }
        }
    }

    /// At the bound the file gets past the parser in every shape, and
    /// the value every derived walk recurses over (clone, compare,
    /// format, drop) fits the same stack.
    #[test]
    fn a_nesting_at_the_bound_is_not_refused_for_depth() {
        on_the_smallest_stack(|| {
            for shape in SHAPES {
                let text = nested(shape, MAX_NESTING);
                let outcome =
                    import_step(&text, &ImportOptions::default(), geom_core::Tol::witness());
                assert!(
                    !matches!(
                        outcome,
                        Err(StepImportError::Syntax { expected, .. }) if expected == NESTING_REFUSAL
                    ),
                    "{shape}: a nesting at the bound is not refused for depth"
                );
                let file = parse_file(&text).expect("a nesting at the bound parses");
                let records = &file.data[&1].records;
                let copy = records.clone();
                assert_eq!(&copy, records, "{shape}: the clone compares equal");
                let debug = format!("{records:?}");
                assert_eq!(
                    debug.matches("List(").count() + debug.matches("Typed(").count(),
                    MAX_NESTING - 1,
                    "{shape}: every list below the record's own is in the value"
                );
            }
        });
    }

    #[test]
    fn the_refusal_states_the_bound_it_enforces() {
        assert!(
            NESTING_REFUSAL.contains(&format!("at most {MAX_NESTING} lists")),
            "{NESTING_REFUSAL}"
        );
    }

    /// A file whose HEADER carries `body` verbatim and whose DATA
    /// section is empty — the lexical rows need no entities.
    fn header_only(body: &str) -> String {
        format!("ISO-10303-21;\nHEADER;\n{body}\nENDSEC;\nDATA;\nENDSEC;\nEND-ISO-10303-21;")
    }

    /// Leg A: ST-Developer folds a long literal at column ~72 with no
    /// continuation character. The two halves are one word, and the
    /// line counter still advances (the `#` after the fold reports
    /// its true line).
    #[test]
    fn a_string_folded_across_a_raw_newline_splices_back_into_one_word() {
        let file = parse_file(&header_only("FILE_NAME('328 2500mAh batt\nery.step');")).unwrap();
        assert_eq!(file.header[0].0, "FILE_NAME");
        assert_eq!(
            file.header[0].1,
            [Value::Str("328 2500mAh battery.step".to_owned())]
        );
    }

    /// The same fold with NIST's CRLF line endings: `\r\n` is one
    /// break, not a carriage return inside the word.
    #[test]
    fn a_crlf_fold_splices_the_same_way_and_a_lone_cr_still_refuses() {
        let file = parse_file(&header_only("FILE_NAME('asserted c\r\nonnectivities');")).unwrap();
        assert_eq!(
            file.header[0].1,
            [Value::Str("asserted connectivities".to_owned())]
        );
        let lone = parse_file(&header_only("FILE_NAME('asserted c\ronnectivities');"));
        assert!(
            lone.unwrap_err()
                .render()
                .contains("basic-alphabet string character"),
            "a lone CR is not a fold — it stays outside the basic alphabet"
        );
    }

    /// The fold does not swallow the line count: an error after two
    /// folded literals still names the line it is on.
    #[test]
    fn folding_advances_the_line_counter() {
        let err = parse_file(&header_only("FILE_NAME('a\nb');\nFILE_SCHEMA(@);"))
            .unwrap_err()
            .render();
        // Line 1 is the magic, 2 the HEADER keyword, 3 the literal's
        // first half, 4 its folded tail; the bad record is on 5.
        assert!(err.contains("line 5"), "got {err}");
    }

    /// Fusion/ST-Developer annotate each argument slot with a comment
    /// inside the record; comments are whitespace at every position.
    #[test]
    fn comments_inside_an_entity_record_are_whitespace() {
        let file = parse_file(&header_only(
            "FILE_NAME(\n/* name */ 'x',\n/* stamp */ 'y');",
        ))
        .unwrap();
        assert_eq!(
            file.header[0].1,
            [Value::Str("x".to_owned()), Value::Str("y".to_owned())]
        );
    }

    /// `\X2\` stays a typed refusal that names the directive family —
    /// it encodes annotation text the import never consumes, and
    /// decoding it would put invented characters in a name.
    #[test]
    fn an_x2_control_directive_refuses_typed_naming_the_directive() {
        let err = parse_file(&header_only(r"FILE_NAME('\X2\30D530A9\X0\');"))
            .unwrap_err()
            .render();
        assert!(err.contains(r"\X2\"), "got {err}");
    }
}
