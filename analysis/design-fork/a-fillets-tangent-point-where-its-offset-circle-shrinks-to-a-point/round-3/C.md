## For Ev

**The decision.** Whether a tangent joint's place along its leg is promised like any vertex's (within the band, in any frame), or only to the stretch where the fillet and the leg agree within ε.

**Recommendation: only to the stretch. No decision reads the joint's place; fit and reach read the fillet's centre; no band on ρ at the rounding reach.** Confidence: **likely**. This is the state I recommended first, left in round 2, and now return to. All three reports now hold it, so what remains is one sentence for you to rule on, given below.

Terms.
- **ρ**: a circular leg's signed offset radius, R ∓ r. The fillet's centre P is |ρ| from the leg's centre O. ρ is small only for a fillet nested in an arc of nearly its own radius.
- **Joint**: the stored tangent point, O pushed out along P − O to the leg's carrier.
- **Slide** Δ: how far the joint moves along the leg per rounding of P: the rounding times R/|ρ|.
- **Contact stretch** W = √(8·r·R·ε/|ρ|): the length around the joint over which fillet and leg lie within ε of each other.
- **Rounding reach**: `Tolerance::rounding_reach`, the longest lever whose rounding fits the headroom (K−1)·ε, charged at the whole session box.

**Premise check.** My round-2 report rested on two readings of ratified text, and both over-read it.
- I said the rounding-reach band is the kernel's existing rule for the joint. The geom-core README, "Float rounding", says the band applies "where what is decided is singular at that pose and no re-posing removes it". Here a re-posing does remove it from everything decided. I applied the rule to a stored place, which its words do not cover.
- I said `[placement.frame]` already promises the joint's place. Its words are "the body up to that rigid map, its names and every verdict outside the sliver band are the same in any frame". It does not say whether "the body" is compared as a set of points or cell by cell. So the text leaves it unsaid.

**1. What moved me, and what of my round-2 argument stands.**
- *The words "what is decided"*, above. The same section already describes a stored form that "fixes a point of its arc only to the rounding of the centre's distance and directions", which is the nearest existing sentence to the joint's case, and it states the limit without banding it.
- *The contact stretch.* Δ is never more than about 1e-7 of W for any ρ the kernel decides nonzero (unit scene, ε = 1e-9, |ρ| = 1e-8: Δ ≈ 1e-7 m, W ≈ 0.9 m). Along W the two curves are one curve at ε. This was my own first argument; in round 2 I set it aside for the downstream readers.
- *Where the exposure actually is.* Measured slide between two frames is about 1.4e-15·scale·R/|ρ| (table in section 3). It exceeds ε = 1e-9 only when |ρ| < 1.4e-6·scale·R, and ρ's own band already refuses below about 1e-8. So it needs scale·R above about 7e-3 m²: a 10 mm arc in a 0.1 m part never has a joint off by ε at any buildable ρ. The band I proposed would still refuse that part's fillets within 2 µm of the arc's radius, and buy nothing.
- *The band's price at small ε.* It refuses |R − r| below 2e-4·R at ε = 1e-9, 0.02·R at 1e-11, 0.2·R at 1e-12, and every nested fillet at the least admissible ε. It cannot be made kinder: a guard that read the scene's scale instead of the box would itself change verdict with the frame. In round 2 I called this the reach's problem; it is this state's price.

What stands of my round-2 argument, unanswered by the other two reports:
- *Downstream readers exist.* One report says the slide "adds no new undecided reading" downstream. That is true face against face, and too strong otherwise; section 2 lists what each reader gets.
- *The fit window widens for nested fillets.* One report says ordinary fillets are unchanged. That holds only where |ρ| ≥ R (fillets tangent from outside, or r ≥ 2R). For a nested fillet with r < R the undecided window along the leg is R/|ρ| times today's: twice at r = 0.5·R, ten times at r = 0.9·R (runs up to 1e-7 m), a thousand times at r = 0.999·R (1e-5 m). I now count this a mild cost and not a wrong answer: every run it drops lies within ε of the fillet's own circle.
- *The one-ulp scan* (verdict flips at 11 to 62 of 241 positions once the slide reaches the band) rules out deciding fit about the stored joint. All three reports now agree on that.

**2. What the kernel promises of a tangent joint's place, by which text.**
- On one side: `[placement.frame]` (quoted above) and `[intrinsic.absolute]` ("within ε of what it describes").
- On the other: `[simple.conditioned]` and "Float rounding" (re-pose what is decided; the reach only where no re-posing removes it), and `[topology.census]` ("Near what two cells share, every pair is within the band whatever its angle. That neighbourhood is not a coincidence, and its extent is not a number the census reads").
- They do not conflict; they leave it unsaid. **The sentence that settles it**, in `[placement.frame]` after "the body up to that rigid map": *a vertex where two of the body's curves meet tangentially is the same to ε across those curves, and along them to the stretch over which they agree within ε.* Ruling the other way is the sentence *every vertex, a tangent joint included, is the same to within the band*, and then "Float rounding" needs the reach extended from what is decided to what is stored.

What each downstream reader is owed under my state (Δ as measured; beyond ε only in the window of section 1):

| Reader | Owed |
|---|---|
| `Profile::validate`, `seg::joint_tangency`, `seg::build_seg` | Unaffected: the joint is on both carriers to ulps; measured turn ≤ 4e-16 at every ρ. |
| The next verb on the same leg (it reads the stored joint as the leg's end) | A verdict about the stored loop. Two frames may disagree where its margin is within Δ of its band. |
| Extrude, revolve (the joint becomes a seam edge) | The same solid to ulps as a point set; the seam's place to Δ. |
| Loft and skin (`skin::check_shapes` pairs sections' segments by index; "the produced NURBS is the definition") | A wall ruled from the stored joint. Between frames it may differ by a fraction of Δ where sections twist. This is the one point-set difference. |
| Census and booleans between a body and a twin built at other coordinates | Faces in the band over W either way. The two seam vertices sit Δ apart: one vertex when within ε, an escalation in the band, a sliver edge of length Δ beyond it. |
| A dimension or constraint to the joint (`ProfileVertexRef`) | A value good to Δ. |
| Names; STEP export | Names go by role, unaffected. The written vertex carries Δ. |

**3. My whole final state.**
- The centre is placed by geom-core's `Circles`. `LEVER_ULPS`, the least-lever law, its tripwire and `FilletOffsetLeverTooShort` go.
- ρ is classified once on every circular leg. Zero or in band refuses (the fillet's circle is the leg's own). Nonzero builds, with no further band.
- Reach is the sign of P's side of the line through O and the corner.
- Fit on a circular leg reads the centre: margin `min(R, |ρ|)·Δθ`, the distance between this fillet's centre and that of the same-radius fillet ending exactly at the leg's end, capped at the run. Straight legs are unchanged.
- A Zero fit lands the arc on the authored anchor (`end_side_at` changes; it absorbs the anchor into the joint today).
- A Positive fit leaves a run of at least K·ε·R/|ρ|. The slide is the centre's rounding times the same R/|ρ|, so the leg piece outlasts the slide wherever the run's admission rule holds, at every ρ.
- Refusal payloads report the margin that was decided.

*What newly refuses, against today.*
- A Zero ρ on any leg (today a Zero enclosing class passes through).
- Nested fillets with |ρ| < R whose run past the joint is below K·ε·R/|ρ|: they escalate, or land on the anchor below ε·R/|ρ|, where today a run above K·ε built.

*What newly builds.* Small ρ on the outgoing leg. Today 143 of 150 refuse at ρ = 1e-5 and all at 1e-6; with the centre well placed all 150 build down to 1e-6.

*What differs between frames* (unit scene, ε = 1e-9, K = 10, 150 corners per row, second frame shifted about 0.4 m):

| ρ | joint differs by at most | loop, centre, other joint |
|---|---|---|
| 1e-2 | 1.2e-13 | ≤ 5e-15 |
| 1e-4 | 7.7e-12 | ≤ 5e-15 |
| 1e-6 | 1.7e-9 | ≤ 5e-15 |
| 1e-7 | 1.2e-8 | ≤ 5e-15 |

This is less than today, not more: today's placement moves the outgoing joint 2.7e-8 between frames at ρ = 1e-4. The worst case under my state is about 1e-7·scale·R at the edge of ρ's band (100·ε for a 1 m arc in a 1 m scene). No verdict of the fillet's own door differs outside the sliver band.

**4. The split, as a ruling.** No report now differs from mine on the state. The choice is still yours, because it turns on the sentence in section 2.

| | Place promised to the stretch (recommended) | Place promised to the band |
|---|---|---|
| Makes true | Every fillet with ρ decided nonzero builds; every decision is well conditioned; the loop is right to ulps. | Every vertex agrees within the band in any frame; fit stays in metres along the leg. |
| Costs | One new sentence in `[placement.frame]`. Joints, and what is ruled from them, differ between frames by Δ, above ε only for scale·R > 7e-3 m² and |ρ| within about 1e-6·scale·R. Wider fit window for nested fillets. | Refuses loops right to ulps: |R − r| < 2e-4·R at ε = 1e-9, 0.2·R at 1e-12, every nested fillet at the least ε. "Float rounding" extended to stored places. |

**Ratified text to change.** DESIGN `[placement.frame]`: the one sentence. `crates/profile/README.md`, "Enclosing tangency" and the refusal envelope: Zero ρ refuses, the lever refusal goes, the joint's promise is stated beside "The fillet door never mints a joint the verify layer refuses".

## For the orchestrator

**Nothing was run this round.** Every measured number is from round 2: the probe test `zz_probe_small_rho_readers` on `origin/main` at 4b3825279ae9, through the build slot, in a worktree and target directory that were removed then. `origin/main` is now 2c357c9f088a; I read `docs/DESIGN.md`, `crates/geom-core/README.md` and `crates/sweep/src/skin.rs` from it and built nothing. No worktree or target directory exists, nothing was written this round, and `/home/user/cad` is untouched.

**Scratch still on disk**, safe to delete: `/root/.local/share/cad-work/designer-7400390b-fillet-lever-k3v9/` (the round-1 Python scripts and `probe-round2.patch`, which applies to 4b3825279ae9).

**Where I still differ from the other two reports in detail, none of it a split.**
- "Ordinary fillets are unchanged" is true only for |ρ| ≥ R. The profile README should state the nested window, K·ε·R/|ρ| along the leg, as the fit's refusal envelope.
- "The slide adds no new undecided reading" downstream is too strong; the table in section 2 is what I would write into the promise.
- Reach: one report keeps today's exact-order sign on the setback, the other reads the centre. The signs agree; I would spell it at the centre so no reading goes through the joint.

**Not established.**
- The re-posed fit is not prototyped in Rust by any report. The claim that it has no slide-driven flips rests on the centre's measured stability (≤ 2e-15 between frames), not on a run of the changed door.
- The flattening read one report flags (a fillet arc whose own sagitta is near ε, |ρ| within a decade of the band at ε = 1e-12) is unmeasured. So is the `Interval` lane, where the joint's enclosure is R/|ρ| wider and stored-form reads may escalate where `f64` builds.
- No run at ε other than 1e-9 and none far from the origin. The window arithmetic in section 1 scales the unit-scene measurement by scale·R/|ρ|.
- Whether `profile` computes a fillet in a frame local to the corner or in sketch coordinates. "Scale" above means the magnitude of the coordinates the fillet is computed in; if it is the sketch's, a sketch drawn far from its origin widens the window in proportion.
- The loft row: I confirmed that sections pair by index (`skin::check_shapes`); the size of the wall's difference ("a fraction of Δ where sections twist") is reasoned, not measured.
- Provenance of `[placement.frame]`'s sentence was not traced with `git log -S`; whoever opens the `[ev]` PR should, per CLAUDE.md.

**For filing, unchanged from round 2.**
- The second lever (offset carriers crossing near tangency) is untouched by this state and belongs with `work/profile/a-line-arc-near-tangent-crossing-resolves-coarser-than-eps.md`.
- `work/profile/offset-circles-centres-are-placed-by-differences-of-squares.md` is reproduced by the outgoing-leg rows.
- The 10 of 150 escalations at ρ = 1e-7 were the probe's own short neighbouring piece (sagitta below ε, stored as a line), not the joint.
