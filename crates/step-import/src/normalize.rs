//! **Reported structure normalizations** for periodic faces the kernel
//! cannot represent as stated (M7-2 Leg C; the sphere's edge-free face
//! is the sibling case, minted in [`crate::entities`] where the bound
//! is read).
//!
//! # Why a shell can arrive unrepresentable
//!
//! Open CASCADE never splits a periodic face: a full cylinder wall, a
//! full cone, and a whole torus each arrive as ONE `ADVANCED_FACE`
//! whose loop uses its wrap edges twice — when the exporter kept them
//! at all. Most of that is fine — the importer's manifold precondition
//! and the wrap-edge adoption rung were built for exactly that shape,
//! and the cylinder, the truncated cone and the whole torus (one face
//! cut once each way, D1) assemble and certify as stated. Two shapes
//! do not:
//!
//! - **A chart singularity that is not a vertex.** A sphere's pole or a
//!   cone's apex inside a face or inside one of its edges. A chart
//!   singularity inside a face is a vertex of it, the tip of one wrap
//!   edge ([`geom::pole_form`]); the [`singularity`] pass mints it. A
//!   wrap tip the file states (Open CASCADE's full cone and its sphere
//!   cap, a seam ending at the point) already is that form.
//! - **The seamless band.** A cylinder, cone, sphere or torus face
//!   stated as its two full-period rim bounds with NO seam generator
//!   at all. The kernel's face model is one outer loop plus rings,
//!   and a ring that winds the chart's period is a loop whose chart
//!   walk does not close on its start (`topo::loop_windings`), so
//!   adopting the second rim as a ring would hand back a face that
//!   does not lift to a disc of its chart. Detection tags
//!   the shape at the face gate ([`crate::entities`]); [`band_seam`]
//!   re-mints it here.
//!
//! # What this module does about it
//!
//! The same D7 stage-3 repair the edge-free sphere takes: the LOCUS is
//! fully explained by the file's own surfaces and carriers and is
//! adopted unchanged — only the boundary-graph tessellation is
//! re-minted, into the splitting a natively built body carries (its own
//! revolved wall is ONE face whose loop uses its wrap edge twice, and
//! reaches a pole or an apex by one wrap edge walked out and back). The
//! census mapping
//! is carried out as [`crate::StructureNormalization`] data.
//!
//! What a mint may state that the file did not is bounded and named:
//! a singularity's minted curves are each a sub-arc of a carrier the
//! file states, or of the surface's own meridian at the azimuth of the
//! face's boundary point nearest the singularity;
//! the band's seam generator is a
//! NEW carrier — the surface's own ruling (cylinder, cone) or
//! meridian arc (sphere, torus), the same license under which the
//! edge-free sphere's re-mint ([`crate::entities`]) states its one
//! meridian from nothing but the surface's own fields. In
//! every case the minted curve lies ON the file's stated surface by
//! construction and is certified there by the same adoption gates as
//! any file-stated edge; no minted curve is a new shape.
//!
//! Anything that does not match these shapes exactly is left alone —
//! this is a bounded repair of named cases, not a licence to
//! re-tessellate.
//!
//! # Orientation is derived, never minted
//!
//! A re-tessellation decides how its new faces are wound, which makes
//! it the exact place an inside-out solid could be quietly turned
//! right-side-out. So a re-mint reads the file's winding — against `u`
//! and `v` directions sampled through the kernel's own chart inverse —
//! and cross-checks it against the face's `same_sense` before it mints
//! anything: a wrap tip the file states, inside [`singularity`], and —
//! read-only — two-rim cylinder/cone walls ([`wall_inversion`]). The
//! kernel's tier-3 curved sense gate (check 6, `CurvedSenseInverted`)
//! refuses the inside-out body such a file would build, and import
//! returns certified bodies, so the orientation-inverted diagnosis
//! fires HERE, pre-body, typed. A face adopted as stated, the whole
//! torus included, is read by that gate on the body: its chart Green
//! form reads the winding off the loop's cyclic order, which is where
//! a fundamental polygon's winding lives.
//!
//! [`band_seam`] reads its winding the same way — each rim's
//! chart-u direction against `same_sense` — before it re-mints: an
//! inverted cylinder band refuses typed pre-body, and a torus band's
//! reading selects which of the two v-intervals between its rims the
//! face covers (its docs say why that is the honest maximum there).

use std::collections::BTreeMap;

use geom::Curve3;
use geom::Surface;
use geom_core::interval::max_bound;

use crate::entities::{BoundRole, EdgeSpec, EdgeUse, LoopSpec, SolidSpec};
use crate::error::StepImportError;
use crate::interpret::Reading;
use crate::interpret::{FileBand, Read};
use crate::origin::{MadeAt, MadeEdge};
use crate::{FaceCensus, NormalizationKind, StructureNormalization};

mod singularity;
pub(crate) mod surgery;

use surgery::{CutLine, boundary_census, split_at_point, use_start};

/// The shell's vertex valences: how many edge ENDS meet each vertex (a
/// self-loop contributes two).
fn valences(solid: &SolidSpec) -> BTreeMap<u64, usize> {
    let mut out = BTreeMap::new();
    for spec in solid.edges.values() {
        *out.entry(spec.start).or_insert(0) += 1;
        *out.entry(spec.end).or_insert(0) += 1;
    }
    out
}

/// Whether traversing `carrier` in its increasing parameter raises the
/// chart u — the file's own winding, read off the geometry rather than
/// assumed from a flag.
///
/// Sampled a quarter and three tenths of the way along the interval,
/// far enough from both ends that the samples sit mid-quadrant, and the
/// step between them read modulo a turn, so the window's cut falling
/// between them is no direction. `None` when the samples do not invert
/// onto the chart, or when the step is too small to have a sign — an
/// undecidable winding is refused by the caller, never guessed.
fn chart_direction(
    surface: &Surface<f64>,
    carrier: &Curve3<f64>,
    t0: f64,
    t1: f64,
    chart_band: Option<geom_core::Band>,
) -> Option<bool> {
    let span = t1 - t0;
    let at = |f: f64| {
        crate::chart::uv_of(surface, carrier.eval(t0 + span * f), chart_band).map(|uv| uv.x)
    };
    let (lo, hi) = (at(0.25)?, at(0.30)?);
    // The step, brought into (−π, π] so a window's cut between the two
    // samples reads as the step it is. It covers 5% of a full period,
    // i.e. ~0.31 rad; anything materially smaller than that is not a
    // reading.
    let step = geom_core::period::Period::<f64>::angle().near(hi - lo, 0.0);
    (step.abs() > 0.1).then_some(step > 0.0)
}

/// Runs the shell normalizations (module docs), reading the file at
/// its band (`file`, floored at the run's).
pub(crate) fn normalize_shell(
    solid: &mut SolidSpec,
    file: FileBand,
    mint: &mut dyn FnMut() -> u64,
    sink: &mut Vec<StructureNormalization>,
) -> Result<(), StepImportError> {
    let chart_band = Some(file.band());
    crate::knot_split::split_c0_knots(solid, file, mint, sink)?;
    band_seam(solid, file, mint, sink)?;
    // The walls' orientation is read first. An inverted cone wall this
    // leaves, its outer loop no rectangle, holds its apex on the side its
    // bit claims, and the singularity pass refuses it as inverted before
    // it cuts.
    wall_inversion(solid, chart_band)?;
    singularity::singularity_vertices(solid, file, mint, sink)
}

/// **The seamless periodic band**: a cylinder, cone, sphere or torus face
/// two of whose bounds each wrap the chart's full u period with no seam
/// generator between them, its rims ([`BoundRole::Rim`]) by detection at
/// [`crate::entities`]'s face gate. Re-minted as ONE face, its interior
/// rings kept, whose outer loop walks one rim, the minted seam generator,
/// the other rim, and the generator again reversed — the seam edge used
/// twice, the shape a natively revolved wall carries.
///
/// The seam azimuth is the surface's own `u_ref` azimuth where that reads
/// clear of every interior ring, and else the clearest middle of a gap
/// the rings leave ([`band_seam_azimuth`]): a wrap edge
/// may sit at any azimuth (D1), and it may not cross a ring. Where a rim
/// has no vertex at that azimuth, the rim is split there
/// ([`split_at_point`]) and the split propagates to EVERY face
/// sharing the rim — load-bearing for shared
/// rims between adjacent bands.
///
/// The winding is derived, never assumed (spec D2, the module's
/// orientation doctrine): each rim's chart-u direction is read
/// through the kernel's own chart inverse and the two must OPPOSE
/// (every coherent band boundary's property). Against `same_sense`
/// they determine the face:
///
/// - **Cylinder, cone, sphere** — `v` is not periodic, so exactly one region lies
///   between the rims and the winding is a pure cross-check: the CCW
///   boundary of the chart rectangle traverses its low-`v` rim in
///   `+u`, so a face whose derived winding disagrees with its stated
///   `same_sense` describes an inside-out solid and REFUSES typed
///   here, pre-body (the whole-torus posture; the kernel's tier-3
///   curved sense gate stays the backstop).
/// - **Torus** — `v` IS periodic, so the two rims bound TWO
///   complementary regions and the winding × sense pair is not a
///   redundant check but the file's only statement of WHICH: the
///   region runs v-increasing from the rim whose traversal is `+u`
///   (for `same_sense`) or `−u` (for a reversed face). Both ISO
///   encodings of one region decode identically; the encoding that
///   would be "inverted" is, face-locally, a legitimate statement of
///   the complementary region, so there is nothing left to refuse —
///   a file that misstates its region builds a body whose locus its
///   own neighbours contradict. *Not yet* caught: the band this mints
///   has its seam on the side the bit says, so tier 3 passes it, at
///   the other region's volume
///   (`work/embedgate/the-at-rest-gate-certifies-embedding.md`). What DOES refuse here, typed, is
///   every unreadable winding: nothing is guessed.
///
/// The minted seam generator is a ruling of the cylinder or the cone (a
/// line segment) or a meridian of the sphere or the torus (an arc): NEW
/// carriers, not sub-arcs of file-stated ones — the same license as the
/// edge-free sphere's minted meridians (module docs).
fn band_seam(
    solid: &mut SolidSpec,
    file: FileBand,
    mint: &mut dyn FnMut() -> u64,
    sink: &mut Vec<StructureNormalization>,
) -> Result<(), StepImportError> {
    for fi in 0..solid.faces.len() {
        let rims = solid.faces[fi]
            .loops
            .iter()
            .filter(|l| l.role == BoundRole::Rim);
        if rims.count() > 0 {
            mint_band(solid, fi, file, mint, sink)?;
        }
    }
    Ok(())
}

/// One tagged band face's re-mint ([`band_seam`] docs).
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn mint_band(
    solid: &mut SolidSpec,
    fi: usize,
    file: FileBand,
    mint: &mut dyn FnMut() -> u64,
    sink: &mut Vec<StructureNormalization>,
) -> Result<(), StepImportError> {
    let chart_band = Some(file.band());
    let face_id = solid.faces[fi].id;
    let surface = solid.surface(fi).clone();
    let drawn = solid.faces[fi].drawn();
    let Some(frame) = band_frame(&surface) else {
        return Err(StepImportError::Topology {
            id: face_id,
            what: "internal: a face tagged as a periodic band on a chart the band \
                   detection does not recognize",
        });
    };
    let (s_axis, axis_point) = (frame.axis_unit(), frame.origin());
    let (entry_edges, entry_vertices) = boundary_census(solid, &[fi]);
    let rims: Vec<usize> = (0..solid.faces[fi].loops.len())
        .filter(|&li| solid.faces[fi].loops[li].role == BoundRole::Rim)
        .collect();
    let Ok(rims) = <[usize; 2]>::try_from(rims) else {
        return Err(StepImportError::Topology {
            id: face_id,
            what: "internal: a face tagged as a periodic band without its two rims",
        });
    };
    let undecidable = || StepImportError::Topology {
        id: face_id,
        what: "a seamless periodic band whose winding its own geometry cannot state \
               (a rim vertex that does not invert onto the chart, or coincident rim \
               levels): the orientation of the re-mint would be a guess, and D7 \
               forbids guessing it",
    };
    // ---- Each rim loop's derived chart-u direction and v level ----
    //
    // The direction read is STRUCTURAL, never sampled (R1 fix pass):
    // every rim carrier is required here to be a circle coaxial with
    // the surface within the file's own budget, and a coaxial circle
    // traversed in its increasing parameter raises the chart azimuth
    // exactly when its own axis points ALONG the surface axis — the
    // sign of n · axis, composed with the use's direction. A sampled
    // read (`chart_direction`) has two defects on this class the
    // review executed: a rim vertex in the (0.4π, 0.5π] azimuth
    // window puts the two samples astride the u = ±π wrap (direction
    // read INVERTED — a silent complement-region mint), and a rim
    // already split by a NEIGHBOUR band's mint can leave `uses[0]`
    // shorter than the sampler's step floor (a spurious undecidable
    // refusal on a valid solid). The structural read has neither
    // failure mode and is exact on the class the mint admits.
    //
    // The coaxiality that licenses it is read at the file's band, not
    // a loose classifier: a tilt moves rim points off the iso-v circle
    // by ~radius·|n × axis| and an off-axis centre by its offset, so
    // both must read Zero — a
    // Villarceau-tilted rim takes the typed band refusal here rather
    // than a generic certification message downstream.
    let mut rim = Vec::with_capacity(2);
    for li in rims {
        let lp = &solid.faces[fi].loops[li];
        let mut raises = None;
        for (ui, u) in lp.uses.iter().enumerate() {
            let spec = &solid.edges[&u.edge];
            let coaxial = match spec.carrier {
                Curve3::Circle(circle) => {
                    let (center, n) = (circle.frame().origin(), circle.axis());
                    let radius = circle.radius();
                    let off_axis = geom::Line {
                        origin: axis_point,
                        dir: s_axis,
                    }
                    .distance(center);
                    let tilt = radius * n.cross(s_axis.get()).norm();
                    if ui == 0 {
                        raises = Some(u.forward == (n.dot(s_axis.get()) > 0.0));
                    }
                    // Coaxial is a lane choice (`[verdicts]`): Zero
                    // takes the re-mint, whose winding read, splits and
                    // seam endpoints are exact only on coaxial rims; in
                    // band and apart take the general lane, which is not
                    // written, so both refuse below with the closed
                    // form's pose as the lever and no tolerance offer.
                    file.read(Reading::BandRimCoaxial, max_bound(tilt, off_axis)) == Read::Zero
                }
                _ => false,
            };
            if !coaxial {
                return Err(StepImportError::Topology {
                    id: face_id,
                    what: "a seamless periodic band whose rim chain is not made of \
                           circles coaxial with the surface at the file's band — outside the \
                           band re-mint's minted class (its winding read, splits and seam \
                           endpoints are exact only on coaxial rims). Recourse: pose each rim \
                           as a circle centred on the surface's axis in a plane normal to it, \
                           or extend the band re-mint to this rim shape",
                });
            }
        }
        let raises = raises.ok_or_else(undecidable)?;
        let use0 = lp.uses[0];
        let p0 = solid.vertices[&use_start(solid, use0)];
        let v = crate::chart::uv_of(&surface, p0, chart_band)
            .ok_or_else(undecidable)?
            .y;
        rim.push((raises, v));
    }
    if rim[0].0 == rim[1].0 {
        return Err(StepImportError::Topology {
            id: face_id,
            what: "a seamless periodic band whose two rims traverse the chart's u in \
                   the SAME direction — no coherent band boundary does that, so the \
                   face's winding contradicts itself and the re-mint refuses rather \
                   than guessing",
        });
    }
    // The region's start rim, the one with the face above it: a rim's
    // left is above it where its use runs in +u. The region runs
    // v-INCREASING from it (band_seam docs; for the torus this SELECTS the
    // v-interval, wrapping allowed).
    let ls = usize::from(!drawn.interior_is_on(rim[0].0));
    let le = 1 - ls;
    let (v_s, v_e) = (rim[ls].1, rim[le].1);
    if matches!(surface, Surface::Cone(_))
        && nappe_at(&surface, v_s) * nappe_at(&surface, v_e) <= 0.0
    {
        return Err(StepImportError::Topology {
            id: face_id,
            what: "a seamless cone band whose two rims lie on either side of the apex: \
                   the wall between them passes through the apex, where it is no surface",
        });
    }
    if !matches!(surface, Surface::Torus { .. }) {
        if v_s == v_e {
            return Err(undecidable());
        }
        if v_s > v_e {
            return Err(StepImportError::Topology {
                id: face_id,
                what: "an ORIENTATION-INVERTED periodic band face: its stated \
                       same_sense and the derived winding of its rims (their chart-u \
                       directions against their levels) disagree, so the solid it \
                       describes is inside out. The re-mint will not re-tessellate it \
                       right-side-out — that would launder the inversion — and the \
                       kernel's tier-3 curved sense gate (check 6) would refuse the \
                       built body; import returns certified bodies, so the refusal \
                       fires here, before any body exists",
            });
        }
    }
    // A cone's chart azimuth on its negative nappe is the one opposite.
    let nappe = nappe_at(&surface, v_s);
    let u_seam = band_seam_azimuth(solid, fi, frame, nappe, file)?;
    // Note which rims already carry a vertex at the seam azimuth
    // BEFORE any surgery, then ensure both do.
    let mut splits = 0usize;
    let mut seam_v = [0u64; 2];
    for li in [ls, le] {
        seam_v[li] = seam_vertex_on_loop(solid, fi, rims[li], u_seam, file, mint, &mut splits)?;
    }
    let (p_start, p_end) = (solid.vertices[&seam_v[ls]], solid.vertices[&seam_v[le]]);
    // The minted seam generator's length: a positive length, which the
    // band reads apart from zero or refuses as the file's (two rims that
    // meet at the seam azimuth leave the band degenerate).
    file.positive_length(
        face_id,
        "a seamless periodic band's seam generator (its two rims' distance at the seam \
         azimuth)",
        (p_end - p_start).norm(),
    )?;
    // ---- The minted seam generator (band_seam docs) ---------------
    let gen_id = mint();
    let turned = seam_frame(frame, u_seam);
    let carrier = match surface {
        Surface::Cone(cone) => {
            crate::signed_zero::plus_zero_curve(geom::pole_form::cone_generator(
                turned
                    .with_origin(cone.ruling_base(turned.u_ref()))
                    .motion(),
                cone.slope(),
            ))
        }
        // The meridian's parameter starts at the pole its axis points to, so
        // about the axis run back it grows with `v`, as every other arm's
        // carrier does: the seam runs from the low rim to the high one
        // through no pole.
        Surface::Sphere { radius, .. } => {
            crate::signed_zero::plus_zero_curve(geom::pole_form::sphere_meridian(
                axis_point,
                radius.size(),
                -s_axis,
                turned.u_ref_unit(),
            ))
        }
        // The tube circle at the seam: the torus frame rolled a quarter
        // turn about its seam (its axes permuted, one reversed), standing
        // at the tube's centre there, so nothing is decided or re-squared.
        Surface::Torus { ring, .. } => Curve3::Circle(geom::Circle::new(
            geom::Frame::of_motion(&turned.motion().rolled().with_origin(
                crate::signed_zero::plus_zero_point(
                    axis_point + turned.u_ref() * ring.major_radius(),
                ),
            )),
            ring.minor(),
        )),
        _ => Curve3::Line(geom::Line {
            origin: p_start,
            dir: s_axis,
        }),
    };
    let (t0, t1) = crate::geometry::endpoint_params(gen_id, &carrier, p_start, p_end, false)?;
    solid.edges.insert(
        gen_id,
        EdgeSpec {
            start: seam_v[ls],
            end: seam_v[le],
            carrier,
            t0,
            t1,
            // A minted edge: the importer states its own
            // start → end, so there is no sense to compose.
            reversed: false,
            curve: None,
        },
    );
    solid.made.edge(gen_id, MadeEdge::Seam { face: face_id });
    // ---- The single loop: [rim_s…, seam⁺, rim_e…, seam⁻] ----------
    //
    // The chart rectangle's boundary (CCW about the chart normal for
    // `same_sense`, its reversal otherwise): out of the start rim's
    // seam vertex round its whole period, up the seam generator, round
    // the end rim, and back down the generator — both rims keep their
    // FILE-stated uses verbatim (the derived winding above is what
    // certifies they already run the right way): the face cut along
    // the seam ([`surgery::relink`]), traced from the start rim's seam
    // vertex.
    let leaving = |li: usize| -> Result<(usize, usize), StepImportError> {
        let uses = &solid.faces[fi].loops[rims[li]].uses;
        let k = uses
            .iter()
            .position(|u| use_start(solid, *u) == seam_v[li])
            .ok_or(StepImportError::Topology {
                id: face_id,
                what: "internal: a band rim lost its seam vertex during the re-mint",
            })?;
        Ok((li, k))
    };
    let (at_s, at_e) = (leaving(ls)?, leaving(le)?);
    let loops = std::mem::take(&mut solid.faces[fi].loops);
    let (rims, rings): (Vec<_>, Vec<_>) = loops.into_iter().partition(|l| l.role == BoundRole::Rim);
    let rims: Vec<Vec<EdgeUse>> = rims.into_iter().map(|l| l.uses).collect();
    let seam = CutLine {
        first: EdgeUse {
            edge: gen_id,
            forward: true,
        },
        ends: [Some(at_s), Some(at_e)],
    };
    let Ok(Ok([uses])) =
        surgery::relink(solid, &rims, &[seam], &[at_s]).map(<[Vec<EdgeUse>; 1]>::try_from)
    else {
        return Err(StepImportError::Topology {
            id: face_id,
            what: "internal: a band's rims and seam did not close into one loop",
        });
    };
    solid.faces[fi].loops = std::iter::once(LoopSpec {
        role: crate::entities::BoundRole::Outer,
        uses,
    })
    .chain(rings)
    .collect();
    sink.push(StructureNormalization {
        face: face_id,
        kind: NormalizationKind::SeamlessPeriodicBand,
        file_census: FaceCensus {
            faces: 1,
            edges: entry_edges,
            vertices: entry_vertices,
        },
        // Each rim split replaces one edge by two (+1) and mints one
        // vertex; the seam generator is one more edge. The face count
        // is UNCHANGED — the band stays one face, now with a seam.
        kernel_census: FaceCensus {
            faces: 1,
            edges: entry_edges + splits + 1,
            vertices: entry_vertices + splits,
        },
    });
    Ok(())
}

/// The frame of a surface a periodic band is minted on.
fn band_frame(surface: &Surface<f64>) -> Option<geom::Frame<f64>> {
    match *surface {
        Surface::Cylinder { frame, .. }
        | Surface::Sphere { frame, .. }
        | Surface::Torus { frame, .. } => Some(frame),
        Surface::Cone(cone) => Some(cone.held_frame()),
        _ => None,
    }
}

/// The nappe of a cone that the parallel at `v` is on, the sign of its
/// radius, and `1.0` on any other surface.
fn nappe_at(surface: &Surface<f64>, v: f64) -> f64 {
    match surface {
        Surface::Cone(cone) => cone.radius_along(v).signum(),
        _ => 1.0,
    }
}

/// `frame` turned about its axis onto azimuth `u`, itself at zero: the
/// chart's own seam is kept bit for bit.
fn seam_frame(frame: geom::Frame<f64>, u: f64) -> geom::Frame<f64> {
    if u == 0.0 {
        frame
    } else {
        frame.turned_onto(frame.radial(u).get())
    }
}

/// What the rings of face `fi` sweep about the axis of `frame`
/// ([`crate::chart::Swept`]), on the nappe `nappe` of a cone (`1.0` on any
/// other surface).
pub(crate) fn ring_sweeps(
    solid: &SolidSpec,
    fi: usize,
    frame: geom::Frame<f64>,
    nappe: f64,
) -> Result<Vec<crate::chart::Swept>, StepImportError> {
    let mut out = Vec::new();
    let rings = solid.faces[fi]
        .loops
        .iter()
        .filter(|l| l.role == BoundRole::Ring);
    for u in rings.flat_map(|l| &l.uses) {
        let spec = &solid.edges[&u.edge];
        let swept = crate::chart::swept(frame, nappe, (&spec.carrier, (spec.t0, spec.t1)));
        out.extend(swept.ok_or(StepImportError::Topology {
            id: u.edge,
            what: "an edge of a ring in a periodic face whose range of azimuth about the \
                   face's axis is not bounded (it runs to the axis, or its carrier has no \
                   bound there): the edge the import adds to such a face must keep clear \
                   of every ring, and beside this one that is not known. Recourse: state \
                   the face with a seam edge",
        })?);
    }
    Ok(out)
}

/// The azimuth band face `fi`'s seam takes: the surface's own `u_ref`
/// where it reads clear of every ring, and otherwise the clearest middle
/// of a gap between them, so the seam meets the rims alone.
fn band_seam_azimuth(
    solid: &SolidSpec,
    fi: usize,
    frame: geom::Frame<f64>,
    nappe: f64,
    file: FileBand,
) -> Result<f64, StepImportError> {
    use crate::chart::NoClearAzimuth;
    let rings = ring_sweeps(solid, fi, frame, nappe)?;
    let id = solid.faces[fi].id;
    crate::chart::clear_azimuth(0.0, &rings, file).map_err(|none| match none {
        NoClearAzimuth::Close(refusal) => file.refused(id, refusal),
        NoClearAzimuth::NoGap => StepImportError::Topology {
            id,
            what: "a seamless periodic band whose interior rings leave no azimuth the import \
                   reads clear of them all: the seam the re-mint adds runs straight from rim \
                   to rim, and would cross a ring, or come nearer one than its range of \
                   azimuth is read. Recourse: state the wall with a seam edge, or as two \
                   faces",
        },
    })
}

/// The vertex of loop `li` of face `fi` at the seam azimuth `u_seam` —
/// an existing rim vertex when one sits in that
/// half-plane within ε_in (spec D1: the file's own interpretation
/// budget), else minted by splitting the rim arc that crosses the
/// azimuth, propagating the split to every sharing face.
#[allow(clippy::too_many_arguments)] // one parameter per named quantity
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn seam_vertex_on_loop(
    solid: &mut SolidSpec,
    fi: usize,
    li: usize,
    u_seam: f64,
    file: FileBand,
    mint: &mut dyn FnMut() -> u64,
    splits: &mut usize,
) -> Result<u64, StepImportError> {
    let face_id = solid.faces[fi].id;
    let surface = solid.surface(fi).clone();
    let Some(frame) = band_frame(&surface) else {
        return Err(StepImportError::Topology {
            id: face_id,
            what: "internal: a band seam-vertex walk on a chart the band \
                   detection does not recognize",
        });
    };
    // An existing vertex already in the half-plane: measured
    // SPATIALLY, as certification will meter it — the distance from
    // the vertex to the surface's seam locus at the vertex's v. One
    // that reads there decides it, wherever the loop states another the
    // band leaves undecided.
    let mut nappe = 1.0;
    let mut undecided = None;
    for u in &solid.faces[fi].loops[li].uses {
        let vid = use_start(solid, *u);
        let p = solid.vertices[&vid];
        if let Some(uv) = crate::chart::uv_of(&surface, p, Some(file.band())) {
            nappe = nappe_at(&surface, uv.y);
            let gap = (surface.eval(u_seam, uv.y) - p).norm();
            match file.read(Reading::BandSeamVertex, gap) {
                Read::Zero => return Ok(vid),
                Read::InBand => {
                    undecided.get_or_insert((vid, gap));
                }
                Read::Apart => {}
            }
        }
    }
    if let Some((vid, gap)) = undecided {
        return Err(file.refused(vid, file.ambiguous(Reading::BandSeamVertex, gap)));
    }
    // No vertex there: split the rim arc whose parameter interval
    // crosses the azimuth. The crossing point is EXACT — the rim is a
    // coaxial circle (the caller checked), so the seam half-plane
    // meets it at `rim center + rim radius · d`, `d` the seam azimuth's
    // radial (a cone's negative nappe lies opposite it), and the carrier
    // parameter of that point comes from the same angle convention as
    // [`crate::geometry::endpoint_params`].
    let toward = seam_frame(frame, u_seam).u_ref() * nappe;
    let mut crossing = None;
    for u in &solid.faces[fi].loops[li].uses {
        let spec = &solid.edges[&u.edge];
        let Curve3::Circle(ref circle) = spec.carrier else {
            // The caller checked every rim carrier is a coaxial
            // circle; anything else lands in the typed refusal below.
            continue;
        };
        let q =
            crate::signed_zero::plus_zero_point(circle.frame().origin() + toward * circle.radius());
        let t = circle
            .period()
            .above(geom::Conic::azimuth(circle, q).near(0.0), spec.t0);
        if t < spec.t1 {
            crossing = Some((u.edge, t, q));
            break;
        }
    }
    if let Some((edge, t, q)) = crossing {
        // The split vertex is the EXACT crossing point `q`, and both halves' intervals
        // are re-derived from their endpoints as a re-import derives
        // them: the writer round-trip must be a fixed point. The split
        // reaches EVERY face, this band's own loops included (the rim may
        // be shared with the neighbouring face, or with another band
        // whose mint runs later).
        let mid_v = split_at_point(solid, edge, (t, q, MadeAt::Seam { face: face_id }), mint)?;
        *splits += 1;
        return Ok(mid_v);
    }
    Err(StepImportError::Topology {
        id: face_id,
        what: "a seamless periodic band rim with no vertex at the seam azimuth and no \
               arc crossing it — the loop does not wrap the period it was detected \
               to, so the re-mint refuses rather than guessing",
    })
}

/// **The cylinder/cone wall orientation cross-check** (M6-6 rider, the
/// torus check's pattern, read-only): a lateral face bounded by two
/// rims whose stated `same_sense` disagrees with the winding of its
/// own loop ([`geom_brep::PolygonOrientation::of_face`]) describes an
/// inside-out solid. Adoption would carry the disagreement into a body
/// verbatim (sense and traversal both copied)
/// and the kernel's tier-3 curved sense gate (check 6,
/// `CurvedSenseInverted`) would refuse that body — but import returns
/// certified bodies, so the honest surfacing is the whole-torus
/// refusal's: typed, PRE-BODY, with the orientation-inverted
/// diagnosis.
///
/// The winding is derived, never assumed, exactly as the torus reads
/// its fundamental polygon: each rim's chart-`u` direction is sampled
/// through the kernel's own chart inverse, and the CCW boundary of a
/// chart rectangle traverses its low-`v` rim in `+u` (the high-`v` one
/// in `−u`). A winding that agrees with the sense is right-side-out; both
/// ISO encodings (`.T.` CCW / `.F.` CW) adopt, the two inverted ones
/// refuse. Scope
/// is bounded to the shape the reading is exact on, a chart rectangle:
/// a cylinder/cone face whose outer loop is generators and exactly two
/// distinct rims, at distinct levels, with opposite `u`-directions. Two
/// arcs beside any other edge may be the floor and ceiling of a slot
/// between obliquely cut ends, which run the opposite way to a lower and
/// an upper rim. Two rims that run the same way go round the axis
/// together, the steps of a cone tip's base: the wall is on one side of
/// both, and neither is its lower or upper rim. Anything but a rectangle
/// (those walls, one-rim caps,
/// unreadable charts, partial walls whose rims agree in direction) is
/// left for the kernel's own ladder — which catches the CIRCLE-rimmed
/// analytic class from below (executed on a three-rim wall), and reads
/// an ellipse-trimmed cylinder's side through the rotational quadrature
/// lane's signed chart area, refusing its flips
/// (`CurvedSenseInverted`; `step-export`'s `m6_6_sense_gate` rows).
#[expect(
    clippy::disallowed_methods,
    reason = "a circle's centre frame, which a circle stores: owed a reading through the conic (work/oneround/one-stored-form-waits-on-the-readers-of-a-conics-centre.md)"
)]
fn wall_inversion(
    solid: &SolidSpec,
    chart_band: Option<geom_core::Band>,
) -> Result<(), StepImportError> {
    for face in &solid.faces {
        let axis = match solid.surface_of(face) {
            Surface::Cylinder { frame, .. } => frame.axis(),
            Surface::Cone(cone) => cone.axis(),
            _ => continue,
        };
        // A ring says nothing of which way the wall between the rims faces.
        let Some(lp) = face.outer() else {
            continue;
        };
        // The rims: circle uses whose carrier axis is the surface axis
        // (the torus check's `> 0.5` structural classifier). A line on the
        // wall is a generator, the rectangle's other two sides.
        let mut rims: Vec<(EdgeUse, f64, bool)> = Vec::new(); // (use, v, raises u)
        let mut readable = true;
        for use_ in &lp.uses {
            let spec = &solid.edges[&use_.edge];
            match &spec.carrier {
                Curve3::Line(_) => continue,
                Curve3::Circle(circle) if circle.frame().axis().dot(axis).abs() > 0.5 => {}
                _ => {
                    readable = false;
                    break;
                }
            }
            let Some(p) = chart_direction(
                solid.surface_of(face),
                &spec.carrier,
                spec.t0,
                spec.t1,
                chart_band,
            ) else {
                readable = false;
                break;
            };
            let Some(uv) = crate::chart::uv_of(
                solid.surface_of(face),
                spec.carrier.eval(spec.t0),
                chart_band,
            ) else {
                readable = false;
                break;
            };
            rims.push((*use_, uv.y, use_.forward == p));
        }
        let [(ra, va, ru_a), (rb, vb, ru_b)] = rims.as_slice() else {
            continue;
        };
        // Exact-shape gates: two DISTINCT rims at distinct levels,
        // traversed in opposite chart-u directions, and generators alone
        // beside them. A face outside them is not a clean reading and is
        // left to the kernel gate.
        if !readable || ra.edge == rb.edge || va == vb || ru_a == ru_b {
            continue;
        }
        // The wall is above its lower rim, whose left is above it where its
        // use runs in +u.
        let lower_raises_u = if va < vb { *ru_a } else { *ru_b };
        if !face.drawn().interior_is_on(lower_raises_u) {
            return Err(StepImportError::Topology {
                id: face.id,
                what: "an ORIENTATION-INVERTED cylinder/cone wall face: its stated same_sense \
                       and the winding of its own loop (the rims' chart directions against \
                       their levels) disagree, so the solid it describes is inside out. \
                       Adoption would copy both encodings verbatim and the kernel's tier-3 \
                       curved sense gate (check 6) would refuse the built body — import \
                       returns certified bodies, so the refusal fires here, before any \
                       body exists",
            });
        }
    }
    Ok(())
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use core::f64::consts::TAU;

    use super::*;
    use crate::entities::FaceSpec;
    use geom_core::{Point3, Vec3};

    /// **The rim vertex on the seam is found whichever order the loop
    /// states its vertices in.** A rim of radius 1 is split at the seam and
    /// 5 µm past it, which the 1 µm band leaves undecided: the one on the
    /// seam is the seam's vertex, and none is minted. With the undecided
    /// one alone the file refuses.
    #[test]
    fn a_vertex_on_the_seam_decides_it_before_an_undecided_one() {
        const PAST: f64 = 5e-6;
        let (x, z) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
        let surface = Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), z, x),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let rim = Curve3::circle(Point3::origin(), z, geom_core::Size::fixture(1.0), x);
        let arc = |start, end, t0, t1| EdgeSpec {
            start,
            end,
            carrier: rim.clone(),
            t0,
            t1,
            reversed: false,
            curve: None,
        };
        let run = |order: &[u64]| {
            let forward = |&edge: &u64| EdgeUse {
                edge,
                forward: true,
            };
            let mut solid = SolidSpec {
                id: 1,
                faces: vec![FaceSpec {
                    id: 2,
                    record: 20,
                    sense: true,
                    loops: vec![LoopSpec {
                        role: crate::entities::BoundRole::Outer,
                        uses: order.iter().map(forward).collect(),
                    }],
                }],
                edges: BTreeMap::from([
                    (10, arc(1, 2, 0.0, PAST)),
                    (11, arc(2, 1, PAST, TAU)),
                    (12, arc(2, 2, PAST, TAU + PAST)),
                ]),
                vertices: BTreeMap::from([(1, rim.eval(0.0)), (2, rim.eval(PAST))]),
                surfaces: crate::entities::records_of([(20, surface.clone())]),
                made: crate::origin::Made::default(),
            };
            seam_vertex_on_loop(
                &mut solid,
                0,
                0,
                0.0,
                FileBand::test(1e-6),
                &mut || 99,
                &mut 0,
            )
        };
        for order in [[10, 11], [11, 10]] {
            assert_eq!(run(&order).unwrap(), 1, "{order:?}");
        }
        assert!(
            matches!(
                run(&[12]),
                Err(StepImportError::Interpretation { id: 2, .. })
            ),
            "an undecided vertex alone refuses"
        );
    }

    /// **A seamless cone band takes one seam wherever its cone is held**: a
    /// wall between two rims, on each nappe, from its apex and from two
    /// circles, down to a slender wall. Each rim states its one vertex a
    /// quarter turn from the chart's seam, so each is split where the seam
    /// meets it, on the side its nappe puts the chart's azimuth, and the
    /// seam runs up the wall's own ruling there.
    #[test]
    fn a_seamless_cone_band_takes_one_seam_wherever_its_cone_is_held() {
        for k in [0.4_f64, 1e-3, 1.2e-7] {
            let slope = geom::ConeSlope::fixture(k);
            let tol = geom_core::Tol::witness();
            let at =
                |h: f64| geom::Frame::new(Point3::new(0.0, 0.0, h), Vec3::unit_z(), Vec3::unit_x());
            let circle = |h: f64| {
                geom::Cone::at_circle(at(h), geom::Radius::fixture(1.0 + k * h, tol), slope)
            };
            let cones = [
                geom::Cone::at_apex(at(-1.0 / k), slope),
                circle(0.0),
                circle(0.5),
            ];
            for (cone, sign) in cones.into_iter().flat_map(|c| [(c, 1.0), (c, -1.0)]) {
                // The wall one metre up from the unit rim, or its mirror
                // image through the apex.
                let base = if sign > 0.0 { 0.0 } else { -2.0 / k };
                let heights = [base, base + sign];
                let rim = |id: u64, h: f64, radius: f64| {
                    let start = Point3::new(0.0, radius, h);
                    let spec = EdgeSpec {
                        start: id,
                        end: id,
                        carrier: Curve3::circle(
                            Point3::new(0.0, 0.0, h),
                            Vec3::unit_z(),
                            geom_core::Size::fixture(radius),
                            Vec3::unit_y(),
                        ),
                        t0: 0.0,
                        t1: TAU,
                        reversed: false,
                        curve: None,
                    };
                    (id, start, spec)
                };
                let rims = [rim(1, heights[0], 1.0), rim(2, heights[1], 1.0 + k)];
                // The lower rim runs with the chart's azimuth.
                let bound = |id: u64, forward| LoopSpec {
                    role: crate::entities::BoundRole::Rim,
                    uses: vec![EdgeUse { edge: id, forward }],
                };
                let mut solid = SolidSpec {
                    id: 100,
                    faces: vec![FaceSpec {
                        id: 101,
                        record: 900,
                        sense: true,
                        loops: vec![bound(1, sign > 0.0), bound(2, sign < 0.0)],
                    }],
                    edges: rims.iter().map(|(id, _, e)| (*id, e.clone())).collect(),
                    vertices: rims.iter().map(|&(id, p, _)| (id, p)).collect(),
                    surfaces: crate::entities::records_of([(900, Surface::Cone(cone))]),
                    made: crate::origin::Made::default(),
                };
                let what = format!("k = {k:e}, nappe {sign}, held at {:?}", cone.hold());
                let mut minted = 1000;
                let file = crate::interpret::FileBand::new(1e-9, tol).unwrap();
                super::band_seam(
                    &mut solid,
                    file,
                    &mut || {
                        minted += 1;
                        minted
                    },
                    &mut Vec::new(),
                )
                .unwrap_or_else(|e| panic!("{what}: {e:?}"));
                let seam = solid
                    .edges
                    .values()
                    .find(|e| matches!(e.carrier, Curve3::Line(_)))
                    .unwrap_or_else(|| panic!("{what}: no seam"));
                let ends = [seam.t0, seam.t1].map(|t| seam.carrier.eval(t));
                let mut want = [(heights[0], 1.0), (heights[1], 1.0 + k)]
                    .map(|(h, radius)| Point3::new(sign * radius, 0.0, h));
                if sign < 0.0 {
                    want.reverse();
                }
                // A point on the mirror nappe stands `2/k` off.
                let near = 1e-12 + 8.0 * f64::EPSILON / k;
                for (got, want) in ends.into_iter().zip(want) {
                    assert!((got - want).norm() <= near, "{what}: {got:?} for {want:?}");
                }
            }
        }
    }

    /// A cone face whose loop states its seam twice in the SAME
    /// direction does not end that seam at a strut tip — the walk does
    /// not close over the seam — so the singularity pass declines and
    /// leaves the shell untouched. The import pipeline never presents this shape
    /// (the shell's manifold precondition refuses a twice-forward
    /// edge before normalize runs); the decline guards direct
    /// constructors of a `SolidSpec`.
    #[test]
    fn the_singularity_pass_declines_a_same_direction_doubled_seam() {
        let (apex_v, base_v) = (1, 2);
        let (seam_e, circle_e) = (10, 11);
        let apex = Point3::new(0.0, 0.0, 0.0);
        let base = Point3::new(1.0, 0.0, -1.0);
        let mut edges = BTreeMap::new();
        edges.insert(
            seam_e,
            EdgeSpec {
                start: apex_v,
                end: base_v,
                carrier: Curve3::line(
                    apex,
                    geom::stated_direction(Vec3::new(1.0, 0.0, -1.0) * 0.5_f64.sqrt()),
                ),
                t0: 0.0,
                t1: 2.0_f64.sqrt(),
                reversed: false,
                curve: None,
            },
        );
        edges.insert(
            circle_e,
            EdgeSpec {
                start: base_v,
                end: base_v,
                carrier: Curve3::circle(
                    Point3::new(0.0, 0.0, -1.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    geom_core::Size::fixture(1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                t0: 0.0,
                t1: TAU,
                reversed: false,
                curve: None,
            },
        );
        let mut vertices = BTreeMap::new();
        vertices.insert(apex_v, apex);
        vertices.insert(base_v, base);
        let fwd = |edge| EdgeUse {
            edge,
            forward: true,
        };
        let mut solid = SolidSpec {
            id: 100,
            faces: vec![FaceSpec {
                id: 101,
                record: 900,
                sense: true,
                loops: vec![LoopSpec {
                    role: crate::entities::BoundRole::Outer,
                    uses: vec![fwd(seam_e), fwd(circle_e), fwd(seam_e)],
                }],
            }],
            edges,
            vertices,
            surfaces: crate::entities::records_of([(
                900,
                Surface::Cone(geom::Cone::at_apex(
                    geom::Frame::new(apex, Vec3::new(0.0, 0.0, -1.0), Vec3::new(1.0, 0.0, 0.0)),
                    geom::ConeSlope::fixture_half_angle(std::f64::consts::FRAC_PI_4),
                )),
            )]),
            made: crate::origin::Made::default(),
        };
        let mut minted = 0_u64;
        let mut sink = Vec::new();
        singularity::singularity_vertices(
            &mut solid,
            crate::interpret::FileBand::new(1e-9, geom_core::Tol::witness()).unwrap(),
            &mut || {
                minted += 1;
                1000 + minted
            },
            &mut sink,
        )
        .expect("a declined detection is not an error");
        assert_eq!(minted, 0, "a declined detection mints nothing");
        assert!(sink.is_empty(), "a declined detection reports nothing");
        assert_eq!(solid.faces.len(), 1, "the face is left as stated");
        assert_eq!(solid.edges.len(), 2, "no edge is split or minted");
    }
}
