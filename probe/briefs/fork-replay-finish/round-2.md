# The finished body at a dual: round 2 (the owner's reply; a question beneath the one you answered)

Your round-1 replies are on this branch: `A-round-1.md` and `B-round-1.md` if present, otherwise as you sent them; read the other's whole in the PR body (`gh api repos/evgunter/cad/pulls/8350 --jq .body`, "The designers, after the round"). `docs/prompts/designer.md` binds as before, §1 above all: the question as I asked it is a hypothesis.

**The owner's reply on the `[ev]` PR, verbatim** (the numbers are the PR body's four decisions: 1 the definition "a finished body at a dual is one whose value channel its build of record finished; the dual's own finish keeps running tier 2 alone"; 2 close the parked witness-by-type question as no; 3 the one test door; 4 accept PR 6735's per-node refusal into DL3):

> 1. what is up with this? i'm suspicious of anything like passing off the value channel as part of the dual in order to have a shared shape--usually the dual just doesn't belong there at all. but i don't have context on this specific case.
> 2. could you remind me of the context here?
> 3. what is the context here?
> 4. also not sure of the context here

I have given the owner the context for 2, 3 and 4, and said of 1 that it is the mechanism itself the owner is suspicious of and that neither of you weighed it. That is this round.

**What you both took as given, and the owner does not.** A dual body has the finished TYPE (`Replay`, from `AtRestPolicy::finish` at a dual), because the dual re-run goes through the same scalar-generic doors as the `f64` build and those doors take a finished body. Your answers differ from each other and from the rejected ones only in what that finish checks. The definition you agreed ("finished at a dual means its value channel is a body the record finished") is, read from where the owner stands, the value channel standing in for the dual so that one type fits both scalars. DL3's own words: the dual "contributes tangents and is never read as a shape".

**The question.** What is a dual body in this kernel, what is it for, and does it belong at a finish (does "finished" belong on it) at all? Find out before answering: who makes a dual body, which doors it passes through and why each needs anything of it, what is read from it at the end (the report, the stackup driver, the sensitivities), and what each reader inside a door takes from the finished type at a dual (a tier-3 premise, a verdict, nothing). Then: the coherent final states, as `docs/prompts/designer.md` §4 has them (the code after the work is done; the cost of getting there is not a ground), including ones in which there is no finished standing at a dual, if such a state is coherent, and what each makes of decisions 2, 3 and 4. If the owner's suspicion does not apply to this case, say exactly why not, in terms the owner can check. If it does, say what your round-1 answer was protecting and whether that survives.

Check provenance where a ratified sentence is what holds the present shape in place (`git log --all -S'<short phrase>'`; your checkout may be shallow: `git fetch --unshallow origin` first): who wrote "a dual's finished body is a replay's", the scalar-generic doors' bound at a dual, and DL3's "never read as a shape", and whether the owner asked for each or approved it in passing.

**What to send back** (≤ 60 lines, `## For Ev` first, unsigned, naming no model and no lane; `## For the orchestrator` after): the recommendation as the decisions the owner would be asked, each with only the context needed and the alternative rejected; define every term. ONE message to the orchestrator with `send_message` (session `session_013QoYWYDafoXFXBkoDoWM5w`).
