## For Ev

**Recommendation (likely).** The offset certificate goes on the body's surface slot, and the finish reads it there by the rule you ratified on PR 7182. I recommended "stored nowhere" last round; that was wrong, and the reason is yours, not the other designer's position. Both designers are now at the slot, so nothing is split. Your one decision is the ratified wording below.

**Terms.** *Approximating surface* (`Surface::Approx`): a description of a surface with no exact spline form (an offset of a spline), a spline fitted to it, and its parameter window. *Offset certificate*: the bound on the distance between the fit and the description. *Support*: the exact data a certificate was derived from; here the description, fit and window. *Slot*: the body's record of one face's surface. *Finish*: the one gate that derives a body's verdict. *Gather*: the door that merges finished members under their placements. *Projection*: a dual number to its value part, its base point in the tangent bundle.

### Why I moved: which sentence is the later one

Two ratified sentences answer differently for this face.

- **The older one.** DESIGN `[surfaces]`: "a certificate bounding the distance, re-derived per face and never trusted from storage". It restates what OFFSET-DESIGN O5 said when it was ratified with PR 907 (draft of 2026-08-21): "Tier 3 never trusts a stored certificate: `validate.rs` re-runs the O3 derivation on every `Approx` face on every call … The stored `OffsetCertificate` is provenance, kept for reporting."
- **The later one, and a redesign.** PR 7182 (2026-11-20, an `[ev]` PR) asked you whether a stored certificate may be read where its support is bit-identical. You answered: "if just saved in memory, yes certainly we can trust our own caches." Its diff (commit `308ad0814b5`) replaced O5's text with what stands today: "The validator reads a certificate by its support, per face as per edge. A certificate is a fact about its support … one the kernel derived in this process is read wherever that support is bit-identical, and derived wherever it is not." The PR body names O5's old sentence as agent-written text approved in passing.

So the redesign already covers approximating faces by name ("per face as per edge"). Two things were left behind when it landed: the `[surfaces]` sentence, and the code. `topo::validate` still re-derives on every call, and its comment ("recomputed … on EVERY call, and the stored certificate is not read") describes the rule PR 7182 replaced. The build that followed (PR 7193) did edges and chords; I found no approximating face in its row. (sure for the two texts and your comment, read from the PR and the commit; likely for "left behind": the clone is shallow, so I could not date the `[surfaces]` sentence itself, only the O5 sentence it mirrors.)

My round-3 argument leaned on exactly those two leftovers. It is answered: "a slot would store a number nothing reads" is true of the code today and false of the design you ratified.

### The two final states, whole

| | **On the slot (recommended)** | **Stored nowhere** |
|---|---|---|
| What is stored | the slot holds the surface (pure geometry) and its certificate; empty at a dual by type | nothing |
| Finish, on an approximating face of a finished operand | the slot's surface is the support; unchanged, so the certificate is read; derived only where a door replaced the surface | derived again, one grid per face, on every call |
| A gather | reads each member's, as it will each member's edge certificates (`the-gathers-finish-re-derives-certificates-its-moved-members-carry`) | derives the fit bound for every approximating face every member brings |
| A face moved by an isometry | the certificate is carried with the edges' (an isometry keeps the distance); the body stays finished | nothing to carry; derived at the next finish, where it can refuse at rounding scale near the band |
| Copy-out from a dual | the dual's slot is empty; the base earns it once | the base's finish derives it |
| Ratified text that changes | `[surfaces]`: "re-derived per face and never trusted from storage" is re-worded to O5's rule. O2: "`ApproxSurface::certify(spec, certifier)` is the sole door and its fields are private, so an uncertified approximating surface is unrepresentable" becomes a statement about the slot | the same O2 sentence, and O5 as you ratified it on PR 7182 loses "per face as per edge" |
| Cost of being wrong | one field carried by moves that a finish could have derived | every finish and gather pays the fit's grid per face, the cost PR 7182 was opened to remove |

The certificate still leaves `Surface` in both: that is agreed and closed. What you are approving is the `[surfaces]` and O2 wording under the slot column.

### The storing door's proof types

These (`Proposal`, `Held`, `Along`, `Bisected`, `Advance`) are a search's candidate and its working bounds, used inside one door and never stored on a body. At a dual the door reads them on the value channel so the base's own check can admit them.

My answer stays: they derive the projection, and the five hand-written dual-to-base views go (likely). The review's objection was to a proof crossing by an inclusion into `Interval`, which the old trait allowed; nothing objected to reading a dual's proof at its base, and with the map fixed by the door's type the inclusion is no longer reachable. What the hand-written views do, field by field, is the projection. A second spelling of the same walk is the thing this whole question began with.

The other designer's reason is that these are not stored records, so the derive is not for them. That is true and does not decide it: the agreed rule is that every stored record derives the projection, not that nothing else may. Either way is sound, since both are checked field by field by the compiler. This is an implementer's choice and not a decision for you.

### The agreed final state, in one place

Two doors, the map fixed by each door's type: the projection, derived; the inclusion of stored `f64` geometry at `Interval`, on geometry only. No certificate crosses a scalar. `Surface` is geometry in every variant; an approximating face's certificate sits on its slot and is read by its support. Every certificate-kind field is empty at a dual by type. No door embeds `f64` geometry into a dual. The closure-taking doors go.

## For the orchestrator

**On 1: agreed with the other report, at the slot.** What moved me was not its two reasons as stated (the gather row; `[one-way.places]` being "later and more general", which it marked unchecked). It was the provenance you pointed at: PR 7182 is Ev's own answer, it rewrote O5 itself, and O5 today says "per face as per edge". Under `designer.md` §2 the redesign stands and what it replaced changes. Your framing of the question beneath is right, and it is already answered by a ruling; it does not need a new one.

**Checked this round.**
- Commit `308ad0814b5` (fetched): its diff to `crates/geom-brep/README.md` O5 and the edge door's rest clause, quoted above. It sits under merge `3315d01348`, PR 7182, `sect/ev-certificate-support`.
- PR 7182's title, body (first 2,500 characters) and comments through `gh api`; Ev's two comments are "does 'stored' mean read from a file or just saved in memory? if just saved in memory, yes certainly we can trust our own caches…" and "great!".
- O5 at `4cc574df47`, read whole.
- `work/sect/a-certificate-is-read-by-its-support.md`: closed, PR 7193; a search of it for "surface" and "face" finds one line, about a pair of surfaces, none about an approximating face.
- The gather row's "agreed final state" paragraph, which the other report quotes accurately.
- `topo::validate`'s approximating-face arm (read last round): it calls `lane.recertify` with no comparison first.

**Not checked.**
- The date and author of the `[surfaces]` sentence: `git log -S` on the shallow clone returns only graft merges. Its content matches O5's pre-7182 text, which is why I call it the older one.
- Whether PR 7193 changed anything for approximating faces in code. The arm I read says no.
- Whether some caller skips the validate arm for a face of a finished operand.
- The rest of PR 7182's body past what I fetched.

**A defect this turns up, to file under SECT or BOXFINISH.** O5 as ratified says an approximating face's certificate is read by its support; `topo::validate` derives it on every call and its comment states the superseded rule. The stored copy has no support comparison today because the surface it lives in is its support. Moving it to the slot is what gives the read a place to happen, so this is one unit with the move, not a separate fix.

**Under the slot, things that follow.** `map_approx`'s constant-closure certify becomes the move carrying the slot's field. `copy_out`'s `approx_earned` arm stays as the base's earning. `OffsetCertificate::rounds` and `carrying_rounds` go: `rounds` is not a function of the support, so it cannot be part of a certificate read by support. `SurfaceImage` and `ApproxSurface::map_scalar` go.

**On 2: we still differ, and it is not Ev's.** Mine: derive. The other's: keep the private views. One line each on being wrong. Derive: a public projection of a proposal exists that only the storing door should call; its image is the base's own proposal, so nothing unsound follows. Keep the views: five more hand-written walks to keep in step with their structs, each exhaustive, so a missed field fails to compile. I would let the implementer of the storing door choose and not spend Ev's attention on it.

**My earlier sentences, corrected.** Round 3's recommendation ("stored nowhere") and its table are withdrawn. Its three readings are still accurate as readings of the tree; what was wrong was treating stale code and a superseded sentence as the design.

**Waits on a build?** No.
