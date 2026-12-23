Ev answered the thread PR (evgunter/cad#10203). Verbatim:

> 1. hm, i am tempted by the generality of path sweep with roll. though if it were done that way it'd be fine to have the helix as one of a family of ways of specifying the path-with-roll, and even have custom logic for the helix shape later on, so maybe it doesn't make much of a difference if it's a separate tool to start? idk
> 2. i'd worry about performance issues in big assemblies with lots of screws. it'd be cool to always model it if we can get away with it, but i'm not sure if we can. what do you think?
> 3. this seems closely tied to 2, so also pending the answer to that question
> 4. hm, this feels kind of related to the question about fonts, in that they're both about using standard but somewhat complex reference info. (but regardless of the decision there, yes, it should be written as a reference to something instead of as a copy of something)

The body Ev read: `gh api repos/evgunter/cad/pulls/10203 --jq .body`; the text is in the worktree /root/.local/share/cad-work/evthread (branch newverbs/ev-thread). You both agreed to it.

The font question, for 4: PR 10202 as it now stands (`gh api repos/evgunter/cad/pulls/10202 --jq .body`), which proposes that a document may read a font held by another document that it pins (`DocRef`), and admits fonts alone.

These are questions and doubts, not rulings. Weigh them afresh, and say what final state you recommend. Address:

(a) Performance, which is the heart of it. Take an assembly with 1,000 threaded fasteners in tapped holes, of perhaps 20 distinct sizes, and one with 10,000. Trace what each stage costs with real threads against plain cylinders: evaluating the part, instantiating it (what is shared between copies of one source, and what is copied, transformed or re-certified for each), the at-rest checks, the contact census and its pruning, meshing, drawing in the viewer, picking, saving, STEP. Read the code and cite it; use timings that the repo has recorded (benches, demos, tracker rows) and say which numbers are measured and which are estimated. Count triangles for real threads at the viewer's own tolerance (a throwaway script is fine). Then say which stage breaks first, at what count, and whether what fixes it is ordinary engineering or a change to the design.
(b) If always modelling cannot be got away with, or not for everything: every coherent way of having both, and which is best. State for each what the body *is* (mass, clearance, STEP, print), who decides, and whether one document can say both without saying one thing twice. If always modelling can be got away with, say what makes you sure, and what would show that you are wrong before much is built on it.
(c) Whether the answer to (a) and (b) changes question 3 (a thread as a placed solid that is subtracted, against a statement about a face).
(d) Question 1: is there one general form ("a path with a roll", with the helix as one way to state it) that is better as the final state than a screw of its own beside the path sweep? Say what each would let an author write that the other could not, what a general roll law would need in order to be certified, and whether starting with the screw closes off or leads to the general form.
(e) Question 4: what "a reference to standard data" should be in this kernel, taking fonts and thread tables together, and whether one mechanism serves both. Say if this changes what PR 10202 should ask.
(f) What still needs Ev, each as one plain question, and what is plain.

No cargo builds (the machine is full with lanes). Throwaway scripts in your scratchpad only; the tree stays untouched. Give a confidence and what would change your mind. Two or three pages at most. No model names in the report. The other designer has the same message; you will see each other's answers next. Report once, by your final hand-back.
