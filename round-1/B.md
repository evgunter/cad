(Designer B, reach-lengths fork) Report, whole:

# Designer B — what the admission floor owes a carrier past the reach

## Recommendation

**The reach refusal is right for the floor unit to land with, unchanged, and it is the final state for one class only (N3). For N2 and N1 the far length is not the body's geometry but the carrier's anchor, and the final state is that the anchor is derived, so those classes stop existing.** (`likely`)

- **Now:** the floor unit lands with the approved bullet and the refusal for all three classes. With it, no reading of a past-reach carrier exists, so none is decided on the wrong side. One addition: the refusal names the least ε that admits the carrier, as `BelowFloor` names ε_min.
- **Next, N2 (about M):** a plane's or line's origin, and a cylinder's axis point, is set where the carrier is minted to the carrier's point nearest the box's centre. After it no N2 body refuses at any ε.
- **Then, N1 (L to XL):** a cone is stored as STEP writes it (axis point, radius there, slope), and the apex is derived. After it no N1 body refuses at any ε.
- **N3 stays a refusal** until a model needs otherwise, which PR 9580 already says ("until a model needs it").
- **Nothing here needs Ev before the unit lands**, on my reading of "likely to write naturally": at the default ε no natural body is in any class. The one thing worth telling Ev is the N3 residue (below).

## Premise check (designer.md §1)

1. **The question presumes the length is the carrier's. In two of three classes it is not.** (`sure`)
   - N2: a plane's origin is any point of it. The length is a file's choice, and carries no geometry.
   - N1: the apex is far exactly where the cone is nearly a cylinder. The cone is regular there; the apex form is what is singular. STEP's form has no far point, and import converts away from what the user wrote.
   - N3: the radius is geometry (the piece's curvature is 1/R). Only here does the floor face a real body.
   So the issue is evidence of carriers anchored at an arbitrary or singular point: a stored value that should be derived (designer.md §1's own examples).
2. **N2 is wider than "plane or line".** `Surface::stored_lengths` asks a cylinder's frame origin as `AxisPoint` too, and that point is free along the axis. (`sure`)
3. **"PR 9580 makes every rounding site bare" is not the tree.** The branch holds 78 `rounding_charge(` calls in 25 files, and BODY.md says the ten sites keep main's charge. The charge is `16·u·terms`, so it grows with a far length: a charged site refuses in the band there, on main and on the branch. The uncharged sites read bare on both. (`sure` of the count, `likely` of the reading)
4. **The brief's default-ε N3 example is inside the reach.** A 1 m chord with 50 nm sag has R = 2.5e6 m; the reach is 2.533e6 m. It refuses only under about 49 nm.
5. **Is it a question?** Mostly sequencing. The one real choice is whether N1 and N3 are refusals for good or carriers to re-form; I answer N1 re-form, N3 refuse.

## What the reach guards (measured)

A reading's first step subtracts a world point from the carrier's stored point. Its rounding is in proportion to that difference's length, whatever the piece's size.

I read three single-carrier point readings at `f64` and at `Interval` on the PR's branch, in the family tests' manner (20,000 draws each; the figure is the `f64` value's distance from the farther end of the enclosure). The piece lies in the box; the stored point stands L away.

| L | N2 plane, far origin | N1 cone, apex form | N3 sphere, centre form | each held locally | headroom |
|---|---|---|---|---|---|
| 5.3 km | 3.2e-12 m (5.4 u·L) | 6.9e-12 (11.7) | 4.6e-12 (7.7) | 1e-15 to 2e-15 | 1.23e-11 (least ε) |
| 10 km | 6.4e-12 (5.7) | 1.16e-11 (10.5) | 9.1e-12 (8.2) | 9e-15 to 2e-14 | 1.23e-11 |
| 4.0e6 m | 1.9e-9 (4.2) | 4.4e-9 (9.8) | 2.8e-9 (6.3) | 3e-15 to 7e-15 | 9e-9 (default ε) |

"Held locally" is: the plane's origin at the piece; the cone as (axis point at the piece, radius there, slope); the sphere as (point, normal, curvature).

- **What goes wrong, and how far.** A point reading loses 5 to 12 u·L. The pair readings of the family tests lose up to 19 to 22. So at the reach itself (32 u·L of headroom) nothing reads wrong; a pair reading passes the headroom from about 1.5 reaches, and a point reading from about 3. The named rows (apex at 10 km and 4.0e6 m, origin at 5.3 km) sit between 1 and 3 reaches: their point readings still fit, their pair readings do not. (`likely`; the probe is my own formulas, not the sites')
- **Main today** admits these bodies. Its charged sites refuse close calls; its other sites read bare with nothing holding them. Main is unguarded from about 1.5 reaches out, not wrong at the named rows.
- **A local form does not round at L at all.** The error follows the piece's size. So the reach guards the anchor, not the carrier.

## Each class as a final state

### N2: free anchors (planes, lines, cylinder axis points)

- **Final state:** the mint derives the origin: the carrier's point nearest the box's centre. Any carrier meeting the box has that point within half a diagonal of the centre, so the bullet's test passes by construction. The refusal stays in the door and no N2 body reaches it.
- **Why the foot of the box's centre, not "a point of the piece".** It is one per carrier. Two faces on one plane, written with different origins, store the same origin, so carrier identity does not come to depend on which piece minted it. A per-piece anchor stores one plane differently per face.
- **What it leaves possible.** The mint's own arithmetic rounds once at L (a few u·L), before anything is read from the carrier, so no two readings disagree. Where that move passes ε (L beyond about 1e7 m at the default ε, 1.2e4 m at the least), a file's own vertices no longer lie on the face, and import's incidence checks answer, typed. (`likely`)
- **Alternatives.** Refuse for good: refuses a valid body for where a file put an origin, which nothing about the body explains. Re-anchor per piece: above.
- **Reversible:** yes, it is one function at each mint.

### N1: the cone's apex

- **Final state:** `Cone` stores (axis point nearest the box's centre, signed radius there, slope). `apex()` is derived. Import stops converting. A cylinder is this form at slope zero, so the form has no singular case between them.
- **The readers that want the apex as a point** (apex rulings, apex vertices, mesh fans, the apex closed forms) act only where the apex is at the piece, hence in the box, where deriving it is well-conditioned. A far apex is asked for by nobody. (`likely`; I did not walk the 1,500 lines)
- **Alternatives.**
  - Refuse for good. It refuses every taper under r/R: under 0.008° at r = 0.5 m at the least ε, 150 nm over 1×3 m at the default. The body is as well-conditioned as a cylinder; the refusal exists only because of the stored form.
  - Both forms, the local one for far apexes. One thing represented twice, with a rule choosing between them. Lost.
- **Feasibility, apart from the ranking:** L to XL across about 850 match sites. It is the largest thing I recommend.

### N3: a radius or centre past the reach

- **Final state: refused, typed, naming the ε that admits it.** The reach refusal is the admission rule with the carrier's length in place of the diagonal. A run is refused under ε_min because the box is too long for ε; this carrier is refused because it is. Same rule, same remedy, so the same shape of refusal.
- **Why not the curvature form here.** It is sound (the table), and it would be the general form: a plane is curvature zero. But the need is not shown:
  - the closed forms that read the centre as a point (sphere–torus gap, coaxial tube, cone–sphere, the pair sections) would each need a second posing for the near-flat arm;
  - the class is narrow. The piece must be definitely curved (sag over Kε) yet have R past the reach. That needs a chord over about 0.45 m at the default ε, and never arises at 1e-6.
- **Reversible:** yes. Adding a local form later widens what is admitted and changes no answer.

### Alternatives that apply to every class

- **Admit, and leave the readings bare** (main's behaviour without charges). Unsound from 1.5 reaches out, by the table.
- **Read a past-reach carrier at `Interval`.** Only close calls would refuse. But every reader gains a branch on its carrier and a second arithmetic, which "computed as if exact" excludes.
- **A reach per kind** (12 u for point readings, so about 3 times longer). A number per site, which "Float rounding" says no site holds.

## Which bodies answer differently

| body | main | floor unit lands (now) | after N2 | after N1 |
|---|---|---|---|---|
| default ε: `a_kink_in_a_pocket…` (apex 4.0e6 m) | builds | refuses, past reach | same | builds |
| default ε: arc or sphere, R over 2.53e6 m | builds | refuses | same | refuses (N3) |
| least ε: tier-3 slab rows (origin 5.3 km) | build | refuse | build | build |
| least ε: `a_seamless_frustum_band…` (apex 10 km), drafts under 0.008° | build | refuse | same | build |
| least ε: 50 mm mirror, R = 5 km | builds | refuses | same | refuses; admitted from ε ≈ 2.0e-12 |
| any ε: runs under 1.37e-12 | admitted from 2.0e-13 | refused at admission | same | same |

- **Valid bodies still refused at the end:** N3 only. At the default ε that is R over 2,530 km, which I take as written by nobody; it arrives only as an imported near-flat arc (under 49 nm sag per metre of chord squared). At the least ε it is R over 3.47 km: long-radius optics. The remedy is a tolerance R/3464 m times the least.
- **In between** (after the unit, before N2 and N1): the N1 and N2 rows refuse, typed. At the default ε that is one suite row and no natural body. Near the least ε it includes tapers a person could write (1 mm over 10 m at r = 1 m). That window closes with the cone unit; the kink and frustum rows should be pinned to it, not re-posed away.

## Ratified text

- **The Stored-lengths bullet needs no change to land.** Provenance: agent-written in PR 9580's diff, approved by Ev whole ("this plan sounds good!"), not in Ev's words.
- **With the cone unit**, "an apex" leaves the bullet's parenthesis. That is a re-wording because approved code moved what it describes, so it lands with the unit.
- **One clarification I would propose to Ev**, as text and not as a new rule: the bullet's exception says "held about a point of the piece it serves". The principle under it is that a carrier is asked the lengths its readings carry. I recommend the anchor be the carrier's point nearest the box's centre, which meets the bullet's main test and never invokes the exception. If the orchestrator reads that as within the approved text, it need not go to Ev.

## For the orchestrator

- **Not checked:** the site counts (850, 1,500, 3,200); the 47 door hits; that every apex-as-point reader acts only near the apex; what the real sites (not my formulas) lose on these carriers. I ran no body through the kernel on either tree.
- **Assumed:** the kernel's own operations mint no far anchor (sketch planes, Boolean carriers and placements keep origins near the body), so N2 arrives only from files and rows.
- **The probe** was a scratch test in geom-core's `all` target, removed after the run; nothing is committed.
- **Off the question:**
  - `PastReach`'s message names the reach and the excess but not the admitting ε.
  - `StoredLength::AxisPoint` prints a plane's origin as "its axis point's distance".
  Both belong to the floor unit's review.
