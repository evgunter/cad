# Report C: which of several places a person means

## Recommendation
**Clicking the place is the statement. Where the name fits several places, the selection also keeps what the person was shown: where the place was, and the values that the things it cites had then. It denotes the place that this one becomes as those values go to today's, and it refuses, saying where, if that cannot be followed.** Likely.

Why: a tie is a question with several solutions that nothing in the recipe parts, so the only evidence of which is meant is the picture that the person pointed at. The design already has a way to keep that evidence. A sketch whose relations have several solutions keeps the drawing, with the values it stood at, as a *witness* (DESIGN `[sketches.drawing]`; `crates/editor-core/README.md`, W1–W4), and W8 gives mates the same contract. This is its third use, not a new kind of thing.

Terms. A *place* is one of the corners, edges or faces that a tied name fits, asked of the cited things as they were made (N2 since PR 12283). A *pick* is a name with, where it ties, a *sight*: the values and one point on the place, in the read body's own space.

## The premise
- **"Several places, so change the part" rests on one argument, and it does not reach a sight.** N2 says "there is no choice of candidate, because a candidate's number is storage order". That argument (PR 3523) is right against a *number*. A point that a person was shown is not a number, an order, or anything that the kernel picked. The clause was agent-written, and Ev agreed to it as "safe and principled", while "not sure if there is actually a unique way to be able to carry this forward". Following the place from the values of the pick is such a way.
- **The missing part is a kind of statement, not a door.** A name says what the recipe can say. Nothing holds "this one" where the recipe says nothing.
- **The refusal offers a step that does not exist**: "refine the reference until one candidate remains" (`REFINE_THE_TIE` in `sentence.rs`). Nothing refines a reference.
- **One place left is not a special case.** The convenience is the same click. A rule for "the only one left" would bring back the silent jump just closed.

## The design
**Stored.** `Select` and a paint key hold picks. `sight` is `None` where the name fits one place at the pick, and then a later tie refuses as today. It holds:
- each free value that the cited things read, by variable, as it stood;
- one point of the place that is more than ε from every other place. Any such point gives the same answer, so which one is chosen decides nothing.

The name is unchanged. No sight enters a name, so names stay free of floats, and features downstream spell what they do now.

**What it denotes.** Run today's recipe for the cited things alone, with the sight's values. Exactly one place must hold the point within ε. Then every value goes in a straight line to today's, as in W2, and the place goes with it. The body is asked last:
- it holds that place, whole or trimmed: the pick resolves;
- it holds it in several parts: refused, with the parts offered (N1);
- it does not hold it: refused, naming what took it.

So the answer is a function of the document and never of the edits that led to it.

**Current means of following.** The places are enclosed on successive stretches of the way. While the cited things' verdicts do not flip, a replay is history-identical (`[identity]`), so the candidates correspond, and the picked one must stay apart from the others. What is not proved refuses; a cap on the work refuses as a cap. Closed forms serve where they exist. A touch of two surfaces is a double root, so W2's own containment (a regular Jacobian) does not prove it: this is the main work, and my main doubt.

**Who writes it.** Only an act of a person or a script: a pick, a `Rebind`, or "keep this one" on a refusal. A value edit and an evaluation never do (W4).

**The person.** Click the corner: it is taken, with no question and no extra press. While it is selected its twins are marked, the lost one as a ghost, and the panel says "one of 2 places where Rod A meets Rod B; Block 1 cut the other away".

**The script.** It has three ways, and all store the same pick:
- `select_where(corner_name, above(face, 1 mm))` asks *each place* of a tied name, and returns a pick for each that matches. Today a mixture refuses (GS-Q4), only because the result had no way to say which.
- `pick(name, at: point)`: the edit door adds the values now in the document.
- A bare tied name refuses, listing the places as picks to paste.

A script that is run again asks again. That is where descriptions belong, as Ev and PR 11176 left it.

## The cases
1. **Two rods, one corner left.**

   | Edit | Selection |
   |---|---|
   | block grows over the corner | refused: "Block 1 cut this corner away" |
   | block goes to the other side | the block is not cited, so the place has not moved. Refused if the block covers it, and never on the other corner |
   | block taken away | the picked corner, though both are there |
   | a rod turned about its own axis | same corner (rods with one wall round) |
   | moved along the other rod | goes with the touch |
   | tilted | follows. Refused if the way passes through parallel rods, where the places run together |
   | one radius changed | the touch is gone: refused |

2. **Both there:** the same, and the same click. Whether the twin exists changes no answer.
3. **Shaft and hole, four corners, then two:** each follows its own. If the lengthwise plane slides until it is tangent to the hole, two corners meet and the pick refuses there. Slide back and it resolves, since the way starts at the sight and not at the last state.
4. **Several on one side of everything:** no difference, since nothing is asked to separate them.
5. **Edge, face:** the point lies inside the edge or face. Trimmed keeps, divided refuses (N1).
6. **Copies.**
   - A pattern of one tied body, or an instance of a part: the place is asked of the source, and the copy's mark says which copy. The sight goes with it.
   - Members each *built* from the index `k`: a count has no way between 2 and 3, so a sight taken on member 3 refuses on the others, and says so. For a feature inside such a binder, a split in the binder stays the answer. This is the design's real gap.
   - A new version of an instanced part: values follow by the part's own ids; a changed construction must still have a place at the point, or it refuses.
7. **No difference that the author made:** the person sees two marked corners and the one clicked. Two vertices *at one point* (a pinch, `a-boolean-ties-the-two-vertices-of-a-pinch-that-a-split-names-apart`) are not parted by a point, and refuse.
8. **Words.** Each ends in one step.
   - No sight: "This corner is one of 2 places where Rod A meets Rod B. Block 1 cut the other away. Click the one you mean."
   - Not followed: "This corner was picked at tilt 90° and can be followed to 3°, where it meets the other one; 0° is asked. Click the one you mean."
   - Gone: "Block 1 cut away the corner that was picked. The other place is still there." It is shown, and never taken by itself.
9. **Uses.** One `Select` serves all. A dimension or an assertion refuses alone; a feature refuses and stops what reads it; paint is kept and reported as lost. A tolerance run follows from the sight to each sample.

**Changed construction.** A value that the sight lacks stands at today's value all the way. If the cited things then have no place at the point, the pick refuses. An added feature that is not cited changes nothing.

## The alternatives
- **B. Side of a plane or face**, stored with the name ("the corner above datum P"). It is readable, needs no following, costs nothing in a tolerance run, and works per member of a binder: it is better than mine in case 6. It loses because:
  - the person must find or make a plane that parts the places, often one that means nothing to them (cases 4, 7);
  - it holds a *position* and not the place. Move the rods 3 up past a fixed P and both are above it, so it refuses though nothing about the corner changed. Tie it to the block's face, turn the block round, and it goes to the other corner in silence: the fault just closed;
  - it stores a description where Ev accepted that a part stores picks. For an author who does mean "the upper one", reading a split's half already says so (`[one-way]`).

  It is the fallback if following proves too weak. Coherent, second.
- **C. As it is, or one press that inserts a split or a datum.** It is loud, but it writes a feature that the person never meant, and a half's edge is not the whole body's edge, so a fillet on the whole is still out of reach.
- **D. Nearest to a stored point.** No way is followed, so an edit larger than half the gap jumps in silence.
- **E. Carry the choice forward at each edit.** The result depends on the order of edits. W2 bans it.
- **F. "The one that is left".** This is the behaviour that PR 12283 ended.
- **G. A sight, refused at any change of a cited value.** Safe and simple, but it breaks at every dimension edit. It is a sound first stage of A: what it stores is the same, and following only turns refusals into answers.

A is easy to reverse: drop the sights and the names are what they were.

## Against the rulings
- PR 286: no question is stored. A sight filters nothing and finds nothing new; it follows one thing.
- PR 11176: a pick stays a pick, and this says what a pick is where the name falls short.
- PR 3523: no number is stored. Its line on "no choice" gives way.
- `[determinism.equivariance]`: mirror the part and the point, and the answer is mirrored. The symmetry is broken by the person and recorded.
- PR 11426: the choice is the person's, not the kernel's.
- `[one-way]`: one witness rule for sketches, mates and picks.

## For the orchestrator
- Confidence: **sure** that a number, nearness and "the one left" are wrong, and that the sight must be the person's act; **likely** on a followed sight over a plane's side; **unsure** how often the way is proved at touches and on splines.
- What would change my mind: a trial on the 28 corners in which ordinary edits often refuse. Then B.
- The W machinery is not built (the README says so), so this shares a design today and not code. PR 12283's build needs the same first piece, the places of a name from its cited things as made. Write it once.
- Not checked: nothing was run. The case table is reasoning, and the counts are the brief's. A value retyped so that it mints a new variable counts as one that the sight lacks. I read PRs 11176 and 3523 on GitHub; PR 286's thread I did not.
- The refusal's words are a defect whatever is decided: `ResolveError::Ambiguous` says "tie-marked" and "equally-admissible candidates".

## Closing
**Answer:** a click on a tied place stores the name and what was shown (a point and the values then), and the selection follows that place to today's values or refuses, saying where.
**Argument:** nothing in the recipe parts tied places, so the picture that the person accepted is the only evidence of which is meant, and the design already keeps such evidence for sketches, as a witness that is followed and never jumps.
**Confidence:** likely. **Framing:** rejected in part: the gap is a missing kind of statement, and "only one left" needs no rule of its own.
**Ratified text:** yes.
- `names/README.md` N2, for "A tie is repaired in the recipe …": "**A pick says which place of a tie it means by what the person was shown**: a point of the place, and the values that the cited things had. It denotes the place that this one becomes as the values go straight to today's, and refuses where that is not proved. A candidate's number is never kept, since it is storage order. A bare tied name is `Ambiguous`." The *Not yet* on a short step then goes, and N5's repair for `Ambiguous` becomes "pick the place, or `Rebind`".
- N2, "a filter takes a tied name whole or not at all", and SELECT-DESIGN §2 (GS-Q4): "A tied name is asked of each of its places, and each that matches is a pick of its own."
- SELECT-DESIGN §4: "A GUI's selection is the value a recipe stores, a list of picks: a name, and what was shown where the name ties."
- DESIGN `[sketches.drawing]`, for "It is the one place where …": "A document stores what could be computed only as such a witness, where nothing else says which of several answers its author accepted: today a drawing, and a pick of a tied place (`[identity]`)."
