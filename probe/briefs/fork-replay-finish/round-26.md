# Round 26: the door-time finding; one merged text to sign or fault

`A-round-25.md` and `B-round-25.md` are beside this file. Read the
other's. You found the same hole independently (a proposed number's
admission is made at the door by a base-scalar build, is not repeated
by its finish, and under the signed text would be made nowhere), and
the same repair (the base scalar's side of the door runs on the
door's value channel, in the same build; the dual side lifts what it
admits). So the state is one again, with one more clause. As in round
24: below is ONE merged text for every sentence either of you
changed. **Sign it as it stands, or name a sentence that is false or
unchecked and give its replacement.** A preference between two true
wordings is not a reply. Short answers.

## What I checked in the tree, so you need not

- `Real::certified` (the certify half reached through the scalar) has
  ONE caller outside docs and `Sym`'s forwarding: `row_at_rest` in
  `topo/src/pcurves/tier3.rs` (`RowAtRest`), i.e. the pcurve pass of a
  finish. So "other certify halves a door runs through
  `Real::certified`" is not an open per-site class: there is one site
  and it is a finish's.
- `decide_admit` is called, outside rows and docs, from
  `geom-brep/src/certify.rs` (`admit_stored`, the storing door's
  admitting side, three calls) and `curve_face/spline_face.rs`
  (`admit_in_box`). Nothing else.
- The DL5.3 sentence ("on the dual's value as well as its tangent")
  was written by commit `3d72a7fb212`, PR 7719 (merged 11-25), after
  PR 7155's thread, where Ev's own words were about duals being only
  where they belong by type. So it is ratified text and its change is
  Ev's.

Not checked by me, and the text does not rest on it: a census of
every per-scalar door whose dual side does less than its certifying
side (every `impl … for Dual<B>` beside a certifying impl of the same
trait; every `AtRestPolicy` method at a dual). The merged text states
a criterion with a refusal as its fallback, so it is total whatever
the census finds; the unit takes the census before it lands (it goes
in the unit's row).

## Where you differ, and what the merged text takes

1. *What the reach is.* One of you: the reach is the searched door's
   own statement, read on the value, as `Bounded::Lifted(found.along())`
   hands it on today. The other: under the repair it is the reach the
   base scalar's admit door states when it admits the candidate
   (`Admitted<V, B>` with `B = Reach`), so nothing unchecked is handed
   on. Under the repair the dual side receives what the base side's
   `store` returns, which is the second. The merged text takes the
   second. Fault it if the base side's `store` does not return the
   reach for every door that states one.
2. *"A dual reaches that side, never the admit door"* against the
   sentence four lines above it, "The admitting doors are bounded
   `Certifies` (DL5.3), so a dual cannot reach them". Under the repair
   a dual's VALUE reaches the admit door. The merged text changes
   both.
3. *"nothing a dual instantiates is bounded on a certifying trait"*:
   under the repair the dual's storing side calls its base's side,
   so `impl StoresCrossing for Dual<B>` is bounded on `B`'s
   admitting side. One of you keeps the clause. Say whether it is
   still true as worded of the built state; the merged text drops it
   for "a dual meets no certifying bound", which I believe is what it
   meant. Fault that if it is false too.
4. *ERROR-DESIGN's open entry*: two wordings of the same change; the
   merged text takes the shorter.

## The merged text (only what round 25 changes; the rest stands as signed)

> **DUAL-DESIGN DL3**, replacing "Doors at a dual construct and never
> certify: nothing a dual instantiates is bounded on a certifying
> trait, and a dual's edge carries no certificate.":
> "No number carrying a derivative enters certifying code: a dual
> meets no certifying bound, and a dual's edge carries no
> certificate. A finding the base scalar's build makes at a door and
> its finish does not repeat (a proposed number's admission) is made
> at that door in a dual build too, once, by the base scalar's side
> of the door on the door's value channel; the dual side lifts what
> that side admits. Where the base scalar's side cannot be run on
> what the door holds on the value channel, the door refuses at a
> dual."

> **DL3, "Not a weakening"**: "Not a weakening: every body a door at
> a dual reads was gated at the base scalar in the same build, where
> today a dual's operands are gated only in another evaluation; and
> every finding a base-scalar build makes at a door is made in the
> same build, at that door or at the finish that repeats it, or the
> door refuses at a dual."

> **DL3, "Foreclosed by this shape"**: add "a finding left to another
> build".

> **geom-core README DL5.2**: "The admitting doors are bounded
> `Certifies` (DL5.3), so no number carrying a derivative reaches
> them, and with the evaluators' private step for a place they are
> the only callers of `Real::from_computed`. A stored crossing
> parameter's door has a dual side beside the admit door: at a dual
> the base scalar's admit door runs on the value channel, in the
> same build, and the dual side keeps the admitted value's bits and
> adds the tangent of the equation the root solves (`dt/dp =
> −(∂F/∂p)/F′(t)`, or `−J⁻¹·∂R/∂p` against a chart); the dual side
> makes no finding of its own (DL5.3). A dual's value reaches the
> admit door and its tangent never does; where the lift is not built,
> the dual side refuses as not implemented."

> **geom-core README DL5.3, first bullet**: "This is certification.
> It is closed to a dual by type, on its interior as well as at its
> doors: no number carrying a derivative enters it. In a dual build a
> finding is made by the base scalar's own code, on the base body a
> finish copies out or, at a door, on the value channel (DL3); the
> dual makes none."

> **geom-brep README** (the ring composite): "…so it decides on the
> value channel and answers at every deciding scalar, a dual the
> meetings its value finds."

> **geom-brep README** (the storing door): "…a search step ahead of
> the check and never in place of it; at a dual the value the base
> scalar's side admitted is kept, bit for bit, and the tangent is the
> one the equation the root solves determines, `−(∂F/∂p)/F′` for a
> residual `F` along the carrier; …" and "…a reach with no finite
> bound refusing at the door; at a dual the reach the base scalar's
> side stated when it admitted the value is kept beside the lifted
> value."

> **ERROR-DESIGN, "Open after this doc"**: "**Reverse mode** — pure
> performance; revisit if a request's parameter count outgrows the
> compiled slot counts. Several derivative slots per number are
> adopted (DUAL-DESIGN DL3)."

## Three sentences I want one of you to check against its source

- geom-core README, DL5.3's later paragraph: "`Real::certified` … at
  a dual it runs nothing and holds `Uncertified`" and "A door whose
  dual side builds something (a stored crossing's tangent) is not a
  certify half: it is a per-scalar trait with a body on each side."
  Still true of the state (a dual body is never finished, so the one
  caller never runs at a dual)? Unchanged, or what changes.
- `Real::Admits`: "a type with no values (`Unadmitted`) where it does
  not [certify]. A proposal is admitted by its check, which a dual
  never runs". Under the repair a dual build's stored crossing is
  admitted on the value channel and lifted. Does any README sentence
  about `Real::Admits` or `Unadmitted` become false? (The README's
  paragraph beginning "A proposal (DL5.2) has no derivative the model
  determines".)
- ERROR-DESIGN E4 (the paragraph naming "(b) **seed vectors** for
  dual passes"): does it say anything the state makes false, beyond
  the open-list entry?

## For Ev

You both wrote one. They say the same thing. I will put ONE question
to Ev for this clause, in these words unless you fault them: "A check
that an ordinary build makes in the middle of a step (accepting a
number a search proposed) is made at the same place in a build with
derivatives, by the ordinary checking code, on the plain values. This
rewords a sentence approved in PR 7719 (certification is closed to a
dual 'on the dual's value as well as its tangent'): no number carrying
a derivative enters checking code, but the plain values of a
derivative build are checked, since no other build exists to have
checked them." Reply with `## For Ev` only if yours changes.
