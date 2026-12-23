# Corners fork, round 4: designer A

## (1) Does main's code change my answer? Partly.

**What changes.** The tied vertex must hold more than a sign. `Tie` needs the direction the second edge stands past the first (`parting_dir`) and an extent (`arm`). So the fact is the side, its direction, and the part it was read over; the part replaces `arm`. B's gap is also right: two edges that bound no common face have a direction and no side about a normal.

**What does not: I still keep one fact, not two.** `tied_parted` does not take "curvatures apart" from tier 3. It takes tier 3's sign (`toward`) and proves for itself, over its own cells, that every bend enclosure of one side lies past the other's toward that sign (`Margin::sagitta((by − bx) * toward, tie.arm)`). That is a bound over the cell, and tier 3 cannot prove it for cells it never sees. A second stored fact would be a gate in front of a proof the question runs anyway, kept in step by hand.

On the ellipse both designs end the same: the question's bend test fails and it refuses. The difference is the refusal's wording. Under mine it must say the question's own means does not reach the pair, since tier 3 lacks nothing. A later means could take tier 3's `AllOnSide` over the part directly; `crossed` already brings held tier-3 residuals onto the interval lane.

**Question for Ev, if B holds:** "Does a tied vertex also store that its curvatures decide the side, or is that the embedding question's own proof?"

## (2) text.diff, sentence by sentence

- **`AllOnSide` paragraph, "alone it proves neither a contact nor a definite sign".** "It" reads as `SomeNonzero`. Replace with "`AllOnSide` alone proves neither a contact nor a definite sign."
- **Bullet, "the part where both run".** The diff deletes the sentence that defined it. Add "(each out to the lesser of their two far distances from the point)".
- **Bullet, "off the other edge".** We agreed the curve, where it runs. Replace with "off the other edge's curve, where that edge runs".
- **Bullet, "The two are one only where … `AllZero`: any two curves out of one point are, near enough to it."** "Are one" says more than agreed, and the second clause is ambiguous. Replace with "The two run together only where the whole part where both run is `AllZero`; on less it proves nothing, since any two curves out of one point are `AllZero` near enough to it."
- **Bullet, "Where no surface orders the two".** Replace with "Where the two bound no common face there is no side about a normal: what is read is that one stands clear of the other, and in which direction."
- **Bullet, "The tilt … proves neither, except as today's means between straight edges".** "Neither" has no referent, and it says less than agreed: the tilt is also a means where the bend is bounded. Replace with "The tilt between their tangents proves neither the side nor that they run together. It is today's means between straight edges, where the known point is the shorter one's far end and its stand-off the tilt times that length, and elsewhere only with a bound on the bend over the part."
- **DESIGN item 3, "Where the directions they leave along decide it".** Replace "decide" with "show", plus "(today's means, wherever the bend is bounded)".
- **DESIGN item 3, the end.** The diff turns the end's legality rule into "today's means". That is more than we agreed; ends were to stay as they are. Restore: "of the edge (an **end**: a cusp or a knife slit), where the body is legal only where the second order decides it (the tangency is jet-determinate)".
- **DESIGN item 3, the tied vertex.** Replace "and where their curvatures decide it, that they are apart is kept too" with "with the direction and the part it was read over".
- **"The body's tangency".** To match: "That the two curvatures are apart is tier 3's fact at an end. At a tied vertex tier 3's fact is the side, its direction and its part, and the question reads the bends over its own cells against it."
- **DESIGN item 3, "first stands clear".** It carries no ε clause. Add "(`crates/geom-core/README.md`, *Two edges out of one point*)" so the definition has one home.

The rest of the diff says what I agreed. I did not review the `[topo.split-face]` section beyond checking that its use of `AllOnSide` matches the claim.
