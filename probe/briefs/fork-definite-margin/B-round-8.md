# Round 8 reply: final

## For Ev

**Recommendation (likely): change E12 so that a decision over a parameter box may read its margin from the expression's normal form as well as from the computed value.** Today E12 uses the expression only to prove a margin is exactly zero. The measured effect is that documents which stop at the budget today certify, with no certified leaf found wrong.

Terms. A *margin* is the number a decision takes the sign of. Its *value* is the interval computed step by step over the box; it treats two uses of one parameter as unrelated numbers, so it over-states the range. Its *normal form* is the same expression with like terms cancelled. A *leaf* is one box of a tolerance study; it is *certified* when every decision in it is definite and matches the nominal build's.

**The text.**
- E12, Decision, replacing "Everything else decides numerically as today.": *"Every other margin decides on the intersection of its value's enclosure and its normal form's enclosure over the box's brackets, each atom enclosed from its own arguments; where the form cannot be enclosed, on the value's."*
- E12, Soundness, replacing "the leaf replay's numeric channel is untouched for every non-identity margin, so E6's containment claims are unchanged": *"both are certified enclosures of one real, so their intersection is, and E6's containment claims are unchanged; an empty intersection is a kernel bug, asserted in debug builds."*
- E12, the affine rejection: strike "; plain intervals suffice for the real margins". It was never measured, and it is false.
- E6, one sentence added: *"Every decision of a certified leaf holds of its margin's real value at every member, and the leaf takes the decisions the witness took."*

**The one choice.** What a certified leaf says about an `f64` build at a member other than the nominal.
- **A (recommended): nothing beyond the sentence above.** Cost: in principle a member's `f64` build could decide differently where its own rounding decides. Measured: 6,612 member builds, corners included, none differing.
- **B: it also vouches for each member's `f64` build.** The only place the two ever disagreed is an exact comparison of a margin smaller than rounding, seen on hand-built fixtures and on no driven document. If you want B, the way to have it is a rule on the band ("the form gives no sign at an exact comparison"), which costs nothing on any document measured. I would not build that rule under A: nothing exercises it.

**The evidence.**
- 190 leaves certify with the reading on that do not today: 47 on a tilted cut made only with kernel verbs, 142 across the editor's 312 test drives, one on the tour (the cut plate's whole box).
- Each was rebuilt at `f64` at its corners and interior members: 6,612 builds, every one taking the nominal build's decisions.
- No empty intersection in any run. Leaf time is flat (tour 657 to 673 s, corpus 783 to 782 s).
- It does nothing for the tour's first drive, and should not: every split and refusal there is a document assertion's true boundary.

**One regression, and it must be fixed before this ships.** On the tilted cut, a box that certifies whole today is refused with the reading on. The reading is not wrong there. With earlier decisions now answered the leaf runs to completion, an unlogged check in the side reader drops its first ray, and the leaf's record then differs from the nominal's with no decision actually turned; the driver calls any difference a flip and refuses. Bisecting that leaf certifies it. The same fault is latent today behind one undecided margin. What such a leaf is owed is the question already in front of you on pull request 7700; the side reader's fixed ray, in build, removes it on this document.

**What I would still want before the text merges.**
- Certified mass, reading off against on. Leaf counts fall (corpus 694 to 604) because real, named flips are reached at larger boxes; mass has not been measured.
- The earlier 11,028-build population and the study documents one by one, which were not run.
- The tilted cut certifying whole at ± 0.05 and ± 0.1 with the reading on.

**Confidence.** The change: likely. That it is sound: likely (argued, and no counter-example in any count). A over B: likely. That the regression is not the reading's: likely, from the probe's trace, which I did not re-run.

## For the orchestrator

- **1. Threshold.** Met as I stated it in round 7. The regression and the unmeasured mass were not part of it; both belong to item 2 and item 4.
- **2. Order.** Ask now, with the dependency stated as above; the question does not depend on the parting's answer. The unit ships only after the fixed ray has landed or pull request 7700 is answered. It must not ship without:
  - a row that the tilted cut certifies whole at ± 0.05 and ± 0.1 with the reading on;
  - a gate that the corpus differential holds "certified to anything else: 0" on the same box;
  - the round-3 test-only instrument (form answer against the one-member rounded reading), with a row asserting it asked;
  - the golden for the planted flip re-cut with its reason (a named flip reached at a larger box), not repaired.
- **The fixed ray changes the evidence on the tilted cut**, and the pull request should use the post-fix numbers for that document: with it, the reading no longer halves the leaves at the narrow widths and certifies 16 leaves at ± 0.4 against none. The threshold is still met there.
- **3. The least-band rule.** Nowhere under A. Under B it is the mechanism, in the unit and as one clause in E12; the sampled hold-back should not come back in either case.
- **4. Before the owner is asked:** nothing more. Before merge: the three items in the owner's section, plus attribution of the 39 leaves from unnamed threads.
- **For pull request 7700's designers, not mine to weigh:** M19a item 3 (a parted leaf certifies when bisected, members agreeing) and item 1 (the set-aside ask is logged nowhere). The unlogged check that changes a leaf's record deserves its own row whatever 7700 decides.
- **M18's invalid margins** are two sites and no deciding margin of any split: the quotient over `√disc − b` with `b` identically zero (PR 7724's ground) and the winding's `atan2` of a vector 1e-12 long. Site work, ordered by time saved, not verdicts.
