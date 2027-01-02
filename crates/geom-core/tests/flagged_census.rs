//! **Every shipped call of a door that cites a ledger row names a row
//! the ledger has** (the standing rule on
//! [`geom_core::k_stats::decide_flagged`]; issue #214). Shipped means a
//! crate's `src/` tree: fixtures and demos carry prose reasons instead of
//! rows and are not counted, and an in-file `#[cfg(test)]` module is
//! counted (the safe direction; move such a fixture to `tests/`).
//!
//! **The doors are read off their home.** Every `pub` fn of
//! `geom_core::k_stats` (methods and `pub(…)` included, `#[cfg(test)]`
//! out, as the least-band gate reads it) that takes a row-like parameter,
//! a text type beside `name` (`&str`, `String`, an alias the home gives
//! one) or a name holding `row`, is a door, its row at
//! that parameter's index, unless [`NON_ROW_DOORS`] names it
//! ([`home_doors`]): `unlogged`, `check_unlogged`, `respell`,
//! `steer`, `quote`, `decide_flagged` and its reporting form today, and a door added there
//! tomorrow with no list here to update. A door of the home is that
//! module's fn, not its verb: a call counts when it goes through
//! `k_stats` (or an `as` name of it, or `self` in the home), or bare
//! where the name resolves to an import of it, in a group, by glob or
//! renamed; a method door's `.m(` and `Type::m(` count too. A fn that
//! forwards a `&'static str` parameter to a door's row is a door in its
//! own right, keyed on its name, and its callers are checked
//! ([`forwarding_door`]), to a fixed point.
//!
//! **Scopes are read off a parse** ([`source_scope`]): a bare name
//! resolves to its innermost binding, a `use`, a `let`, a closure's or a
//! pattern's binding, a parameter or an item, as Rust resolves it, so a
//! call inside another binding of the door's name is that other meaning
//! and a field or a method binds nothing. An import whose path stays in
//! the file (`use super::choose`, `use self::m::choose`, a glob of a
//! glob) and a `self::`/`super::` call are followed to the import that
//! leaves it, a path's head read first in the block around it. This
//! census asks only its own question of what the parse resolves.
//!
//! **What the census cannot read, it lists rather than skips**: a row
//! that is not a string literal and not a forwarded parameter; a
//! forwarded parameter something rebinds before the call; a door named
//! without a call (a fn pointer, a binding); a door's name inside a
//! macro whose arguments do not parse as expressions, or in a
//! `macro_rules!` body; a bare call of a door's name that nothing in its
//! file resolves (no import, or a glob that leaves the file with nothing
//! behind it); a `self::`/`super::` path, called or imported, that
//! leaves the file; a name with two `#[cfg]`-kept bindings, the door
//! among them; a `pub use` re-export of a door or of the module under
//! another name. Each is a
//! site citing no row. A home fn with two row-like parameters, a stale
//! [`NON_ROW_DOORS`] entry and a file that does not parse stop it.
//!
//! **Blind spots, stated:** a call a macro generates; a door whose row
//! reaches it inside a struct argument, or as a type named for text
//! outside the home (the shape `k_stats`' header rules out); and what a
//! glob other than `k_stats::*` brings in: the binding behind it is read
//! in its place, so a glob that does define the door's name over an
//! outer import of the door is read as the door.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use source_scope::{Arg, Bound, Callee, Event, Source};

/// One shipped call site: where it is, and the row it cites.
#[derive(Debug)]
struct Site {
    file: PathBuf,
    line: usize,
    ledger_row: String,
}

/// What a door call cites as its ledger row.
enum Cite {
    /// A string literal: the row itself.
    Row(String),
    /// An identifier passed straight through: a wrapper's forwarding,
    /// which [`forwarding_door`] resolves.
    Forwarded {
        ident: String,
        bound: Option<Bound>,
        around: Option<usize>,
    },
}

/// The home of the doors, under the crates directory, and the module a
/// call reaches them through.
const HOME: &str = "geom-core/src/k_stats.rs";
const HOME_MODULE: &str = "k_stats";

/// A door that cites a ledger row: its name, the row's argument index
/// (from 0), and, for a door of the home, the file that defines it. A
/// door of the home is reached through [`HOME_MODULE`] or an import of
/// it ([`door_calls_in`]); a forwarding wrapper ([`forwarding_door`]) is
/// keyed on its name alone, which reads every same-named call as one of
/// its sites: the loud direction.
///
/// A door of the home defined in an `impl` is a method: a `.m(` or
/// `Type::m(` call of it is a site too, its row one argument later in
/// the second form when it takes `self`.
#[derive(Clone, Debug, PartialEq)]
struct Door {
    name: String,
    cite: usize,
    home: Option<PathBuf>,
    method: bool,
    receiver: bool,
}

/// The home's `pub` fns that take a row-like parameter and cite no
/// ledger row: each must be one ([`home_doors`] refuses a stale entry).
/// `new` is the mark sites' constructors (`QuerySite`, `TestSite`), whose
/// `words` say what a site asks; `one_sided`, `passed`, `prove_one_sided`,
/// `proved`, `reading`, `shown`, `step`, `stepped` and `supersede` take a site's
/// `why`, an argument in words and no row.
const NON_ROW_DOORS: [&str; 11] = [
    "one_sided",
    "identity_pass_set",
    "new",
    "passed",
    "prove_one_sided",
    "proved",
    "reading",
    "shown",
    "step",
    "stepped",
    "supersede",
];

/// Whether a parameter reads as a ledger row: a name holding `row`, or,
/// under any name but the predicate's `name`, a type that names `str` or
/// `String` (`&'static str`, `&str`, `String`, `Cow<str>`) or one of
/// `texts`, the home's aliases of those, and is no list. A list of text,
/// `[&'static str; 2]` or `&'static [String]`, is predicate names, as
/// `name` is, unless its name holds `row`.
fn row_like(p: &source_scope::Param, texts: &[String]) -> bool {
    let Some(name) = p.name.as_deref() else {
        return false;
    };
    name.contains("row")
        || (name != "name"
            && !p.ty.list
            && p.ty
                .idents
                .iter()
                .any(|w| w == "str" || w == "String" || texts.contains(w)))
}

/// The home's `type` aliases of a text type (`str`, `String`, or another
/// such alias), to a fixed point.
fn text_aliases(src: &Source) -> Vec<String> {
    let mut texts: Vec<String> = Vec::new();
    loop {
        let before = texts.len();
        for alias in &src.type_aliases {
            let texty = alias
                .rhs
                .iter()
                .any(|w| w == "str" || w == "String" || texts.contains(w));
            if texty && !texts.contains(&alias.name) {
                texts.push(alias.name.clone());
            }
        }
        if texts.len() == before {
            return texts;
        }
    }
}

/// `text`, parsed: a file that does not parse stops the census.
fn parse(path: &Path, text: &str) -> Source {
    source_scope::read(text).unwrap_or_else(|e| {
        panic!(
            "{} does not parse ({e}): this census reads scopes off a parse, so a file it \
             cannot parse is a file it cannot check",
            path.display()
        )
    })
}

/// **The roster is the home's signatures**: every `pub` fn of `home`
/// (outside `#[cfg(test)]`, methods included) that takes a row-like
/// parameter ([`row_like`]) is a door, its row at that parameter's
/// index, unless [`NON_ROW_DOORS`] names it. A door added to the home is
/// read here the day it is written, whatever it calls its row, and no
/// list beside it names it. A fn with two row-like parameters is one this
/// census cannot classify, and stops it.
fn home_doors(home: &Path, text: &str) -> Vec<Door> {
    home_doors_but(home, text, &NON_ROW_DOORS)
}

/// [`home_doors`] with the non-doors `but`.
fn home_doors_but(home: &Path, text: &str, but: &[&str]) -> Vec<Door> {
    let src = parse(home, text);
    let texts = text_aliases(&src);
    let mut doors = Vec::new();
    let mut takers = Vec::new();
    for f in &src.fns {
        if !f.public || f.in_test {
            continue;
        }
        let rows: Vec<usize> = (0..f.params.len())
            .filter(|&i| row_like(&f.params[i], &texts))
            .collect();
        let cite = match rows.as_slice() {
            [] => continue,
            [one] => *one,
            _ => panic!(
                "{}'s `{}` takes two row-like parameters ({:?}): this census cannot tell which \
                 is its ledger row. Name one `ledger_row`, or teach `home_doors` the shape.",
                home.display(),
                f.name,
                f.params.iter().map(|p| p.name.clone()).collect::<Vec<_>>()
            ),
        };
        takers.push(f.name.clone());
        if !but.contains(&f.name.as_str()) {
            doors.push(Door {
                name: f.name.clone(),
                cite,
                home: Some(home.to_path_buf()),
                method: f.in_impl,
                receiver: f.receiver,
            });
        }
    }
    for nd in but {
        assert!(
            takers.iter().any(|t| t == nd),
            "NON_ROW_DOORS names `{nd}`, which is no `pub` fn of {} with a row-like parameter: \
             drop the stale entry",
            home.display()
        );
    }
    assert!(
        !doors.is_empty(),
        "{} defines no `pub` fn taking a ledger row: the roster this census reads came back empty",
        home.display()
    );
    doors
}

/// A source file read once for every door, its events indexed by every
/// name they reach ([`Event::reaches`]: their own, and the item each
/// import they resolve through ends at, so `choose as pick` is found
/// under `choose`). [`reach`] matches a binding by the same followed
/// paths, so the index and the match are one alias rule.
struct Scanned<'a> {
    path: &'a Path,
    src: Source,
    by_name: std::collections::HashMap<String, Vec<usize>>,
}

impl<'a> Scanned<'a> {
    fn of(path: &'a Path, text: &str) -> Self {
        let src = parse(path, text);
        let mut by_name: std::collections::HashMap<String, Vec<usize>> =
            std::collections::HashMap::new();
        for (i, ev) in src.events.iter().enumerate() {
            for name in ev.reaches() {
                by_name.entry(name.to_string()).or_default().push(i);
            }
        }
        Scanned { path, src, by_name }
    }
}

/// Whether `path` ends with the segments `tail`.
fn ends(path: &[String], tail: &[&str]) -> bool {
    path.len() >= tail.len() && path[path.len() - tail.len()..].iter().eq(tail.iter())
}

/// How one event reaches a door.
enum Reach {
    /// A site of the door, its row at this argument index.
    Site(usize),
    /// A bare call of the door's own name that nothing in the file
    /// resolves.
    Unresolved,
    /// A `self::`/`super::` path of the door's name, called or imported,
    /// that leaves the file's modules.
    LeavesFile,
    /// The door's name inside macro tokens this census cannot parse.
    InMacro,
    /// The name resolves to more than one binding here, one of them the
    /// door (`#[cfg]`-kept declarations, or globs that each bring it in).
    Ambiguous,
    /// Not the door.
    No,
}

/// How a binding of `ev`'s name reaches `door`. A followed import
/// reaches it when its path ends at the home's item
/// ([`Bound::targets`], the rule [`Scanned::of`] indexes by); a glob of
/// the home brings in the door's own name; what lies behind any other
/// glob is read in its place.
fn reach_bound(b: Option<&Bound>, ev: &Event, door: &Door, in_home: bool) -> Reach {
    let own = ev.name == door.name;
    let called = ev.args.is_some();
    match b {
        Some(Bound::Use { path, .. }) if ends(path, &[HOME_MODULE, &door.name]) => {
            Reach::Site(door.cite)
        }
        Some(Bound::Glob { paths, behind }) => {
            if own && paths.iter().any(|g| ends(g, &[HOME_MODULE, "*"])) {
                Reach::Site(door.cite)
            } else if behind.is_some() {
                reach_bound(behind.as_deref(), ev, door, in_home)
            } else if own && called {
                Reach::Unresolved
            } else {
                Reach::No
            }
        }
        Some(Bound::Item) if own && in_home => Reach::Site(door.cite),
        Some(Bound::Ambiguous(all)) => {
            if all
                .iter()
                .any(|b| matches!(reach_bound(Some(b), ev, door, in_home), Reach::Site(_)))
            {
                Reach::Ambiguous
            } else {
                Reach::No
            }
        }
        // An import the parse could not place: still headed by `super` or
        // `self` after following, it points past this file's modules, so
        // it may be the door.
        Some(Bound::Use { path, .. })
            if matches!(path.first().map(String::as_str), Some("super" | "self"))
                && path.last() == Some(&door.name) =>
        {
            Reach::LeavesFile
        }
        None if own && called => Reach::Unresolved,
        _ => Reach::No,
    }
}

/// How `ev` reaches `door`, given the file's module qualifiers `quals`.
fn reach(ev: &Event, door: &Door, quals: &[String], in_home: bool) -> Reach {
    let own = ev.name == door.name;
    if door.home.is_none() {
        return match (own, &ev.callee) {
            (false, _) => Reach::No,
            (true, Callee::Macro) => Reach::InMacro,
            (true, _) => Reach::Site(door.cite),
        };
    }
    match &ev.callee {
        Callee::Bare(b) => reach_bound(b.as_ref(), ev, door, in_home),
        Callee::Path {
            qualifier,
            resolved,
        } => {
            if resolved.is_some() {
                let r = reach_bound(resolved.as_ref(), ev, door, in_home);
                if !matches!(r, Reach::No) {
                    return r;
                }
            }
            if !own {
                return Reach::No;
            }
            let q = qualifier.as_deref().unwrap_or("");
            let through = quals.iter().any(|m| m == q);
            let typed = door.method && q.starts_with(char::is_uppercase);
            let in_file_head = matches!(q, "self" | "super");
            match (through, typed) {
                (true, _) => Reach::Site(door.cite),
                (false, true) => Reach::Site(door.cite + usize::from(door.receiver)),
                // `self::`/`super::` the parse could not follow: the path
                // leaves this file's modules, so it may be the door.
                (false, false) if in_file_head && resolved.is_none() && ev.args.is_some() => {
                    Reach::LeavesFile
                }
                (false, false) => Reach::No,
            }
        }
        Callee::Method if own && door.method => Reach::Site(door.cite),
        Callee::Macro if own => Reach::InMacro,
        _ => Reach::No,
    }
}

/// Every site of `door` in `file`, with what each cites at the row's
/// index; an identifier is a [`Cite::Forwarded`].
///
/// **A door named and not called is a site citing no row**: a fn
/// pointer (`let f = choose;`), anything that reaches the door other than
/// by a call this census can read. A `pub use` re-export of the door, or
/// of the module under another name, is one too: its importers reach the
/// door by a path this census does not read.
fn door_calls_in(file: &Scanned, door: &Door) -> Vec<(usize, Cite)> {
    let in_home = door.home.as_deref() == Some(file.path);
    let mut out = Vec::new();
    let mut quals = vec![HOME_MODULE.to_string()];
    if in_home {
        quals.push("self".to_string());
    }
    if door.home.is_some() {
        for leaf in &file.src.uses {
            let module = ends(&leaf.path, &[HOME_MODULE]);
            let is_door = ends(&leaf.path, &[HOME_MODULE, &door.name]);
            let glob = ends(&leaf.path, &[HOME_MODULE, "*"]);
            if let (Some(a), true) = (&leaf.alias, module)
                && a != "_"
            {
                quals.push(a.clone());
            }
            if !in_home && leaf.public && (is_door || glob || (module && leaf.alias.is_some())) {
                let what = match (&leaf.alias, module) {
                    (Some(a), true) => format!("the module `{HOME_MODULE}` as `{a}`"),
                    _ => format!("`{}`", door.name),
                };
                out.push((
                    leaf.line,
                    Cite::Row(format!(
                        "<re-exports {what} (`pub use {}`): its importers reach the door by a \
                         path this census does not read>",
                        leaf.path.join("::")
                    )),
                ));
            }
        }
    }
    let events = file.by_name.get(&door.name).map_or(&[][..], Vec::as_slice);
    for ev in events.iter().map(|&i| &file.src.events[i]) {
        let name = &ev.name;
        let cite_at = match reach(ev, door, &quals, in_home) {
            Reach::No => continue,
            Reach::Unresolved => {
                out.push((
                    ev.line,
                    Cite::Row(format!(
                        "<calls `{name}` bare where nothing in this file resolves it: import \
                         it from `{HOME_MODULE}`, or qualify it>"
                    )),
                ));
                continue;
            }
            Reach::LeavesFile => {
                out.push((
                    ev.line,
                    Cite::Row(format!(
                        "<reaches `{name}` by a `self::`/`super::` path, called or imported, \
                         that leaves this file's modules, so this census cannot follow it: \
                         import it from `{HOME_MODULE}`, or qualify it>"
                    )),
                ));
                continue;
            }
            Reach::Ambiguous => {
                out.push((
                    ev.line,
                    Cite::Row(format!(
                        "<calls `{name}` where it resolves to more than one binding, the door \
                         among them (`#[cfg]`-kept declarations, or globs): this census reads \
                         none of them; give the name one binding>"
                    )),
                ));
                continue;
            }
            Reach::InMacro => {
                out.push((
                    ev.line,
                    Cite::Row(format!(
                        "<names `{name}` inside a macro whose arguments this census cannot \
                         parse>"
                    )),
                ));
                continue;
            }
            Reach::Site(at) => at,
        };
        let Some(args) = &ev.args else {
            out.push((
                ev.line,
                Cite::Row(format!(
                    "<names `{name}` without calling it: a fn pointer, a binding or a macro \
                     argument this census cannot follow>"
                )),
            ));
            continue;
        };
        let cited = args.get(cite_at).unwrap_or_else(|| {
            panic!(
                "{}:{}: `{name}` call with fewer than {} arguments",
                file.path.display(),
                ev.line,
                cite_at + 1
            )
        });
        out.push((
            ev.line,
            match cited {
                Arg::Str(row) => Cite::Row(row.clone()),
                Arg::Ident { name, bound } => Cite::Forwarded {
                    ident: name.clone(),
                    bound: bound.clone(),
                    around: ev.enclosing_fn,
                },
                Arg::Other => panic!(
                    "{}:{}: a door's site cites its ledger row as an expression, not a string \
                     literal. The census can only verify literals; give the site its row \
                     directly, or teach this test to resolve the indirection — do not leave it \
                     unchecked.",
                    file.path.display(),
                    ev.line
                ),
            },
        ));
    }
    out
}

/// The sites of `doors` in `files`, wrappers resolved to a fixed point
/// ([`forwarding_door`]).
fn door_sites(files: &[(PathBuf, String)], doors: &[Door]) -> Vec<Site> {
    let scanned: Vec<Scanned> = files.iter().map(|(p, t)| Scanned::of(p, t)).collect();
    door_sites_in(&scanned, doors)
}

/// [`door_sites`] over files already read.
fn door_sites_in(scanned: &[Scanned], doors: &[Door]) -> Vec<Site> {
    door_sites_among(scanned, doors, doors)
}

/// The sites of `doors`, some of the home's `roster`: a door of the home
/// that forwards its row to one of `doors` is a door of its own, whose
/// sites are not theirs.
fn door_sites_among(scanned: &[Scanned], doors: &[Door], roster: &[Door]) -> Vec<Site> {
    let mut known: Vec<Door> = doors.to_vec();
    let mut hits: Vec<Site> = Vec::new();
    let mut next = 0;
    while next < known.len() {
        let door = known[next].clone();
        next += 1;
        for file in scanned {
            let path = &file.path.to_path_buf();
            for (line, found) in door_calls_in(file, &door) {
                match found {
                    Cite::Row(ledger_row) => hits.push(Site {
                        file: path.clone(),
                        line,
                        ledger_row,
                    }),
                    Cite::Forwarded {
                        ident,
                        bound,
                        around,
                    } => {
                        let around = around.map(|i| &file.src.fns[i]);
                        match forwarding_door(around, &ident, bound.as_ref()) {
                            Ok((name, cite)) => {
                                // A door of the home forwarding to another is
                                // already on the roster; any other wrapper is a
                                // door keyed on its name.
                                let own = roster.iter().any(|d| {
                                    d.home.as_ref() == Some(path)
                                        && d.name == name
                                        && d.cite == cite
                                });
                                let wrapper = Door {
                                    name,
                                    cite,
                                    home: None,
                                    method: false,
                                    receiver: false,
                                };
                                if !own && !known.contains(&wrapper) {
                                    known.push(wrapper);
                                }
                            }
                            Err(why) => hits.push(Site {
                                file: path.clone(),
                                line,
                                ledger_row: format!("<forwards `{ident}`, {why}>"),
                            }),
                        }
                    }
                }
            }
        }
    }
    hits.sort_by(|a, b| (&a.file, a.line, &a.ledger_row).cmp(&(&b.file, b.line, &b.ledger_row)));
    // Only an identical citation is a duplicate: two door calls on one line
    // citing different rows are two sites, and each row is checked.
    hits.dedup_by(|a, b| a.file == b.file && a.line == b.line && a.ledger_row == b.ledger_row);
    hits
}

/// **The door a forwarding call makes of the fn around it** (`around`):
/// where that fn takes `ident` as a `&'static str` parameter, its name
/// and that parameter's index.
///
/// **The parameter must be what the call's `ident` resolves to.** A
/// `let`, a closure's parameter or a pattern that binds `ident` again
/// between the fn's head and the call (`bound`, as the parse resolves it)
/// means the caller's literal is not the row the door receives: refused,
/// as a site citing no row, rather than read as a forwarding.
fn forwarding_door(
    around: Option<&source_scope::FnItem>,
    ident: &str,
    bound: Option<&Bound>,
) -> Result<(String, usize), String> {
    let f = around.ok_or_else(|| "outside any fn".to_string())?;
    let index = f
        .params
        .iter()
        .position(|p| p.name.as_deref() == Some(ident) && p.ty.static_str)
        .ok_or_else(|| "which is no `&'static str` parameter of the fn around it".to_string())?;
    match bound {
        Some(Bound::Param { fn_name, index: i }) if *fn_name == f.name && *i == index => {
            Ok((f.name.clone(), index))
        }
        _ => Err(format!(
            "which the body of `{}` names before the call, so it may be rebound",
            f.name
        )),
    }
}

/// Every `.rs` file under each crate's `src/`, with its text.
fn shipped_files() -> Vec<(PathBuf, String)> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(crates_root()).expect("crates dir listing") {
        let src = entry.expect("dir entry").path().join("src");
        if src.is_dir() {
            for path in test_utils::source::rust_sources(&src) {
                let text = std::fs::read_to_string(&path).expect("readable source file");
                files.push((path, text));
            }
        }
    }
    files
}

/// geom-core sits at <workspace>/crates/geom-core.
fn crates_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates dir")
        .to_path_buf()
}

/// The home's row-citing doors, read off its signatures.
fn shipped_doors() -> Vec<Door> {
    let home = crates_root().join(HOME);
    let text = std::fs::read_to_string(&home).expect("readable k_stats home");
    home_doors(&home, &text)
}

/// The shipped files, read and parsed once per process.
fn shipped_scanned() -> &'static [Scanned<'static>] {
    static FILES: std::sync::OnceLock<Vec<(PathBuf, String)>> = std::sync::OnceLock::new();
    static SCANNED: std::sync::OnceLock<Vec<Scanned<'static>>> = std::sync::OnceLock::new();
    SCANNED.get_or_init(|| {
        FILES
            .get_or_init(shipped_files)
            .iter()
            .map(|(p, t)| Scanned::of(p, t))
            .collect()
    })
}

#[test]
fn every_shipped_site_cites_a_ledger_row_that_exists() {
    // Pinned red at every row since SHELL PR 12068 (an opened shell's mode): ledger
    // row F105 argues `**Kind: search.**`, and its one site reads through
    // `check_unlogged`, which is neither a steer nor a scope
    // (`work/shell/the-f105-row-argues-a-search-that-no-door-steers.md`).
    test_utils::pinned_red::row(
        geom_core::Tol::witness().eps(),
        &test_utils::pinned_red::every_row(),
        "every shipped site cites a ledger row",
        &["F105 states `**Kind: search.**` and no door that says so cites it"],
        every_shipped_site_cites_a_ledger_row_that_exists_row,
    );
}

/// The row [`every_shipped_site_cites_a_ledger_row_that_exists`] runs, under its pin.
fn every_shipped_site_cites_a_ledger_row_that_exists_row() {
    let doors = shipped_doors();
    let hits = door_sites_in(shipped_scanned(), &doors);
    let audit = crates_root()
        .parent()
        .expect("workspace root")
        .join("docs/predicate-dimension-audit.md");
    let text = std::fs::read_to_string(&audit).expect("readable predicate-dimension audit");
    // Rows are `- **F13** …` bullets; F1's heading carries a
    // parenthetical before the closing `**`, so the number is read up
    // to the first non-digit.
    let rows: BTreeSet<String> = text
        .lines()
        .filter_map(|l| l.strip_prefix("- **F"))
        .map(|r| {
            let digits: String = r.chars().take_while(char::is_ascii_digit).collect();
            format!("F{digits}")
        })
        .filter(|r| r.len() > 1)
        .collect();
    assert!(
        !rows.is_empty(),
        "no `- **FNN**` row bullets found in {}: the ledger's format changed and this check \
         became vacuous",
        audit.display()
    );
    for site in &hits {
        assert!(
            rows.contains(&site.ledger_row),
            "{}:{} cites ledger row `{}`, which {} does not have. The rule the parameter \
             stands for is that a flagged site is argued for in the audit; a citation that \
             resolves to nothing is a string. Rows present: {:?}",
            site.file.display(),
            site.line,
            site.ledger_row,
            audit.display(),
            rows
        );
    }
    every_pick_is_of_the_kind_its_row_states(&doors, &text);
}

/// **The doors of a pick off the record, and the kind each says its pick
/// is** (`k_stats::Pick`), as a ledger row spells it.
const PICK_KINDS: [(&str, &str); 3] = [
    ("respell", "**Kind: spelling.**"),
    ("steer", "**Kind: search.**"),
    ("steer_at", "**Kind: search.**"),
];

/// **The doors that take a whole run off the log, or drop it**, each under a
/// row: what they hold off is argued by the row's kind.
const SCOPES: [&str; 4] = [
    "unlogged",
    "unlogged_but_escalations",
    "dropped_under",
    "trial",
];

/// **What a run off the log is to the answer**, as a row that a scope cites
/// states it, exactly one:
/// - a *spelling*, its candidates one value;
/// - a *search*, its pick steering what is decided on its own afterwards;
/// - an *answer*, the run handing on what holds of every member whichever
///   way it went;
/// - an *aside*, nothing that a leaf hands on, certifies or refuses by
///   reading it.
const SCOPE_KINDS: [&str; 4] = [
    "**Kind: spelling.**",
    "**Kind: search.**",
    "**Kind: answer.**",
    "**Kind: aside.**",
];

/// What is wrong with the rows that the scopes cite: one that states no
/// kind, or more than one, or a word that is no kind.
fn scopes_unmatched(cited: &BTreeSet<String>, ledger: &[(String, String)]) -> Vec<String> {
    ledger
        .iter()
        .filter(|(n, _)| cited.contains(n))
        .filter_map(|(n, row)| {
            let said = row.matches("**Kind: ").count();
            let kinds = SCOPE_KINDS.iter().filter(|k| row.contains(**k)).count();
            (said != 1 || kinds != 1).then(|| {
                format!("{n} states {said} kinds, {kinds} of them known, and a scope cites it")
            })
        })
        .collect()
}

/// Each ledger row's number with its text; a number that stands twice is
/// two rows.
fn ledger_rows(text: &str) -> Vec<(String, String)> {
    let mut rows: Vec<(String, String)> = Vec::new();
    for line in text.lines() {
        if let Some(of) = line.strip_prefix("- **F") {
            let digits: String = of.chars().take_while(char::is_ascii_digit).collect();
            rows.push((format!("F{digits}"), String::new()));
        }
        if let Some((_, row)) = rows.last_mut() {
            row.push_str(line);
            row.push('\n');
        }
    }
    rows
}

/// What is wrong between the picks' `sites`, each with its kind, and the
/// ledger: a row that does not state the kind of a door that cites it, a
/// kind that a row states and no door of it cites, a row that states both
/// kinds (a door of one could then cite the argument of the other), a number
/// two rows hold.
///
/// `scoped` are the rows that a scope cites, which argue their own kind.
fn kinds_unmatched(
    sites: &[(&'static str, String)],
    scoped: &BTreeSet<String>,
    ledger: &[(String, String)],
) -> Vec<String> {
    let mut out = Vec::new();
    for (kind, cited) in sites {
        let of: Vec<_> = ledger.iter().filter(|(n, _)| n == cited).collect();
        match of[..] {
            [(_, row)] if row.contains(kind) => {}
            [_] => out.push(format!(
                "{cited} does not state `{kind}`, which a door that cites it says"
            )),
            _ => out.push(format!("{cited} is {} rows", of.len())),
        }
    }
    for (n, row) in ledger {
        if PICK_KINDS[..2].iter().all(|(_, kind)| row.contains(kind)) {
            out.push(format!("{n} states both kinds, and a row argues one"));
        }
        for (_, kind) in &PICK_KINDS[..2] {
            if row.contains(kind)
                && !scoped.contains(n)
                && !sites.iter().any(|(k, cited)| k == kind && cited == n)
            {
                out.push(format!(
                    "{n} states `{kind}` and no door that says so cites it"
                ));
            }
        }
    }
    out
}

/// **Every pick off the record is of the kind its ledger row argues**: a
/// row that a `respell` cites says that its candidates are one value, a row
/// that a `steer` cites that its pick steers a search, and a row that says
/// either is cited so. It checks that the claim is made, and not that it is
/// true. Asked by [`every_shipped_site_cites_a_ledger_row_that_exists`],
/// which pays for the scan.
fn every_pick_is_of_the_kind_its_row_states(doors: &[Door], ledger: &str) {
    let sites: Vec<(&'static str, String)> = PICK_KINDS
        .iter()
        .flat_map(|&(name, kind)| {
            let door: Vec<Door> = doors.iter().filter(|d| d.name == name).cloned().collect();
            assert_eq!(door.len(), 1, "`{name}` is one door of the home");
            door_sites_in(shipped_scanned(), &door)
                .into_iter()
                .map(move |s| (kind, s.ledger_row))
        })
        .collect();
    assert!(
        sites.len() > PICK_KINDS.len(),
        "the picks' sites are read: {sites:?}"
    );
    let scopes: Vec<Door> = doors
        .iter()
        .filter(|d| SCOPES.contains(&d.name.as_str()))
        .cloned()
        .collect();
    assert_eq!(
        scopes.len(),
        SCOPES.len(),
        "each scope is a door of the home"
    );
    let scoped: BTreeSet<String> = door_sites_among(shipped_scanned(), &scopes, doors)
        .into_iter()
        .map(|s| s.ledger_row)
        .collect();
    let rows = ledger_rows(ledger);
    let mut wrong = kinds_unmatched(&sites, &scoped, &rows);
    wrong.extend(scopes_unmatched(&scoped, &rows));
    assert!(wrong.is_empty(), "the ledger:\n{}", wrong.join("\n"));
}

/// The reading of the kinds, on a planted ledger: each way that a door and
/// its row part is told, and a pair that agrees is not.
#[test]
fn a_pick_and_its_row_part_in_five_ways() {
    let [spelling, search] = [PICK_KINDS[0].1, PICK_KINDS[1].1];
    let ledger = |text: &str| ledger_rows(text);
    let agreed = format!("- **F1** a\n  {spelling} x\n- **F2** b\n  {search} y\n");
    let sites = [(spelling, "F1".to_string()), (search, "F2".to_string())];
    let none = BTreeSet::new();
    assert!(kinds_unmatched(&sites, &none, &ledger(&agreed)).is_empty());
    for (what, text, of) in [
        (
            "the other kind",
            format!("- **F1** a\n  {search} x\n"),
            &sites[..1],
        ),
        ("no kind", "- **F1** a\n".to_string(), &sites[..1]),
        ("a kind nothing cites", agreed.clone(), &sites[..1]),
        (
            "one row of both kinds",
            format!("- **F1** a\n  {spelling} x\n  {search} y\n"),
            &[sites[0].clone(), (search, "F1".to_string())][..],
        ),
        (
            "one number twice",
            format!("{agreed}- **F1** c\n  {spelling} z\n"),
            &sites[..],
        ),
    ] {
        assert!(
            !kinds_unmatched(of, &none, &ledger(&text)).is_empty(),
            "{what}"
        );
    }
}

/// The reading of a scope's kind, on a planted ledger: a row that states one
/// is passed, whichever it is, and one with none, two, or a word that is no
/// kind is told. A row that no scope cites is not asked.
#[test]
fn a_scope_and_its_row_part_in_three_ways() {
    let cited: BTreeSet<String> = ["F1".to_string()].into();
    let wrong = |row: &str| {
        let text = format!("- **F1** a\n  {row}\n- **F2** b\n");
        !scopes_unmatched(&cited, &ledger_rows(&text)).is_empty()
    };
    for kind in SCOPE_KINDS {
        assert!(!wrong(kind), "{kind}");
    }
    let [spelling, search, ..] = SCOPE_KINDS;
    assert!(wrong("no kind at all"));
    assert!(wrong(&format!("{spelling} x\n  {search} y")));
    assert!(wrong("**Kind: guess.** z"));
}

/// The `(file, row)` of each site, in [`door_sites`]' order.
fn rows_of(sites: &[Site]) -> Vec<(String, String)> {
    sites
        .iter()
        .map(|s| (s.file.display().to_string(), s.ledger_row.clone()))
        .collect()
}

fn planted(name: &str, text: &str) -> (PathBuf, String) {
    (PathBuf::from(name), text.to_string())
}

/// **The roster is the home's signatures**: every `pub` fn with a
/// row-like parameter is a door at that index, whatever the row is called
/// or typed, `pub(crate)` and methods included; a private fn, a `pub` fn
/// with none, one taking an array or slice of text (predicate names), a
/// `#[cfg(test)]` fn and a named non-door are not.
#[test]
fn the_doors_are_the_homes_fns_that_take_a_ledger_row() {
    let home = PathBuf::from("k_stats.rs");
    let doors = home_doors_but(
        &home,
        "pub fn fresh(ledger_row: &'static str) {}\n\
         fn private(ledger_row: &'static str) {}\n\
         pub fn decide<T: Decide>(name: &'static str, m: T, band: Band) -> S { m }\n\
         pub(crate) fn wrapped<T>(\n    name: &'static str,\n    ledger_row: &'static str,\n) {}\n\
         pub fn short(name: &'static str, ledger_row: &str) {}\n\
         pub fn renamed(name: &'static str, m: f64, audit: &'static str) {}\n\
         pub fn rebound(name: &'static str, mut ledger_row: &'static str) {}\n\
         pub fn by_row_name(m: f64, row: Row) {}\n\
         pub fn owned(name: &'static str, cited: String) {}\n\
         pub type Cite = &'static str;\npub type Cited = Option<Cite>;\n\
         pub fn aliased(name: &'static str, cited: Cited) {}\n\
         pub const fn constant(ledger_row: &'static str) {}\n\
         pub fn in_family(family: &'static str) {}\n\
         pub fn across(names: [&'static str; 2], band: Band) {}\n\
         pub fn listed(names: &[&str], band: Band) {}\n\
         pub fn one(label: [&'static str; 1]) {}\n\
         pub fn owned_list(labels: &[String]) {}\n\
         pub fn static_list(labels: &'static [&'static str]) {}\n\
         pub fn mut_list(labels: &mut [&str]) {}\n\
         pub fn mut_static_list(labels: &'a mut [String]) {}\n\
         pub fn row_list(rows: &'static [&'static str]) {}\n\
         impl Bracket {\n    pub fn cite(&self, ledger_row: &'static str) {}\n}\n\
         #[cfg(test)]\nmod tests {\n    pub fn in_a_test(ledger_row: &'static str) {}\n}\n",
        &["in_family"],
    );
    let read: Vec<(&str, usize, bool)> = doors
        .iter()
        .map(|d| (d.name.as_str(), d.cite, d.method))
        .collect();
    assert_eq!(
        read,
        [
            ("fresh", 0, false),
            ("wrapped", 1, false),
            ("short", 1, false),
            ("renamed", 2, false),
            ("rebound", 1, false),
            ("by_row_name", 1, false),
            ("owned", 1, false),
            ("aliased", 1, false),
            ("constant", 0, false),
            ("row_list", 0, false),
            ("cite", 0, true),
        ],
        "the home's row-citing doors"
    );
}

/// A non-door the home no longer defines is a stale entry.
#[test]
#[should_panic(expected = "drop the stale entry")]
fn a_stale_non_door_stops_the_census() {
    let _ = home_doors_but(
        Path::new("k_stats.rs"),
        "pub fn d(ledger_row: &str) {}\n",
        &["gone"],
    );
}

/// A fn with two row-like parameters is one the census cannot classify.
#[test]
#[should_panic(expected = "two row-like parameters")]
fn two_row_like_parameters_stop_the_census() {
    let _ = home_doors_but(
        Path::new("k_stats.rs"),
        "pub fn d(name: &'static str, a: &'static str, ledger_row: &str) {}\n",
        &[],
    );
}

/// **A forwarding wrapper is a door, and its callers are checked**: a fn
/// that takes the row as `&'static str` and passes it on is read as a door
/// with its row at that parameter's index, a wrapper of a wrapper too. Its
/// callers' literals are the sites. A forwarding of something that is no
/// such parameter (a caller's own non-`&'static str` parameter, a `const`,
/// a closure's argument) is a site citing no row; so is a parameter the
/// body may rebind before the call, and a wrapper named without a call.
#[test]
fn a_forwarding_wrapper_is_a_door_and_its_callers_cite_their_rows() {
    let home = "k_stats.rs";
    let files = [
        planted(
            home,
            "pub fn unlogged<R>(ledger_row: &'static str, w: W) -> R {\n    w()\n}\n\
             pub fn check_unlogged<T: Decide>(name: &'static str, m: T, band: B, ledger_row: &'static str) -> S {\n    unlogged(ledger_row, || m)\n}\n",
        ),
        planted(
            "wrap.rs",
            "use geom_core::k_stats::check_unlogged;\n\
             pub fn gated(g: G, m: f64, row: &'static str) -> S {\n    check_unlogged(g.name(), m, B, row)\n}\n\
             pub fn twice(m: f64, ledger: &'static str) -> S {\n    gated(G, m, ledger)\n}\n\
             pub fn shadowed(m: f64, row: &'static str) -> S {\n    let row = pick();\n    check_unlogged(\"n\", m, B, row)\n}\n\
             pub fn by_closure(m: f64, row: &'static str) -> S {\n    [1].map(|row| check_unlogged(\"n\", m, B, row))\n}\n\
             pub fn closure_only(m: f64) -> S {\n    let f = |row| check_unlogged(\"n\", m, B, row);\n    f(\"F9\")\n}\n",
        ),
        planted(
            "use.rs",
            "use geom_core::k_stats::check_unlogged;\n\
             const ROW: &str = \"F1\";\n\
             fn a() { gated(G, 1.0, \"F1\"); }\n\
             fn b() { twice(2.0, \"F2\"); }\n\
             fn c(row: R) { check_unlogged(\"n\", 3.0, B, row); }\n\
             fn d() { shadowed(1.0, \"F3\"); by_closure(1.0, \"F4\"); }\n\
             fn e() { let f = gated; f(G, 1.0, \"BAD\"); }\n\
             fn g() { gated(G, 1.0, ROW); }\n",
        ),
    ];
    let roster = home_doors_but(Path::new(home), &files[0].1, &[]);
    let no_param = "which is no `&'static str` parameter of the fn around it>";
    let rebound = |f: &str| {
        format!(
            "<forwards `row`, which the body of `{f}` names before the call, so it may be rebound>"
        )
    };
    let want: Vec<(String, String)> = [
        ("use.rs", "F1".to_string()),
        ("use.rs", "F2".to_string()),
        ("use.rs", format!("<forwards `row`, {no_param}")),
        (
            "use.rs",
            "<names `gated` without calling it: a fn pointer, a binding or a macro argument this \
             census cannot follow>"
                .to_string(),
        ),
        ("use.rs", format!("<forwards `ROW`, {no_param}")),
        ("wrap.rs", rebound("shadowed")),
        ("wrap.rs", rebound("by_closure")),
        ("wrap.rs", format!("<forwards `row`, {no_param}")),
    ]
    .into_iter()
    .map(|(f, r)| (f.to_string(), r))
    .collect();
    assert_eq!(
        rows_of(&door_sites(&files, &roster)),
        want,
        "the exact site set"
    );
}

/// **A door of the home is the home module's fn, not the verb**: a call
/// through `k_stats` (with or without angle brackets), through an `as`
/// name of it, or `self::` in the home, and a bare call of a name the file
/// imports from it (in a group, nested, by glob or renamed) are sites; so
/// is a method door's `.m(` and `Type::m(`. A method of another type,
/// another module's fn of the same name, a longer name, and a bare call
/// the file imports from elsewhere or binds itself are not. A bare call
/// nothing resolves (a `use super::*` child, no import at all) is a site
/// citing no row.
#[test]
fn a_door_of_the_home_is_its_modules_fn_and_not_the_verb() {
    let home = "k_stats.rs";
    let files = [
        planted(
            home,
            "pub fn choose<T: Decide>(name: &'static str, m: M<T>, ledger_row: &'static str) -> Pick {\n    Pick::Tie\n}\n\
             fn inner() { self::choose(\"n\", m, \"F0\"); }\n\
             impl Bracket {\n    pub fn cite(&self, ledger_row: &'static str) {}\n}\n",
        ),
        planted(
            "qualified.rs",
            "fn a() { geom_core::k_stats::choose(\"n\", m, \"F1\"); }\n",
        ),
        planted(
            "angled.rs",
            "fn a() { <k_stats>::choose(\"n\", m, \"F6\"); }\n",
        ),
        planted(
            "imported.rs",
            "use geom_core::k_stats::{Pick, choose};\nfn b() { choose(\"n\", m, \"F2\"); }\n",
        ),
        planted(
            "glob.rs",
            "use geom_core::k_stats::*;\nfn g() { choose(\"n\", m, \"F3\"); }\n",
        ),
        planted(
            "aliased.rs",
            "use geom_core::k_stats as ks;\nfn h() { ks::choose(\"n\", m, \"F4\"); }\n",
        ),
        planted(
            "renamed.rs",
            "use geom_core::{Band, k_stats::{self, choose as pick}};\nfn i() { pick(\"n\", m, \"F5\"); }\n",
        ),
        planted(
            "method.rs",
            "fn j(b: Bracket) { b.cite(\"F7\"); Bracket::cite(&b, \"F8\"); }\n",
        ),
        planted(
            "child.rs",
            "use super::*;\nfn k() { choose(\"n\", m, \"F9\"); }\n",
        ),
        planted("unimported.rs", "fn e() { choose(n, k); }\n"),
        planted(
            "elsewhere.rs",
            "use rand::seq::SliceRandom;\nuse other::choose;\nfn c() { v.choose(&mut rng); }\nfn d() { other::choose(1, 2); choose(1, 2); }\n\
             fn f() { k_stats::choose_x(1); my_k_stats::choose(1, 2); }\n",
        ),
        planted(
            "bound.rs",
            "fn l() { let choose = |a, b| a; choose(1, 2); }\nfn cite() {}\nfn m() { x.other(); }\n",
        ),
    ];
    let roster = home_doors_but(Path::new(home), &files[0].1, &[]);
    let unresolved = "<calls `choose` bare where nothing in this file resolves it: import it from \
                      `k_stats`, or qualify it>";
    let want: Vec<(String, String)> = [
        ("aliased.rs", "F4"),
        ("angled.rs", "F6"),
        ("child.rs", unresolved),
        ("glob.rs", "F3"),
        ("imported.rs", "F2"),
        (home, "F0"),
        ("method.rs", "F7"),
        ("method.rs", "F8"),
        ("qualified.rs", "F1"),
        ("renamed.rs", "F5"),
        ("unimported.rs", unresolved),
    ]
    .into_iter()
    .map(|(f, r)| (f.to_string(), r.to_string()))
    .collect();
    assert_eq!(
        rows_of(&door_sites(&files, &roster)),
        want,
        "only the module's fn is the door"
    );
}

/// **Another meaning of a door's name holds only in its own scope**: a
/// `let`, an import or a parameter of that name elsewhere in the file, a
/// closure parameter outside its closure's body, a method of that name,
/// or a struct field of it anywhere, leaves a bare call it does not scope
/// over unresolved; so does a match or-pattern or a bitwise or, which
/// open no closure. Inside its scope the call is that other meaning.
#[test]
fn another_meaning_of_a_doors_name_holds_only_in_its_scope() {
    let home = "k_stats.rs";
    let files = [
        planted(
            home,
            "pub fn choose<T: Decide>(name: &'static str, m: M<T>, ledger_row: &'static str) -> Pick {\n    Pick::Tie\n}\n",
        ),
        planted(
            "let_elsewhere.rs",
            "use super::*;\nfn a() { let choose = 3; }\nfn b() { choose(\"n\", m, \"ROW\"); }\n",
        ),
        planted(
            "field.rs",
            "use super::*;\nstruct S { choose: bool }\nfn b() { choose(\"n\", m, \"ROW\"); }\n",
        ),
        planted(
            "import_elsewhere.rs",
            "use super::*;\nmod x { use other::choose; }\nfn b() { choose(\"n\", m, \"ROW\"); }\n",
        ),
        planted(
            "let_after.rs",
            "use super::*;\nfn b() { choose(\"n\", m, \"ROW\"); let choose = |a, b| a; choose(1, 2); }\n",
        ),
        planted(
            "or_pattern.rs",
            "use super::*;\nfn b(x: u8) { match x { 1 | 2 => g(1, choose(\"n\", m, \"ROW\")), _ => {} } }\n",
        ),
        planted(
            "bitwise_or.rs",
            "use super::*;\nfn b(a: u8) { let y = a | b; h(x, choose(\"n\", m, \"ROW\")); }\n",
        ),
        planted(
            "method.rs",
            "use super::*;\nimpl S {\n    fn choose(&self) {}\n    fn b(&self) { choose(\"n\", m, \"ROW\"); }\n}\n\
             trait T {\n    fn choose(&self);\n    fn c(&self) { choose(\"n\", m, \"ROW\"); }\n}\n",
        ),
        planted(
            "closure_scope.rs",
            "use super::*;\nfn b() { let f = |choose: u8| choose + 1; choose(\"n\", m, \"ROW\"); }\n",
        ),
        planted(
            "in_scope.rs",
            "use super::*;\nfn a(choose: F) { choose(1, 2); }\nmod x { use other::choose; fn c() { choose(1, 2); } }\n\
             fn d() { [1].map(|x, choose| choose(x)); }\nfn choose_local() {}\nmod y { fn choose(a: u8, b: u8) {} fn e() { choose(1, 2); } }\n",
        ),
    ];
    let roster = home_doors_but(Path::new(home), &files[0].1, &[]);
    let unresolved = "<calls `choose` bare where nothing in this file resolves it: import it from \
                      `k_stats`, or qualify it>";
    let want: Vec<(String, String)> = [
        "bitwise_or.rs",
        "closure_scope.rs",
        "field.rs",
        "import_elsewhere.rs",
        "let_after.rs",
        "let_elsewhere.rs",
        "method.rs",
        "method.rs",
        "or_pattern.rs",
    ]
    .into_iter()
    .map(|f| (f.to_string(), unresolved.to_string()))
    .collect();
    assert_eq!(
        rows_of(&door_sites(&files, &roster)),
        want,
        "each binding's own scope"
    );
}

/// **A re-export of a door is a site citing no row**: its importers call
/// it by a path the census does not read. The row names what was
/// re-exported, the door or the module under another name.
#[test]
fn a_re_exported_door_is_a_site_citing_no_row() {
    let home = "k_stats.rs";
    let files = [
        planted(
            home,
            "pub fn choose<T: Decide>(name: &'static str, m: M<T>, ledger_row: &'static str) -> Pick {\n    Pick::Tie\n}\n",
        ),
        planted("door.rs", "pub use geom_core::k_stats::choose;\n"),
        planted("module.rs", "pub(crate) use geom_core::k_stats as ks;\n"),
        planted("private.rs", "use geom_core::k_stats as ks;\n"),
    ];
    let roster = home_doors_but(Path::new(home), &files[0].1, &[]);
    let want: Vec<(String, String)> = [
        (
            "door.rs",
            "<re-exports `choose` (`pub use geom_core::k_stats::choose`): its importers reach the \
             door by a path this census does not read>",
        ),
        (
            "module.rs",
            "<re-exports the module `k_stats` as `ks` (`pub use geom_core::k_stats`): its \
             importers reach the door by a path this census does not read>",
        ),
    ]
    .into_iter()
    .map(|(f, r)| (f.to_string(), r.to_string()))
    .collect();
    assert_eq!(
        rows_of(&door_sites(&files, &roster)),
        want,
        "each re-export is listed"
    );
}

/// **A pattern's binding holds over what the pattern governs, and no
/// further**: an `if let`, a `for`, a match arm and a tuple `let` each
/// bind `choose` somewhere in these files, and a call outside that scope
/// is still a door call. A parameter of one fn does not shadow an
/// import in another. Inside each scope the name is the local, and
/// nothing is reported. A lexical scope reader read each of these
/// shapes as file-wide or block-wide and dropped the door call beside
/// it. That is the census's silent direction, and these shapes are what
/// the move onto a parse closed.
#[test]
fn a_patterns_binding_holds_only_over_what_the_pattern_governs() {
    let home = "k_stats.rs";
    let files = [
        planted(
            home,
            "pub fn choose<T: Decide>(name: &'static str, m: M<T>, ledger_row: &'static str) -> Pick {\n    Pick::Tie\n}\n",
        ),
        planted(
            "if_let_beside.rs",
            "use super::*;\nfn b(x: O) {\n    if let Some(choose) = x { g(choose); }\n    choose(\"n\", m, \"ROW\");\n}\n",
        ),
        planted(
            "for_beside.rs",
            "use super::*;\nfn b() {\n    for choose in xs { g(choose); }\n    choose(\"n\", m, \"ROW\");\n}\n",
        ),
        planted(
            "arm_beside.rs",
            "use super::*;\nfn b(x: O) {\n    match x { Some(choose) => g(choose), None => {} }\n    choose(\"n\", m, \"ROW\");\n}\n",
        ),
        planted(
            "tuple_let_after.rs",
            "use super::*;\nfn b() {\n    choose(\"n\", m, \"ROW\");\n    let (choose, y) = (1, 2);\n}\n",
        ),
        planted(
            "param_elsewhere.rs",
            "use crate::k_stats::choose;\nfn a(choose: F) { choose(1, 2); }\nfn b() { choose(\"n\", m, \"ROW\"); }\n",
        ),
        planted(
            "in_scope.rs",
            "use crate::k_stats::choose;\nfn a(x: O, fs: V) {\n    if let Some(choose) = x { choose(1, 2); }\n    \
             for choose in fs { choose(1, 2); }\n    match x { Some(choose) => choose(1, 2), None => {} }\n    \
             let (choose, y) = (f, 2);\n    choose(1, 2);\n}\n",
        ),
    ];
    let roster = home_doors_but(Path::new(home), &files[0].1, &[]);
    let unresolved = "<calls `choose` bare where nothing in this file resolves it: import it from \
                      `k_stats`, or qualify it>";
    let mut want: Vec<(String, String)> = [
        "arm_beside.rs",
        "for_beside.rs",
        "if_let_beside.rs",
        "tuple_let_after.rs",
    ]
    .into_iter()
    .map(|f| (f.to_string(), unresolved.to_string()))
    .collect();
    want.push(("param_elsewhere.rs".to_string(), "ROW".to_string()));
    want.sort();
    let mut got = rows_of(&door_sites(&files, &roster));
    got.sort();
    assert_eq!(got, want, "each pattern's own scope");
}

/// The row of a door reached by a `self::`/`super::` path that leaves the
/// file.
const LEAVES_THE_FILE: &str = "<reaches `choose` by a `self::`/`super::` path, called or \
                               imported, that leaves this file's modules, so this census \
                               cannot follow it: import it from `k_stats`, or qualify it>";

/// **A door reached through an in-file path is a site**: an import of a
/// parent's or a child's import (`use super::choose`, `use
/// self::inner::choose`, an alias through `super`), a `self::`/`super::`
/// path call, and a glob of a glob of the home. Each is followed to the
/// import that leaves the file. A block's glob that leaves the file
/// keeps the outer import behind it. `super::` past the file's own
/// module, and two `#[cfg]`-kept imports of one name, are rows that say
/// what the census cannot read, never a silent drop.
#[test]
fn a_door_reached_through_an_in_file_path_is_a_site() {
    let home = "k_stats.rs";
    let files = [
        planted(
            home,
            "pub fn choose<T: Decide>(name: &'static str, m: M<T>, ledger_row: &'static str) -> Pick {\n    Pick::Tie\n}\n",
        ),
        planted(
            "use_super.rs",
            "use crate::k_stats::choose;\nmod tests {\n    use super::choose;\n    fn a() { choose(\"n\", m, \"R1\"); }\n}\n",
        ),
        planted(
            "use_self_child.rs",
            "use self::inner::choose;\nmod inner { pub use crate::k_stats::choose; }\nfn a() { choose(\"n\", m, \"R2\"); }\n",
        ),
        planted(
            "self_path.rs",
            "use crate::k_stats::choose;\nfn a() { self::choose(\"n\", m, \"R3\"); }\n",
        ),
        planted(
            "super_path.rs",
            "use crate::k_stats::choose;\nmod t {\n    fn a() { super::choose(\"n\", m, \"R4\"); }\n}\n",
        ),
        planted(
            "glob_of_glob.rs",
            "use crate::k_stats::*;\nmod a {\n    use super::*;\n    mod b {\n        use super::*;\n        fn f() { choose(\"n\", m, \"R5\"); }\n    }\n}\n",
        ),
        planted(
            "block_glob.rs",
            "use crate::k_stats::choose;\nfn f() {\n    use other::*;\n    choose(\"n\", m, \"R6\");\n}\n",
        ),
        planted(
            "alias_through_super.rs",
            "use crate::k_stats::choose as pick;\nmod t {\n    use super::pick;\n    fn a() { pick(\"n\", m, \"R7\"); }\n}\n",
        ),
        planted(
            "super_leaves.rs",
            "fn a() { super::choose(\"n\", m, \"R8\"); }\n",
        ),
        planted(
            "cfg_kept.rs",
            "#[cfg(test)]\nuse crate::k_stats::choose;\n#[cfg(not(test))]\nuse other::choose;\nfn a() { choose(\"n\", m, \"R9\"); }\n",
        ),
        planted(
            "another_meaning_through_super.rs",
            "use other::choose;\nmod t {\n    use super::choose;\n    fn a() { choose(1, 2); }\n}\n",
        ),
    ];
    let roster = home_doors_but(Path::new(home), &files[0].1, &[]);
    let mut got = rows_of(&door_sites(&files, &roster));
    got.sort();
    let leaves = LEAVES_THE_FILE;
    let ambiguous = "<calls `choose` where it resolves to more than one binding, the door among \
                     them (`#[cfg]`-kept declarations, or globs): this census reads none of \
                     them; give the name one binding>";
    // The child's `pub use` is a re-export in its own right.
    let reexport = "<re-exports `choose` (`pub use crate::k_stats::choose`): its importers reach \
                    the door by a path this census does not read>";
    let mut want: Vec<(String, String)> = [
        ("alias_through_super.rs", "R7"),
        ("block_glob.rs", "R6"),
        ("cfg_kept.rs", ambiguous),
        ("glob_of_glob.rs", "R5"),
        ("self_path.rs", "R3"),
        ("super_leaves.rs", leaves),
        ("super_path.rs", "R4"),
        ("use_self_child.rs", "R2"),
        ("use_self_child.rs", reexport),
        ("use_super.rs", "R1"),
    ]
    .into_iter()
    .map(|(f, r)| (f.to_string(), r.to_string()))
    .collect();
    want.sort();
    assert_eq!(got, want, "each in-file path, followed");
}

/// **A path's head is resolved once, in the scopes around it**: a
/// block's own import or inline module names the head before the
/// module's do (P1–P4, P7 of 6694's delta review), a block's glob of an
/// in-file module reads that module, and an import of `super::`'s door
/// past the file, by name or renamed, is a row that says so (Q1–Q3).
#[test]
fn a_door_reached_through_a_block_scope_or_past_the_file() {
    let home = "k_stats.rs";
    let files = [
        planted(
            home,
            "pub fn choose<T: Decide>(name: &'static str, m: M<T>, ledger_row: &'static str) -> Pick {\n    Pick::Tie\n}\n",
        ),
        planted(
            "q1_use_super.rs",
            "use super::choose;\nfn a() { choose(\"n\", m, \"Q1\"); }\n",
        ),
        planted(
            "q2_use_super_as.rs",
            "use super::choose as pick;\nfn a() { pick(\"n\", m, \"Q2\"); }\n",
        ),
        planted(
            "q3_super_super.rs",
            "mod t {\n    use super::super::choose;\n    fn a() { choose(\"n\", m, \"Q3\"); }\n}\n",
        ),
        planted(
            "p1_block_use_super_module.rs",
            "mod m { pub use crate::k_stats::choose; }\nmod t {\n    fn a() {\n        use super::m;\n        m::choose(\"n\", x, \"P1\");\n    }\n}\n",
        ),
        planted(
            "p2_block_import_over_module_import.rs",
            "use other::m;\nmod n { pub use crate::k_stats::choose; }\nfn a() {\n    use self::n as m;\n    m::choose(\"n\", x, \"P2\");\n}\n",
        ),
        planted(
            "p3_block_inline_mod.rs",
            "fn a() {\n    mod inner { pub use crate::k_stats::choose; }\n    inner::choose(\"n\", x, \"P3\");\n}\n",
        ),
        planted(
            "p4_head_a_block_import.rs",
            "fn a() {\n    use crate::k_stats as q;\n    use q::choose;\n    choose(\"n\", x, \"P4\");\n}\n",
        ),
        planted(
            "p7_block_import_over_inline_mod.rs",
            "mod m { pub use x::choose; }\nfn a() {\n    use other::m;\n    m::choose(\"n\", x, \"P7\");\n}\n",
        ),
        planted(
            "b1_block_glob_of_parent.rs",
            "use crate::k_stats::choose;\nmod t {\n    fn a() {\n        use super::*;\n        choose(\"n\", x, \"B1\");\n    }\n}\n",
        ),
    ];
    let roster = home_doors_but(Path::new(home), &files[0].1, &[]);
    let mut got = rows_of(&door_sites(&files, &roster));
    got.sort();
    let reexport = "<re-exports `choose` (`pub use crate::k_stats::choose`): its importers reach \
                    the door by a path this census does not read>";
    let mut want: Vec<(String, String)> = [
        ("b1_block_glob_of_parent.rs", "B1"),
        ("p1_block_use_super_module.rs", "P1"),
        ("p1_block_use_super_module.rs", reexport),
        ("p2_block_import_over_module_import.rs", "P2"),
        ("p2_block_import_over_module_import.rs", reexport),
        ("p3_block_inline_mod.rs", "P3"),
        ("p3_block_inline_mod.rs", reexport),
        ("p4_head_a_block_import.rs", "P4"),
        ("q1_use_super.rs", LEAVES_THE_FILE),
        (
            "q2_use_super_as.rs",
            &LEAVES_THE_FILE.replace("`choose`", "`pick`"),
        ),
        ("q3_super_super.rs", LEAVES_THE_FILE),
    ]
    .into_iter()
    .map(|(f, r): (&str, &str)| (f.to_string(), r.to_string()))
    .collect();
    want.sort();
    assert_eq!(got, want, "each head in its own scope");
}

/// **An import that names an in-file module re-enters the file**: a
/// path's middle segment bound by an import of a sibling module (N1, and
/// its `use` leaf form), and a module brought in by a `use super::*`
/// glob, as a path's head (N18) and as an import's (N19), each reach the
/// door the module re-exports (6694's second delta review).
#[test]
fn an_import_of_an_in_file_module_is_walked_on() {
    let home = "k_stats.rs";
    let files = [
        planted(
            home,
            "pub fn choose<T: Decide>(name: &'static str, m: M<T>, ledger_row: &'static str) -> Pick {\n    Pick::Tie\n}\n",
        ),
        planted(
            "n1_middle_import.rs",
            "mod a { pub use super::n as q; }\nmod n { pub use crate::k_stats::choose; }\nfn f() { a::q::choose(\"n\", x, \"N1\"); }\n",
        ),
        planted(
            "n1_leaf.rs",
            "mod a { pub use super::n as q; }\nmod n { pub use crate::k_stats::choose; }\nuse self::a::q::choose;\nfn f() { choose(\"n\", x, \"N1L\"); }\n",
        ),
        planted(
            "n18_glob_brought_head.rs",
            "mod m { pub use crate::k_stats::choose; }\nmod t {\n    use super::*;\n    fn f() { m::choose(\"n\", x, \"N18\"); }\n}\n",
        ),
        planted(
            "n19_glob_brought_import.rs",
            "mod m { pub use crate::k_stats::choose; }\nmod t {\n    use super::*;\n    use m::choose;\n    fn f() { choose(\"n\", x, \"N19\"); }\n}\n",
        ),
    ];
    let roster = home_doors_but(Path::new(home), &files[0].1, &[]);
    let mut got = rows_of(&door_sites(&files, &roster));
    got.sort();
    let reexport = "<re-exports `choose` (`pub use crate::k_stats::choose`): its importers reach \
                    the door by a path this census does not read>";
    let mut want: Vec<(String, String)> = [
        ("n18_glob_brought_head.rs", "N18"),
        ("n18_glob_brought_head.rs", reexport),
        ("n19_glob_brought_import.rs", "N19"),
        ("n19_glob_brought_import.rs", reexport),
        ("n1_leaf.rs", "N1L"),
        ("n1_leaf.rs", reexport),
        ("n1_middle_import.rs", "N1"),
        ("n1_middle_import.rs", reexport),
    ]
    .into_iter()
    .map(|(f, r)| (f.to_string(), r.to_string()))
    .collect();
    want.sort();
    assert_eq!(got, want, "each import of an in-file module, walked on");
}
