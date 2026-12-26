//! **Wire surgery** — a saved document, corrupted at one path of its
//! wire form, for the suites that measure what the LOAD door does with
//! a file the edit doors could not have produced.
//!
//! Its own helper tree rather than a block in [`crate::fixture`],
//! because `tests/fixture/` is SYMLINKED into `crates/viewer/tests/`
//! and is compiled as part of viewer's test binary: viewer's
//! dev-dependencies deliberately carry no serde edge (the comment on
//! them says so), and this helper's whole subject is
//! `serde_json::Value`. Nothing in `crates/viewer/tests/` mounts this
//! module, so the edge stays where it belongs.
#![allow(dead_code)] // one instance per binary; not every consumer uses all of it
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![allow(unreachable_pub)] // why: root Cargo.toml, the `unreachable_pub` stanza

/// One saved document against another up to minted ids, the newer
/// one's output variables set aside.
pub mod up_to_ids;

/// **A saved document, corrupted at one path of its wire form.**
///
/// The load-door suites need files the edit doors could not have
/// produced, and the only honest way to get one is to save a good
/// document and edit the TEXT: the header passes through untouched,
/// the JSON body is parsed, `edit` moves what the row is about, and
/// the result is re-rendered.
///
/// **BY PATH, not by byte.** A byte substitution proves only that a
/// byte moved; going through the parsed value proves the INTENDED
/// field moved, because the path names it and the caller's `edit`
/// asserts what it found there — so a fixture or field-order change
/// breaks the surgery loudly instead of silently landing it on a
/// neighbour. The `assert_ne!` below is the same guard one level up: a
/// surgery whose path missed writes the file back unchanged, and a row
/// over it would pass while measuring nothing.
///
/// One body, read by every suite that doctors a save: the copies it
/// replaces — each cutting the file for itself, and each free to cut
/// it somewhere else — are the reason it lives here.
pub fn doctored(text: &str, edit: impl FnOnce(&mut serde_json::Value)) -> String {
    let (header, mut wire) = split_body(text);
    edit(&mut wire);
    let out = format!("{header}\n{wire}");
    assert_ne!(out, text, "the corruption really landed");
    out
}

/// **A saved document's JSON body, parsed** — the READ-ONLY half of
/// the same surgery.
///
/// A row that only READS one place of the wire — which keys an object
/// carries, what a reference was written as — needs the two steps
/// [`doctored`] begins with (find the body after the id header, parse
/// it) and none of its write-back. Spelling those two again beside
/// such a row is how the split this module exists to own comes back
/// one suite at a time, so the read-only walk lives here too and both
/// halves cut the file in the same place by construction.
///
/// It wears no door's name: what it answers is the file's own wire
/// form, and which object inside it a row is about is the row's
/// business.
pub fn wire_body(text: &str) -> serde_json::Value {
    split_body(text).1
}

/// **A saved document's id line and its body, as text** — the one
/// place a save's two parts are told apart. The id line comes without
/// its newline, so a caller that puts the file back together writes
/// `"{header}\n{body}"`.
///
/// The cut is at the first newline because that is where the load door
/// cuts (`persist::parse_id_line`).
///
/// It answers text for the rows that [`doctored`] and [`wire_body`]
/// cannot serve: a repeated key, which `serde_json::Value` cannot hold,
/// a line and column of the body, or one body doctored several ways.
///
/// # Panics
///
/// When `text` is one line.
pub fn header_and_body(text: &str) -> (&str, &str) {
    text.split_once('\n')
        .expect("a save is an id line, then its body")
}

/// The id line and the parsed body.
fn split_body(text: &str) -> (&str, serde_json::Value) {
    let (header, body) = header_and_body(text);
    (header, serde_json::from_str(body).expect("the body parses"))
}

/// The id key a saved snapshot holds the variable `name` under.
///
/// # Panics
///
/// When the snapshot names no such variable.
pub fn wire_var_key(wire: &serde_json::Value, name: &str) -> String {
    wire["snapshot"]["var_names"]
        .as_object()
        .and_then(|names| {
            names
                .iter()
                .find_map(|(id, held)| (held == name).then(|| id.clone()))
        })
        .unwrap_or_else(|| panic!("the snapshot names no variable {name}"))
}

/// The variable `name` taken out of a saved snapshot, its name with it:
/// the declaration gone from under every reader of the name.
///
/// # Panics
///
/// When the snapshot names no such variable.
pub fn wire_undeclare(wire: &mut serde_json::Value, name: &str) {
    let id = wire_var_key(wire, name);
    let names = wire["snapshot"]["var_names"]
        .as_object_mut()
        .expect("the names are a map");
    assert!(names.remove(&id).is_some(), "the surgery removes the name");
    let vars = wire["snapshot"]["vars"]
        .as_object_mut()
        .expect("the variables are a map");
    assert!(vars.remove(&id).is_some(), "and the variable");
}

/// The variable `name` removed from a saved snapshot AND from its mint
/// log as a variable's, so its readers read an id the document never
/// minted as a variable — the file-only fault ([`wire_undeclare`] alone
/// leaves them a deleted variable's readers, which is legal). The log
/// entry is retagged a node's rather than dropped, so the log still
/// counts up from one.
///
/// # Panics
///
/// As [`wire_undeclare`]'s, and when the log does not hold the id.
pub fn wire_unmint(wire: &mut serde_json::Value, name: &str) {
    let id = serde_json::Value::from(wire_var_key(wire, name));
    wire_undeclare(wire, name);
    let log = wire["snapshot"]["mint"]["log"]
        .as_array_mut()
        .expect("the mint log is a list");
    let entry = log
        .iter_mut()
        .find(|entry| entry["var"] == id)
        .expect("its mint log entry");
    *entry = serde_json::json!({ "node": id });
}

/// The continuous variable `name` retyped in a saved snapshot, from
/// `from` to `to`, its kind and display unit moved with it so the
/// document is broken in exactly one way: the pairing between the
/// variable and the dimension its readers read it at.
///
/// # Panics
///
/// When the snapshot names no such variable, or it is not `from`.
pub fn wire_retype(wire: &mut serde_json::Value, name: &str, from: &str, to: &str, unit: &str) {
    let id = wire_var_key(wire, name);
    let var = &mut wire["snapshot"]["vars"][id.as_str()];
    assert_eq!(
        var["kind"],
        serde_json::json!(from),
        "the surgery is aimed at the declared kind"
    );
    var["kind"] = serde_json::json!(to);
    let decl = &mut var["def"]["Free"]["Continuous"];
    decl["dim"] = serde_json::json!(to);
    decl["display_unit"] = serde_json::json!(unit);
}

/// **Retypes, in a saved document's wire, the free variable a slot
/// reads**: the slot at `slot`'s JSON holds its variable's id, and the
/// variable's kind, dimension and display unit all move to `dim` and
/// `unit`, so the variable stays well-formed and only a rule about
/// what reads it can refuse it.
pub fn retype_slot_var(
    wire: &mut serde_json::Value,
    slot: impl Fn(&serde_json::Value) -> &serde_json::Value,
    dim: &str,
    unit: &str,
) {
    let var = slot(wire)
        .as_str()
        .unwrap_or_else(|| panic!("a stored slot holds its variable's id, got {}", slot(wire)))
        .to_owned();
    let held = &mut wire["snapshot"]["vars"][var.as_str()];
    let def = &mut held["def"]["Free"]["Continuous"];
    assert!(
        def.is_object(),
        "the surgery is aimed at a free continuous variable: {held}"
    );
    def["dim"] = serde_json::json!(dim);
    def["display_unit"] = serde_json::json!(unit);
    held["kind"] = serde_json::json!(dim);
}

/// **The id of coordinate `axis` of the point a step holds**, in a
/// saved document's wire: `point` is the point's id, and its definition
/// writes the two.
pub fn coordinate<'v>(
    wire: &'v serde_json::Value,
    point: &serde_json::Value,
    axis: usize,
) -> &'v serde_json::Value {
    let point = point.as_str().expect("a step holds a point by its id");
    &wire["snapshot"]["vars"][point]["def"]["Pose2"]["Written"]["at"][axis]
}

/// **The free continuous definition, in a saved document's wire, of
/// the variable a slot reads** — the slot at `slot`'s JSON holds the
/// variable's id — for a row that doctors a written value.
pub fn slot_var_def(
    wire: &mut serde_json::Value,
    slot: impl Fn(&serde_json::Value) -> &serde_json::Value,
) -> &mut serde_json::Value {
    let var = slot(wire)
        .as_str()
        .unwrap_or_else(|| panic!("a stored slot holds its variable's id, got {}", slot(wire)))
        .to_owned();
    &mut wire["snapshot"]["vars"][var.as_str()]["def"]["Free"]["Continuous"]
}
