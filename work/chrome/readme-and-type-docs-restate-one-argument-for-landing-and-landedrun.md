---
id: readme-and-type-docs-restate-one-argument-for-landing-and-landedrun
kind: issue
title: the README/type-doc double statement one-argument-for-outstanding found is also true of LandedRun, and nothing declares either a copy
status: closed
opened: 2026-09-06
priority: P4
cost: E
closed: 2026-12-23
---


## What

The residue of
`work/view/one-argument-for-outstanding-restated-in-five-places.md`,
whose last line asked the same question of the session's other minted
values. Split out at that item's close (#2055) rather than left in its
prose, since a closed item is a record and not a slate.

Checked, and it holds for one of the two:

**`LandedRun`.** `crates/viewer/README.md:379-386` and
`crates/viewer/src/session.rs:366-379` make the same argument in the
same order — that the things a landing produces are statements about
one (document, evaluation) pair, taken from that pair's single gather
in `land`, so that one field read beside another run's would describe a
run that never happened. Neither site declares the other, so the
disclosed-copy vocabulary (`verbatim`, `mirror of`, `re-derived`) does
not find the pair; only reading both does. The README then continues
for two further paragraphs on `body`'s cost, which the type doc points
at rather than repeats — so the drift risk is concentrated in the first
paragraph, where the two are closest.

**`AtRestBadge`.** Not an instance. The README names it and does not
argue it; `crates/viewer/src/session.rs:495-508` is its only home.

## Why it matters here and not everywhere

`crates/viewer/README.md` is the design doc beside the code and is
meant to carry argument, so overlap with a type's doc is not by itself
a defect — the defect is an argument written twice with nothing saying
which is the home, because the gate that reads this README checks its
module tables and not its paragraphs. #2055 settled that for
`Outstanding` by declaring the README the one home and cutting the type
docs to invariant-plus-pointer. The same treatment is what this row
wants for `LandedRun`; it was not taken there because it is not that
unit's subject and the section is load-bearing for `Derived`.

Moved from VDOC to CHROME on 2026-11-20, by `git mv`, when VDOC merged into CHROME: VDOC held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one CHROME carries.

## Closed

2026-12-23. The page states the rule and its consequence in a few sentences. The argument
is in `LandedRun`'s own doc.
