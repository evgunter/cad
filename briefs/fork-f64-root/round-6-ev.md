# Round 6: Ev's two questions on "yes" and "no"

Ev read the orchestrator's 06:29Z answer on PR 9181 (comment 7689805892; read the thread with `gh api "repos/evgunter/cad/issues/9181/comments?per_page=100"`). That answer recommended "yes" for three reasons:
1. "yes" is what Ev ratified on PR 8145;
2. nothing new has to be built;
3. until a reader exists, "no" can answer on the wrong side.

It ended: the two "yes" designers would build the curve-against-edge reading as its own reader beside the root's side, under either answer.

Ev's reply, 2026-12-14T17:04Z (comment 7707155273), verbatim:

> 1. was it explicitly contrasted to the current state then, or was the alternative just not considered?
> 2. sure, but which state is simpler in the long run? (especially with the "they would build it as its own reader" thing)

The same rules hold: read-only, no builds, and `docs/prompts/designer.md` binds. Your earlier position is not something to defend: if Ev's second question changes your answer, say so.

## Facts the orchestrator found (check them; correct any that are wrong)

**F1. What PR 8145 contrasted.** The body and thread are at `gh api repos/evgunter/cad/pulls/8145 --jq .body` and `gh api "repos/evgunter/cad/issues/8145/comments"`. Ev's whole comment was: "added an inline comment; otherwise looks good (aside from my preexisting unease about raising f64 values to T)". The inline comment was about "last resort" wording.
- The body weighed:
  - Answer 1, the enclosure of the root, which was taken;
  - Designer A's Answer 2: keep the ON stretch (band ÷ sine) as the candidate set, and re-pose the trim reader as an edge × edge meeting;
  - Designer B's alternative B: the PR as it stood, plus a later curve × trim-edge meeting;
  - Designer B's alternative C: the near-face run as the one object for every crossing, with the stored parameter only a representative.
- The body said: "If you do not, the trim-edge case is re-posed as an edge × edge meeting instead (the designers' second answer)."
- So the *reader* half of today's "no" was contrasted. Answer 2 lost on these grounds:
  - a searched and a closed-form crossing read differently "unless every crossing is re-posed";
  - the stretch reads no run on a cone or a spline face;
  - the thin torus's stretch is a millimetre.
- What was not contrasted:
  - **Answer 1's premise at `f64`.** The body said "the walk's bisection stops at adjacent floats", and that the arc term "is about nothing at `f64`". One item was left unmeasured: whether the bracket closes to adjacent floats.
  - **The miss.** That an adjacent-float bracket can miss the exact root by u·L ÷ sine (56 bands measured, PR 9147's review, 2026-12-13) was not known.
  - **A remark that was accepted, not contrasted.** Designer A wrote: "at `f64` the root is trusted to the last bit of an ill-conditioned form, which is `[simple.conditioned]`'s general bargain".
  - So no alternative of the form "an adjacent-float bracket, claiming which root, with every crossing's trim side read by curve against edge" was set against "within the enclosure".

**F2. What exists of the reader.**
- SPLICE's `curve_face::stretch` (PR 8039; `work/splice/a-stretch-near-a-faces-boundary-is-read-by-the-boundary-pass-and-the-door.md`, its Closed section):
  - it reads the stretch of a span *lying within the band of a carrier*, against the trim, from the boundary pass's meetings (`curve_pair::meet`);
  - its run is certified by `carrier_distance::run_on`. As of 2026-11-30 that covered a plane, a sphere, a cylinder and a ring torus, and not a cone or a spline surface.
- It is not wired for a strict crossing whose near-face run passes within the band of a trim edge. PR 8145 left that case to SPLICE, and it is the same for closed forms.
- Check the current carriers of `run_on`, and whether anything else on main already reads a strict crossing's near-face run against the trim.

## Answer these, each in a few lines, with sources

1. **Ev's first question.**
   - Confirm or correct F1.
   - Then say plainly, for Ev: was today's "no" contrasted on 8145, or not considered?
   - Do 8145's three grounds against Answer 2 hold against today's "no"? Today's "no" re-poses every crossing alike, closed forms included, and keeps a root's stored number as a determined place to split at.

2. **Ev's second question: which final state is simpler in the long run?** Take the long run to include everything each side would build in the end.
   - **"Yes":** the rounding pose test per crossing, with its lever L, the sine bound and R threaded. The steep adjacent-float bracket. The past-R handling. The root-side readers. **And** the curve-against-edge reader, if you would build it under "yes".
   - **"No":** the adjacent-float bracket, no test, and the curve-against-edge reader wherever a side is decided: trim edges, span ends, two roots close together.
   - For each, list the mechanisms: tests, tiers, readers, ratified sentences, and what each door and each reader must know.
   - Then answer directly. If the reader is built under both answers, is "yes" in the long run "no" plus the test and the tiers? If not, what does the root's side do under "yes" that the reader does not?

3. **Is the reader needed under "yes" at all?** B and C said it is worth having under every answer.
   - Say what a user would see without it under "yes", in a natural case: a trim edge passing within the band of a crossing's near-face run, closed form or searched.
   - Is that a wrong answer by the 8145 standard, a refusal, or acceptable?
   - Would it ever be built if Ev answered "yes"?

4. **Span ends and two close roots under "no".** Is it one reader or several?
   - The curve against the span's end point.
   - The run between two roots read against the band.
   - Say what exists (`near_end`, `slope_lever`, the stretch reading), and what is new.

5. **What a user sees differently** between the two long-run states on models people build. If nothing differs there, say so: then simplicity decides.

6. **Your recommendation now.**
   - The For-Ev part is at most 12 lines, and answers Ev's two questions directly before anything else.
   - If you still split from a peer, put the split as ONE question, with its options in a line each.

Report under 110 lines: a `## For Ev` section (verbatim to Ev, unsigned) and a `## For the orchestrator` section.
