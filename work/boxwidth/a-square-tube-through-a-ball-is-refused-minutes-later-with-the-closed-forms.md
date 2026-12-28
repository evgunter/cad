---
id: a-square-tube-through-a-ball-is-refused-minutes-later-with-the-closed-forms
kind: issue
title: A square tube through a ball is refused over a box, and with the closed forms of an arcsine eight times later and more
status: open
opened: 2026-12-27
priority: P1
cost: M
---

A ball of radius 1 and a square tube through it along x, 0.4 outside, the half side of its bore about 0.1. Main refuses the pair over a box; with
the closed forms of an arcsine (PR 11896) it is refused as well, later. Six poses at ±1e-6 and one at ±1e-3, three Booleans each, that main `6526a75adc7` refused in 120 s
do not end within 120 s and 4.6 GB with the folds. No pose here certifies on either side.

**Measured** 2026-12-27, release, a drive of one leaf, ε 1e-9, −; seconds of the first of the drive's two builds:

| pose | tree | ends | s |
|---|---|---|---|
| axis 0.3 off the seam, bore ±1e-3 | main `883445cd422` | refused, "where the surfaces of a face of each solid meet" | 0.7 |
| the same | the folds and the crest reading of `a-run-between-two-ends-is-halved-over-a-box-until-memory-runs-out` | refused, the start of a minted edge reads 1.3e-5 off its carrier (`Join`) | 78 to 88 |
| axis 0.3 off the seam, height ±1e-6 | main `883445cd422` | refused, `SpanRead::EndChord` at 1.3e-9 | 41 |
| the same | the folds alone, `da553cfe61` | refused, "which way a ring run of the section winds", ±1.01e-9 (`EndRunRead::Off`) | 416 |
| axis through the middle, bore ±1e-6 | main `883445cd422` | refused, which way a ring run winds, ±4.2e-9 | 64 |
| the same | the folds alone, `da553cfe61` | refused, the same decision | 522 |

With the crest reading as well the two at ±1e-6 refuse at the same decisions, in 168 and 131 s.

**The time is not the size of a form.** On the tree with the crest reading, a fold was left out where its argument squared has more terms than a cap,
numerator and denominator together. The bore at ±1e-3 refuses in 0.7 and 0.8 s at caps 0 and 1, main's refusal at cap 0, and in 78 to 88 s at every cap of
2, 3, 4, 8, 12, 16, 24 and 40. So folds of one term over one term are enough, and the sunk ball that the folds win at ±1e-6 needs a cap of 3.

**What it is, read off the two ends:** the folds prove the reading that main gives up at, and the Boolean goes on to a later one that they do
not prove. The time is what lies between, most of it asked over a box by the retry ladder. Stack samples of the bore at ±1e-3 at cap 4, 12 of them:
`cross::met` → `carrier_distance::reading` in 9 (6 under `Span::place_root_by`, 3 under `between_ends`), `Span::end_rule` in 2 and
`pose::off_the_surface` in 1; inside the ladder, `turn::mint` and `form::settle_root` are the common leaves.

**Not shown:** what the ladder's attempts each cost there, and how often one question is asked again.

**Done** when the ±1e-3 pose ends within 10 s and the ±1e-6 ones within what main takes, refused or certified, and the sunk ball and the flared rod still certify at ±1e-6
and ±5e-6.
