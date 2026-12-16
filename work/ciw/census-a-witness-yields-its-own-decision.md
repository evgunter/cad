---
id: census-a-witness-yields-its-own-decision
kind: unit
title: a boolean witness yields its own Decision, so a site cannot raise another's key
status: parked
opened: 2026-12-11
priority: P4
cost: M
design: true
refs: [8965, census-offer-rows-snapshot-retires]
blocked_on: [census-decided-names-are-a-closed-type]
---

From PR 8965 (Q6). The MY5 class: a site raises one decision under another's key (a declared-Tangent witness raised as `Rim`). Final state: the reading or witness that asks the question yields its own `Decision` variant, so a site cannot choose its key. Open: whether every variant has such a witness (all three designers were unsure). Ev, on PR 8965: the type changes of this family need no `[ev]` PR unless the design turns out unclear.

## The design (2026-12-15)

A read-only survey of `crates/topo/src/boolean` and two designers (one
Opus, one Fable, from the same problem statement; their reports agree)
settle the open question, and the answer ties this unit to
`census-decided-names-are-a-closed-type` (Q7b).

**The open question, answered: a reading alone does not have a
decision, so "every variant has a witness" is the wrong test.**
`Coincide`'s own doc defines a question by its pass set, what the
deciding code does with each verdict ("sites whose code passes on
different sets ask different questions"), and the pass set belongs to
the consumer. One margin formula, `bool_vertex_face_side`, is consumed
three ways (`VertexOnFace`, `VertexOnCoveredFace`,
`VertexOnCurvedFace`); those are three questions sharing a formula, not
one reading under three keys. Of the ~110 production raise sites, ~18
already take their key from the reading; 15 readings are raised under
two or more keys; ~7 variants (`Sectors`, `Join`, `Section`,
`Crossing(OnEdge)`, ...) gather many readings, which is many-to-one and
not a defect.

**So the rule this unit makes true: a decision is stated once, at the
call that decides its margin, and an escalation is never re-keyed
afterwards.**

1. **One closed type is both the decide key and the refusal key.** The
   Boolean's Q7b decision type maps totally onto `BooleanDecision`
   (a gate per decide call, grouped by a `const fn decision`, as
   `profile/src/gate.rs` does), so there is no second list of names to
   keep in step with the decisions. `boolean::decision_words`, a
   `match` on predicate strings, is deleted with it.
2. **`BooleanError::Escalated` carries a token with private fields**,
   minted only by the Boolean's decide funnel or by a total map from a
   lower crate's typed escalation (`of_normal`, `of_lever` generalised).
   `BooleanError::coincidence(which, ..)`, the `Escalated { decision: X,
   .. }` literals and the ~20 key-taking helpers go; a raise is `?`.
3. **A lower crate's escalation carries that crate's own key** (geom-brep,
   or topo root under `[topo.homes]`, which may not name a Boolean
   type). Where the Boolean's question depends on its own state, the map
   takes the typed fact the site already branched on (a cover, the
   upstream decided reading), never a `BooleanDecision`. Lower errors
   that throw their producer away today are fixed at their source:
   `geom_brep::SectionError::Escalated(Indeterminate)`, `MeetKind`,
   `Placed::NappeGap`.
4. **`DeclarationRead` stops doing two jobs.** It is minted under one
   question and used as a lookup of the pair's glue class (`recl.rs`,
   `vtxfac.rs`, `insert.rs`), then raised under another (`sectors::
   junction_lump` under `Rim`, `tangent_lump` under `TangentLocus`): the
   MY5 example. Routing reads the pair's class; the declaration offer is
   carried only by the variants whose ending reads it (`Sectors`,
   `FlankSense`).

**Sequencing.** This is one type change with Q7b, not two: if Q7b lands
a flat list of topo predicate names, this unit needs a second closed
type and a hand-kept map between them, which recreates the class. Q7b's
type must therefore (a) hand a crate back its own typed key without a
downcast (a funnel returning an `Escalation<D>` token, or a generic
`Indeterminate<D>`), (b) be per reading family, the existing rung enums
being the model, and (c) in topo be per home: root modules and
`boolean/` separate. This unit is parked on Q7b and lands with or
right after it.

The two designers part only on a follow-on, not filed here: whether the
key should own its pass set, so `decide` returns only passing signs
(one leaned to doing it next, the other to filing it). The refinement
of Q6's wording, "no site re-keys" for "a site cannot choose its key",
changes what is achievable, not the intent, so no `[ev]` PR is opened.

A live instance found on the way is filed:
`spline-nappe-gap-is-raised-under-the-wrong-decision`.
