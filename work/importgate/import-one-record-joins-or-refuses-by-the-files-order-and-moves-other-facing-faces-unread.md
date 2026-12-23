---
id: import-one-record-joins-or-refuses-by-the-files-order-and-moves-other-facing-faces-unread
kind: issue
title: Import's one-record stage joins or refuses by the file's order, and moves a joined record's other-facing faces unread
status: closed
opened: 2026-12-04
closed: 2026-12-23
priority: P1
cost: M
pr: 10209
branch: importgate/one-record-sets
---


Filed by the ONEROUND orchestrator on 2026-12-04, from two designers weighing what PR 7926's one-record rule leaves unsaid (`work/oneround/the-one-record-rule-leaves-its-mechanics-at-seven-sites-unsaid.md`). Everything here is by reading `origin/oneround/ev-sector-bound`'s `crates/step-import`, both designers independently, not run; a measurement lane is running the corpus and its figures go on PR 8221.

**The design question is with Ev: PR 8221** (`oneround/ev-import-keeps`, on PR 7926's branch). Recommended: import forms its sets first (DESIGN's connected classes: records of one solid, facing one way, chained by Zero readings at the file's band) and each set keeps by PR 7926's rule in the file's order, amending DESIGN `[import]` step 3's "the record earlier in the file stays" (PR 7074) for records of one locus. One case inside it has no recommendation: a group that reads undecided against a record, Zero against none, and shares no edge with it, either stays as two records or refuses the file as today. This row's build waits on that answer; the findings below stand whatever it is.

**Findings.**
1. **The outcome turns on the file's order** (`step_import::one_record`'s inner loop over `kept`; `one_round_record` has the same shape). `Read::Zero => { found; break }` stops before a later in-band candidate is read, and `Read::InBand => return Err(file.refused(.., file.ambiguous(STEP_ONE_RECORD, gap)))` refuses when the in-band candidate comes first. With record P in band of a group G and record Q Zero against it, the file refuses when P is written first and joins onto Q when Q is.
2. **A kept group's faces never grow.** In the order A, B, C with A–B and B–C Zero and A–C undecided, B joins A (`joined` gains B → A) and `kept` stays `[A]`; C is then read against A alone, in band, and the file refuses, while with B written first it imports. DESIGN's "solving each connected class … jointly" is not what the walk does.
3. **Other-facing faces move unread.** The reading is `locus_gap(solid, &keep.faces, &group.faces)` over one facing's faces; the move then takes every face with `f.record == group.record`, the other facing's included. DESIGN `[coincidence.door]`: "a verdict decided from values moves only the faces it was read over".
4. **`import_step`'s doc** says files written by `step_export::step_string` from finished kernel bodies "import cleanly". By reading, a valid native body with two non-adjacent plane faces whose planes stand between ε and K·ε apart exports (the export declares the run's ε; `interpret::file_band` floors the band at the run's ε) to a file the one-record stage refuses as ambiguous. Whether that stays so is the open case on PR 8221; the doc line follows the answer.
5. `interpret`'s module doc line "a structural one acts at Zero, keeps apart where apart, and refuses in band" follows the same answer.

**Not checked:** round sets beyond `one_round_record` having the loop's shape; whether any import test pins the P-first refusal; whether the revolve or any other writer path depends on the present order.

**Measured, 2026-12-04** (main's tip `636e5bdfce`, ε = 1e-9, K = 10, a local run; report, instrument and logs at `analysis/oneround/import-undecided-pair/` on the branch `analysis/oneround/import-undecided-pair`, `f5235cb5c5`).
- Finding 4 by a run: two posts on one base with tops 5ε apart build, export, and are refused by import (`Ambiguous { reading: "step_one_record", gap: 4.999999969612645e-9 }`); the tops share no edge and no vertex. At 0 and 0.5ε the tops are joined onto one record, at 50ε kept as two. An import tolerance below the run's ε does not change the band; 2e-9 still refuses; 1e-8 and wider joins the tops, one post moved by 5e-9.
- The tracked corpus (119 STEP files; 110 reach the one-record stage): no file takes an in-band reading on any pair of same-facing records of one solid, read or skipped by the loop, at ε = 1e-9, 1e-6 or 1e-12. So findings 1 and 2 (an outcome that turns on the file's order) are met by no tracked file; they are reached by texts written for the purpose. The nearest pair is a factor of 2 past its band's upper edge (`wild/adafruit/931_OLED_128x32_I2C.step`).
- Not measured: the 7 files refusing before the stage; a round-surface twin of the posts body; files outside the repo.

## Un-parked (2026-12-22)

PR 8221 merged on 2026-12-15 with both decisions answered by Ev, so no
design question is open: import forms its sets first and keeps by the rule in
the file's order, and an undecided pair on faces that share no edge stays two
records. That PR changed text only. On main `one_record` and
`one_round_record` (`crates/step-import/src/one_record.rs`) still stop at the
first Zero and refuse an in-band pair, so the build is what is left.

## Closed (2026-12-23)

`step_import::one_record` reads every pair first, connects whole records by
their Zero readings, and then keeps, of each set, the earliest in the file
that holds every face moving onto it; planes and round records go through the
one pass. topo and import share the order in which a kept record is chosen
(`topo::first_that_holds`), and each keeps its own reading of what it is for
a record to hold a face. By finding:

1. An undecided pair is no link and refuses nothing here, so what joins does
   not turn on the order (`one_record_forms_its_sets_first`, every order of
   the P, Q, G and the A, B, C tops).
2. A chain is kept on the record that holds it, in every order; one no record
   holds refuses in every order.
3. Every face of a joined record is read against the kept one, whichever way
   it faces; a record it does not read Zero against does not hold the set.
4. The posts export and import back at 0, 0.5, 5 and 50 ε, and so do two
   coaxial collars, their round twin. **Not every export does.** A
   staircase of steps each under ε is a set no record holds, and refuses
   (`a-kernel-built-staircase-of-sub-eps-steps-does-not-re-import`), and a
   prism folded just past the band refuses at another stage
   (`an-extruded-prism-folded-just-past-the-band-does-not-re-import`).
   `import_step`'s doc says what an export comes back as, and names both.
5. `interpret`'s module doc says where in band refuses.

An undecided pair whose faces share an edge is the edge's to decide
(`build::choose`): where the build finds no edge it refuses on the one-record
reading, with the ε_in that would join the two, and where the two planes
definitely cross over their faces' run it builds the crease
(`a_crease_is_read_over_its_faces_run`).

**The tracked corpus** (134 STEP files, at ε = 1e-9, 1e-6 and 1e-12) moves in
one file, `wild/framework/ExpansionCard_SelfTapping.stp`, which still refuses.
It stopped at `#1008` on two planes 10 µm apart, in a part that declares
3.95 µm. Two faces facing one way wear them and share no edge, so they stay
two records, and the file goes on to refuse in another part, at `#5179`, on a
snap relation 12.6 µm off in a part that declares 4.47 µm.
