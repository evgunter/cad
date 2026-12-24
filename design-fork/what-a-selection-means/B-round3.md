# What a selection means — designer B, round 3

## Position

I move on three of the five open points, to A's answer on each, and hold on two. On each move the fact is A's run or a design page, not A's agreement. Nothing below was run by me.

| Point | Round 2 | Now | What moved me |
|---|---|---|---|
| 1. Assemble (`⊔`) | passes names on | **move to A**: it says which piece | A's run, and the split-halves case below |
| 2. Drafted body | the draft makes the tilted face | **move to A**: the wall keeps its name | what the author means; DR5 |
| 3. Family member | always `Member` | **hold the rule, concede the timing** | I could not show the spelling from the emitter |
| 4. Sheets apart | unsettled | **a loud tie may ship**, on one condition | the realistic case is a split, which has a cheap answer |
| 5. The guard | land as written | **move**: mark at the instance in the first unit | A's gap is the defect the unit exists to remove |

## 1. Assemble

**Serve it; refusing is not an option.** The ordinary case is one body split into lid and base and assembled, or two derivations of one blank shown together. `⊔` glues nothing, so the same made thing is present twice with no copy between. My round-2 rule ("equal names are one cell if they glue") has nothing to apply there. A's 4 to 26 shared names in all six pairs is that fact measured.

**What says which piece:** a mark in the name, keyed by an id minted when the member is listed, as A proposes. I withdraw "member ids are not to be built", for `⊔` only.

- **A member re-pointed** (the lid gains a chamfer just before the `⊔`): the id stays with the list entry, so names in the assembly hold. Keyed by the read, every mate on that piece would break, and this is the common edit in a multi-body part.
- **An operation inserted before the assembly:** nothing changes.
- **A `⊔` inserted into a run:** it renames what follows. That is a real change of what the body is, and rare.
- **What it needs:** the list edit must carry each entry's id. `SetMembers` states a whole new list today; loft sections already have the id-keeping shape (`SetLoftSections`).

**Considered and not chosen:** keeping "which piece" out of the name and in the selection's body read, since `eval::Pieces` already holds a `⊔`'s pieces apart. It needs the same id to survive a re-point, so it only moves the question, and I could not check that every reader of a `⊔`'s flat table could do without one.

## 2. A drafted body beside its undrafted self

**The wall keeps its name through a draft.**

- The author who picked "the pocket's side wall" and then adds draft means the same wall, tilted. A radius edit moves a face too, and holds.
- `VerbatimEdge::Drafted` cites DRAFT-DESIGN DR5: a draft "moves its walls… and makes none".
- My rule would have ended selections that hold on main today, to keep names distinct in a body united with its own drafted self. Nobody writes that document.

Where it is written, it is a tie: loud when referenced, never a wrong hit. Under `⊔` the piece mark already tells the two apart. I would not build A's rim rule for it.

## 3. A family's member

**The rule I hold:** the mark is put on by what makes the plurality (the binder), not by whichever operation first carries the member. This is the reason A and I both give for the copy mark, and the reason A gives against the guard in point 5.

**What I concede:** DM3 says names carry `Member` "where an operation carries an entity on from a member", so today's spelling may already stay unique once `From` is dropped. I have not read the emitter to tell. Inside a binder a member's names are relative to the indexed read, and an absolute mark there needs its own design, as A says.

**So:** keep today's spelling in these units. The run that decides it is A's family less one member, plus one more: a cut inserted between a member read and a fillet of that member. If the fillet's selection fails there, it is the guard's gap again and the rule is needed.

## 4. Sheets left apart

**A loud tie is acceptable as the state that ships, if the split says its half first.**

- A tie refuses when referenced and never lands wrongly. The cost is real: main names both sheets today, and N4 says ties propagate downstream.
- A's failing case (a plate cut to its left third united with the same plate cut to its right third) is contrived. The case people do write is: split a body, work on one half, unite the halves. There the two pieces of each cut wall share a name because N1 says "a split's roles carry no half".
- **What comes first:** the cells a split makes or divides say which half they are in. That is a role the split fixes, not a route. Uncut cells stay bare. This reverses that one N1 bullet.
- A's rim rule can wait until a real document meets the residue.

## 5. The guard in PR 10510

**The first unit should put the copy mark on at the instance, and drop the guard.**

- A's gap: a cut inserted between an instance and a fillet moves the fillet's selection from the bare name to a wrapped one. That is a selection lost on an untouched face by an insertion, so the unit as written is not right by itself for assemblies.
- Keying the guard by the instance's node while leaving it at the first reader keeps the gap: a selection sited on the instance itself is still unwrapped.
- "Wrapped by whoever reads first" depends on the route, which the direction forbids.
- **Scope:** instances only, where another document's ids enter. Placements and mirrors can wait for the next unit, because gathers still wrap by the read until then.
- **What it touches beyond PR 10510 as Ev read it:** stored mate sides on an instance, the "A copy keeps its source's names" sentence in `ASSEMBLY.md`, `[assemblies.split]`'s identity (now up to the mark), and `Doc::spelled_at`, which stops inferring.

## 6. The question to Ev

> A name says what made a face or edge, which copy it is on and which piece of an assembly it is in, and an operation that only keeps it adds nothing: a union, an intersection and a cut's tools included. Where one made thing then reaches a body twice and stays as two cells, which is rare, the name is a tie and says so, where today the two are named apart. Yes?

- **On yes:** PR 10510 with the mark at the instance; then marks at placement and mirror, and the split's half; then piece ids at `⊔`; then the read comes off the other gathers.
- **On no:** PR 10510 alone, and a boss inserted into a run goes on renaming what follows.

## Attack on A's experiment

**What it establishes:** in 35 corpus documents, copies were the only source of shared names. That is a statement about the corpus. A's own six hand-built pairs found exceptions at once.

**What a rewritten finished table hides that an emitter would meet:**

1. **Every division, merge and qualifier was decided with the read in hand.** The probe collapses `Merged{f via a, f via b}` to `f` afterwards (`unwrapped`, the one-member `Merged` arm). An emitter has to reach "one face" without the read. The same goes for the union's "within one member edge / several flush / a seam" split, and for vertex senses, which N2 reads "against the closed bodies of the other entries' members".
2. **It measures distinctness, not resolution.** It never takes a name selected in a member and looks it up in the gather. `cut(plate, slot)` ∩ `cut(plate, pocket)` shows 0 shared, but a piece selected in the first member may be spelled there as a `Merged` of that piece and the whole face. That would be unique and unresolvable.
3. **Order.** Sets are "written in name order", and a tie's candidates are numbered in storage order. With reads gone, arrivals that were ordered by read are equal. The probe re-sorts its JSON, so it cannot show an emitter choosing among equals.
4. **Its marks are inferred, and fail silently.**
   - `chain` returns `None` off a pure pass-through route, and the name is then left unmarked without a word.
   - `inside` takes the first upstream input that reaches the minter (`find`), which is arbitrary when two inputs do.
   - `own` treats a part's id that the host also minted as the host's, which is the collision case itself.
5. **Test c's "same shape" is vertex sets rounded to 1e-6.** Two arcs between the same two vertices, or two faces of a cylinder, compare equal. `shapes` also inserts into a map by name, so a shared name overwrites without a count.
6. **Rows tied today are skipped,** and only `f64` at one tolerance and one member order was run.

**Cases I would add to make it fail:**

- **Split a block and assemble the two halves in place.** I expect the section face, its edges and vertices, and both pieces of every cut wall to be shared. This is the realistic form of point 1.
- **Split a block, chamfer the section's rim on one half, unite the halves.** I expect the two pieces of each cut wall to be shared under `∪`, with copy marks on. This is point 4's condition.
- **A resolution check:** for each name in each member's table, whether its rewritten form is a row of the gather's rewritten table, or sits there only inside a `Merged`.
- On main: a draft, and a fillet of a family member with a cut put between.

## Not checked

- The split-halves predictions are from the N1 text ("no split role says which half"), not from the split emitter.
- Whether `SetMembers` can carry entry ids without a new edit.
- Everything in A's output is taken as A reports it. I read the probe's source and its summary lines, not its 20 KB of examples.

Read only this round: no checkout changed, nothing pushed, no comments.
