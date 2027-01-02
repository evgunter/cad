---
id: a-persons-own-font-comes-in-cut-down-to-its-characters
kind: unit
title: A person's own font comes into a document cut down to the characters that they ask for
status: parked
opened: 2026-12-27
priority: P0
cost: M
parent: a-word-cannot-be-engraved-or-embossed
blocked_on: [a-letter-of-curves-is-drawn-as-its-font-states-it]
---

`docs/DESIGN.md` `[variables.text]`: a document holds its font, cut down
to the characters that its author asks for. Today a document holds a font
whole (`editor_core::Font`), and the one that the program offers is its
own font of straight strokes. Nearly every real font has curves, so
nothing could go through this door before a letter of curves is drawn.

**The door** takes a font file and a set of characters, cuts the font down
to what those need, and names the current reader.

- The cut font has to draw every string of those characters as the whole
  font does, joined letters and spacing included. Compare the two through
  the reader, over the strings asked for, and refuse a cut that differs.
- **Where the font does not state the height of its capitals, the cut
  keeps its `H`**, since the reader then measures that (10 of 417 fonts
  tried, the DejaVu family among them). A font with neither refuses.

**What cuts it.** Read on 2026-12-27, from the crates' pages and sources.
Nothing was run.

| crate | what it is |
|---|---|
| `skera` 0.10.0 | the subsetter of Google's `fontations`, MIT or Apache-2.0. On `read-fonts` 0.47, `skrifa`, `write-fonts` and `clap`. Its README states that it cuts the shaping tables (GSUB, GPOS) and both kinds of CFF |
| `subsetter` | for PDF alone: it drops the tables that shape a string |
| `klippa` | on crates.io an unrelated clipper of polygons |
| `fontcull-klippa` | a fork, vendored by another project |

`skera` as a WebAssembly file, run by the interpreter that runs the
readers, keeps every font library out of the kernel's own dependencies
and gives the same cut on every machine.

**What the font's licence bits say** (`fsType` in its `OS/2` table):

| bits | what the door does |
|---|---|
| restricted (2) | refuses, by name |
| preview and print (4) | refuses by name, proposed. It is the value that fontTools writes where nobody chose one, so some fonts that carry it mean nothing by it. LETTERING asks Ev when this unit starts |
| editable (8), or none | cuts |
| no subsetting (0x100) | keeps the file whole |
| bitmaps only (0x200) | refuses, by name |

**Two costs in a store grow with the font.** Nothing was measured, and the
font that ships is 6 KB. Measure both with a font of many megabytes, which
`no subsetting` still keeps whole:

- `write_version` (`crates/pncad/src/workspace.rs`) reads the whole file
  back and compares it, at every state that is saved.
- `with_files` (the same file) reads and hashes the file for every state
  that is loaded, and each such state keeps a copy of its own. States of
  one session share one copy, and the store has one.

## Done when

A person writes a word in a font of their own from Rust and from Python,
the document holds the cut and no more, and it replays on a machine that
does not have the font. Each refusal above has a row.

**Review: single, full; letter M.**
