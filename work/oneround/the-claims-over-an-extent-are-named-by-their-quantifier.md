---
id: the-claims-over-an-extent-are-named-by-their-quantifier
kind: issue
title: The claims a verdict makes over an extent are named by their quantifier (Ev: AllZero / SomeZero / AllNonzero / SomeNonzero or the like); 'apart' reads as 'no touch'
status: closed
opened: 2026-12-04
priority: P1
cost: M
pr: 8214
branch: oneround/ev-claim-names
closed: 2026-12-04
---


Asked for by Ev on PR 7948 (2026-12-02), accepting its wording: "this seems good, but i'm wondering if a row should be filed to make the naming more sensible, like AllZero / SomeZero / AllNonzero / SomeNonzero or something. in particular, Apart is confusing (it sounds like it means 'no touch', not 'there is a part that's not a touch')".

**What is named today.** PR 7948's text ("Float rounding", the consumed-extent bullet) has three claims about a point's stand-off over an extent:

| the claim | the text's name | in the tree |
|---|---|---|
| every point stands within the band | a Zero | `Sign::Zero`, `Decided` with it |
| every point stands past the band on one side | a definite sign | `Sign::Positive` / `Negative`; `decide_across`'s floor |
| some known point stands past the band | apart | `CarrierVerdict::Apart`, `FaceAlignment::Oblique`, the pair door's tilt rung: today a bare `Sign` or margin, one variant for the witnessed and the unwitnessed reading |

The fourth corner of Ev's scheme, some point within the band, is not a claim the text makes or a verdict the tree acts on by that name (a touch at a known point is the nearest thing); the weighing says whether it is one, and whether a name for it is owed.

**Why it is a question and not a rename.** "Zero" and "a definite sign" are the band's own words across the kernel (`Sign`, `Decided`, every decision row), where they are the outcome of ONE reading; here they name a claim about every point of an extent. A quantifier in the name says which, at the cost of two vocabularies or of renaming the band's. "Apart" was taken because the tree already says it; Ev reads it as "no touch", which is the every-point claim, the opposite of what it holds.

**To settle:** the names of the claims (in the text and as types); whether the every-point claims keep the band's words; whether the fourth corner exists. It is weighed before the unit on `a-definite-sign-over-a-face-is-levered-past-its-displacement-arm` builds the some-point type, so that type is minted under its settled name and the text on PR 7948 changes with it, in one place.

## Closed

Answered by Ev on PR 8214, 2026-12-04: "sounds good, including the leans!" The text is merged into PR 7948's branch (`oneround/ev-definite-sign`, merge `38626efb80`) and lands with it.

- Three types named by quantifier, each holding what proves it: `AllZero` and `AllNonzero` the cover they were proved over (`AllNonzero` also its side), `SomeNonzero` its point and that point's stand-off. `AllNonzero` plus a known point gives a `SomeNonzero`; nothing converts back. The band's words (`Sign`, `Decided`, `NonzeroSign`) stay what one number decides. "Apart" names none of the claims.
- The three choices of taste, each as both designers leaned: `SomeZero` is written into the text as no type of its own; the face-pair door's two-carrier answer is `Two(SomeNonzero)`; the datum-level verdicts (the carrier ladder, the identity ladder) get their own words, `Holds` / `Differs`.

Where the names go: the types and `decide_across`' return, and the face-pair door's `Two(SomeNonzero)`, on `a-definite-sign-over-a-face-is-levered-past-its-displacement-arm` (they are minted where a definite sign over an extent stops being a tilt times a far distance); `Holds` / `Differs` on `the-datum-level-verdicts-say-holds-and-differs`; "ruled out by a `SomeNonzero`" in the rule's text on `one-record-per-set-of-faces-is-built`; the split's `InPlane` / `OffPlane(SomeNonzero)` on a plane face, and the curved wall's names, on `parallel-face-is-one-type-for-a-plane-face-in-the-plane-and-a-curved-wall-tangent-at-a-vertex`.
