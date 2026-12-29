# Round 2, designer A

**What I changed:** I give up a stored side and take C's stored sight (a point of the place and the values then), on two things I can name. (a) A fact against my own
design: flip the block's extrude direction and its face looks the other way, so "beyond F" is the other corner, with no refusal, in the very case Ev named. (b)
`[sketches.drawing]` is ratified and already answers this question, in these words: it keeps what could be computed "since nothing else says which solution its
author accepted", and "it never jumps". `[one-way]` asks for that rule again, not a second one. I keep a side as a selector atom that is answered once (PR 286), and
I change C's means of following (7).
## 1. Silent moves
- **A (sides of faces or datums).** The block extruded from a sketch plane between the corners; the cap at the sketch plane faces the kept corner. Flip the extrude
  direction: the block now covers the kept corner, the same cap faces the lost one, and the selection is there. One everyday edit. I called this a mirror image that
  equivariance forces; it is that only if the sketch plane is midway. Also: a datum fixed in the world and the part moved or turned under it.
- **B (planes built from cited things).** No side of such a plane can be covariant: if the cited things told the places apart, the name would, and there would be no
  tie (NS4). The rods' mirror plane holds both axes and both ends, and swaps the corners. So "above" comes from the hand of a built frame, or from an authored
  direction that the body does not show. Silent moves: rod B drawn from its other end (the body is the same, the selection moves); the part mirrored; B's own half
  turn. A cited-only plane is B's first rank, so this is its usual offer.
- **C (followed sight).** None by its own rule, and none that I can build on the rods. In principle: two values that together go round a point where the places meet.
  The straight way and the person's way then differ, and at one edit the corner shown changes with no refusal. The same residual as a sketch's, already accepted
  there ("the way is part of the rule"). Unsure that an everyday part has it.
## 2. Refusals where the person would say nothing changed

| Edit | A | B | C |
|---|---|---|---|
| a dimension | only if the plane passes the place, or the block's face leaves the body | none | where the way is not proved (a touch), or the places meet on the way |
| a member added to the union | if it covers or merges face F | none | none: not cited |
| an input re-pointed | if F's maker is the input | if a pose's source is | a value the sight lacks stands at today's; refuses only if no place is at the point |
| a feature before the cited things | none | none | as above |
| a pattern's count | none | none | none on the member picked; a sight does not carry to members built from the index |
| a tolerance run | band near the plane only | the same | each sample followed: cost, and refusals where not proved |
| block removed, or slid off, or turned in place | **refuses each time** | none | none |

A is worst here: its plane is usually the cutter, which is the thing most likely to be edited.
## 3. Ev's case: one place in view, to a finished fillet
- **A**: click; a refusal with offers; press one; fillet. Two presses, and "beyond", a face's name, and why a face is asked for at all. With a round cutter no face
  serves: make a datum first.
- **B**: click; fillet. One press. To know that the statement is right the person must read "above the plane through Rod A's axis and Rod B's end" and foresee which
  edits flip it. Few will.
- **C**: click; fillet. One press, no words. The panel's "one of 2 places; Block cut the other away" informs and asks nothing.
## 4. Read and correct
- **A, B**: the chip's words and the plane drawn; in a script `corner.beyond(face)`. Readable, but a wrong statement looks right today: its harm is a later silent
  move (1), which nothing shows before.
- **C**: the panel lights the place, with ghosts of the others and the values of the pick. A wrong pick is the wrong corner lit, seen at once; a click corrects it.
  In a script `pick(name, at: point)` holds numbers that no review can read. So a script should say a description instead, answered at the run: `select_where(name,
  above(face))` returning a pick for each place that matches.
## 5. What the kernel chooses
- **B's first offer** is a pick on which answers turn: the order decides what is stored, and so which later edits refuse or move. Showing it does not make it the
  author's (PR 11426). So is the hand of a built frame (`[determinism.equivariance]`: "no left hand").
- **A's set** is no pick, but the person chooses among offers whose difference they cannot judge.
- **C's point**: none, if it is proved more than ε from every other place, since then every such point answers alike. **C's straight way** is a designed rule,
  equivariant, the same for every value, and ratified for sketches. It is a convention, and not storage order or a frame.
## 6. One final state
C's sight is the one stored statement. The others enter without a second way to say it:
- **A side is a selector atom, answered once into picks** (script, and a viewer's filter "of these four, those above this face"). GS-Q4's mixture then answers.
  Nothing live is stored (PR 286, PR 11176). An author who means "the upper one, always" reads a split's half, as today.
- From B: the tie is met at the click (`hit.rs` hands out a tied name unmarked); one `Reference` type in every holder, both ends of a `Rebind` included; the places
  as made, and the ghosts.
- Staged: first the sight with a refusal wherever a cited value changed and nothing proves the place kept (C's G); then following. What is stored is the same in
  both.
- The gap that stays: a feature inside a binder whose members are built from the index. There a description is the honest statement, and a half is its means. I would
  not add a stored side for it.
## 7. C's cost in certainty
A touch is a double root: it exists only while a coincidence holds (equal radii, axes that meet), so no regular Jacobian contains it, and at `f64` each evaluation
only decides it by a margin. To follow it one must prove that the coincidence holds all the way, and that the touch stays apart from its twin. A way that needs less,
and no new root-following: **prove that every recorded verdict of the cited things is decided alike over the whole segment of values** (a box verdict, as the drive
takes; the coincidence itself by the symbolic reading that `[coincidence.door]` uses). Inside a region with no flip the replay is identical (`[identity]`, N7), so
the minter's candidates correspond all along and the picked one is followed by its number, which is never stored. Verdicts equal at the two ends only are not enough:
that would be the candidate's number again. (unsure; names read, not code)
## Closing
- **Answer**: a click on a tied place stores the name and what was shown, a point of the place and the values that the cited things had; the reference means the
  place that this one becomes on the straight way to today's values, and refuses where that is not proved. A side is asked once, as a selector, and yields such
  picks.
- **Argument**: every side has an everyday edit that moves it in silence (a face flipped; a rod drawn from its other end), and none built from the cited things can
  be covariant, or there would be no tie; the witness rule that the design already has never jumps and costs the person one click.
- **Confidence**: likely on the sight as what is stored; sure that B's filled-in first offer is a kernel pick; unsure how much is proved at touches. If a trial on
  the 28 corners refuses on ordinary dimension edits, a stored side on a datum or face is the fallback, offered and never filled in.
- **Framing**: as in round 1 (a split does not change the part; the reference lacks a place for the statement), and with C: "only one left" needs no rule of its own.
- **Ratified text, as it would stand** (Ev's sign-off):
  - names README, N2, for "A tie is repaired in the recipe …": "**A reference says which place of a tie it means by what the person was shown**: a point of the
    place, and the values that the cited things had then. It means the place that this one becomes as those values go to today's, refuses where that is not proved,
    and never moves to another place. The current means: the way is a straight line (`[sketches.drawing]`), and the place is followed where every verdict of the
    cited things is decided alike along it. Only an act of a person or a script writes it. A candidate's number is never kept, since it is storage order. A bare tied
    name is `Ambiguous`." The *Not yet* on a short step goes. N5, repair for `Ambiguous`: "pick the place, or `Rebind`".
  - SELECT §2, GS-Q4: "A tied name is asked of each of its places, and each that matches is a pick."
  - SELECT §4: "A GUI's selection is the value a recipe stores, a list of picks: a name, and what was shown where the name ties."
  - DESIGN `[sketches.drawing]`, last sentence: "A document stores what could be computed only as such a witness, where nothing else says which of several answers
    its author accepted: today a drawing, and a pick of a tied place."
