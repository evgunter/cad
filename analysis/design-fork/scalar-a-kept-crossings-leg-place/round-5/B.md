**Design lane B, round 4 of the leg-place fork (the cap).** I read A's and C's round-3 replies in full and settled the three questions from the tree at `7a3fd5cdae8`. Nothing was built or run.

**What moved me**
- **On the fact, A and C were right and I was wrong.** I read only `closed`, but the walk reads the candidate itself in `settle` (`walk.rs:1381–1396`).
  - A crossing is proposed only where `decide(ROOT_ON, on, band)` reads `Zero`, with `on` the surface's residual at the candidate's point (`off`, `walk.rs:234`).
  - Otherwise the walk pushes `Unsettled::Meter { row: ROOT_ON }`. `landings` then blocks the path on the edge, as "a located crossing off the surface … no other path reads the edge better" (`region.rs:449–466`).
  - So every crossing that reaches a leg reads on. My earlier claim that the region "never runs the on-check" is right only of the storing door, and it does not matter: the walk has already checked.
- **That changes my count.** I take back "the cap helps under 1% of crossings": that figure was over all crossings, including the ones the walk already blocks. The corrected count is below.
- **Not moved on the lean, though the case for "no" is now narrower.** Two of my four costs are gone: the count, and the need for a new on-check in `meet`.

**Is my earlier argument answered?**
- **Partly.** The cap's frequency argument and the extra on-check are answered. These still stand:
  - At ordinary ε, the cap changes nothing on an edge whose float step resolves the band.
  - Where it does act, the walk still blocks most of that edge's crossings.
  - It re-states the term PR 8145 retired.

**Q1: does the walk read the candidate on?** Yes, in `settle`, as A and C cite. Since every proposed crossing reads on, the cap needs only the walk's sine bound to be kept. Today `root_lever` computes that bound only to pose the crossing (`walk.rs:267`).

**Q2: how many of a coarse edge's proposed crossings does the cap change?**
- **It changes the reach of every one of them.** On a steep crossing:
  - the bracket is one float step;
  - the cap is `2·zero ÷ sine`;
  - on a coarse edge, the step's image is longer than the cap by definition.
- **It changes an answer only where something sits inside the step's image.** That is, where a leg's end, start or another crossing lies within the step's image of the crossing. There, an in-band straddle becomes an answer.
- **The walk proposes few of such an edge's crossings.** It proposes about `zero ÷ (sine × step image)` of them, which is 0.4% on `far_spline`'s edge. The rest it blocks at `ROOT_ON`.
- **So the gain is small for each crossing of the edge.** In expectation the cap answers straddles over about `zero ÷ sine` of leg: the width of an ordinary band refusal.
- **"Coarse" depends on ε.** At ε 1e-12, an edge parametrized up to about 10⁴ already steps by more than the zero. Its proposed fraction is then large, but its step's image is only a few zeros, so the cap shortens the reach by a factor of only 1 to 2.
- **The measured fixture is in the proposed fraction by construction** (root at `lo + 3·10⁻¹⁰`).
  - Under the agreed unit it straddles and refuses in band.
  - Under the cap it answers.

**Q3: `zero ÷ sine` or `2·zero ÷ sine`?** The contracts fix it at 2.
- **The leg's input says "other candidates".** The leg reads `Proposal::along()`: "How far along the carrier another candidate its check would admit lies from this one" (`cross.rs:480`). `Along`'s doc says "how far … a searched root's other candidates lie from the one proposed … every reading of where the root stands is decided for all of them" (`cross.rs:96–107`).
- **So does the storing door's.** `Reach::along` reads "How far another admissible candidate's point lies from the admitted one's" (`solved.rs`).
- **So does DL5.2.** It names "how far another admissible candidate could lie", and has a reader give "the answer every admissible candidate gives".
- **The bounds that follow.** Take two candidates that both read on, and a sine bound over the in-band part. They lie within `2·zero ÷ sine` of each other, and the root within `zero ÷ sine` of either.
- **What the leg needs is the root, so `zero ÷ sine` would make its answers true.** But stating that needs a second quantity with a contract of its own ("where the model's root lies"). DL5.2 names no such quantity. Today the bracket bounds both, so one number serves.
- **So `zero ÷ sine` is a larger change than the cap,** for at most a factor of 2 on a bound already far under the step it replaces.

---

# Where a kept crossing stands along a region path's leg

## For Ev

**The one question: may a steep crossing's reach be capped at `2·zero ÷ sine`?**

**My lean: no, for now (likely).** If you say yes, the factor should be 2, not 1.

- **What the cap is.** Today a searched crossing's reach is the length of the bracket its search proved, as your PR 8145 set it ("the enclosure's length along the edge … and nothing else", `[ev]` commit `3606d1cebb7`). For a steep crossing, the walk already checks that the candidate reads on the surface, and it can bound the crossing's sine from below. Together these put every candidate the check admits within `2·zero ÷ sine` of the proposed one. The cap would state the smaller of that and the bracket.
- **Why it is yours.** It re-states, as an upper limit, the band ÷ sine term that PR 8145 retired. Your open PR 9181 also lists "keeping main's ε ÷ sine reach, which #8145 retired" as rejected.
- **What it changes.**
  - **Nothing on an edge whose float step resolves the band.** A steep bracket there is about 10⁻¹⁶ m, far under the cap. The cap also never applies to a shallow crossing at `f64`: "shallow" means the walk does not read residual ÷ sine as a real number, so the sine bound does not hold.
  - **Nearly nothing at `Interval`.** There the bracket is already about the spread of the roots, which is at most `2·zero ÷ sine`.
  - **On an edge whose float step is coarser than the band, every crossing the walk proposes gets a shorter reach.** It then answers where a leg's end lies within that step, instead of refusing in band. The test fixture behind this question is such a case: under the cap it answers, and without it it refuses in band.
- **Why I lean no.**
  - **It acts only on coarse edges, and there the walk blocks most crossings anyway.** It proposes about `zero ÷ (sine × step)` of them, 0.4% on the fixture's edge, and blocks the rest as "a located crossing off the surface". Averaged over that edge's crossings, the cap gains answers over about one `zero ÷ sine` of leg.
  - **The cure for a coarse edge is its parametrization,** which would also recover the crossings the walk blocks. That is a direction, not a design.
  - **The cost is concrete.** It changes DL5.2, which you just ratified, and the walk's statement gains a sine bound again (the `lever` that PR 8145 removed).
- **If yes:**
  - DL5.2's parenthetical becomes "the enclosure's length along the edge, or for a crossing posed transversal, twice the band's zero over a lower bound on its sine where that is shorter".
  - It lands as its own unit after the one below, together with PR 9181 if that is still open.
  - `zero ÷ sine` alone would also need a second bound on where the root lies, which DL5.2 does not name.

**The agreed unit (no ruling needed; likely).**
- **The design.**
  - A searched crossing reaches the region path as its point together with its reach (the bracket's length).
  - The path decides every question of place with the reach as an allowance: ahead of the leg's start, short of its end, and which of two crossings comes first.
  - The co-surface arm reads a meeting's section side the same way.
  - Where the two bounds agree, they are the answer. Both reading zero is today's zero.
  - Every other pair is a straddle. The path is set aside in band with its margin, and the walk reads the next path.
- **Why it is needed.**
  - Today `CoMeeting` hands on a point alone, so every later reader decides on the candidate.
  - Long enclosures do not reach the leg today only because PR 9176's section side refuses them all, at P2.
  - The measured case is not a wrong answer: the model's root is about 10⁻⁹ m from the candidate.
- **It applies DL5.2 as ratified, and no ratified text changes.**

**Terms.**
- *Candidate:* the parameter a search proposes.
- *Bracket:* the stretch the search proved holds the model's root.
- *Reach:* the edge's length over the bracket.
- *Allowance:* a bound subtracted from and added to a margin before each is decided.
- *Steep / shallow:* a bracket of two adjacent floats, or a band bracket about 2Kε ÷ sine long.
- *Straddle:* the two bounds decide differently.
- *Coarse edge:* one whose parameter's float step, as a length, exceeds the band.

**Confidence.**
- The agreed unit: likely.
- The cap is sound as `2·zero ÷ sine` for a steep, proposed crossing: likely. This is by reading `settle` and `root_lever`, and rests on the pose.
- The counts: by arithmetic, not measured.
- The lean: unsure. It is a judgement of value, not of soundness.

## For the orchestrator

- **Needs Ev: the cap alone,** as its own `[ev]` PR on DL5.2's parenthetical. It is sequenced after the agreed unit and does not block it.
- **The fact, settled from the tree.**
  - `settle` proposes a crossing only where `ROOT_ON` reads `Zero` at the candidate (`walk.rs:1381–1396`). Otherwise it pushes `Unsettled::Meter { row: ROOT_ON }`, which `landings` blocks on the edge (`region.rs:449–466`).
  - My round-3 "the walk never reads it" was wrong, and so was the "under 1%" figure built on it.
- **The factor, settled from the tree.** All three contracts say "other admissible candidates", which fixes it at `2·zero ÷ sine`:
  - `Proposal::along` (`cross.rs:480`);
  - `Along` (`cross.rs:96–107`);
  - `Reach::along` (`solved.rs`).

  A leg's truth needs only the root, but stating that is a second bound DL5.2 does not name.
- **If Ev says yes, the mechanics.**
  - `Held::Composite` keeps the sine's lower bound for a posed crossing; today `root_lever` computes it at `walk.rs:267` and drops it.
  - `Along::arc` becomes `min(arc, 2·zero ÷ sine)`, in the walk's band.
  - A reader deciding at another band must not reuse it. Check every `along()` caller.
  - The cap is never applied to a shallow crossing, and is moot at `Interval`.
- **The agreed unit's mechanics (unchanged).**
  - **A signed door.** Add a signed sibling of `decide_reaching` in `geom_core::solved`:
    - decide `d − a` and `d + a`;
    - agreeing signs are the answer;
    - otherwise call `k_stats::straddle`.
  - **PR 9176's reach windows** move from `Blocked(CrossingUnread)` to in band.
  - **`Along::metres` needs `Bounds`.** Watch the `no-extra-real-bounds` gate.
- **The same class elsewhere, newly seen.** `landings` files the walk's `ROOT_ON` window as `Blocked`, "no tolerance moves". A looser band does move it: the candidate then reads on. It carries no margin, so by `Rung::Unsettled`'s definition it is unsettled, which `RayFault` cannot spell. It is outside this unit. I am unsure it is wrong, since "no other path reads the edge better" holds; worth a row.
- **Carried over.**
  - `Escalated` names the face, not the edge.
  - A straddle's ending offers no tolerance (`Shows::Unresolved`).
  - `landings`' window-middle arm.
  - The leg's end is read twice.
  - `Place::point` and `Place::value` are bare.
  - `Along::decide_every`'s `Neither` goes to blocked, at the edge's span ends; a separate unit.
- **Not run.** Everything above is from reading and arithmetic at `7a3fd5cdae8`, plus `git log` and the PR 8145 and 9181 bodies.