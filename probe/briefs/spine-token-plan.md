~3-4 h left after your answer. spine-token PLAN (no edits yet; branch cut from main 7b8170e89). The row file is not on main or orchestrator yet, so I worked from the brief.
1. WHERE THE VALUES COME FROM. The brief's premise fails: ONE node. My M30 trace logs give both the same SymId: spine = token_spine = SymId(2097…780).
- The record's spine is ArmRecord's BandRecord::Torus{spine} (arms.rs:1020 sphere arm s = sqrt((off-h)(off+h)); arms.rs:1680 s.abs()).
- link_spine hands p3 link.band().spine() (battery.rs:2117), the record's own node. regular_as keeps it as is (Size::new is Self(x), size.rs:115).
- So the mint's certifies (arms.rs:453) compares one node with itself.
- Sym::same_value is false by impl (sym.rs:5548). The fallback a-b goes through select_le_zero, which reads the value channel only (sym.rs:5820). Interval x-x = [-w,w] (dependency), so le_zero is None and the mint refuses Unregulated, logged nothing. The form x-x = 0 is never asked.
2. MAKERS / PRESENTERS / MATCHERS.
- Mint: SpineRegular::regular_as only (surfaces.rs:616; compile_fail doc pins it), called from battery spine_regularity (battery.rs:746) via link_spine at battery.rs:2117 and reach.rs:3473.
- Presented: Vec<(EdgeKey, token)> -> minted -> Chain::minted pairs by edge key (battery.rs:378) -> Link::minted -> ArmRecord::mint.
- Matched: certifies (surfaces.rs:659), then RingTorus::of_regular_spine (ring.rs:323). same_number has no other caller.
- Between p3 and mint, links are moved (split_at_decided_turns), never re-derived. So the match guards an invariant the code keeps by construction.
- What it catches: a token paired to the wrong link (an edge-key mix-up, or a record re-derived after p3). Without it, that would mint a torus whose ring is not the trim circles' spine: a wrong body, unlogged.
3. FINAL STATES (as code).
A. The token is the band. p3 maps Link<T,ArmRecord> into Link<T,RegularArm>, whose torus band holds the SpineRegular in place of (spine, tube): `BandRecord::Torus{frame, ring: SpineRegular<T>}`. The mint makes the ring from it, with no certifies, same_number or edge-key Vec.
- Unrepresentable: a torus band beside a token for another spine; a torus band minted without p3.
- Left to run time: nothing at this mint. The trims' circle radius s stays a separate copy of the same value, made with the record.
- f64: holds the rounded (s, r) at which margin and ring decided Positive.
- Interval: holds enclosures decided over every point in them.
- Sym<Interval>: holds the node; the decision read its enclosure, so the claim covers every value there and the ring keeps the node's identities.
- dual: holds value and tangent; the decision read the value channel, so the claim is about the value and the tangent rides uncertified.
- Cost: steps 4-6 and reach read spine()/ball() through the new arm type. BandRecord is Copy and the token is not, so it is a type split, not a field swap.
B. Keep the match, ask it right. certifies asks an identity question each scalar answers: f64 bits; Interval same enclosure; Sym the same node, or a - b proved zero by the tier; dual value channel. A refusal is logged as an escalation.
- Unrepresentable: nothing new.
- Left to run time: the match.
- The token means "decided for any number provably equal to these".
**A and B differ in what the token MEANS** (the sole holder of its radii, against a certificate about numbers matched by equality). That is your designers' question; I do not pick.
4. THE CLASS (geom, geom-brep, sweep).
- 1 refusing member: SpineRegular::certifies / same_number. It is also the worst.
- 2 more use same_value as a reuse key with re-derive fallback: locus_certificate::reads (geom-brep locus_certificate.rs:118) and pcurve_cache.rs:5579. At Sym they re-derive: cost, not a refusal.
- Fillet/chamfer's other "tokens" (HalfAngle::new, Radius::of_size) are mints at the mint, not matches; admit.rs tokens are structural.
5. same_value FALSE AT Sym is right for its other callers. It is a REUSE predicate: "a read may stand in for a derivation". At Sym the derivation IS the session's record (registrations, decision counts), so reusing a certificate would drop decisions a re-derivation records, and false costs only a re-derivation. certifies borrows it as an EQUALITY predicate, which it was never meant to answer. Fix certifies' question (B) or remove it (A); leave same_value alone.
Rows I owe either way: Sym fillet at nominal and over a real box on its radius (red on main); the token-for-another-spine mutant; three-scalar standing on the ten traced files; mint refusal logged.
