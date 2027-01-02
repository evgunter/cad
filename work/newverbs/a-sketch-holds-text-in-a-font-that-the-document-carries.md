---
id: a-sketch-holds-text-in-a-font-that-the-document-carries
kind: unit
title: A sketch holds text: a string in a font that the document carries, drawn beside its other loops
status: dispatched
opened: 2026-12-24
priority: P0
cost: H
parent: a-word-cannot-be-engraved-or-embossed
---

`docs/DESIGN.md` `[variables.text]` and `[variables.kinds]`, and the
profile README's V4: the kinds `Text` and `Font`, and an entry in a
sketch's list of loops that stores the string, the font, the height of a
capital and where it stands. It is drawn by the font reader
(`a-published-font-reader-runs-in-the-kernel-and-answers-alike-everywhere`),
in Rust, in a document and from Python.

- **A document holds a font whole**, in one table of files. A person's own
  font comes in through a door of its own
  (`a-persons-own-font-comes-in-cut-down-to-its-characters`), and nearly
  every one has curves, so that door waits on them.
  A font that gives no height of its capitals has to refuse where it is
  drawn with.
- **Straight outlines that do not meet** are built here. A letter with a
  curve refuses, and so do two outlines of a word that meet, by the names
  of the letters, until
  `a-letter-of-curves-is-drawn-as-its-font-states-it`.
- **A font of straight lines** ships with the program, so that the first
  words can be written before curves are.
- Names of a letter's pieces hold when another letter of the string is
  edited, as far as the string itself says which letter is which. Two
  glyphs can come from the same characters (a letter and its accent), so
  the characters do not name a glyph alone: a piece's name needs a number
  beside them.
- **A cap needs that number too.** A cap is named by the step that opens
  its region (`RegionRef::Drawn`, `crates/editor-core/src/names/README.md`,
  "The caps of a region"), and one text entry opens a region for each
  letter, and two for an `i`. So `Drawn` gains a piece number beside its
  step and its member, written only for a step that opens several regions.
  It goes in as `member` does, an optional field left out where it says
  nothing (`#[serde(default, skip_serializing_if = …)]`), so a file saved
  before then reads unchanged and writes the same text. A step's kind says
  whether it opens several, and not how many it opens today, since no name
  may read how many siblings there are.
- **What an outline can hold.** A contour can be one point repeated, or run
  back over itself, where the font states such a one. It has no side to
  draw, and is not a fault of the font. A letter that the font's own rules
  leave blank has no contours, since the next one is drawn over its place.
- **A refusal says where in bytes** (`text_outlines::Refusal`). The door
  turns that into a place that a person can see in the string.

## The three PRs

1. The kinds `Text` and `Font`, the files, save, load, pin and edits, and
   the font that ships.
2. The entry in a sketch's list of loops, its names and its refusals: a
   part number engraved and embossed in Rust.
3. Python, the guide and a demo.

## Done when

A part number is engraved into a flat face and embossed on one, in Rust
and from Python, saves and loads, and replays with no font on the
machine. Editing the string rebuilds it, and a character that the font
does not have refuses.

**Review: single, full; letter H.**
