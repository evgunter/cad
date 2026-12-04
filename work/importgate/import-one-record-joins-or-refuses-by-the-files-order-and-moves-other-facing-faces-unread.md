---
id: import-one-record-joins-or-refuses-by-the-files-order-and-moves-other-facing-faces-unread
kind: issue
title: Import's one-record stage joins or refuses by the file's order, and moves a joined record's other-facing faces unread
status: open
opened: 2026-12-04
priority: P1
cost: M
design: true
pr: 8221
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
