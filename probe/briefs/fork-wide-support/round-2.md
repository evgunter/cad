# The over-wide support: round 2 (the owner's reply; a question beneath the one you answered)

`docs/prompts/designer.md` binds as before, §1 above all: the question as I put it is a hypothesis. Your round-1 replies are beside this file; the `[ev]` PR's body carries what the owner was asked (`gh api repos/evgunter/cad/pulls/7852 --jq .body`; item 1: "may every read of a value over a parameter box use a certified enclosure of the value's expression, as well as its computed interval?"; item 2: what a certified leaf says of a member's own `f64` build).

**The owner's reply on the `[ev]` PR, verbatim:**

> 1. hm, now i am wondering about the broader context of interval vs sym. is interval actually useful for what it was supposed to be used for, or is it actually only well-served by sym?
> 2. (a)

Item 2 is settled as (a). Item 1 is not answered: the owner has asked the question beneath it, and it is this round. (The owner's earlier remark on PR 7835, which you have: "is this an instance of the really general issue of 'the support given by Interval can be way bigger than the configuration space that's actually reachable'?".)

**The question.** What was `Interval` supposed to be used for in this kernel, is it serving that, and what should it be? Find out before answering:
- What it was for, in ratified text and in the owner's own words (ERROR-DESIGN E1 and its "Ev, #110"; DESIGN `[scalars]`, `[determinism]`, `[tolerance.epsilon]` and wherever else a role is given to it; E12's opening, "we need to make this parameter-aware so it's usable; that's the whole point of this machinery"). Check provenance (`git log --all -S'<short phrase>'`; unshallow first): which sentences the owner asked for and which were agent-written and approved in passing.
- Every role `Interval` actually plays on main today, each with who depends on it: the scalar a leaf's build runs at; the value half of `Sym<Interval>`; the arithmetic an expression's certified enclosure is evaluated in; the enclosure a measure reports; the rounding certificate at a point; values found by iteration; `Dual<Interval>`; anything else you find. For each: is it served, by the measurements you have (M10's "a macroscopic box refuses all of its mass"; M22's tables in the PR body; `work/boxfinish/log.md`, 2026-12-05) or by your own reading, and say which.
- What "sym" is in the owner's sentence: a scalar, an expression beside a value, a tier ahead of a numeric one. Say what the two are to each other in the code as it stands, and whether "interval or sym" is the right cut.

Then: the coherent final states, as `docs/prompts/designer.md` §4 has them (the code after the work is done; the cost of getting there is not a ground), each with what it makes of every role above, of item 1 as put to the owner, and of your own round-1 answer. If the owner's doubt does not apply, say exactly why not, in terms the owner can check. If it does, say what follows, and what your round-1 answer was protecting and whether that survives.

**A measurement is being taken beside you** (say if it is the wrong one, what is missing, and which outcome moves you which way): of all reads over a leaf, the share the operation-by-operation interval decides alone, the share decided as an exact zero by the form, and the share left undecided, by box width, on the tour's first drive, the editor's test drives, the tilted cut and the plates.

**What to send back** (≤ 60 lines, `## For Ev` first, unsigned, naming no model and no lane; `## For the orchestrator` after): the recommendation as the decisions the owner would be asked, each with only the context needed and the alternative rejected; define every term; the owner reads on a phone and knows differential geometry better than this kernel's vocabulary. ONE message to the orchestrator with `send_message` (session `session_013QoYWYDafoXFXBkoDoWM5w`).
