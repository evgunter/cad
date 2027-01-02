# Review of PR 12431

Head `0f56ab5cc5fccd0987c8218fe965bf0a160e9d13`, merge base `a3dc59d7885`.
"Main" below is the merge base.

**Verdict: APPROVE-WITH-FIXES.** The rule is right, and no file made it pick a
wrong outer bound. But it samples a trimmed spline edge over the whole spline,
and so refuses some sound, rightly labelled files that main reads (F1). Sample
each edge over its own stretch, or merge after PR 11562, which does that.

## Findings

**F1. Sound files that main reads are refused. Confirmed.**
`half-cone-pocket-trimmed-splines.step` (beside this) is half a cone with a
pocket, full print, right labels. Two of the pocket's edges are trimmed out of
longer splines. Main reads it at the right volume. This head says "a face with
no single bound containing all the others".

- *Cause.* `endpoint_params` answers a spline's whole domain (the doc of
  `geometry::taken` says so), and `sampled` (`entities.rs:2779`) walks that
  domain. The polygon then runs off the bound, and the axis reading answers
  `NoUniqueOuter` or `OrientationContradicts`. Those count as decided, so
  `outer_bound_index` drops the file's right label. On main the chart had no
  answer there, and the label stood.
- *How often.* I restated the conic edges of cone walls on longer pieces of
  their own conics, 1,634 files at 1e-9. The axis was asked in 892 and refused
  wrongly in 317. Main reads 190 of those 317 whole, all at the right volume.
  It never picked a wrong bound.
- *Cure, tried.* With each edge's interval from `geometry::taken` before the
  256 samples, all 892 get the right bound (resolve stage only).
- *With PR 11562.* I put this change on `dafc1455108`. Of the 317 it reads 287,
  the same number as PR 11562 alone, and none is refused over its outer bound.
  Three lines had to be ported to the older `Surface::Cone`.
- The chart reading has the same fault on main already: 53 more of the 1,634
  are refused by it at both heads.
- One of the earlier strutless tips hits this too (`t6` 176). Main refuses it
  later for another reason, so nothing is lost there today.

**F2. Files with a hole labelled outer that main reads are now refused. Confirmed;
say so in the PR body.** The body says that such a file "used to call the wall
inside out". That is so only where the file leaves out the edge to the apex (35
of 35). Where it states that edge, main reads the file at the right volume (56
of 60), and this head refuses it by name. This matches what the import does on
other walls, so I would keep it.

**F3. Much of the rule is held by no test. Confirmed.** See the mutants. The
ones that matter: 256 samples can become 16, and a decided answer of the axis
reading can be dropped, or asked for where the chart has decided.

## The claims

1. **No wrong outer bound: holds.**
   - *Whole files.* 448 random cones built with the kernel and cut through,
     past, short of or aslant the apex, notched, or kept as a wedge; slopes from
     1 to 89 degrees; one to three pockets. The chart was asked first, and where
     the axis was asked I imported the files stating no bound outer, at full
     print and 7 digits:

     | ε | asked and resolved | read by main | read here | wrong volume or counts |
     |---|---|---|---|---|
     | 1e-9 | 290 | 0 | 220 | 0 |
     | 1e-6 | 37 | 0 | 34 | 0 |
     | 1.37e-12 | 43 | 0 | 35 | 0 |

     Each one reads exactly where its rightly labelled twin does.
   - *The rule alone.* About 34,500 sound sets of bounds in the last run, with
     the answer known: cuts by the apex, conics with their focus there, sectors,
     a slot with a round end about the apex, free shapes, one-edge bounds, one
     to three holes, both nappes, file bands from 1e-10 to 1e-5, points rounded
     to 1e-7 and 1e-6. 28,569 right, 5,886 left open, 67 refused as decided. The
     40 of those that I printed all have a hole smaller than the rounding.
   - Two rims about the apex, and holes outside the bound, were never answered.
   - A solid with both nappes was not built; that case is in the unit row only.
2. **Nothing that main reads is lost: holds on the earlier draws, fails on F1.**
   All 6,835 tips, and 1,279 readings of tips without struts, went through the
   resolve stage with both answers logged. The axis is asked in 2,110. No
   rightly labelled file that main reads changes. Files where it is not asked
   take the same path as before.
3. **Fast turns: not broken, torus included.** No wrong pick came from an edge
   crowded or thinned by the apex. On a torus, 24,000 bounds with the hole's
   radius from 0.002 to 0.5, edges run at even speed: none wrong, the rest left
   open. By reading, an edge that doubles back between two samples could still
   give a wrong decided refusal; the doc of `beside_a_side` says as much.
4. **Names: holds.** A hole labelled outer is named so in 95 of 95. A turned
   cone is refused in the same words as on main in all 95, `ORIENTATION-INVERTED`
   in 18 of them, and by the at-rest gate in most of the rest.
5. **Mutants**, against `chart::` (8 tests) and `a_ringed_curved_face` (15), at
   1e-9. 5 of 16 caught:

   | Mutant | |
   |---|---|
   | one ring on both nappes read; rings on two nappes read | caught |
   | no check that an inner bound winds; an unread winding taken as none | caught |
   | the outer bound may not wind either | caught |
   | 256 samples to 64, to 16 | lives |
   | a decided refusal of the axis reading dropped | lives |
   | the chart's words replaced by the axis reading's | lives |
   | axis asked where the chart decided; asked always | lives |
   | `may_wind` without `contains`; without `beside_a_side` | lives |
   | a winding that reads taken as none | lives; `curved_bounds` refuses first |
   | points not projected; plane held off the apex | lives; same answer by reading |

   The narrow cone's pocket is there for the sample count, and passes at 16.

## Not done

The whole `step-import` suite, and today's main. CI on the head is mostly
skipped, as it is a draft. F1's cure was not run through whole imports.

# Second look: head `56489b4bbd454e3cefbd017df4493faf8b7cad37`

**Verdict: APPROVE.** F1 and F2 are closed, and no wrong label passes. Here
"main" is the new merge base, `f4e1aa9ab2c`.

**A wrong label that was refused at `0f56ab5cc5f` can get further now, but no
further than on main.** With one bound stated outer, the new reading can only
take acceptances away: it acts on finding another bound outer, and on nothing
else. So any file accepted here with such a label is accepted on main. I
looked for a wrong body all the same:

| Wrong files | Files | Imported |
|---|---|---|
| A hole labelled outer, on random cones, with any of the bounds or the face turned | 1,052 | 0 |
| The same, no edge turned, edges on longer splines | 1,448 | 0 |
| Two walls of one cone stated as one face; one of its bounds labelled outer, both, or none | 66, at 1e-9 and 1e-6 | 0 |

In 432 of the first row the reading gives no outer bound and the wrong label
stands. All are then refused because an edge is not used once each way, the same
words as on main. In the third row, 15 files with one label now reach the at-rest
gate, which refuses them, as on main.

What is lost is the wording: where a hole is turned the wrong way in a file with
one label, `0f56ab5cc5f` said so, and this head says what main says. The PR pins
that by a test.

**The sets again:**

| Set | Result |
|---|---|
| The 892 files, as labelled | none refused over its outer bound; 502 read, the same 502 as main, right volume and counts |
| The 190 lost in F1 | all read again |
| The 892 with no bound stated outer | the same number, 502, read; main reads none |
| The 289 newly read | all read, right volume and counts; no other file of those sets changes |
| The bounds draw, same seeds | 0 wrong picks; the same 67 refusals, holes under the rounding; on the torus 0 wrong |

In the draw, where the chart has no answer, the axis finds the right bound in
22,039 and has none in 6,249.

*Not done:* the mutants were not run again (the PR's word is taken for which are
caught), nor the whole `step-import` suite. CI on the head is mostly skipped.
