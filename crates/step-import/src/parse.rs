//! The Part 21 substrate (Leg A): tokenizer and exchange-structure
//! parser for the subset the writer emits — HEADER and DATA sections,
//! simple entity instances, and complex (multi-record) instances (the
//! writer's rational B-spline complexes, `SI_UNIT` records, and the
//! `GEOMETRIC_REPRESENTATION_CONTEXT`).
//!
//! Values stay close to the wire: numbers keep their raw token (reals
//! parse downstream with `str::parse::<f64>`, which round-trips the
//! writer's printer to identical bits, `-0.0` aside, which it prints as
//! `0.0`), strings keep the bytes the file wrote ([`UndecodedString`]),
//! and typed parameters (`LENGTH_MEASURE(1e-9)`) are their own variant.
//! The file is bytes and need not be UTF-8.
//! Errors are typed and carry the 1-based line number. A parameter
//! nested more than [`MAX_NESTING`] lists deep refuses as a syntax
//! error at the line where it crosses the bound.

use std::collections::BTreeMap;

use crate::error::StepImportError;

/// The bytes a file wrote between a string literal's apostrophes,
/// **undecoded**: `''` is still two apostrophes, a control directive
/// (`\X\`, `\X2\`, `\X4\`, `\S\`) still its letters, and an exporter's
/// line fold still a line break.
///
/// These bytes are not text. ISO 10303-21 says what the directives mean,
/// but exporters also write raw bytes outside its basic alphabet in
/// whatever encoding they were using, and nothing in the file need say
/// which. So a string's text is asked for where it is wanted, exactly or
/// with a typed refusal, and a name that cannot be read costs that reader
/// the name and no one the file. **No reader wants one today** (no
/// geometry, unit or schema check reads a string), so there is no decoder
/// here.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct UndecodedString(Vec<u8>);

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
    /// A string literal, as the file wrote it.
    Str(UndecodedString),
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
    bytes: &'a [u8],
    pos: usize,
    line: usize,
}

impl<'a> Cursor<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self {
            bytes,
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

    /// Skips whitespace and `/* … */` comments. A comment that never
    /// closes refuses at the line that opened it.
    fn skip_ws(&mut self) -> Result<(), StepImportError> {
        loop {
            match self.bytes.get(self.pos) {
                Some(b'\n') => {
                    self.line += 1;
                    self.pos += 1;
                }
                Some(c) if c.is_ascii_whitespace() => self.pos += 1,
                Some(b'/') if self.bytes.get(self.pos + 1) == Some(&b'*') => {
                    let opened = self.line;
                    self.pos += 2;
                    loop {
                        if self.pos >= self.bytes.len() {
                            return Err(StepImportError::Syntax {
                                line: opened,
                                expected: "a terminated comment (the one opened on this line \
                                           never closes)",
                            });
                        }
                        if self.bytes[self.pos] == b'\n' {
                            self.line += 1;
                        }
                        if self.bytes[self.pos] == b'*'
                            && self.bytes.get(self.pos + 1) == Some(&b'/')
                        {
                            self.pos += 2;
                            break;
                        }
                        self.pos += 1;
                    }
                }
                _ => return Ok(()),
            }
        }
    }

    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    /// Consumes `token` (exact bytes) after whitespace, or errors.
    fn expect(&mut self, token: &str, expected: &'static str) -> Result<(), StepImportError> {
        self.skip_ws()?;
        if self.bytes[self.pos..].starts_with(token.as_bytes()) {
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
        self.skip_ws()?;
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
        Ok(String::from_utf8_lossy(&self.bytes[start..self.pos]).into_owned())
    }

    /// An unsigned decimal integer (entity ids).
    fn integer(&mut self, expected: &'static str) -> Result<u64, StepImportError> {
        self.skip_ws()?;
        let start = self.pos;
        while self.peek().is_some_and(|c| c.is_ascii_digit()) {
            self.pos += 1;
        }
        if self.pos == start {
            return Err(self.syntax(expected));
        }
        String::from_utf8_lossy(&self.bytes[start..self.pos])
            .parse()
            .map_err(|_| self.syntax(expected))
    }

    /// Steps past the line breaks at the cursor, counting them. An
    /// exporter folds its output at a column wherever that falls, inside
    /// a string and inside a directive too, so a break is no character of
    /// the string.
    fn skip_folds(&mut self) {
        loop {
            match (self.peek(), self.bytes.get(self.pos + 1)) {
                (Some(b'\n'), _) => self.pos += 1,
                (Some(b'\r'), Some(b'\n')) => self.pos += 2,
                _ => return,
            }
            self.line += 1;
        }
    }

    /// Takes the string's next byte if `wanted` admits it.
    fn string_byte(&mut self, wanted: impl FnOnce(u8) -> bool) -> bool {
        self.skip_folds();
        let taken = self.peek().is_some_and(wanted);
        self.pos += usize::from(taken);
        taken
    }

    /// The rest of a string literal, after its opening `'`: every byte up
    /// to the `'` that closes it, kept as written ([`UndecodedString`]).
    ///
    /// Only what decides where the literal ends is read: `''` is an
    /// apostrophe, and so is the `'` of `\S\'`, whose directive takes the
    /// one character after it. The other directives are stepped over
    /// whole, so that the `\` that ends one is not paired with the `\`
    /// that opens the next. A `\` that opens none of them is a byte like
    /// any other.
    ///
    /// That `\S\` takes an apostrophe is the grammar of ISO 10303-21:2016
    /// (its `PAGE` directive) from memory: its text was not at hand.
    fn string_body(&mut self) -> Result<UndecodedString, StepImportError> {
        let (start, opened) = (self.pos, self.line);
        loop {
            self.skip_folds();
            let Some(byte) = self.peek() else {
                return Err(StepImportError::Syntax {
                    line: opened,
                    expected: "a terminated string literal (the one opened on this line never \
                               closes)",
                });
            };
            self.pos += 1;
            match byte {
                b'\'' => {
                    let end = self.pos - 1;
                    if !self.string_byte(|c| c == b'\'') {
                        return Ok(UndecodedString(self.bytes[start..end].to_vec()));
                    }
                }
                b'\\' => {
                    if self.string_byte(|c| c == b'S') {
                        if self.string_byte(|c| c == b'\\') {
                            self.string_byte(|_| true);
                        }
                    } else if self.string_byte(|c| c == b'X') {
                        self.string_byte(|c| matches!(c, b'0' | b'2' | b'4'));
                        self.string_byte(|c| c == b'\\');
                    } else if self.string_byte(|c| c == b'P') {
                        self.string_byte(|c| c.is_ascii_uppercase());
                        self.string_byte(|c| c == b'\\');
                    } else if self.string_byte(|c| matches!(c, b'N' | b'F')) {
                        self.string_byte(|c| c == b'\\');
                    } else {
                        self.string_byte(|c| c == b'\\');
                    }
                }
                _ => {}
            }
        }
    }

    /// One parameter value, inside `depth` enclosing parameter lists.
    fn value(&mut self, depth: usize) -> Result<Value, StepImportError> {
        self.skip_ws()?;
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
                let name = String::from_utf8_lossy(&self.bytes[start..self.pos]).into_owned();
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
                    String::from_utf8_lossy(&self.bytes[start..self.pos]).into_owned(),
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
        self.skip_ws()?;
        if self.peek() == Some(b')') {
            self.pos += 1;
            return Ok(out);
        }
        loop {
            out.push(self.value(depth)?);
            self.skip_ws()?;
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
pub(crate) fn parse_file(bytes: &[u8]) -> Result<StepFile, StepImportError> {
    let mut c = Cursor::new(bytes);
    c.expect("ISO-10303-21;", "the 'ISO-10303-21;' exchange-file magic")?;
    c.expect("HEADER;", "the HEADER section")?;
    let mut header = Vec::new();
    loop {
        c.skip_ws()?;
        if c.bytes[c.pos..].starts_with(b"ENDSEC;") {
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
        c.skip_ws()?;
        if c.bytes[c.pos..].starts_with(b"ENDSEC;") {
            c.pos += "ENDSEC;".len();
            break;
        }
        let line = c.line;
        c.expect("#", "'#id = …;' or 'ENDSEC;' in the DATA section")?;
        let id = c.integer("an entity id after '#'")?;
        c.expect("=", "'=' after the entity id")?;
        c.skip_ws()?;
        let records = if c.peek() == Some(b'(') {
            // Complex (multi-record) instance.
            c.pos += 1;
            let mut records = Vec::new();
            loop {
                c.skip_ws()?;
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
    use super::{MAX_NESTING, NESTING_REFUSAL, UndecodedString, Value, parse_file};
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
                        nested(shape, nesting),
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
                let file = parse_file(text.as_bytes()).expect("a nesting at the bound parses");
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

    /// The strings of a header record whose argument list is `args`.
    fn strings(args: &[u8]) -> Vec<Vec<u8>> {
        let file = header_only("FILE_NAME(@);");
        let (before, after) = file.split_once('@').unwrap();
        let file = parse_file(&[before.as_bytes(), args, after.as_bytes()].concat())
            .unwrap_or_else(|e| panic!("{}: {}", args.escape_ascii(), e.render()));
        file.header[0]
            .1
            .iter()
            .map(|value| match value {
                Value::Str(UndecodedString(bytes)) => bytes.clone(),
                other => panic!("a string, got {other:?}"),
            })
            .collect()
    }

    /// Each literal is kept byte for byte and ends where it ends: the
    /// string after it is read as its own.
    #[test]
    fn a_string_is_kept_as_written_and_ends_at_its_own_apostrophe() {
        for body in [
            &b""[..],
            b"o''brien",
            b"''",
            br"C:\\parts\\",
            // A path whose exporter did not double its backslashes.
            br"C:\parts\",
            br"\X\E9t\X\E9",
            br"\X2\30D530A9\X0\",
            br"\X4\0001F600\X0\",
            br"\PA\Stra\S\_e",
            // `\S\'` is one character, whatever stands before it.
            br"\S\'",
            br"\S\'''",
            br"\X2\00E9\X0\\S\'",
            br"\PA\\S\'",
            br"\N\\S\'",
            br"\F\\S\'",
            // And `\\` is one too, so these have no directive.
            br"\\S\\",
            br"\\S\''",
            // An exporter's fold, in a word, a directive and a doubled
            // apostrophe.
            b"328 2500mAh batt\nery.step",
            b"asserted c\r\nonnectivities",
            b"\\S\n\\\r\n'",
            b"o'\n'brien",
            b"o'\r\n'",
            // Latin-1, UTF-8, and Shift-JIS whose last byte is a `\`.
            b"\xe9t\xe9",
            "フォ".as_bytes(),
            b"\x83\\",
            b"\t\r\x00\x7f",
        ] {
            let args = [b"'", body, b"','next'"].concat();
            assert_eq!(strings(&args), [body, b"next"], "{}", body.escape_ascii());
        }
    }

    /// Every fold counts its line, inside a directive too, so an error
    /// after one names the line it is on.
    #[test]
    fn folding_advances_the_line_counter() {
        let err = parse_file(header_only("FILE_NAME('a\nb\\S\r\n\\\nc');\nX(@);").as_bytes())
            .unwrap_err()
            .render();
        // The literal opens on line 3 and folds three times.
        assert!(err.contains("line 7"), "got {err}");
    }

    /// A comment that never closes names the line that opened it, not the
    /// end of the file, where the parser finds out.
    #[test]
    fn an_unterminated_comment_refuses_at_the_line_that_opened_it() {
        let err = parse_file(header_only("FILE_NAME('a');\n/* open\nX();").as_bytes())
            .unwrap_err()
            .render();
        assert!(
            err.contains("line 4") && err.contains("terminated comment"),
            "got {err}"
        );
    }

    /// Fusion/ST-Developer annotate each argument slot with a comment
    /// inside the record; comments are whitespace at every position.
    #[test]
    fn comments_inside_an_entity_record_are_whitespace() {
        assert_eq!(
            strings(b"\n/* name */ 'x',\n/* stamp */ 'y'"),
            [&b"x"[..], b"y"]
        );
    }
}
