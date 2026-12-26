## Round 3, from C

**Position: moved again.** The floor on the PR repairs what is recorded; the question itself is asked wrongly. There is one flaw beneath these sites, and the scheme should change. Confidence: likely on the flaw, unsure between the two forms of the fix below. All from reading; nothing run.

### 1. The allowances, taken together

| allowance | pays for, by its own text | then decided against |
|---|---|---|
| `sweep_pad` = Kε + 2ε per item (`topo/src/boxes.rs:279-313`) | ε for a point read ON a face; ε per side for vertex attachment; Kε "keeps a point the band leaves undecided ... inside candidate range" | varies by door, below |
| used for candidate boxes (`census.rs:1257, 15456`, `face_boxes.rs:75-119`) | pruning must lose no accepted pair | exact box overlap, no band |
| used in `apart_along`, `reach_clears`, `PastEveryReach`, `depth_gap::gap` (`separating.rs:388-391`, `classify.rs:123-188`, `solid_contain.rs:1391-1398`, `depth_gap.rs:275-283`) | the same pad, twice (one per item) | the run's band, Positive only: a further Kε |
| `screen_pad` = noise + 2Kε (`geom-brep/src/curve_pair/pose.rs:2189-2194`) | rounding of the overlap, and two escalations | `BandEdge::Far` of the run's band: a further Kε |
| `clear_of_a_touch` = 2Kε (`geom-brep/src/half_angle.rs:303-308`) | "so that a decision of the gap there is clear of the band's edge" | the run's band |
| `Band::padded` (`region.rs:926`, `pcurve_cache/allowance.rs:71`, `spline_implicit.rs:654`, `section_cert.rs:2096`, `pcurves/decision.rs:2592`) | a point known only within the pad | the widened band; three-way, so not a screen |

The coordinator's three facts check out. At K = 10 a separation certificate asks for 34ε: Kε for each item and Kε again from the band. The pad's doc admits the sharing matters: at the depth gap "a smaller pad parts faces a larger one would not" (`boxes.rs:300-305`).

### 2. The one flaw

**The tolerance is applied twice, and the first application is disguised as geometry.** An allowance is already the screen's whole statement about ε: the level past which no later reading can find the pair touching or undecided. The sites subtract it into the margin and then hold the remainder against the band as if it were a model distance. Everything on this PR is a symptom:
- ε inside margins, which k-lint misreads;
- screens that record an in-band escalation though they cannot refuse (the pose screens' rule-1 rows at exactly Kε);
- pads sized to dodge the band's edge (`clear_of_a_touch`);
- a recorded Zero that its own comment says means "no floor is known" (`pose.rs:1933-1938`).

Candidate generation is the one door that does it right: pad, then an exact comparison.

### 3. The scheme if it were right

- **A screen's question:** is this lower bound on a distance past the door's level?
- **Its answers:** shown, or not shown. Never Zero, never an escalation at a point; only an enclosure straddling the level is open.
- **The ε it may use:** the level alone, a `BandWidth` built by one named function per door, with its derivation, as `sweep_pad`'s doc does today. Each door states its own; the shared pad goes.
- **Decided by** `k_stats::proved`, which takes no `Band`. `prove`'s doc already assigns this case to it: "a bound's own inequality against a fixed level" (`k_stats.rs:2794-2807`), and `past_zero` and `TouchZero` already use it.
- **Recorded:** a sign against no tolerance, which k-lint already exempts.
- **A person writing one** names the level's derivation and calls `proved`. With no `Band` parameter, the margin cannot be held against the band by mistake.

### 4. What changes, and the PR's clause

- **With the level set to today's pad plus Kε, no answer changes** except at exact equality. In-band points become "not shown" where today they escalate; the callers I traced (`parted_by`, `separating.rs:362-370`) return the same either way. `past_less` returns its escalation to callers I did not trace.
- **Re-deriving each door's level is then a separate, visible decision.** Dropping the duplicated Kε makes screens answer "apart" more often. By the pad's own derivation that is sound, but it must be argued per door, the depth gap first.
- **Clause (iv), the floor, is withdrawn.** A proof has no magnitude to floor. In its place: an allowance is the level of a proof, never a term of a margin held against the band.

### 5. The strongest case against

**The level depends on K and ε, so these samples are evidence about K, and a sign-only record removes them from the K stream.** The PR's "10 µm apart" row would stop flagging, and after "apart" no later reading records that gap. The floor keeps it.

If Ev wants that evidence kept, the alternative form is `decide_past` against a band whose far edge is the level (`k_stats.rs:2580-2622`): also one threshold, also no refusal at a point. It needs the floor as its magnitude precondition, so clause (iv) would stay, and it needs B's fix so a widened band does not distort K and the offered tolerance (`predicate.rs:743`). I lean to `proved` because the text and precedent exist and nothing needs repair first.

A second objection: this touches every screen in topo, where the floor touches six lines. That is cost, not final state.