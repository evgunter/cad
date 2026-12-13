---
id: a-row-of-holes-lights-the-checks
kind: issue
title: a row of holes made with the Pattern and Boolean tools lights one warning and eight cautions, in kernel words, on a correct part
status: open
opened: 2026-12-13
priority: P1
cost: M
design: true
---


## Finding

Driven (exploratory drive 2). A plate with a row of holes, made the
only way the GUI offers (a pattern of a pin, subtracted; there is no
pattern inside a profile, `work/repeat/a-loop-cannot-repeat-inside-a-profile.md`):

```text
click "Add feature"
click "New profile"
click "Add rectangle loop"
click "Extrude*"                      # the plate, 3 mm
click "New profile"
click "Add circle loop"
clickat 1212 729 / key A ctrl / type "1 mm" / key Enter     # radius
clickat 1000 729 / key A ctrl / type "-3 mm" / key Enter    # centre x
click "Extrude*"
clickat 1012 633 / key A ctrl / type "10 mm" / key Enter    # pin length
click "Combine bodies"
click "Pattern tool…"
vclick 0.385 0.405                    # the pin
click "fused"
click "Commit pattern"
click "Boolean tool…"
click "subtract"
vclick 0.357 0.762                    # the plate
vclick 0.466 0.465                    # a pin
click "Commit boolean"
```

The part is right (three holes; the fourth pin stood off the plate, see
`the-pattern-tool-asks-nothing`), and the toolbar reads
**checks: 1 warning, 8 cautions, 1 note**. The Checks window:

- warning, on `"Union 1"`: "check connectedness: Place 2c4f70fb9630
  output 0: 4 disconnected component(s) where 1 was expected —
  Recourse: a stray component usually means a boolean that missed its
  operand or an instance placed nowhere; if it is deliberate, state the
  expected count in ChecksConfig::expected_components". The author
  chose `fused` for a row of pins that do not touch; the four pieces
  are the pattern, not a stray, and `ChecksConfig` is a Rust type.
- eight cautions, on `"Subtract 1"`: "check unproven-coincidence: … the
  start cap of "Extrude 1" continues on one carrier with member 0's
  copy of the start cap of "Extrude 2", joined at "Union 1" from Place
  7675218c3c71, decided from values (a pair of planes its margins read
  as one, margin 0e0), is not proven structural: the two cells are two
  constructions, placed or reflected apart; …". The pins start on the
  plate's bottom plane because both profiles were drawn on the one
  plane the GUI gives a free profile; every hole made this way meets
  it.

The subtract also inserted a second node, `Place 2c4f70fb9630`, "a
placed copy of "Union 1"", unlabelled, with six rows of `= 0
computed`, which the author did not ask for; the warning is on it.

## Design question

What the checks should say about a part built the ordinary way: a
`fused` pattern whose members are apart is the pattern (the Union
could expect as many components as members, or `fused` could be
offered only where members touch), and a coincidence between a body's
bottom and the start caps of tools drawn on the same world plane is
the author's intent. `work/coincide/a-check-findings-text-restates-every-path.md`
(P1, COINCIDE) is the text of a finding; this row is that a correct
first part raises them at all. Where the extra Place comes from wants
a look before the design.

The checks are COINCIDE's ground (`crates/editor-core/src/checks.rs`); a change to what they find goes there, with this row as its evidence.
