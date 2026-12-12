## For Ev

**The decision.** Adopt one rule for every loop that the spacing of floats can stop: it stops on its own progress, and its refusal stands on the arm the band gives the value it stopped at. All reports now recommend the same state for the loops (below). Two things were left, and I recommend:
1. *The sentence* carries the arm clause and no cause clause (wording in item 6).
2. *The question beneath needs no new ruling.* It is about placement, not scale, and your ratified text already answers it: a piece the kernel reads badly because of where it sits is a computation owed a re-posing. One thing is yours to confirm: the order in which the march's change and its re-posing land.

**Terms.**
- *Spacing*: the distance between adjacent floats at a coordinate; 1.1e-13 m between 512 and 1024 m.
- *Session box*: no model coordinate exceeds 1000 m. *The floor*: the smallest ε a run is admitted at, 2e-13 m at K = 10. The admission rule: (K − 1)·ε covers 16 roundoffs of the box, 1.8e-12 m.
- *Band*: within ε is "the same point", past K·ε is "definitely apart", between is undecided. A refusal's *arm* is which of these its reading was.
- *March*: traces an intersection curve at `f64`; each step ends with Newton *settling* a *state* onto both surfaces. *Residual*: the state's distance off the partner surface. *Stall*: the lowest residual a settle reaches. A state is *kept* when the march goes on from it. The *certificate* run afterwards re-derives every claim at `Interval`.
- *Limb 1* projects sample points onto a spline face (the *foot*). *Limb 2* subdivides a hull until its bound clears the band.
- *Placement*: where a piece sits in the box. *Scale*: how large a piece, or the partner it is read against, is. *Re-posing*: reading a piece about a point of its own.

**The state, complete.**
1. *March settle.* Newton keeps its lowest-residual state and stops when two corrections in a row do not lower it, or at its cap of 8. The state is kept when that residual is within ε. Deleted: `Readout`, the two noise counts (`SSI_QUADRIC_NOISE_ULPS`, `SSI_SPLINE_NOISE_ULPS`), `SSI_SETTLE_MAX`, the refusal before the march, `SettlingUnresolvable`, and the two scale levers only it reads (`DOMAIN_SCALE`, `PARTNER_SCALE`). Boundary roots and corner crossings settle by the same rule.
2. *March refusal.* A state not kept refuses as today (`StepRefinementFailed` and its siblings), carrying its residual, on the band's arm: undecided up to K·ε, sign-certain past it. A caller that reads a failed settle as a fact ("outside the slab", "no curve here") reads only a sign-certain miss that way.
3. *Limb 2* stops on the stall and work stops it has. `round_floored`, `ROUND_FLOOR_FACTOR`, the kernel-limit story's two factors and its "split the edge into shorter edges" ending go. The story names the stop that fired.
4. *The foot projector, and the curve projector* that shares its acceptance, stop on their own progress, not on an absolute 1e-13 m (`PROJECT_EPS_POINT`), which is under one spacing past 512 m.
5. *The certificate's refinement loop and its one-arc tube ladder* stop on the crate's stall rule. Today they run to their caps (20 000 steps; 20 rungs, 8 to 10 s).
6. *Sentences for "Float rounding".* "An iteration whose progress the spacing of floats ends stops on its own progress, read off its iterates; its refusal names the stop that ended it, on the arm the band gives what it stopped at. The spacing of adjacent floats at a coordinate is a fact about representable numbers, which a site may hold and compare exactly; a count of spacings standing for a computation's error is an estimate, which no site holds."
7. *Re-posing.* A door reads a far-placed piece about a point of its own, by exact subtraction; a far knot domain is moved to zero; limb 2's net is built at its own span.

**The clause: what each candidate binds.**
- *The arm clause* binds two things nothing else does. A loop's last value is read on the band, so no such refusal is sign-certain without a reading (today's `StepRefinementFailed` is, and past a build that arm ends "kernel or file defect"). And it makes the loop's refusal a decision's refusal, so `[tolerance.recourse]` governs its words: one story per decision, the lever from the decision and its verdict, a looser ε only as a last resort. That is the rule a story forked on a guessed cause breaks.
- *A cause clause* ("claims a cause only where an enclosure or an exact comparison shows one") binds nothing further. A rounding cause is already bound by `[simple.conditioned]` ("nothing charges, pads or estimates float rounding") and by the principle you kept on PR 8299; an exact spacing comparison is already allowed by the second sentence; any other cause is `[tolerance.recourse]`'s. It would not have caught "split the edge": that story did read an enclosure's width, through fitted factors. And "shows" is a word a site can argue with.

**The question beneath, as I would have you read it.** *When a body inside the box refuses at an admitted tolerance only because of where it sits, is that the kernel's to fix or the user's to move?* The kernel's, and you have already said so:
- `[simple.conditioned]` (PR 6329, merged by you): "Every computation is posed so that it is well-conditioned where its result is decided ... a formula or stored form that loses digits is re-posed or re-minted." Your words there: "try to make our operations nicely conditioned and then treat things like real numbers and ignore float error aside from that".
- PR 8299 (open), your answer of 2026-12-05: "1. yes, i want to keep this principle 2. with re-posing is good".
- *It is about placement.* Measured this round on seven spline-and-partner pairs at four placements (300 to 900 m): read in world coordinates the worst state stalls at 0.5 to 4.4 floors; read about a point of the piece it stalls under 0.003 floors. Every subtraction was exact, so the re-read is of the same stored numbers.
- *It is not about scale.* With the piece at the origin, a sphere or cylinder partner of radius 100, 400, 700 and 1000 m stalls at 0.09, 0.36, 0.62 and 0.58 floors: under ε at every admitted tolerance. That is what the floor is sized for. A plane stated 1000 m along itself does not stall at all; its offset is already read in a form that loses nothing. Your conic text (PR 7258) states the same limit for a form held at its centre.
- *What "the kernel's" commits it to:* item 7 at each door that reads a placed piece; until then such a refusal stands on the undecided arm and names no cause; no refusal tells the user to move a body the kernel could have read exactly.
- *What "the user's" would commit it to:* a truthful "move it nearer the origin". The measured ways to earn that sentence are none: an `Interval` reading of a refused state is 16 to 27 ε wide where the band already calls 10·ε apart, and a count of spacings is what the principle removes.
- *What the text does not promise, and I recommend not adding:* that an admitted run certifies everywhere in the box. Admission promises safe verdicts. Whether re-posing reaches certification at the floor is unmeasured: a result written back to world coordinates rounds by up to 0.28 floors.

**To confirm: the order.** Your PR 8299 answer was that a rounding figure goes with its site's re-posing. Items 3, 4 and 5 refuse nothing that certifies today and can land at once. For the march I recommend items 1, 2 and the re-posing of its door as one unit. If the stop lands first, this ships meanwhile (plane against a 1 m cubic spline wall moved along y and z; release build):

| ε (m) | today | items 1 and 4, no re-posing |
|---|---|---|
| 2e-13 (the floor) | certifies at 0 m; refuses from 100 m | certifies to 100 m; 300 m: certificate refuses after 9.7 s; 520 to 900 m: march refuses in 12 ms |
| 4e-13 | certifies to 100 m; refuses from 300 m | certifies to 300 m; 520 to 900 m: certificate refuses after 8.4 to 8.9 s |
| 6e-13, 1e-12 | refuses from 300 m, from 520 m | certifies everywhere |
| 2e-12 to 1e-10 | certifies, but the foot refuses at 520 m and 900 m at some ε | certifies everywhere |

Nothing that certifies today refuses. Seven in-box rows lose today's immediate "move the geometry nearer the origin", and four of them take 8 to 10 s. A cylinder against a sphere certifies at 500 and 1000 m at the floor where today it refuses. Limb 2's rims of radius 335 to 900 m refuse in tens of milliseconds either way.

**Why within ε and not a share of it.** In the model a state within ε of both surfaces is a point of their intersection. Past ε the certificate cannot accept it; below ε it may, and it will run. A share guesses the certificate's need: `SSI_SETTLE_MAX`'s own doc calls its headroom "the fixture's, not a bound". Measured: at 6e-13 the wall at 700 and 900 m certifies with two or three states between 0.5·ε and ε, and refuses at a share of half.

**Confidence.** The loops' state and the table: sure. The clause: likely; I have changed my wording on it three times, each time on a reason given in that round. That the question is placement and already answered: likely; the stall figures are sure on a one-direction Newton standing in for the march, and re-posing a whole door (march, certificate, write-back) is not built.

## For the orchestrator

**Your reading of my state** is right, with one difference: I do not hold re-posing as "a row of its own" to be scheduled later. It is what ratified text already owes, and its order against the march's change is the one live choice.

**What moved.**
- *The clause.* From "claims a cause only where an enclosure or an exact comparison shows one" to the arm clause alone. Moved by the report that argued the exact comparison is already admitted by the second sentence, and by three things I read this round: `[tolerance.recourse]`'s "The recourse follows from the decision and its verdict" and its (i); your-brief's PR 8299 principle already covering any rounding cause; and that limb 2's old story did read an enclosure width, so the cause clause would not have caught it.
- *The question.* From my round-5 "is a loop stopped by float spacing a state the kernel is meant to reach" to placement only. My round-5 line that the 400 m partner is "scale, which re-posing does not cure" stands, but it is no cost: it stays under ε.
- *From the other states, now held:* the slab bisection point, generalised in item 2 to every caller that branches on a failed settle (eight call sites; not designed per site); the curve projector in item 4.
- *Held last round, now dropped:* the refusal carrying the spacing at the state. `[tolerance.recourse]` has a failure carry "what its recourse determines"; the spacing determines no recourse, and printed beside a residual it is a count of spacings by the back door.
- *The partner-scale lever:* `PARTNER_SCALE` and `DOMAIN_SCALE` are read only by `SettlingUnresolvable`'s ending (`crates/geom-brep/src/ssi.rs:1556-1557`, checked) and go with it. The filing about its "or a coarser tolerance" matters only if that deletion is delayed.

**Provenance checked** (I lean on all four).
- `[simple.conditioned]` and the "Float rounding" admission and re-posing bullets: commit `31576a6c6e`, PR 6329, merged by `evgunter`; Ev's comments of 2026-11-02 read on the PR.
- PR 8299: open, not merged; its two sentences are not in the tree. Ev's comment of 2026-12-05 read on the PR. I lean on the comment, not on text.
- The conic sentences: commit `35b1559d50`, PR 7258, merged by `evgunter`.
- `[tolerance.recourse]`: words read at `origin/main`; provenance not traced.
- Not found: a statement by Ev on PR 7140 that newly refusing bodies are reported first. Ev's one comment there is general. I do not rely on it.

**What I ran this round.** One standalone test on a scratch worktree of `origin/main` at `11fcb8a706`, release, own target directory, through the build slot. Seven pairs (cubic, degree 11 and rational walls against a plane; cubic wall against a small sphere and cylinder; bicubic and biquintic bumps against a plane) plus the 400 m sphere, at 300 and 900 m along y and z and 900 and 777.123 m along all three, read in world coordinates and with every control point and partner origin shifted by one float per far coordinate. Each subtraction was checked for rounding with a two-sum: none rounded. Then partners of radius 10 to 1000 m and planes stated 10 to 1000 m along themselves, with the wall at the origin. The far-placed wall against the 400 m sphere, re-read, keeps 0.36 floors.

**Figures I rely on and did not check this round.**
- The table, the enclosure widths and the share rows: my round-4 runs at `4e91ffa08a`, not rerun on the two later heads.
- Cylinder against sphere at the floor, the limb-2 counts, the knot-domain rows: round 3, at `2c357c9f08`.
- "Refuses nothing that certifies today" for item 5: argued, never run. For items 1 and 4 it rests on the suite at 1e-9 only.
- Why the far-stated plane does not stall: I infer a cancellation-free `plane_offset` from the figure; I did not read it.
- Re-posing beyond the settle's residual: the certificate's readings, the write-back, a piece near the origin in one coordinate and far in another under a real door. None built.
- The settle in every by-body figure is a one-direction Newton in the test, not the march's.

**To file** (I am read-only): as in rounds 4 and 5, plus: the re-posing row should record that the subtraction is exact and the stall goes to under 0.003 floors on these pairs, and should name the order question if Ev answers it.

**Clean-up.** Worktree and target directory removed; nothing running; `/home/user/cad` untouched.
