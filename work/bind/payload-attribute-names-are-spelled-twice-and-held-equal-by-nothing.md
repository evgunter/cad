---
id: payload-attribute-names-are-spelled-twice-and-held-equal-by-nothing
kind: issue
title: 39 payload attribute names are spelled in a payload module's presence() and again at its door's raise, and nothing holds the two equal
status: open
opened: 2026-09-15
priority: P4
cost: E
---

Found by CENSUS-ERRORS-ARRIVAL's sweep (2026-09-15), which asked a
question no earlier sweep on this crate asked: **which files under
`crates/pncad-py/src/` spell string literals at all, and which of them
is read by an instrument.** Three are —
`crates/pncad-py/src/tags.rs` (`TAG_INVENTORY`),
`crates/pncad-py/src/node_kind.rs` (`NODE_KIND_ROSTER`) and, from that
unit, `crates/pncad-py/src/errors.rs` (`ERRORS_MINTING_ITEMS`). The
payload modules are not, and what they spell is Python-visible.

## The measurement

Re-measured 2026-12-05 against the tree after
`bind/persist-err-named-fields`. Every arm's payload record in the
**five** payload modules — `crates/pncad-py/src/edit_payload.rs`,
`mate_payload.rs`, `persist_payload.rs`, `check_payload.rs` and
`pick_payload.rs` — carries a `presence()` map built from an
exhaustive destructure, whose rows are `("word", field.is_some())`:

- **68 such rows across the five files** — 25 in `edit_payload.rs`,
  18 in `mate_payload.rs`, 14 in `persist_payload.rs`, 8 in
  `check_payload.rs`, 3 in `pick_payload.rs` — naming **59 distinct
  words**.
- **All 68 currently pair the word with the identically named field**,
  so there is no live defect. What holds them equal is that someone
  wrote them that way: the destructure is exhaustive, so a NEW field
  is an `E0027` and arrival is the compiler's, but the WORD beside it
  is a free literal and `("nodes", node.is_some())` compiles.
- **39 of the 59 are spelled a second time** at a raise site under
  `crates/pncad-py/src/py/`, as the key of the door's payload list —
  `("referenced_by", node(payload.referenced_by))` in
  `crates/pncad-py/src/py/doc.rs`'s edit-boundary raise is one, and
  `persist_err`'s fourteen keys in the same file are the newest. The
  list is `again`, `column`, `count`, `declared`, `detail`,
  `document`, `expected`, `expected_kind`, `fault`, `first`, `found`,
  `found_kind`, `from_kind`, `given`, `header`, `index`,
  `inner_variant`, `input`, `key`, `kind`, `line`, `mate`, `name`,
  `node`, `offered`, `param`, `patch`, `path`, `pin`, `process`,
  `reason`, `site`, `slot`, `snapshot`, `to_kind`, `triangle`, `unit`,
  `value`, `value_path`.

So an attribute name has **three spellings** — the Rust field, the
`presence()` literal, and the raise-site key — and nothing in the tree
holds any two of them equal.

## Why it costs something

The raise-site key is the word Python sees. The `presence()` literal
is what `present()` answers, and `present()` is read only by
`crates/pncad-py/src/tests.rs`, at six call sites in the five
modules' arm-table tests, which assert
which attributes an arm carries. So a drift between the two does not change
what Python receives — it makes those assertions pin a name Python
never sees, which is a pin that reports agreement about the wrong
word. That is this program's charter shape rather than a wire bug, and
it is why this is filed rather than fixed: the repair is a decision
about where the one spelling lives, not an edit.

`crate::py::typed_err` already asserts a raise's payload keys against
`ErrorClass::class_discriminant`'s attribute set for the two classes
that carry a discriminant (CENSUS-PY-RAISE-LITERALS' fix pass). That
device is the shape a fix would extend; what it does not reach is the
payload records, whose words are not a class's discriminant
vocabulary.

## What the sweep could not match

The `py/` half was found with a `\("([a-z_0-9]+)",\s` pattern over
`src/py/*.rs`, which **over-matches** — any two-tuple opening with a
lowercase literal — so the 109 distinct words it saw (2026-12-05) are
an upper bound and only the 39-word intersection is claimed. It **under-matches**
a payload key written across lines, or one passed as a `const` rather
than a literal, so 39 is a floor on the overlap rather than the whole
of it.

Territory: `crates/pncad-py/*` is LIB's fence and CENSUS's `keep_out`
announces its pncad-py rows there.

Moved from CENSUS to BIND on 2026-11-20, by `git mv`, when CENSUS merged into BIND: CENSUS held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one BIND carries.

## 2026-12-05 — a fifth payload module

`bind/persist-err-named-fields` added `crates/pncad-py/src/persist_payload.rs`
(`PersistPayload::presence`), whose 14 rows each pair a word with the
identically named field; `persist_err` in `crates/pncad-py/src/py/doc.rs`
spells the same 14 words a second time as the keys of its raise. Same
shape as the other four modules, same fix; the measurement above
counts it.

## 2026-12-05 — test scaffolding in the library

`presence()` and `present()` are `pub` in all five payload modules
(`EditPayload`, `MateFaultPayload`, `PersistPayload`, `CheckEvidencePayload`,
`IndexPayload`), yet nothing in the library or the
Python door reads either: every caller is `crates/pncad-py/src/tests.rs`
(six call sites). They are test scaffolding shipped as public API of
the crate, and the `presence()` literal they rest on is the second
spelling this row is about.

- 2026-12-24, tracker clean-up: P4, from P3: it improves the code or its own guards, and no caller meets it.

## 2026-12-26 — what is mechanical here, and what is not

The row's three spellings are not equally easy to join. The field and
the `presence()` word can be joined without a decision: a small macro
that takes the field names once and writes the destructure and the
`stringify!`d words. The third spelling, the key at the raise in
`crates/pncad-py/src/py/`, cannot, because a raise does more than copy
the record: it converts each value by its own rule (a node to a `NodeId`,
a word to a string), and `CheckEvidencePayload` and the at-rest evidence
are read as value attributes and are never raised. So the open question
is where the one list lives: either the record answers its keys and the
door supplies the conversions, or `typed_err`'s debug check also takes
the record's words. The macro alone would leave the word that Python
sees unheld, so it was not done by itself.
