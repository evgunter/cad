## For Ev

**Decision (likely).** Every loop that float spacing holds back stops on its own progress, and no site holds a number that stands for rounding. Each loop's refusal says which stop ended it, sits on the arm the band gives it, and claims a cause only where an enclosure or an exact comparison shows one. The loops are the intersection march, limb 1's foot, limb 2, the certificate's refinement loop and its tube ladder. No new ruling is needed underneath: text already ratified decides that where a body sits in the box must not change its outcome. What still refuses because of placement is a re-posing that `[simple.conditioned]` already owes, and it is sequenced as its own row.

**Terms.**
- *Spacing*: the distance between adjacent floats at a coordinate, 1.1e-13 m between 512 m and 1024 m.
- *Session box*: no model coordinate exceeds 1000 m.
- *Admission floor*: the least ε a run is admitted at, 2e-13 m at K = 10. It is chosen so that 16 unit roundoffs of the box (1.8e-12 m) fit inside (K − 1)·ε. It is the kernel's one statement about rounding.
- *Band*: within ε is "the same point", past K·ε is "definitely apart", and between is undecided. A refusal's *arm* is which of these its reading fell in.
- *March*: the untrusted `f64` tracer of an intersection curve.
- Newton *settles* each *state* onto both surfaces, and its *residual* is how far off it remains.
- A state is *kept* when the march goes on from it.
- *Certificate*: the `Interval` proof run afterwards.
- *Limb 1* projects sample points onto a face (the *foot*).
- *Limb 2* halves spans until its bound clears the band.
- *Stall*: two rounds in a row that do not improve, the rule the crate's `descent` module already holds.
- *Re-posing*: reading a piece about a point of its own rather than the world origin, so its arithmetic rounds at its own size.

**What goes, and why.** Today these loops hold rounding figures at `f64`, which your principle forbids:
- the march predicts noise as 2 or 8 spacings (`SSI_*_NOISE_ULPS`), and refuses before marching past half of ε (`SSI_SETTLE_MAX`, `SettlingUnresolvable`);
- limb 2 stops at 16 times a "rounding" width (`round_floored`) and chooses a story with factors of 16 and 64, one ending being "split the edge into shorter edges";
- the foot and `geom`'s curve projector accept within an absolute 1e-13 m (`PROJECT_EPS_POINT`), which is less than one spacing past 512 m. They use the same constant for stagnation, so far out they can neither accept nor stall.

**The final state.**
1. **March settle.** Newton aims at 1% of ε and keeps its lowest-residual state. It stops on a stall or at its cap of 8. Boundary roots and crossings settle by the same rule.
 - A state is kept when its `f64` residual is within ε. The contract holds every stored point within ε, and the certificate cannot accept anything farther, so ε is the one threshold that neither keeps a state that cannot pass nor refuses on a guess.
 - The step test allows ε plus the start state's own residual.
 - Deleted: `Readout`, both noise counts, `SSI_SETTLE_MAX`, the refusal before marching, and `SettlingUnresolvable`.
2. **March refusal.** A state not kept refuses as today (`StepRefinementFailed` and its siblings), carrying its residual, ε and the float spacing at the state. The spacing is an exact fact, carried as data and not as a cause.
 - **The arm comes from the band:** undecided up to K·ε, sign-certain past it.
 - This is right by construction under the admission rule's premise. Rounding of an in-box evaluation lies within (K − 1)·ε, so a state stalled by rounding is never "definitely apart".
 - Measured on 22 spline-and-partner pairs at 900 m: the worst stall is 4.4·ε at the floor, against the 10·ε where "definitely apart" begins.
 - Today the arm is always sign-certain, and past a build it ends "kernel or file defect", which is false here.
 - **The slab bisection** reads only a sign-certain miss as "outside". Today it reads every Newton failure that way.
 - **The undecided ending says:** loosen the tolerance, as a last resort, and that this may be a kernel defect worth reporting.
3. **Limb 2.** Rounds end on the loop's existing stall and work stops. `subdivide_until` returns which stop fired, and the story names it, carries the bound and the uncleared spans, and claims no cause.
 - Deleted: `round_floored`, `ROUND_FLOOR_FACTOR`, `CarrierNet::rounding`, `NetSize.rounding`, both `KERNEL_LIMIT_*` factors, and "split the edge into shorter edges". That lever does not work: a 9 m arc of a rim keeps most of the whole rim's bound.
4. **The foot and the curve projector** keep their best iterate and stop on a stall or at their cap. The certificate checks the foot's distance either way.
5. **The certificate's refinement loop** (`ssi::refine::refine_by_certificate`) and its one-arc tube ladder stop on the stall rule. Today they run to their caps (20 000 steps; 20 rungs, 8–10 s) while reporting "Stalled".
6. **Two sentences for "Float rounding"** (`crates/geom-core/README.md`; binding text, so your call):
 > "An iteration whose progress the spacing of floats ends stops on its own progress, read off its iterates; its refusal names the stop that ended it, and claims a cause only where an enclosure or an exact comparison shows one. The spacing of adjacent floats at a coordinate is a fact about representable numbers, which a site may hold and compare exactly; a count of spacings standing for a computation's error is an estimate, which no site holds."

 - **The cause clause** binds the story, which no ratified text binds today. It is what forbids both of today's false endings: "split the edge", and "move nearer the origin" told from a prediction.
 - **"Exact comparison"** keeps `exhaust`'s `SweepFloor` refusal (a cell finer than the floats can cut), the one scale story that is right by construction.
 - **No arm clause.** The arm already follows from DESIGN `[verdicts]` ("K's headroom absorbs f64 rounding by the run's admission rule"), so a clause would state it a second time.
 - The limb-2 paragraph in `crates/geom-brep/README.md` is reworded with the code. Its kernel-limit story came from the PR 5728 fork you approved, so dropping "shorter edges" is the design change to confirm.
7. **Re-posing** is the fix for what still refuses: the march's residuals, the certificate's readings and limb 2's net read a placed piece about a point of its own, and a far knot domain is moved to zero.
 - Subtracting a nearby float from coordinates far out compared with the piece's size is exact, so the stored geometry is read unchanged (argued, not built).

**The question underneath: placement or scale, and is it yours to rule now?** It is about placement, and text you already ratified answers it.
- **Placement.** The `[simple.conditioned]` clause and "Re-posing, never charging" in "Float rounding" say that a formula which loses digits where its result is decided is re-posed, and a stored form which loses digits is re-minted. The same section holds conics "the same at every size".
- Your ruling on PR 6329, restated on PR 8299 ("yes, i want to keep this principle", "with re-posing is good"), confirms the principle.
- A 1 m wall read in world coordinates at 900 m is exactly such a formula. So "where a body sits never changes its outcome" is a consequence the kernel already owes, not a new promise.
- **Scale.** A piece the size of the box, such as a 400 m partner, rounds at its own size wherever it sits. Re-posing cannot help it, and the admission rule is what speaks for it.
- Measured: a 400 m partner stalls at 0.36 floors with the wall at the origin. That is within ε, so it is kept and nothing refuses.
- Promising that an admitted run always certifies a box-sized piece would tie admission to certificate constants that cannot be derived. I would not make that promise.
- Past it, a refusal is told honestly: undecided, with loosening as the last resort.
- **Ask of you:** only to confirm that reading. If you would rather accept placement refusals as part of the contract, the loop state above is unchanged, and the range is stated once, in the admission rule.

**What it costs until re-posing lands.** The body is a plane against a cubic spline wall about 1 m across, moved along y and z; release build of `origin/main`, items 1 and 4.

| ε (m) | today | final state |
|---|---|---|
| 2e-13 (the floor) | certifies at 0 m, refuses from 100 m | certifies to 100 m; 300 m: the certificate refuses after 9.7 s; 520–900 m: the march refuses in 12 ms, undecided |
| 4e-13 | refuses from 300 m | certifies to 300 m; 520–900 m: the certificate refuses after 8–9 s |
| 6e-13 and 1e-12 | refuses from 300 m or 520 m | certifies everywhere |
| 2e-12 to 1e-10 | the foot refuses at 520 m or 900 m at some ε | certifies everywhere |

- A cylinder against a sphere certifies at 500 m and 1000 m at the floor; today it refuses.
- In-box rims refuse at limb 2's kernel limit in tens of milliseconds, told "stalled" and the last resort.
- **What is lost:** today's instant "move the geometry nearer the origin" in seven in-box rows near the floor. Item 5 shortens those waits, and item 7 removes the refusals.
- **Rejected on measurement:**
- Keeping a state only within half of ε loses the 6e-13 rows at 700 m and 900 m, which certify when states are kept within ε.
- An `Interval` reading of a refused state: its enclosure is 16–27·ε wide and reaches zero at every state, so it tells nothing the band does not.

**Confidence.**
- The loop state: likely.
- The table and the limb-2 figures: sure on their fixtures (measured, though not all by me).
- The arm: likely; not built.
- Items 4 and 5: likely.
- That ratified text answers the placement question: likely.
- The sentence: your call.

## For the orchestrator

**Your reading of my round 5 is right.** The changes this round:
- I carry the spacing at the state in the refusal, as data. It is an exact fact, and showing it helps the user.
- I take the slab bisection reading only a sign-certain miss as "outside" (from the other report; it follows from the arm).
- I keep the curve projector.
- For the partner-scale lever, I hold `PARTNER_SCALE`'s "coarser tolerance" to the last resort under `[tolerance.recourse]`.
- I take the tube ladder's stall from the other report.

**What moved me.**
- **The clause.** I drop the arm clause I proposed in round 5. The arm is already bound by DESIGN `[verdicts]` (checked on `origin/main`: "K's headroom absorbs f64 rounding by the run's admission rule"). The cause clause binds stories, which no ratified text binds, so it is the one that earns its place. The other two reports' wordings say the same thing; I take the "only where … shows one" form.
- **The question beneath.** The 400 m partner figure separates scale from placement. Placement is owed by ratified re-posing text, and scale is the admission rule's. So this is not a fresh ruling but a confirmation.
- **Provenance.** I rely on the brief's statement of Ev's own words on PRs 6329 and 8299. I did not re-check those PRs, and `git log -S` cannot reach them in this grafted checkout.

**Figures I rely on but did not check.** I ran nothing in any round. Each is taken from the reports that ran:
- the placement table and the share A/B at 6e-13 (`4e91ffa08a`, release);
- the enclosure widths, the worst stall of 4.4·ε across 22 pairs, and the 400 m partners at 0.36 floors (`bcd5634043`, release, a one-direction Newton standing in for the march);
- the limb-2 counts;
- "shorter edges" being false, measured by two reports.

**Checked by arithmetic:**
- 4.4·ε_min = 8.8e-13 m, below (K − 1)·ε_min = 1.8e-12 m, so the arm claim holds on those figures.
- The foot's 1e-13 m is below the 1.14e-13 m spacing past 512 m. The constant was checked in `crates/geom/src/projection_policy.rs`.

**What would change my answer:** a march run, not the stand-in Newton, on the 22 pairs at 900 m and the floor, showing a stalled state past K·ε. That breaks the arm.

**To file:**
- the comment and ending at `crates/geom-brep/src/ssi.rs` near line 1681;
- the tube ladder and refinement loop running on through "Stalled";
- the foot row's in-box frontier, to close by the stop rather than by a count of spacings;
- `PARTNER_SCALE`'s loosening lever;
- `SSI_SETTLE_MAX`'s doc, which was measured at a raised target;
- `recourse_roster::every_decided_name_is_read`, red on main.
