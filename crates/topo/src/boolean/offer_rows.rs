//! **Every tolerance a Boolean refusal offers, executed** (D4 ¶1 (i)).
//!
//! A refusal that ends "if this size is intended, tighten the tolerance
//! below v m" claims that the same operation passes at a smaller
//! tolerance. Each case here is a raise at a band-decided margin: its
//! child row raises it at whatever tolerance its process runs at, and
//! [`test_utils::offer::execute`] re-runs it just below the value the
//! refusal offered: true of its decision where that decision no longer
//! refuses there and the operation passes further down, every refusal
//! met on the way telling its own true story or logged under the row
//! that owns it (the module docs there state the rule). Each case also
//! states the margin its geometry gives, and the value it quotes and
//! offers is checked against it, but for the two cases
//! [`QUOTED_AS_A_LENGTH`] names, whose quote is held to that margin's
//! magnitude.
//!
//! The census is by construction: every refusal kind that quotes a
//! margin of its own is placed by an exhaustive match ([`quoting`]),
//! every decision among them enumerated as `want()` enumerates them, and
//! each key and side any of them renders a valued tolerance on has a case
//! here, or one `sweep` runs (`OFFERS_EXECUTED_IN_SWEEP`). A case whose
//! arm has withdrawn its tolerance asserts it stays withdrawn, and
//! executes the offer it withdrew to show what that offer would meet.
//! A case that declares a pair declares it through the Boolean's
//! declaration door (`verify_glued_contacts`); the site cases that
//! hand a declared-`Tangent` question its read directly (`tangent_side`,
//! `tangent_side_of`) say so, on the plane x cylinder pair that door
//! admits.
//!
//! The coincfr4 review's poses are adopted here (its wedges W1–W6, its
//! turned corner cc2, its bent prism, its off-axis seam) and in `sweep`'s
//! `offer_rows` (its dome on a tube, its off-axis spheres, its balls by a
//! slab; its brick below a tube refuses at the glue door, offering no
//! value): a harness that passes only on its own
//! poses was that review's finding. The census below is keyed per
//! decision, and [`every_site_names_the_decision_it_raises`] keys the
//! sites.
//!
//! Each case's margin is a fixed length chosen against the band at
//! [`test_utils::offer::DESIGN_EPS`], so a re-run at a smaller tolerance
//! raises the same geometry. A case says which door it raises through:
//! the public Boolean, or the site that asks the question, where no
//! public door is known to reach it with a margin in band.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use super::super::reduce::{ContactAcc, CurvedEvent, curved_face_arm};
use super::super::sectors::{BoundSupport, NO_CURVATURE, side_code, tangent_relative_side};
use super::super::{BooleanError, BooleanErrorKind, Glue, GluedPair, GluedPairs, Operand};
use super::tests::every_decision;
use super::*;
use crate::contact::GlueClass;
use crate::entity::VertexKey;
use crate::test_support::finished;
use crate::test_support_fixtures::{CylFrame, cyl_wall_sheet, prism_z};
use core::f64::consts::FRAC_1_SQRT_2;
use geom_brep::OutwardNormal;
use geom_core::{Band, Indeterminate, MarginDiag, Point3, Tol, Vec3};
use test_utils::offer::{DESIGN_EPS, Executed, Outcome, Verdict, execute, report, run};

/// The fixed margin most cases are built at: the middle of the band at
/// [`DESIGN_EPS`].
const D: f64 = 5.5e-9;

/// A margin in the zero band at [`DESIGN_EPS`].
const Z: f64 = 5e-10;

fn band() -> Band {
    Band::linear(Tol::witness()).unwrap()
}

/// The outcome a child reports for one raise.
fn outcome(got: Result<(), BooleanError>) -> Outcome {
    match got {
        Ok(()) => Outcome::Pass,
        Err(err) => {
            let (key, defect) = crate::test_support::offer_key(&err);
            Outcome::Refused {
                key,
                defect,
                text: err.render(geom_brep::recourse::Reading::Build),
            }
        }
    }
}

/// Where a case raises its refusal.
#[derive(Clone, Copy, Debug)]
enum Door {
    /// Through a public Boolean door.
    Public,
    /// At the site that asks the question, and why no public door is
    /// used.
    Site(&'static str),
}

/// What the case's arm offers at its first raise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Offer {
    /// A valued tolerance, which the chain executes.
    Valued,
    /// No tolerance: the arm withdrew it, and the case pins that, with
    /// what the offer it withdrew would have met.
    Withdrawn(Because),
}

/// What a withdrawn offer would have met, executed: the same raise
/// re-run at [`test_utils::offer::BELOW`] × the value its margin gives
/// (`|m|/K`, the offer the arm would make were it valued).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Because {
    /// It refuses on this decision: F1 where it is the case's own, F2
    /// where it is a defect, F3 where it offers no tolerance and nothing
    /// smaller passes.
    Refuses(&'static str),
    /// It refuses as the join's invariant break with this `what`, so a
    /// different desync turns the row red.
    Desyncs(&'static str),
    /// It refuses at the germ mint's march of the pair's section, whose
    /// refusal says this, so a refusal of the classification (the same
    /// `GermSectionUnbuilt`) turns the row red.
    MarchRefuses(&'static str),
    /// It passes on this pose: the offer is withdrawn for a pose where it
    /// would be false, which the case's comment names.
    Passes,
}

/// One raise.
struct Case {
    /// The child row's name.
    name: &'static str,
    /// The decision its first raise refuses on
    /// (`crate::test_support::offer_key`).
    key: &'static str,
    /// The margin its first raise quotes, computed from its geometry
    /// (signed): the offer a valued case makes is this margin's `|m|/K`
    /// as an offered bound is told, and a withdrawn case executes
    /// `|m|/K` itself. The two cases
    /// [`QUOTED_AS_A_LENGTH`] names declare a negative margin and quote
    /// its magnitude.
    margin: f64,
    door: Door,
    offer: Offer,
}

impl Case {
    /// The side of zero its declared margin lies on: the side of the
    /// offering arm the census counts it under, which for the two cases
    /// [`QUOTED_AS_A_LENGTH`] names is not the side their raise quotes,
    /// so those two negative arms are counted with no case that
    /// executes them.
    fn positive(&self) -> bool {
        self.margin > 0.0
    }
}

/// Declares the cases: one `#[ignore]`d child row each, which raises
/// its refusal and reports it, and the table the parents read.
macro_rules! cases {
    ($($name:ident: $key:literal, $margin:expr, $door:expr, $offer:expr => $raise:expr;)*) => {
        $(
            #[test]
            #[ignore = "a child row: every_offered_tolerance_passes_just_below_it runs it"]
            fn $name() {
                report(stringify!($name), &outcome($raise));
            }
        )*
        fn cases() -> Vec<Case> {
            vec![$(Case {
                name: stringify!($name),
                key: $key,
                margin: $margin,
                door: $door,
                offer: $offer,
            }),*]
        }
    };
}

/// The site doors' shared reason.
const SECTOR_SITE: Door = Door::Site(
    "a corner's side against a face is read inside the vertex neighbourhood walk, where the \
     reach, the arm and the elevation are set directly",
);
const CURVED_ARM_SITE: Door = Door::Site(
    "the curved sweep arm is the one door for an edge against a cylinder wall sheet, and a \
     solid built around the pose meets other questions first",
);
const RIDER_SITE: Door = Door::Site(
    "whether a line along a wall's axis lies on the wall is read inside the slit's rider \
     reading (`slit::carrier_on_surface`), on an edge and a face it is handed; the crossing \
     layer reads a line clear of or inside a wall by the pose's discriminant, so no public \
     raise reaches it at this pose first",
);
const WALL_ROOT_SITE: Door = Door::Site(
    "the wall's axis-parallel rung is read inside the edge sweep's wall crossing, on a line and \
     a run set directly: the prism fixtures' edges run across a wall's axis or exactly along it, \
     never off it by a drift in band",
);

use Door::Public;
use Offer::{Valued, Withdrawn};

/// `x` degrees' sine.
fn sin_deg(x: f64) -> f64 {
    x.to_radians().sin()
}

cases! {
    // The reviewer's C1 table (coincfr3), adopted.
    lever_arm_sector_side_in_band: "LeverArm(SectorSide)", D * FRAC_1_SQRT_2, SECTOR_SITE,
        Valued => sector_side(Vec3::new(1.0, 0.0, 1.0), BoundSupport::Extent(geom_core::test_support::fixture_lever(D)));
    lever_arm_sector_side_in_the_zero_band: "LeverArm(SectorSide)", Z * FRAC_1_SQRT_2,
        SECTOR_SITE, Valued => sector_side(Vec3::new(1.0, 0.0, 1.0), BoundSupport::Extent(geom_core::test_support::fixture_lever(Z)));
    // A bound in the face's plane: its departure is exactly zero, so the
    // arm binds and its length is quoted (the coincfr4 review's in-plane
    // pose, whose offer the previous head withdrew).
    lever_arm_sector_side_in_the_plane: "LeverArm(SectorSide)", D, SECTOR_SITE, Valued =>
        sector_side(Vec3::new(1.0, 0.0, 0.0), BoundSupport::Extent(geom_core::test_support::fixture_lever(D)));
    sector_side_above: "Coincidence(SectorSide)", D, SECTOR_SITE, Valued =>
        sector_side(Vec3::new(1.0, 0.0, D), BoundSupport::Extent(geom_core::test_support::fixture_lever(1.0)));
    sector_side_below: "Coincidence(SectorSide)", -D, SECTOR_SITE, Valued =>
        sector_side(Vec3::new(1.0, 0.0, -D), BoundSupport::Extent(geom_core::test_support::fixture_lever(1.0)));
    pierce_curvature_short_of_its_bend: "PierceCurvature", D, SECTOR_SITE, Valued =>
        pierce_curvature(D);
    conic_bend_short_of_the_band: "ConicBend", D, SECTOR_SITE, Valued => conic_bend(D);
    joined_vertex_off_a_pole: "JoinUndecided", D, EDGE_JOIN_SITE, Valued => vertex_off_a_pole(D);
    tangent_side_in_band: "Coincidence(TangentSide)", -D, TANGENT_SITE, Valued =>
        tangent_side(false);
    lever_arm_sector_curving_in_band: "LeverArm(SectorCurving)", D, TANGENT_SITE, Valued =>
        tangent_side(true);
    line_clear_of_a_wall: "Coincidence(EdgeOnCurvedFace)", D, RIDER_SITE, Valued =>
        line_along_a_wall(1.0 + D);
    line_inside_a_wall: "Coincidence(EdgeOnCurvedFace)", -D, RIDER_SITE, Valued =>
        line_along_a_wall(1.0 - D);
    endpoint_clear_of_a_wall: "Coincidence(VertexOnCurvedFace)", D, CURVED_ARM_SITE, Valued =>
        line_against_a_wall(1.0, (2.0 * D).sqrt());
    edge_drifting_off_a_walls_axis: "WallRoots(AxisParallel)", D, WALL_ROOT_SITE, Valued =>
        line_drifting_off_a_walls_axis(D);
    endpoint_inside_a_wall: "Coincidence(VertexOnCurvedFace)", -D, CURVED_ARM_SITE, Valued =>
        line_run([(1.0 - D, 0.0), (2.0, 0.0), (2.0, 2.0), (1.0 - D, 2.0)]);
    thin_wedge_on_a_block: "Coincidence(CornerBound)", D * sin_deg(5.0), Public, Valued =>
        wedge_on_a_block(super::super::BooleanOp::Union, 5.0, D);
    thin_wedge_cut_from_a_block: "Coincidence(CornerBound)", D * sin_deg(5.0), Public, Valued =>
        wedge_on_a_block(super::super::BooleanOp::Subtract, 5.0, D);
    thin_wedge_meeting_a_block: "Coincidence(CornerBound)", D * sin_deg(5.0), Public, Valued =>
        wedge_on_a_block(super::super::BooleanOp::Intersect, 5.0, D);
    // Tilted past the band across the sector, while its bounds still read
    // On: the steeper bound's tie decides it.
    thinner_wedge_tilted_past_the_band: "Coincidence(CornerBound)", 1.5e-8 * sin_deg(2.0), Public,
        Valued => wedge_on_a_block(super::super::BooleanOp::Union, 2.0, 1.5e-8);
    // Tilted in band over the two faces, so the glue door leaves the pair
    // unglued: the steeper bound's tie, not the glue door's reading, is
    // the one a smaller tolerance clears.
    thin_wedge_in_band_over_its_faces: "Coincidence(CornerBound)", 2e-9 * sin_deg(5.0), Public,
        Valued => wedge_on_a_block(super::super::BooleanOp::Union, 5.0, 2e-9);
    // Tilted inside the zero band at its bound, and in band over the two
    // faces at the glue door, which glues nothing: at every opening the
    // steeper bound's tie is the one a smaller tolerance clears, not the
    // glue door's reading.
    flat_wedge_at_2_degrees: "Coincidence(CornerBound)", Z * sin_deg(2.0), Public, Valued =>
        wedge_on_a_block(super::super::BooleanOp::Union, 2.0, Z);
    flat_wedge_at_5_degrees: "Coincidence(CornerBound)", Z * sin_deg(5.0), Public, Valued =>
        wedge_on_a_block(super::super::BooleanOp::Union, 5.0, Z);
    flat_wedge_at_20_degrees: "Coincidence(CornerBound)", Z * sin_deg(20.0), Public, Valued =>
        wedge_on_a_block(super::super::BooleanOp::Union, 20.0, Z);
    flat_wedge_at_60_degrees: "Coincidence(CornerBound)", Z * sin_deg(60.0), Public, Valued =>
        wedge_on_a_block(super::super::BooleanOp::Union, 60.0, Z);
    flat_wedge_at_90_degrees: "Coincidence(CornerBound)", Z * sin_deg(90.0), Public, Valued =>
        wedge_on_a_block(super::super::BooleanOp::Union, 90.0, Z);
    flat_wedge_cut_from_a_block: "Coincidence(CornerBound)", Z * sin_deg(5.0), Public, Valued =>
        wedge_on_a_block(super::super::BooleanOp::Subtract, 5.0, Z);
    flat_wedge_meeting_a_block: "Coincidence(CornerBound)", Z * sin_deg(5.0), Public, Valued =>
        wedge_on_a_block(super::super::BooleanOp::Intersect, 5.0, Z);
    // Tilted down off the block's top: the bound's tie is negative, and
    // either definite side passes the corner.
    flat_wedge_tilted_down_at_5_degrees: "Coincidence(CornerBound)", -Z * sin_deg(5.0), Public,
        Valued => wedge_on_a_block(super::super::BooleanOp::Union, 5.0, -Z);
    // A tool cornered on a block's corner, its top tilted off the block's
    // so that the two faces read parallel at the tool's 1 mm arm and its
    // 10 m edge stands far off: a pair the glue door did not glue refuses
    // on the arm's tilt, and every op in both orders builds just below it.
    tool_on_a_block_corner_tilted_at_its_arm: "Coincidence(CornerCrossing)", Z, Public,
        Valued => tool_on_a_block_corner(Z);
    // Tilted into the band at the arm: the arm's tilt reads in band
    // rather than Zero, and a smaller tolerance decides it.
    corner_tilted_in_band_at_its_arm: "Coincidence(CornerCrossing)", D, Door::Site(
        "the tool on a block's corner tilted in band at its arm meets a point within the band of \
         the block's boundary first, generic or hinged (Containment)",
    ), Valued => corner_tilted_at_its_arm(D);
    // Sunk into the block, its re-run meets the crossing insertion.
    flat_wedge_sunk_at_5_degrees: "Coincidence(CornerBound)", Z * sin_deg(5.0), Public, Valued =>
        sunk_wedge_in_a_block(5.0, Z);
    flat_wedge_sunk_at_20_degrees: "Coincidence(CornerBound)", Z * sin_deg(20.0), Public, Valued =>
        sunk_wedge_in_a_block(20.0, Z);
    // The coincfr4 review's wedges (W1–W4), on its own poses: turned,
    // scaled, hanging from the bottom face, and tilted into the block,
    // each through the three public ops.
    wedge_turned_on_a_block_union: "Coincidence(CornerBound)", 2.0 * D * sin_deg(3.0), Public,
        Valued => turned_wedge(0, true, 37.0, 3.0, 2.0, D);
    wedge_turned_on_a_block_subtract: "Coincidence(CornerBound)", 2.0 * D * sin_deg(3.0), Public,
        Valued => turned_wedge(1, true, 37.0, 3.0, 2.0, D);
    wedge_turned_on_a_block_intersect: "Coincidence(CornerBound)", 2.0 * D * sin_deg(3.0), Public,
        Valued => turned_wedge(2, true, 37.0, 3.0, 2.0, D);
    small_wedge_on_a_block_union: "Coincidence(CornerBound)", 0.5 * 5e-9 * sin_deg(8.0), Public,
        Valued => turned_wedge(0, true, 120.0, 8.0, 0.5, 5e-9);
    small_wedge_on_a_block_subtract: "Coincidence(CornerBound)", 0.5 * 5e-9 * sin_deg(8.0), Public,
        Valued => turned_wedge(1, true, 120.0, 8.0, 0.5, 5e-9);
    small_wedge_on_a_block_intersect: "Coincidence(CornerBound)", 0.5 * 5e-9 * sin_deg(8.0), Public,
        Valued => turned_wedge(2, true, 120.0, 8.0, 0.5, 5e-9);
    wedge_under_a_block_union: "Coincidence(CornerBound)", D * sin_deg(5.0), Public, Valued =>
        turned_wedge(0, false, 0.0, 5.0, 1.0, D);
    wedge_under_a_block_subtract: "Coincidence(CornerBound)", D * sin_deg(5.0), Public, Valued =>
        turned_wedge(1, false, 0.0, 5.0, 1.0, D);
    wedge_under_a_block_intersect: "Coincidence(CornerBound)", D * sin_deg(5.0), Public, Valued =>
        turned_wedge(2, false, 0.0, 5.0, 1.0, D);
    // Its re-run meets the crossing insertion, whose own offer is true.
    wedge_tilted_into_a_block_union: "Coincidence(CornerBound)", -D * sin_deg(5.0), Public,
        Valued =>
        turned_wedge(0, true, 200.0, 5.0, 1.0, -D);
    wedge_tilted_into_a_block_subtract: "Coincidence(CornerBound)", -D * sin_deg(5.0), Public,
        Valued => turned_wedge(1, true, 200.0, 5.0, 1.0, -D);
    wedge_tilted_into_a_block_intersect: "Coincidence(CornerBound)", -D * sin_deg(5.0), Public,
        Valued => turned_wedge(2, true, 200.0, 5.0, 1.0, -D);
    // The arms this pass withdrew, each on the raise that showed its
    // offer false.
    membership_along_a_curved_flank: "Coincidence(CurvedFlankSense)", D, Door::Site(
        "the membership tie is read inside the edge-edge resolution, on hand-built sectors: \
         an in-band sense needs a flanker arm inside the band, which the corner's arm rung \
         refuses first on a public raise",
    ), Withdrawn(Because::Refuses("CurvedBooleanUnsupported")) => curved_flank_membership(D);
    pierce_germ_line_in_band: "Coincidence(Sectors)", D, Door::Site(
        "the germ line reads in band at a transition sector whose vertices stand off their own \
         face by up to the zero band, which a valid body allows and no public raise here builds",
    ), Valued => pierce_germ_line();
    // A vertex's side of a plane face: withdrawn, since the sweep refuses
    // at the first vertex it reads in band. True on these poses alone.
    vertex_hovering_over_a_face: "Coincidence(VertexOnFace)", D, Public,
        Withdrawn(Because::Passes) => block_on_a_block(1.0 + D);
    vertex_sunk_into_a_face: "Coincidence(VertexOnFace)", -D, Public,
        Withdrawn(Because::Passes) => block_on_a_block(1.0 - D);
    wedge_with_a_far_vertex_in_band_union: "Coincidence(VertexOnFace)",
        1.5 * 3e-9 * sin_deg(20.0), Public, Withdrawn(Because::Passes) =>
        turned_wedge(0, true, 75.0, 20.0, 1.5, 3e-9);
    wedge_with_a_far_vertex_in_band_subtract: "Coincidence(VertexOnFace)",
        1.5 * 3e-9 * sin_deg(20.0), Public, Withdrawn(Because::Passes) =>
        turned_wedge(1, true, 75.0, 20.0, 1.5, 3e-9);
    // The coincfr4 review's cc2: the first margin met is not the binding
    // one, and another vertex refuses below its value.
    corner_turned_on_a_corner: "Coincidence(VertexOnFace)", -3e-9 * 2.0 / CC2_AXIS_NORM,
        Public, Withdrawn(Because::Refuses("Coincidence(VertexOnFace)")) =>
        corner_on_a_corner(Vec3::new(-2.0, 1.0, 0.5), 3e-9);
    // The coincfr4 review's W6: below the vertex's value it builds. Its
    // shell's witnesses read in band there until the ray's parallel test
    // against a face's plane was levered by the selection's reach.
    wide_wedge_with_a_far_vertex_union: "Coincidence(VertexOnFace)", 1.1e-8 * sin_deg(30.0),
        Public, Withdrawn(Because::Passes) =>
        turned_wedge(0, true, 10.0, 30.0, 1.0, 1.1e-8);
    wide_wedge_with_a_far_vertex_intersect: "Coincidence(VertexOnFace)",
        1.1e-8 * sin_deg(30.0), Public, Withdrawn(Because::Passes) =>
        turned_wedge(2, true, 10.0, 30.0, 1.0, 1.1e-8);
    // The rest of the census, one per arm and side.
    edge_nearly_along_an_edge: "Coincidence(EdgeOnEdge)", D, CORNER_SITE, Valued =>
        super::super::sectors::parallel_same_as(
            Vec3::new(1.0, 0.0, 0.0), Vec3::new(1.0, D, 0.0), geom_core::test_support::fixture_lever(1.0),
            super::RAY_COLLINEAR, band()
        ).map(|_| ());
    direction_along_a_short_arm: "DirectionSense", D, CORNER_SITE, Valued =>
        super::super::sectors::direction_sense(
            Vec3::new(1.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0), geom_core::test_support::fixture_lever(D), band()
        ).map(|_| ());
    direction_against_a_short_arm: "DirectionSense", -D, CORNER_SITE, Valued =>
        super::super::sectors::direction_sense(
            Vec3::new(1.0, 0.0, 0.0), Vec3::new(-1.0, 0.0, 0.0), geom_core::test_support::fixture_lever(D), band()
        ).map(|_| ());
    direction_just_outside_a_sector: "Coincidence(Sectors)", -D, CORNER_SITE, Valued =>
        within_a_quarter(Vec3::new(1.0, -D, 0.0));
    tangent_side_curving_away: "Coincidence(TangentSide)", D, TANGENT_SITE, Valued =>
        tangent_side_of(1.0);
    corner_with_a_short_arm: "Corner(Arm)", D, CORNER_SITE, Valued =>
        corner(Vec3::new(D, 0.0, 0.0), at_degrees(90.0, 1.0), false);
    corner_folding_back_at_the_band: "Corner(Straight { full_circle: false })",
        -ARM * FRAC_1_SQRT_2, CORNER_SITE, Valued =>
        corner(Vec3::new(ARM, 0.0, 0.0), at_degrees(135.0, ARM), false);
    circle_corner_folding_forward: "Corner(Straight { full_circle: true })",
        ARM * FRAC_1_SQRT_2, CORNER_SITE, Valued =>
        corner(Vec3::new(ARM, 0.0, 0.0), at_degrees(45.0, ARM), true);
    circle_corner_folding_back: "Corner(Straight { full_circle: true })",
        -ARM * FRAC_1_SQRT_2, CORNER_SITE, Valued =>
        corner(Vec3::new(ARM, 0.0, 0.0), at_degrees(135.0, ARM), true);
    torus_with_a_thin_tube: "Torus(Tube)", D, NORMAL_SITE, Valued =>
        pierced_torus(1.0, D);
    horn_torus_at_the_band: "Torus(Ring)", D, NORMAL_SITE, Valued =>
        pierced_torus(1.0, 1.0 - D);
    // The join reaches this guard through the section door on a
    // cylinder × sphere germ pair: the pose asks its radius guards first.
    coaxial_thin_cylinder: "Radius(Cylinder)", D, FRAME_SITE, Valued =>
        coaxial_frame(D, 1.0);
    // The cylinder's guard asks first, so a sphere radius in band beside
    // a clear cylinder radius is a pair that does not meet: decided, it
    // is no section, which a real germ site never lies on (a desync).
    coaxial_tiny_sphere: "Radius(Sphere)", D, FRAME_SITE,
        Withdrawn(Because::Desyncs("a site lies on no component of its section")) =>
        coaxial_frame(0.5, D);
    // The pose's far reach a band past and short of the walls'
    // tangency. The section's coincidence names its lever and no
    // tolerance; the tolerance it withdrew decides the loop count. On
    // either side the loops nearly meet at the far ruling. Past it, two
    // loops, the germ mint's march over them cannot prove one arc per
    // tube there. Short of it, the figure-eight's lobes, the ruling sweep
    // that counts them cannot bracket the two branch points a band either
    // side of the far ruling, and escalates on its discriminant
    // (`work/sectarms/the-ruling-sweep-cannot-bracket-branch-points-a-band-from-a-node.md`).
    transverse_frame_reach_past_tangency: "Coincidence(Section)", D, TRANSVERSE_FRAME_SITE,
        Withdrawn(Because::MarchRefuses(TUBE_STRADDLES)) => transverse_frame(D);
    transverse_frame_reach_short_of_tangency: "Coincidence(Section)", -D,
        TRANSVERSE_FRAME_SITE, Withdrawn(Because::Refuses("Coincidence(Section)")) =>
        transverse_frame(-D);
    arc_root_just_inside_its_span: "Crossing(OnEdge)", D, ROOT_SITE, Valued =>
        circle_roots(1.0 - D);
    arc_root_just_outside_its_span: "Crossing(OnEdge)", -D, ROOT_SITE, Valued =>
        circle_roots(1.0 + D);
    vertex_near_a_vertex_of_a_curved_face: "VertexOnVertex", D, CURVED_ARM_SITE, Valued =>
        vertex_near_a_sheet_corner();
    germs_nearly_facing: "Coincidence(Join)", D, JOIN_SITE, Valued => germ_facing(D);
    germs_nearly_turned_away: "Coincidence(Join)", -D, JOIN_SITE, Valued => germ_facing(-D);
    // Overlapping plane flanks lie on one plane, which the corner then
    // refuses as a pair no glue door glued, on its own sector.
    flanks_along_a_short_arm: "Coincidence(FlankSense)", D, FLANK_SITE,
        Withdrawn(Because::Refuses("Coincidence(CornerBound)")) =>
        planar_flank_membership(false, false);
    // Declared `Rest`, the one face the door verified.
    flanks_along_a_short_arm_declared_rest: "Coincidence(FlankSense)", D, FLANK_SITE, Valued =>
        planar_flank_membership(false, true);
    flanks_against_a_short_arm: "Coincidence(FlankSense)", -D, FLANK_SITE, Valued =>
        planar_flank_membership(true, false);
    neighbours_bent_at_the_band: "Neighbours(Parallel)", D, GATE_SITE, Valued =>
        bent_neighbours(D);
    // A disc bent about a diameter: its one edge is a closed circle,
    // whose chord is 0, so the angle reads over the circle's extent.
    neighbours_bent_across_a_circle: "Neighbours(Parallel)", D, GATE_SITE, Valued =>
        bent_disc(D);
    // A split top's half lifted off its plane by an offset in band,
    // either way: the gate's offset rung, which passes on either sign.
    neighbours_lifted_in_band: "CoplanarNeighbours", -D, GATE_SITE, Valued =>
        lifted_neighbours(D);
    neighbours_lowered_in_band: "CoplanarNeighbours", D, GATE_SITE, Valued =>
        lifted_neighbours(-D);
    rim_just_above_a_face: "Coincidence(EdgeOnPlane)", D, RIM_PLANE_SITE, Valued =>
        rim_over_a_brick(1.0 - D);
    rim_just_below_a_face: "Coincidence(EdgeOnPlane)", -D, RIM_PLANE_SITE, Valued =>
        rim_over_a_brick(1.0 + D);
    roots_a_hair_apart: "Crossing(Order)", -D, ROOT_SITE, Valued => ellipse_roots(false);
    roots_a_hair_apart_across_the_window: "Crossing(Order)", D, ROOT_SITE, Valued =>
        ellipse_roots(true);
    // At an angle other than a right one, the wedge the arm meters is
    // `sin θ · arm`, and that is the margin quoted.
    seam_over_a_short_edge: "LeverArm(Seam)", D * 1.0_f64.sin(), SEAM_SITE, Valued =>
        seam(1.0, D, Vec3::new(0.0, 0.0, 1.0));
    seam_over_an_edge_in_the_zero_band: "LeverArm(Seam)", Z * 0.5_f64.sin(), SEAM_SITE,
        Valued => seam(0.5, Z, Vec3::new(0.0, 0.0, 1.0));
    // The coincfr4 review's off-axis seam, whose arm offer met the wedge.
    seam_over_a_short_edge_off_axis: "LeverArm(Seam)", 7e-9 * 1.0_f64.sin(), SEAM_SITE,
        Valued => seam(1.0, 7e-9, Vec3::new(0.3, 1.0, 0.2));
    // A wedge that reads zero at the arm's own tolerance leaves the arm
    // binding (the coincv5 review's NF-1 poses): a tangent cylinder and
    // plane, whose `sin θ` is rounding, and planes at 3e-3, 1e-7 and
    // 1e-9 rad, each over an arm of 7e-9.
    seam_tangent_over_a_short_edge: "LeverArm(Seam)", 7e-9, SEAM_SITE, Valued =>
        seam_tangent(7e-9);
    seam_with_a_wedge_in_the_zero_band: "LeverArm(Seam)", 7e-9, SEAM_SITE, Valued =>
        seam(3e-3, 7e-9, Vec3::new(0.3, 1.0, 0.2));
    seam_nearly_flat_over_a_short_edge: "LeverArm(Seam)", 7e-9, SEAM_SITE, Valued =>
        seam(1e-7, 7e-9, Vec3::new(0.3, 1.0, 0.2));
    seam_flatter_still_over_a_short_edge: "LeverArm(Seam)", 7e-9, SEAM_SITE, Valued =>
        seam(1e-9, 7e-9, Vec3::new(0.3, 1.0, 0.2));
    seam_barely_creased: "SeamWedge", D, SEAM_SITE, Valued =>
        seam(D, 1.0, Vec3::new(0.0, 0.0, 1.0));
    seam_barely_bending_apart: "SeamJet", D, SEAM_SITE, Valued => seam_bend(D);
}

/// The norm of the coincfr4 review's cc2 turning axis, `(−2, 1, ½)`.
const CC2_AXIS_NORM: f64 = 2.291_287_847_477_92;

/// An arm just above the band's escalation edge at [`DESIGN_EPS`], so a
/// corner's straightness reads in band once its wideness has not
/// decided.
const ARM: f64 = 1.2e-8;

const CORNER_SITE: Door = Door::Site(
    "a corner's own readings are taken inside the vertex neighbourhood walk, where the arm \
     and the directions are set directly",
);
const NORMAL_SITE: Door = Door::Site(
    "a pierced face's normal is read at the pierce door, on a face whose torus is set \
     directly",
);
const FRAME_SITE: Door = Door::Site(
    "the radius guards run on the cylinder and sphere pose at the section door, whose radii \
     are set directly",
);
/// What the march's tube refusal says ([`geom_brep::SsiError::TubeStraddles`]).
const TUBE_STRADDLES: &str = "the uniqueness tube's lower bound on the crossing angle";
const TRANSVERSE_FRAME_SITE: Door = Door::Site(
    "the cylinder and sphere pose's far reach is read at the section door on the two \
     surfaces, set directly: a ball whose wall reaches the cylinder's far side within the band \
     crosses it near-tangent, which the crossing layer meets first",
);
const ROOT_SITE: Door =
    Door::Site("the conic root lane is asked of a carrier and a plane, set directly");
const TANGENT_SITE: Door = Door::Site(
    "a declared-Tangent pair's second-order side is read inside the vertex neighbourhood walk; \
     the case hands it the read its door gives a cylinder resting on a floor along a ruling, \
     the plane x cylinder pair the door admits, and the arm and the direction are set directly",
);
const JOIN_SITE: Door =
    Door::Site("the join's facing is read on germs the reduction left, set directly");
const FLANK_SITE: Door =
    Door::Site("the membership tie is read inside the edge-edge resolution, on hand-built sectors");
const RIM_PLANE_SITE: Door = Door::Site(
    "a rim's offset from a parallel face is read in the sweep, on a wall sheet and a brick run \
     through it directly",
);
const SEAM_SITE: Door = Door::Site(
    "a seam of the result is read as its edges are re-described, on two surfaces set directly",
);
const GATE_SITE: Door = Door::Site(
    "the maximal-faces gate is asked of the operand directly: a solid whose neighbours are bent \
     at the band has a vertex off its face at a smaller tolerance",
);

// ------------------------------------------------------------------
// The raises.
// ------------------------------------------------------------------

/// A corner's bound `dir` read against the face `z = 0` (outward `+z`),
/// behind it `reach`, at arm 1.
fn sector_side(dir: Vec3<f64>, reach: BoundSupport<f64>) -> Result<(), BooleanError> {
    let n = OutwardNormal::from_chart(Vec3::new(0.0, 0.0, 1.0), true);
    side_code(dir, reach, n, NO_CURVATURE(), band()).map(|_| ())
}

/// A bisector of reach ½ leaving a face of bend radius 1 at the slope
/// `s` whose peak separation from the face, `s²·R/4`, is `margin`.
fn pierce_curvature(margin: f64) -> Result<(), BooleanError> {
    let n = OutwardNormal::from_chart(Vec3::new(0.0, 0.0, 1.0), true);
    let c = 2.0 * margin.sqrt();
    let dir = Vec3::new((1.0 - c * c).sqrt(), 0.0, c);
    side_code(
        dir,
        BoundSupport::straight_bisector(geom_core::test_support::fixture_lever(0.5)),
        n,
        1.0,
        band(),
    )
    .map(|_| ())
}

/// A unit-radius arc leaving a plane along it, short enough that the
/// least lift its bend gives it at its extent, `2·sin²(extent/2)`, is
/// `margin`.
fn conic_bend(margin: f64) -> Result<(), BooleanError> {
    use super::super::sectors::pierce_side;
    use geom_brep::{BendBounds, ConicBend};
    let n = OutwardNormal::from_chart(Vec3::new(0.0, 0.0, 1.0), true);
    let extent = 2.0 * (margin / 2.0).sqrt().asin();
    let bend = ConicBend {
        curvature: Vec3::new(0.0, 0.0, 1.0),
        bounds: BendBounds::Planar {
            least: 1.0,
            reach: core::f64::consts::FRAC_PI_2,
            rise: 1.0,
            arc: extent,
            lifts_to: core::f64::consts::PI,
        },
    };
    pierce_side(
        Vec3::new(1.0, 0.0, 0.0),
        BoundSupport::Conic {
            extent: geom_core::test_support::fixture_lever(extent),
            bend,
            arc: None,
        },
        n,
        crate::bound_side::FaceBend::Plane,
        NO_CURVATURE(),
        crate::link::metric::Reading::plain(band()),
    )
    .map(|_| ())
}

// The join's regularity readings share one refusal. The pole distance
// is rostered at its door below; the pair's wedge is reachable from
// operands, and is not rostered. `classify_dihedral` is levered by the
// extent of the edge the join makes (the larger of the vertex's two
// edges'), so the wedge reads in the band only where the pair itself
// nearly turns tangent at the vertex: a vertex near a crossing of the
// locus. A few-ε arc is not the way in: its own certification refuses
// it at mint (`DescriptionUncertified` `Escalated { Transversality }`), so no
// certified edge beside the vertex is that short
// (`crates/sweep/tests/join_lever_is_the_joined_edge.rs`).
const EDGE_JOIN_SITE: Door = Door::Site(
    "a valence-2 vertex's distance from its chart's pole is read inside the join's predicate, \
     on a vertex an output stage leaves between two edges of one carrier, which no pair of \
     operands places within the band of a pole by construction; the pair's wedge, read beside \
     it, is reachable from operands",
);

/// A point of the unit sphere about `z` at distance `rho` from its
/// axis: the join's regularity reading at a vertex that far off the
/// pole.
fn vertex_off_a_pole(rho: f64) -> Result<(), BooleanError> {
    let sphere = geom::Surface::Sphere {
        frame: geom::Frame::new(
            Point3::origin(),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: 1.0,
    };
    let p = Point3::new(rho, 0.0, (1.0 - rho * rho).sqrt());
    super::super::edge_join::singular_at(&sphere, p, band())
        .map(|_| ())
        .map_err(|diag| {
            BooleanError::JoinUndecided(crate::JoinUndecided {
                vertex: crate::entity::VertexKey::default(),
                reading: crate::JoinReading::Regularity(diag),
            })
        })
}

/// A unit cylinder along `y` resting on a floor from the side `side`
/// (`+1` above), the plane x cylinder pair a declared-`Tangent` door
/// admits (along a ruling).
fn resting_cylinder(side: f64) -> geom::Surface<f64> {
    geom::Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, side),
            Vec3::new(0.0, 1.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: 1.0,
    }
}

/// A cylinder under a floor, handed the read a declared-`Tangent` door
/// gives: the second-order side across its ruling at the arm whose
/// sagitta is `D`, or the arm gate at an arm of `D`.
fn tangent_side(arm_gate: bool) -> Result<(), BooleanError> {
    let (p, d) = (Point3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
    let n = OutwardNormal::from_chart(Vec3::new(0.0, 0.0, 1.0), true);
    let ball = resting_cylinder(-1.0);
    let floor = crate::test_support_fixtures::plane(
        &[p, Point3::new(1.0, 0.0, 0.0), Point3::new(0.0, 1.0, 0.0)],
        Tol::witness(),
    );
    let accel = |s| geom_brep::implicit_graph_acceleration(s, p, d, n.vec());
    let arm = if arm_gate {
        D
    } else {
        (2.0 * D / (accel(&ball) - accel(&floor)).abs()).sqrt()
    };
    let read = DeclarationRead::Spent(GlueClass::Tangent);
    tangent_relative_side(
        &ball,
        &floor,
        n,
        p,
        d,
        geom_core::test_support::fixture_lever(arm),
        read,
        band(),
    )
    .map(|_| ())
}

/// The bottom edge of a thin prism, `x0` from the axis of a unit
/// cylinder wall sheet, the prism's near side at `y0`.
fn line_against_a_wall(x0: f64, y0: f64) -> Result<(), BooleanError> {
    let profile = if y0 == 0.0 {
        [(x0, -0.01), (x0 + 1.0, -0.01), (x0 + 1.0, 0.01), (x0, 0.01)]
    } else {
        [(x0, y0), (x0 + 1.0, y0), (x0 + 1.0, 2.0), (x0, 2.0)]
    };
    line_run(profile)
}

/// A line along a unit wall sheet about `z`, `x0` off its axis: the
/// slit's reading of whether the line lies on the wall.
fn line_along_a_wall(x0: f64) -> Result<(), BooleanError> {
    let tol = Tol::witness();
    let mut y: crate::body::Body<f64> = crate::body::Body::new();
    let wall = cyl_wall_sheet(
        &mut y,
        CylFrame::canonical(1.0),
        (-0.5, 0.5),
        (0.0, 1.0),
        tol,
    );
    let line = geom::Curve3::Line(geom::Line {
        origin: Point3::new(x0, 0.0, 0.0),
        dir: geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
    });
    crate::boolean::slit::carrier_on_surface(&y, &line, (0.0, 1.0), wall, band()).map(|_| ())
}

/// A line from the unit wall about `z`, off the axis direction by
/// `drift` over the unit run its edge covers: its offset from the wall
/// stays within the drift, so the drift in band is the question (a line
/// whose offset clears the drift is apart, however it drifts).
fn line_drifting_off_a_walls_axis(drift: f64) -> Result<(), BooleanError> {
    let z = Vec3::new(0.0, 0.0, 1.0);
    let wall = geom::Surface::Cylinder {
        frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), z, Vec3::new(1.0, 0.0, 0.0)),
        radius: 1.0,
    };
    let line = geom::Curve3::Line(geom::Line {
        origin: Point3::new(1.0, 0.0, 0.0),
        dir: geom_core::UnitVec3::squared(Vec3::new(drift, 0.0, 1.0)),
    });
    crate::boolean::reduce::crossing_mapped(&line, (0.0, 1.0), &wall, band()).map(|_| ())
}

fn line_run(profile: [(f64, f64); 4]) -> Result<(), BooleanError> {
    let tol = Tol::witness();
    let prism = prism_z::<f64>(&profile, 0.25, 0.75, tol);
    let x = prism.body;
    let (u, v) = (prism.bottom[3], prism.bottom[0]);
    let pt = |k: VertexKey| *x.get_point(x.get_vertex(k).unwrap().point).unwrap();
    let (edge_key, _) = x
        .edges()
        .find(|&(k, _)| {
            let ends = crate::query::edge_ends(&x, k);
            ends == (u, v) || ends == (v, u)
        })
        .map(|(k, e)| (k, e.clone()))
        .unwrap();
    let (a, c) = crate::query::edge_ends(&x, edge_key);
    let mut y: crate::body::Body<f64> = crate::body::Body::new();
    let wall = cyl_wall_sheet(
        &mut y,
        CylFrame::canonical(1.0),
        (-0.5, 0.5),
        (0.0, 1.0),
        tol,
    );
    let declared = GluedPairs::<f64>::of_one_carrier(&Glue::none(), Default::default());
    let mut acc = ContactAcc::default();
    curved_face_arm(
        &x,
        &mut y,
        Operand::A,
        x.proven_edge(edge_key),
        a,
        c,
        wall,
        pt(a),
        pt(c),
        &declared,
        &mut acc,
        band(),
        tol,
    )
    .map(|_: CurvedEvent<f64>| ())
}

/// The rim arcs of a unit wall sheet against a unit wall sheet sharing
/// its axis, opposed, the pair glued `Rest` as the face-pair door reads
/// it ([`GluedPair::read`]): the first arc's raise.
fn arc_on_its_glued_wall() -> Result<(), BooleanError> {
    let tol = Tol::witness();
    let mut x: crate::body::Body<f64> = crate::body::Body::new();
    let xw = cyl_wall_sheet(
        &mut x,
        CylFrame::canonical(1.0),
        (0.5, 1.0),
        (0.25, 0.5),
        tol,
    );
    let sense = x.get_face(xw).unwrap().sense;
    x.set_face_sense(xw, !sense).unwrap();
    let mut y: crate::body::Body<f64> = crate::body::Body::new();
    let yw = cyl_wall_sheet(
        &mut y,
        CylFrame::canonical(1.0),
        (0.0, 3.0),
        (0.0, 1.0),
        tol,
    );
    let decls = Glue {
        pairs: vec![GluedPair::read((&x, xw), (&y, yw), GlueClass::Rest, band())],
        ..Glue::none()
    };
    let declared = GluedPairs::of_one_carrier(&decls, [(xw, yw)].into_iter().collect());
    let (edge_key, _) = x
        .edges()
        .map(|(k, e)| (k, e.clone()))
        .find(|(_, e)| {
            matches!(
                x.get_curve_geom(e.curve),
                Some(crate::null::CurveGeom::Certified(c))
                    if matches!(c.carrier(), geom::Curve3::Circle(..))
            )
        })
        .unwrap();
    let (a, c) = crate::query::edge_ends(&x, edge_key);
    let pt = |k: VertexKey| *x.get_point(x.get_vertex(k).unwrap().point).unwrap();
    let mut acc = ContactAcc::default();
    curved_face_arm(
        &x,
        &mut y,
        Operand::A,
        x.proven_edge(edge_key),
        a,
        c,
        yw,
        pt(a),
        pt(c),
        &declared,
        &mut acc,
        band(),
        tol,
    )
    .map(|_: CurvedEvent<f64>| ())
}

/// A wedge-cornered block of opening `opening_deg` whose bottom face is
/// tilted by `tilt` about one wedge edge, its corner on a block's top
/// face: `op`.
fn wedge_on_a_block(
    op: super::super::BooleanOp,
    opening_deg: f64,
    tilt: f64,
) -> Result<(), BooleanError> {
    let (block, wedge) = lane_wedge(opening_deg, tilt);
    let tol = Tol::witness();
    super::super::boolean_op_with(
        op,
        &block,
        &wedge,
        &super::super::BooleanInputs::default(),
        super::super::SweepStrategy::Realized,
        tol,
    )
    .map(|_| ())
}

/// The generic pose of [`crate::test_support_fixtures::tool_on_a_block_corner`],
/// its top tilted so the two faces' tilt at the corner's 1 mm arm is
/// `margin`: every op in both orders, the first refusal.
fn tool_on_a_block_corner(margin: f64) -> Result<(), BooleanError> {
    use super::super::BooleanOp::{Intersect, Subtract, Union};
    let tol = Tol::witness();
    let theta = margin / 1e-3;
    let (block, tool) = crate::test_support_fixtures::tool_on_a_block_corner(theta, 0.0, tol);
    let (block, tool) = (finished("block", block, tol), finished("tool", tool, tol));
    for op in [Intersect, Subtract, Union] {
        for (a, b) in [(&block, &tool), (&tool, &block)] {
            super::super::boolean_op_with(
                op,
                a,
                b,
                &super::super::BooleanInputs::default(),
                super::super::SweepStrategy::Realized,
                tol,
            )?;
        }
    }
    Ok(())
}

/// Two quarter-turn plane sectors cornered at the origin, the glue door
/// gluing neither: `A`'s on `z = 0`, `B`'s tilted to rise `margin` at
/// their 1 mm arm. [`super::super::fan::meeting`] reads where they meet.
fn corner_tilted_at_its_arm(margin: f64) -> Result<(), BooleanError> {
    use super::super::fan::Meeting;
    use super::super::sectors::flat_corner;
    let (arm, plane) = (1e-3, crate::bound_side::FaceBend::Plane);
    let flat = flat_corner(Vec3::new(0.0, 0.0, 1.0), arm, 1, plane);
    let tilted = flat_corner(Vec3::new(margin / arm, 0.0, 1.0).normalize(), arm, 2, plane);
    match super::super::fan::meeting(
        (Operand::A, None, &flat),
        (Operand::B, None, &tilted),
        None,
        band(),
    )? {
        Meeting::Rays(_) => Ok(()),
        other => panic!("tilted past the band, the corner's faces meet along a line: {other:?}"),
    }
}

/// The union of a block and a wedge sunk half its height into the
/// block's top, cornered on it as [`wedge_on_a_block`]'s.
fn sunk_wedge_in_a_block(opening_deg: f64, tilt: f64) -> Result<(), BooleanError> {
    let tol = Tol::witness();
    let (block, wedge) =
        crate::test_support_fixtures::wedge_on_a_block_top(opening_deg, tilt, 0.5, 0.5, tol);
    let (block, wedge) = (
        finished("the lane's block", block, tol),
        finished("the lane's sunk wedge", wedge, tol),
    );
    super::super::boolean_op_with(
        super::super::BooleanOp::Union,
        &block,
        &wedge,
        &super::super::BooleanInputs::default(),
        super::super::SweepStrategy::Realized,
        tol,
    )
    .map(|_| ())
}

/// The block and the wedge of [`wedge_on_a_block`].
fn lane_wedge(opening_deg: f64, tilt: f64) -> (crate::AtRestBody<f64>, crate::AtRestBody<f64>) {
    let tol = Tol::witness();
    let (block, wedge) =
        crate::test_support_fixtures::wedge_on_a_block_top(opening_deg, tilt, 1.0, 0.0, tol);
    (
        finished("the lane's block", block, tol),
        finished("the lane's wedge", wedge, tol),
    )
}

/// The wedge `thin_wedge_in_band_over_its_faces` raises, every op in
/// both orders: the first outcome other than a `Coincidence(CornerBound)`
/// refusal, or that refusal where every op gives it.
#[test]
#[ignore = "a child row: the_in_band_wedge_is_in_band_at_the_glue_door runs it"]
fn wedge_in_band_every_op() {
    use super::super::BooleanOp::{Intersect, Subtract, Union};
    let tol = Tol::witness();
    let (block, wedge) = lane_wedge(5.0, 2e-9);
    let run = |op, a, b| {
        super::super::boolean_op_with(
            op,
            a,
            b,
            &super::super::BooleanInputs::default(),
            super::super::SweepStrategy::Realized,
            tol,
        )
        .map(|_| ())
    };
    let outcomes = [
        run(Union, &block, &wedge),
        run(Union, &wedge, &block),
        run(Intersect, &block, &wedge),
        run(Intersect, &wedge, &block),
        run(Subtract, &block, &wedge),
        run(Subtract, &wedge, &block),
    ]
    .map(outcome);
    let sectors = |o: &Outcome| matches!(o, Outcome::Refused { key, .. } if key == "Coincidence(CornerBound)");
    let first = outcomes
        .iter()
        .find(|o| !sectors(o))
        .unwrap_or(&outcomes[0]);
    report("wedge_in_band_every_op", first);
}

/// `thin_wedge_in_band_over_its_faces`' glue door reads its pair in band
/// over the two faces, and `thin_wedge_on_a_block`'s reads it apart: the
/// two cases are the corner's refusal with and without an in-band glue
/// verdict before it. Just below the tolerance the glue door's margin
/// would offer, the glue door reads the pair apart and every op still
/// refuses at the corner, so that offer would be false; the corner's own
/// executes (the case above).
#[test]
fn the_in_band_wedge_is_in_band_at_the_glue_door() {
    use super::super::carrier_pair::carrier_pair_relation;
    use crate::test_support_fixtures::face_facing;
    let read = |tilt: f64, band| {
        let (block, wedge) = lane_wedge(5.0, tilt);
        carrier_pair_relation(
            &block,
            face_facing(&block, 1.0),
            &wedge,
            face_facing(&wedge, -1.0),
            band,
        )
    };
    let glue_margin = match read(2e-9, design_band()) {
        Ok(Err(geom_brep::CarrierEqError::Escalated { diag, .. })) => {
            geom_core::test_support::upper(diag.margin)
        }
        other => panic!("in band at 2e-9: {other:?}"),
    };
    assert!(
        matches!(
            read(D, design_band()),
            Ok(Ok(geom_brep::CarrierRelation::Distinct))
        ),
        "apart at D: {:?}",
        read(D, design_band())
    );
    let below = test_utils::offer::BELOW * glue_margin / geom_core::tolerance::DEFAULT_K;
    let tighter = Band::new(below, geom_core::tolerance::DEFAULT_K * below).unwrap();
    assert!(
        matches!(
            read(2e-9, tighter),
            Ok(Ok(geom_brep::CarrierRelation::Distinct))
        ),
        "apart below the glue door's offer {below:e}: {:?}",
        read(2e-9, tighter)
    );
    let module = module_path!()
        .split_once("::")
        .map_or(module_path!(), |(_, m)| m);
    match run(&format!("{module}::wedge_in_band_every_op"), below) {
        Outcome::Refused { key, .. } if key == "Coincidence(CornerBound)" => {}
        other => panic!("every op refuses at the corner at {below:e}: {other:?}"),
    }
}

/// Two corners sharing an edge along `z`, one flanked by a cylinder
/// face and the other by a plane tangent to it along the edge, their
/// flankers' arm `arm`: the membership tie on a curved flank (the
/// review's probe, undeclared).
fn curved_flank_membership(arm: f64) -> Result<(), BooleanError> {
    use super::super::recl::{Wedge, resolve_edge_edge};
    use super::super::sectors::BoolSector;
    let tol = Tol::witness();
    let o = Point3::new(0.0, 0.0, 0.0);
    let (x, y, z) = (
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
    );
    let face_on = |surface| {
        let st = crate::fixtures::mvfs_state();
        let mut body = st.body;
        body.set_face_surface(
            st.face,
            crate::euler::FaceSurface::New {
                surface,
                sense: true,
            },
        )
        .unwrap();
        (body, st.face)
    };
    let (ca, fca) = face_on(geom::Surface::Cylinder {
        frame: geom::Frame::new(Point3::new(0.0, 1.0, 0.0), z, x),
        radius: 1.0,
    });
    let (cb, fcb) = face_on(crate::test_support_fixtures::plane(&[o, o + x, o + z], tol));
    // Each corner's face counterclockwise about its outward normal, its
    // bounds at `reach`: A's quarter-turn under `y = 0`, B's over it,
    // each with a flank along `x`, B's bounds at the short arm.
    let sector = |start: Vec3<f64>, end: Vec3<f64>, reach: f64, face| BoolSector {
        he: crate::entity::HalfEdgeKey::default(),
        start,
        end,
        start_reach: BoundSupport::Chord {
            base: o,
            far: o + start * reach,
        },
        end_reach: BoundSupport::Chord {
            base: o,
            far: o + end * reach,
        },
        face,
        at_vertex: crate::star::StarFace::Tangent(OutwardNormal::from_chart(
            start.cross(end),
            true,
        )),
        arm: geom_core::test_support::fixture_lever(arm),
        bend: crate::bound_side::FaceBend::Plane,
    };
    let declared = GluedPairs::<f64>::of_one_carrier(&Glue::none(), Default::default());
    let sa = [sector(z, x, 1.0, fca), sector(-y, z, 1.0, fca)];
    let sb = [sector(z, y, arm, fcb), sector(x, z, arm, fcb)];
    resolve_edge_edge(
        &sa,
        &sb,
        &ca,
        &cb,
        super::super::BooleanOp::Union,
        &declared,
        band(),
        [None, None],
        [&[], &[]],
        Wedge::at_bound(&sa, 0),
        Wedge::at_bound(&sb, 0),
        None,
    )
    .map(|_| ())
}

/// A transition sector whose face parts from the pierced face by an
/// in-band angle at its reach.
fn pierce_germ_line() -> Result<(), BooleanError> {
    use super::super::sectors::BoolSector;
    let o = Point3::new(0.0, 0.0, 0.0);
    let (x, y) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
    let s = BoolSector {
        he: crate::entity::HalfEdgeKey::default(),
        start: x,
        end: y,
        start_reach: BoundSupport::Chord {
            base: o,
            far: o + x,
        },
        end_reach: BoundSupport::Chord {
            base: o,
            far: o + y,
        },
        face: crate::entity::FaceKey::default(),
        at_vertex: crate::star::StarFace::Tangent(OutwardNormal::from_chart(
            Vec3::new(0.0, 0.0, 1.0),
            true,
        )),
        arm: geom_core::test_support::fixture_lever(1.0),
        bend: crate::bound_side::FaceBend::Plane,
    };
    super::super::vtxfac::pierce_germ_dir(
        &s,
        Vec3::new(D.sin(), 0.0, D.cos()),
        crate::star::CutEnd::Start,
        band(),
    )
    .map(|_| ())
}

/// `A` a block `[0, 2]² × [0, 1]`, `B` a unit block standing over its
/// middle with its bottom at `z0`: their union.
fn block_on_a_block(z0: f64) -> Result<(), BooleanError> {
    use crate::test_support_fixtures::brick;
    let tol = Tol::witness();
    let a = finished(
        "block",
        brick::<f64>((0.0, 2.0), (0.0, 2.0), (0.0, 1.0), tol),
        tol,
    );
    let b = finished(
        "standing block",
        brick::<f64>((0.5, 1.5), (0.5, 1.5), (z0, 2.0), tol),
        tol,
    );
    super::super::union(&a, &b, tol).map(|_| ())
}

/// `dir` against the quarter sector from `x` to `y` about `z`, arm 1.
fn within_a_quarter(dir: Vec3<f64>) -> Result<(), BooleanError> {
    use super::super::sectors::BoolSector;
    let o = Point3::new(0.0, 0.0, 0.0);
    let (x, y) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
    let s = BoolSector {
        he: crate::entity::HalfEdgeKey::default(),
        start: x,
        end: y,
        start_reach: BoundSupport::Chord {
            base: o,
            far: o + x,
        },
        end_reach: BoundSupport::Chord {
            base: o,
            far: o + y,
        },
        face: crate::entity::FaceKey::default(),
        at_vertex: crate::star::StarFace::Tangent(OutwardNormal::from_chart(
            Vec3::new(0.0, 0.0, 1.0),
            true,
        )),
        arm: geom_core::test_support::fixture_lever(1.0),
        bend: crate::bound_side::FaceBend::Plane,
    };
    super::super::sectors::within(&s, dir, false, DeclarationRead::Moot, band()).map(|_| ())
}

/// A declared-`Tangent` cylinder resting on a floor along a ruling from
/// the side `side` (`+1` above), at the arm whose sagitta is `D`.
fn tangent_side_of(side: f64) -> Result<(), BooleanError> {
    let (p, d) = (Point3::new(0.0, 0.0, 0.0), Vec3::new(1.0, 0.0, 0.0));
    let n = OutwardNormal::from_chart(Vec3::new(0.0, 0.0, 1.0), true);
    let ball = resting_cylinder(side);
    let floor = crate::test_support_fixtures::plane(
        &[p, Point3::new(1.0, 0.0, 0.0), Point3::new(0.0, 1.0, 0.0)],
        Tol::witness(),
    );
    let accel = |s| geom_brep::implicit_graph_acceleration(s, p, d, n.vec());
    let arm = (2.0 * D / (accel(&ball) - accel(&floor)).abs()).sqrt();
    let read = DeclarationRead::Spent(GlueClass::Tangent);
    tangent_relative_side(
        &ball,
        &floor,
        n,
        p,
        d,
        geom_core::test_support::fixture_lever(arm),
        read,
        band(),
    )
    .map(|_| ())
}

/// A direction in the `z = 0` plane at `degrees` from `x`, of length
/// `len`.
fn at_degrees(degrees: f64, len: f64) -> Vec3<f64> {
    let t = degrees.to_radians();
    Vec3::new(t.cos(), t.sin(), 0.0) * len
}

/// A corner between chords `own` and `next` about `z`, read as the
/// vertex neighbourhood walk reads it.
fn corner(own: Vec3<f64>, next: Vec3<f64>, full_circle: bool) -> Result<(), BooleanError> {
    use geom_brep::sector_shape::{SectorFault, sector_shape};
    let n = OutwardNormal::from_chart(Vec3::new(0.0, 0.0, 1.0), true);
    sector_shape(own, next, n, full_circle, band())
        .map(|_| ())
        .map_err(|fault| match fault {
            SectorFault::Rung { rung, diag } => BooleanError::Escalated {
                decision: BooleanDecision::Corner(rung),
                diag,
            },
            other => panic!("the corner's chords are finite: {other:?}"),
        })
}

/// One face on a torus of radii `major`, `minor`, its normal read at
/// the tube's outer equator.
fn pierced_torus(major: f64, minor: f64) -> Result<(), BooleanError> {
    let st = crate::fixtures::mvfs_state();
    let mut body = st.body;
    body.set_face_surface(
        st.face,
        crate::euler::FaceSurface::New {
            surface: geom::Surface::Torus {
                frame: geom::Frame::new(
                    Point3::new(0.0, 0.0, 0.0),
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                major_radius: major,
                minor_radius: minor,
            },
            sense: true,
        },
    )
    .unwrap();
    let p = Point3::new(major + minor, 0.0, 0.0);
    crate::face_normal::face_outward_normal_at(&body, st.face, p, band())
        .map(|_| ())
        .map_err(|refusal| BooleanError::of_pierced_normal(refusal, Operand::B, st.face))
}

/// The section door's reading of a germ site on the coaxial pair of a
/// cylinder of radius `cyl` and a sphere of radius `sph` on one axis,
/// as the germ mint reads it.
fn coaxial_frame(cyl: f64, sph: f64) -> Result<(), BooleanError> {
    let c = geom::Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: cyl,
    };
    let s = geom::Surface::Sphere {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: sph,
    };
    // On the upper circle, `z = √(R² − r²)`, where the sphere meets the
    // wall; a sphere too small to meet it has no such point, and the
    // site stands where the wall's would.
    let z = (sph * sph - cyl * cyl).max(0.0).sqrt();
    section_site(&c, &s, Point3::new(cyl, 0.0, z))
}

/// **The germ mint's reading of the site `site` on the section of `c`
/// and `s`**: the pair classified, carried through the march's lane,
/// and the site's foot on it ([`geom_brep::CarriedSection::site`]).
fn section_site(
    c: &geom::Surface<f64>,
    s: &geom::Surface<f64>,
    site: Point3<f64>,
) -> Result<(), BooleanError> {
    let face = crate::entity::FaceKey::default();
    let kinds = ((face, c.kind()), (face, s.kind()));
    let unbuilt = |why: super::super::section_table::Uncarried<'_>| {
        super::super::join::section_unbuilt(why, kinds.0, kinds.1)
    };
    let section = match geom_brep::pair_section(c, s, None, None::<geom_core::NoLane>, band()) {
        Ok(geom_brep::SectionRead::Built(section)) => section,
        Ok(geom_brep::SectionRead::Elsewhere(_)) => panic!("the value builds this pair"),
        Err(e) => return Err(unbuilt(super::super::section_table::Uncarried::Section(&e))),
    };
    let carried = section
        .carry(Some(geom_brep::SsiLane::marched()), band())
        .map_err(|e| unbuilt(super::super::section_table::Uncarried::Carry(&e)))?;
    carried
        .site(site, band())
        .map(|_| ())
        .map_err(super::super::join::site_refusal)
}

/// The section door's reading of a germ site on a radius-0.5 cylinder
/// about `z` and a sphere centred 0.25 off its axis whose radius
/// reaches `reach` past the cylinder's far side.
fn transverse_frame(reach: f64) -> Result<(), BooleanError> {
    let c = geom::Surface::Cylinder {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: 0.5,
    };
    let s = geom::Surface::Sphere {
        frame: geom::Frame::new(
            Point3::new(0.25, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: 0.75 + reach,
    };
    // On the nearest ruling, where the sphere meets the wall at
    // `h² = R² − (r − d)²`.
    let h = ((0.75 + reach).powi(2) - 0.0625).sqrt();
    section_site(&c, &s, Point3::new(0.5, 0.0, h))
}

/// The arc `[0, 1]` of the unit circle about `z` against the plane
/// `x = cos(t)`: a root at `t`, the conic root lane's.
fn circle_roots(t: f64) -> Result<(), BooleanError> {
    let circle = geom::Curve3::circle(
        Point3::new(0.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        1.0,
        Vec3::new(1.0, 0.0, 0.0),
    );
    conic_roots(&circle, (0.0, 1.0), t.cos())
}

/// The semi-axes of [`ellipse_roots`]' ellipse: long along the plane's
/// normal, so its two roots can stand a band apart (metered on the minor
/// axis) while the plane still reaches clearly into it.
const ELLIPSE: (f64, f64) = (1e4, 1e-3);

/// An ellipse's arc about its `+x` tip (or, `beyond`, its `−x` tip)
/// against the plane `x = const` cutting it at two parameters `D` apart
/// in metres on the minor axis: which comes first is the root order's
/// question, read negative about `+x` and positive about `−x` (the
/// window's reduction takes the later root first there).
fn ellipse_roots(beyond: bool) -> Result<(), BooleanError> {
    let (major, minor) = ELLIPSE;
    let ellipse = geom::Curve3::Ellipse(geom::Ellipse::new(
        geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        major,
        minor,
    ));
    let half = D / (2.0 * minor);
    let (mid, x) = if beyond {
        (core::f64::consts::PI, -major * half.cos())
    } else {
        (0.0, major * half.cos())
    };
    conic_roots(&ellipse, (mid - 0.5, mid + 0.5), x)
}

/// `carrier` over `span` against the plane `x = x0`, as the planar lane
/// reads it: `cross`'s answer, its leading window read by the lane's map
/// ([`super::super::reduce::plane_refused`]).
fn conic_roots(carrier: &geom::Curve3<f64>, span: (f64, f64), x0: f64) -> Result<(), BooleanError> {
    let plane = geom::Surface::Plane {
        frame: geom::Frame::new(
            Point3::new(x0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            Vec3::new(0.0, 1.0, 0.0),
        ),
    };
    let span = geom_brep::curve_pair::Span::new(carrier, span);
    match geom_brep::curve_face::cross(&span, &plane, band()) {
        Ok(_) => Ok(()),
        Err(refused) => super::super::reduce::plane_refused::<f64>(
            refused.leading().why,
            |diag| BooleanError::Escalated {
                decision: BooleanDecision::of_plane_coincidence(DeclarationRead::Moot),
                diag,
            },
            || panic!("a conic's plane window with no margin: {carrier:?}"),
        )
        .map(|_| ()),
    }
}

/// A half cylinder-wall sheet whose top rim runs at `z = 1`, over a
/// brick whose top face is the plane `z = top`: the sweep, where the
/// rim's plane parallel to that face is read for its offset.
fn rim_over_a_brick(top: f64) -> Result<(), BooleanError> {
    use super::super::reduce::coplanar_conic_rows::{brick_under, split_sheet, sweep};
    sweep(&split_sheet().0, &brick_under(top).0).map(|_| ())
}

/// A cylinder of radius 1 and the plane tangent to it along a ruling,
/// the pair turned generically so the two normals agree only to rounding,
/// read as a seam of the result at a point of the ruling over `extent`
/// (the coincv5 review's `seam_tangent_noise`).
fn seam_tangent(extent: f64) -> Result<(), BooleanError> {
    let k = Vec3::new(0.37, -0.81, 0.45).normalize();
    let a = 0.913_f64;
    let r = |v: Vec3<f64>| v * a.cos() + k.cross(v) * a.sin() + k * (k.dot(v) * (1.0 - a.cos()));
    let c0 = Point3::new(0.4, -1.3, 2.2);
    let cylinder = geom::Surface::Cylinder {
        frame: geom::Frame::new(
            c0 + r(Vec3::new(0.0, 1.0, 0.0)),
            r(Vec3::new(0.0, 0.0, 1.0)),
            r(Vec3::new(1.0, 0.0, 0.0)),
        ),
        radius: 1.0,
    };
    let plane = plane_through(
        c0,
        r(Vec3::new(1.0, 0.0, 0.0)),
        r(Vec3::new(0.0, -1.0, 0.0)),
    );
    let p = c0 + r(Vec3::new(0.0, 0.0, 0.3));
    super::super::ops::seam_class(&cylinder, &plane, p, extent, band()).map(|_| ())
}

/// Two planes through a line along `axis` at `angle` to one another,
/// read as a seam of the result over `extent` (the coincfr4 review's
/// `seam_site`, off the origin).
fn seam(angle: f64, extent: f64, axis: Vec3<f64>) -> Result<(), BooleanError> {
    let o = Point3::new(0.2, -0.3, 0.7);
    let k = axis.normalize();
    let across = if k.x.abs() < 0.9 {
        Vec3::new(1.0, 0.0, 0.0)
    } else {
        Vec3::new(0.0, 1.0, 0.0)
    };
    let n1 = k.cross(across).normalize();
    let n2 = n1 * angle.cos() + k.cross(n1) * angle.sin();
    let (s1, s2) = (plane_through(o, k, n1), plane_through(o, k, n2));
    super::super::ops::seam_class(&s1, &s2, o, extent, band()).map(|_| ())
}

/// A unit cylinder resting on the floor `z = 0` along the `y` axis,
/// read as a smooth seam of the result along that ruling over the
/// extent whose sagitta under the cylinder's bend is `sagitta`: the
/// must-carry rule's second-order reading at every station.
fn seam_bend(sagitta: f64) -> Result<(), BooleanError> {
    let o = Point3::new(0.0, 0.0, 0.0);
    let y = Vec3::new(0.0, 1.0, 0.0);
    let floor = plane_through(o, y, Vec3::new(0.0, 0.0, 1.0));
    let extent = (2.0 * sagitta).sqrt();
    let ruling = geom::Curve3::Line(geom::Line {
        origin: o,
        dir: geom::stated_direction(y),
    });
    super::super::ops::seam_must_carry(
        &floor,
        &resting_cylinder(1.0),
        &ruling,
        0.0,
        extent,
        extent,
        band(),
    )
    .map(|_| ())
    .map_err(|refusal| match refusal {
        super::super::ops::SeamRefusal::Undecided(escalation) => {
            super::super::ops::seam_refusal(escalation)
        }
        mixed @ super::super::ops::SeamRefusal::Mixed(_) => {
            panic!("a resting cylinder reads smooth at every station, got {mixed:?}")
        }
    })
}

/// A point on a unit wall sheet's carrier well outside its trim, `D`
/// from a corner of a second sheet in the same body.
fn vertex_near_a_sheet_corner() -> Result<(), BooleanError> {
    use super::super::reduce::vertex_on_curved_face;
    let tol = Tol::witness();
    let mut y: crate::body::Body<f64> = crate::body::Body::new();
    let face = cyl_wall_sheet(
        &mut y,
        CylFrame::canonical(1.0),
        (0.0, 1.0),
        (0.0, 1.0),
        tol,
    );
    crate::test_support_fixtures::set_sheet_sense(&mut y, face, true, tol);
    cyl_wall_sheet(
        &mut y,
        CylFrame::canonical(1.0),
        (3.0 + D, 4.0),
        (0.5, 1.0),
        tol,
    );
    let px = Point3::new(3.0_f64.cos(), 3.0_f64.sin(), 0.5);
    let mut acc = ContactAcc::default();
    vertex_on_curved_face(
        Operand::A,
        &mut y,
        VertexKey::default(),
        px,
        face,
        geom_core::MarginDiag::value(0.0),
        &mut acc,
        band(),
        tol,
    )
    .map(|_| ())
}

/// Two germs a metre apart along `x`, the second facing the first, the
/// first leaning off the chord so its facing reads `lean` metres.
fn germ_facing(lean: f64) -> Result<(), BooleanError> {
    use super::super::HalfGerm;
    let germ = |dir| HalfGerm {
        he: crate::entity::HalfEdgeKey::default(),
        a_face: crate::entity::FaceKey::default(),
        b_face: crate::entity::FaceKey::default(),
        a_locus: super::super::Locus::InFace(crate::entity::FaceKey::default()),
        b_locus: super::super::Locus::InFace(crate::entity::FaceKey::default()),
        dir,
        branch: geom_brep::SectionPick::Only,
    };
    let (p1, p2) = (Point3::new(0.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0));
    let g1 = germ(Vec3::new(lean, 1.0, 0.0).normalize());
    let g2 = germ(Vec3::new(-1.0, 0.0, 0.0));
    super::super::join::germs_face_each_other(None, &g1, &g2, p1, p2, band()).map(|_| ())
}

/// The membership tie on two prisms' shared side plane `x = 1`, each
/// corner's flanker along `x` (or against it, for the second corner,
/// where `against`), at an arm of `D`, the pair declared `Rest` through
/// the Boolean's declaration door where `rest`.
fn planar_flank_membership(against: bool, rest: bool) -> Result<(), BooleanError> {
    planar_flank_membership_at(against, rest, D)
}

/// [`planar_flank_membership`] at the flankers' arm `arm`.
fn planar_flank_membership_at(against: bool, rest: bool, arm: f64) -> Result<(), BooleanError> {
    use super::super::recl::{Wedge, resolve_edge_edge};
    use super::super::sectors::BoolSector;
    let tol = Tol::witness();
    let o = Point3::new(0.0, 0.0, 0.0);
    let (x, y, z) = (
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
    );
    let square = |x0: f64| [(x0, 0.0), (x0 + 1.0, 0.0), (x0 + 1.0, 1.0), (x0, 1.0)];
    let pa = prism_z::<f64>(&square(0.0), 0.0, 1.0, tol);
    let pb = prism_z::<f64>(&square(1.0), 0.0, 1.0, tol);
    let (fa, fb) = (pa.side_faces[1], pb.side_faces[3]);
    // Each corner's face counterclockwise about its outward normal, its
    // bounds at `reach`.
    let sector = |start: Vec3<f64>, end: Vec3<f64>, reach: f64, face| BoolSector {
        he: crate::entity::HalfEdgeKey::default(),
        start,
        end,
        start_reach: BoundSupport::Chord {
            base: o,
            far: o + start * reach,
        },
        end_reach: BoundSupport::Chord {
            base: o,
            far: o + end * reach,
        },
        face,
        at_vertex: crate::star::StarFace::Tangent(OutwardNormal::from_chart(
            start.cross(end),
            true,
        )),
        arm: geom_core::test_support::fixture_lever(arm),
        bend: crate::bound_side::FaceBend::Plane,
    };
    let decls = Glue {
        pairs: if rest {
            vec![GluedPair::read(
                (&pa.body, fa),
                (&pb.body, fb),
                GlueClass::Rest,
                band(),
            )]
        } else {
            Vec::new()
        },
        ..Glue::none()
    };
    let one = super::super::verify_glued_contacts(&pa.body, &pb.body, &decls, band())?;
    let declared = GluedPairs::build(&decls, one, &pa.body, &pb.body, Default::default(), band())?;
    // A's quarter-turn under `y = 0` with a flank along `x`, B's over it
    // with a flank along `x` (overlapping A's) or `-x` (only touching it
    // along the line), B's bounds at the short arm.
    let sa = [sector(z, x, 1.0, fa), sector(-y, z, 1.0, fa)];
    let sb = if against {
        [sector(z, -x, arm, fb), sector(y, z, arm, fb)]
    } else {
        [sector(z, y, arm, fb), sector(x, z, arm, fb)]
    };
    resolve_edge_edge(
        &sa,
        &sb,
        &pa.body,
        &pb.body,
        super::super::BooleanOp::Union,
        &declared,
        band(),
        [None, None],
        [&[], &[]],
        Wedge::at_bound(&sa, 0),
        Wedge::at_bound(&sb, 0),
        None,
    )
    .map(|_| ())
}

/// A unit prism's top split on its diagonal, one half bent about it by
/// an angle whose sine over the diagonal is `margin`: the operand's
/// maximal-faces gate.
fn bent_neighbours(margin: f64) -> Result<(), BooleanError> {
    let body = super::tests::top_split_redescribed(|p0, along, diagonal| {
        let theta = margin / diagonal;
        let up = Vec3::new(0.0, 0.0, 1.0);
        plane_through(p0, along, up * theta.cos() + along.cross(up) * theta.sin())
    });
    super::super::reduce::gate_maximal_faces(&body, Operand::A, band())
}

/// A unit prism's top split on its diagonal, one half re-described on
/// the parallel plane `offset` above: the operand's maximal-faces gate,
/// whose offset rung reads it.
fn lifted_neighbours(offset: f64) -> Result<(), BooleanError> {
    let body = super::tests::top_split_redescribed(|p0, along, _| {
        let up = Vec3::new(0.0, 0.0, 1.0);
        plane_through(p0 + up * offset, along, up)
    });
    super::super::reduce::gate_maximal_faces(&body, Operand::A, band())
}

/// A brick's top with a disc of radius ½ planted in it, the disc bent
/// about its diameter along `x` by an angle whose sine over the
/// circle's extent, its diameter, is `margin`: the operand's
/// maximal-faces gate.
fn bent_disc(margin: f64) -> Result<(), BooleanError> {
    let tol = Tol::witness();
    let square = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];
    let prism = prism_z::<f64>(&square, 0.0, 1.0, tol);
    let mut body = prism.body;
    let outer = body.get_face(prism.top_face).unwrap().outer;
    let crate::LoopBoundary::Cycle { first } = body.get_loop(outer).unwrap().boundary else {
        panic!("the top face's outer loop is a cycle");
    };
    let center = Point3::new(1.0, 1.0, 1.0);
    let disc = crate::test_support_fixtures::plant_disc_face(&mut body, first, center, 0.5, tol);
    let up = Vec3::new(0.0, 0.0, 1.0);
    let along = Vec3::new(1.0, 0.0, 0.0);
    let theta = margin.asin();
    // Lifts RechartStrandsDescriptions: the bent disc is the gate's input; its circle is not the row.
    body.set_face_surface_unvouched_for_tests(
        disc.face,
        crate::euler::FaceSurface::New {
            surface: plane_through(
                center,
                along,
                up * theta.cos() + along.cross(up) * theta.sin(),
            ),
            sense: true,
        },
    )
    .unwrap();
    super::super::reduce::gate_maximal_faces(&body, Operand::A, band())
}

/// The public op `k` (0 union, 1 subtract, else intersect) of `a` and
/// `b`.
fn public_op(
    k: u8,
    a: &crate::AtRestBody<f64>,
    b: &crate::AtRestBody<f64>,
) -> Result<(), BooleanError> {
    let op = match k {
        0 => super::super::BooleanOp::Union,
        1 => super::super::BooleanOp::Subtract,
        _ => super::super::BooleanOp::Intersect,
    };
    super::super::boolean_op_with(
        op,
        a,
        b,
        &super::super::BooleanInputs::default(),
        super::super::SweepStrategy::Realized,
        Tol::witness(),
    )
    .map(|_| ())
}

/// `v` turned by `deg` degrees about `z`.
fn turned_z(deg: f64, v: Vec3<f64>) -> Vec3<f64> {
    let (s, c) = deg.to_radians().sin_cos();
    Vec3::new(v.x * c - v.y * s, v.x * s + v.y * c, v.z)
}

/// The coincfr4 review's wedge (`wedge_body`): a wedge-cornered block of
/// opening `opening` degrees and scale `s`, standing on (`top`) or
/// hanging from the big block's face, its corner on it, its second
/// in-face edge rising off the face by `tilt · s · sin(opening)` away
/// from the block (into it where negative), the whole turned by `rot`
/// degrees about `z`.
fn review_wedge(top: bool, rot: f64, opening: f64, s: f64, tilt: f64) -> crate::AtRestBody<f64> {
    use crate::test_support_fixtures::mapped_cube;
    let tol = Tol::witness();
    let phi = opening.to_radians();
    let up = if top { 1.0 } else { -1.0 };
    let ea = turned_z(rot, Vec3::new(s, 0.0, 0.0));
    let eb = turned_z(rot, Vec3::new(s * phi.cos(), s * phi.sin(), 0.0))
        + Vec3::new(0.0, 0.0, up * tilt * s * phi.sin());
    let p = Point3::new(0.3, -0.2, if top { 1.0 } else { 0.0 });
    let h = Vec3::new(0.0, 0.0, up);
    let wedge = if top {
        mapped_cube::<f64>(move |u, v, w| p + ea * u + eb * v + h * w, tol)
    } else {
        mapped_cube::<f64>(move |u, v, w| p + eb * u + ea * v + h * w, tol)
    };
    finished("the review's wedge", wedge, tol)
}

/// The review's big block, `[−4, 4]² × [0, 1]`.
fn big_block() -> crate::AtRestBody<f64> {
    let tol = Tol::witness();
    finished(
        "the review's big block",
        crate::test_support_fixtures::brick::<f64>((-4.0, 4.0), (-4.0, 4.0), (0.0, 1.0), tol),
        tol,
    )
}

/// The review's wedge on its big block, through the public op `k`.
fn turned_wedge(
    k: u8,
    top: bool,
    rot: f64,
    opening: f64,
    s: f64,
    tilt: f64,
) -> Result<(), BooleanError> {
    let wedge = review_wedge(top, rot, opening, s, tilt);
    public_op(k, &big_block(), &wedge)
}

/// A unit block whose corner sits on the corner `(1, 1, 1)` of the unit
/// block, turned about `axis` through it by `theta`: their union (the
/// coincfr4 review's `corner_on_corner`).
fn corner_on_a_corner(axis: Vec3<f64>, theta: f64) -> Result<(), BooleanError> {
    use crate::test_support_fixtures::{brick, mapped_cube};
    let tol = Tol::witness();
    let a = finished(
        "unit block",
        brick::<f64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol),
        tol,
    );
    let k = axis.normalize();
    let c = Point3::new(1.0, 1.0, 1.0);
    let turn = move |v: Vec3<f64>| {
        v * theta.cos() + k.cross(v) * theta.sin() + k * (k.dot(v) * (1.0 - theta.cos()))
    };
    let b = finished(
        "turned block",
        mapped_cube::<f64>(move |u, v, w| c + turn(Vec3::new(u, v, w)), tol),
        tol,
    );
    public_op(0, &a, &b)
}

/// **A stranded split top is refused typed at the at-rest gate, before
/// any door**: the half re-described on the parallel plane `1000 ε` above
/// leaves its own edges and vertices `1000 ε` off it, which no finished
/// body does, so finishing it refuses with the planar residuals of that
/// half and nothing else, each finding naming the stranded half's own
/// face, edges or vertices. It never reaches a classification: every
/// door that classifies — the boolean doors and `boolean_reduce`
/// alike — takes a finished body. The offset
/// is far past the band at every tolerance, so the refusal is the
/// stranded body's, not any offer's (the coincv5 review's NF-2).
#[test]
fn a_stranded_split_top_is_refused_at_the_at_rest_gate() {
    let up = Vec3::new(0.0, 0.0, 1.0);
    let offset = 1e3 * Tol::witness().get().eps;
    // The stranded half: the face whose plane is lifted off the top,
    // and the vertices and edges of its boundary.
    let (body, stranded) = super::tests::top_split_redescribed_face(|p0, along, _| {
        plane_through(p0 + up * offset, along, up)
    });
    let outer = body.get_face(stranded).expect("a live face").outer;
    let crate::LoopBoundary::Cycle { first } = body.get_loop(outer).expect("its loop").boundary
    else {
        panic!("the stranded half's outer loop is a cycle");
    };
    let boundary: Vec<_> = body
        .loop_cycle(first)
        .expect("its loop walks")
        .into_iter()
        .map(|he| body.get_half_edge(he).expect("a live half-edge"))
        .collect();
    let edges: Vec<_> = boundary.iter().map(|he| he.edge).collect();
    let vertices: Vec<_> = boundary.iter().map(|he| he.start).collect();
    let errors = crate::finish(crate::Built::of(body), Tol::witness())
        .expect_err("a stranded body is not a finished body");
    assert!(
        errors
            .iter()
            .any(|e| matches!(e, crate::ValidationError::PlanarFaceResidual { .. })),
        "the stranded half's vertices lie off its plane: {errors:?}"
    );
    for e in errors.iter() {
        let own = match e {
            crate::ValidationError::PlanarFaceResidual { face, vertex } => {
                *face == stranded && vertices.contains(vertex)
            }
            crate::ValidationError::PlanarBoundaryResidual { face, edge } => {
                *face == stranded && edges.contains(edge)
            }
            crate::ValidationError::DescriptionNotAdjacent { edge } => edges.contains(edge),
            _ => false,
        };
        assert!(
            own,
            "a finding that is not the stranded half's own: {e:?} in {errors:?}"
        );
    }
}

/// The plane through `p` with unit normal `n`, containing the unit
/// direction `along` (perpendicular to `n`).
fn plane_through(p: Point3<f64>, along: Vec3<f64>, n: Vec3<f64>) -> geom::Surface<f64> {
    crate::test_support_fixtures::plane(&[p, p + along, p + n.cross(along)], Tol::witness())
}

// ------------------------------------------------------------------
// The parents.
// ------------------------------------------------------------------

/// The libtest path of a child row.
fn row(case: &Case) -> String {
    let module = module_path!()
        .split_once("::")
        .map_or(module_path!(), |(_, m)| m);
    format!("{module}::{}", case.name)
}

/// The point margin a refusal quotes, read off its payload.
fn quoted_margin(text: &str) -> Option<f64> {
    if let Some((_, tail)) = text.split_once("margin ") {
        return tail.split_whitespace().next()?.parse::<f64>().ok();
    }
    // An enclosure on one side of zero quotes its nearer end.
    let (_, tail) = text.split_once("enclosure [")?;
    let (lo, tail) = tail.split_once(", ")?;
    let (hi, _) = tail.split_once(']')?;
    let (lo, hi) = (lo.parse::<f64>().ok()?, hi.parse::<f64>().ok()?);
    Some(if lo.abs() < hi.abs() { lo } else { hi })
}

/// **An enclosure quotes its end nearer zero**, on either side: the
/// offer below it is the one that decides the whole enclosure. The
/// fixtures' enclosures are an ulp wide, so these are wide on purpose.
#[test]
fn a_quoted_enclosure_is_its_end_nearer_zero() {
    let quote = |enclosure: &str| {
        quoted_margin(&format!(
            "whether a shell of the result bounds material or a cavity is undecided: \
             enclosure {enclosure} cannot be classified against the ambiguity band (1e-9, 1e-8)"
        ))
    };
    assert_eq!(quote("[3e-9, 6e-9]"), Some(3e-9), "the outer side");
    assert_eq!(quote("[-6e-9, -3e-9]"), Some(-3e-9), "the void side");
    assert_eq!(
        quoted_margin("margin 5.5e-9 lies inside the ambiguity band (1e-9, 1e-8)"),
        Some(5.5e-9),
        "a point margin"
    );
}

/// The cases declared negative whose first raise quotes their margin's
/// magnitude: the conic root lane reads a root against an end, and two
/// roots against each other, by the chord between their points, a
/// length, so a root past its end and one short of it quote alike. A pin
/// of what the lane reads, held by
/// `every_offered_tolerance_passes_just_below_it`. Whether these cases stand for a negative arm
/// at all is
/// `work/onecopy/the-conic-root-lanes-chord-rungs-quote-a-length-where-two-offer-cases-declare-a-negative-margin.md`'s.
const QUOTED_AS_A_LENGTH: [&str; 2] = ["arc_root_just_outside_its_span", "roots_a_hair_apart"];

/// **The value a case's first raise quotes and offers is its computed
/// margin's**: the quoted margin is the one the case computes from its
/// geometry, and a valued offer is that margin's `|m|/K` at the design
/// band as an offered bound is told, for a margin within [`test_utils::offer::near_margin`] of it
/// (the coincfr4 review's MY1: a chain's outcome alone cannot see an
/// inflated value that still reaches a pass). Held by
/// [`every_offered_tolerance_passes_just_below_it`] and
/// [`every_withdrawn_tolerance_stays_withdrawn`].
fn check_value(case: &Case, text: &str) -> Result<(), String> {
    let quoted = quoted_margin(text);
    let computed = if QUOTED_AS_A_LENGTH.contains(&case.name) {
        case.margin.abs()
    } else {
        case.margin
    };
    if !quoted.is_some_and(|m| test_utils::offer::near_margin(m, computed)) {
        return Err(format!(
            "{}: quotes margin {quoted:?}, computed {computed:e}: {text}",
            case.name
        ));
    }
    let offered = test_utils::offer::offered_below(text);
    let within = |v| {
        geom_core::test_support::is_offer_of_a_margin_within(
            design_band(),
            v,
            case.margin,
            test_utils::offer::margin_precision(case.margin),
        )
    };
    match (offered, case.offer == Valued) {
        (Some(v), true) if within(v) => Ok(()),
        (None, false) => Ok(()),
        _ => Err(format!(
            "{}: offers {offered:?}, where a valued case quotes the told offer of a margin \
             within {:e} of {:e} over K, at most |m|/K and within the grid's step of it \
             (valued: {}): {text}",
            case.name,
            test_utils::offer::margin_precision(case.margin),
            case.margin,
            case.offer == Valued
        )),
    }
}

/// The rows a chain's later refusals are logged under, and whether each
/// names a file in this repository.
fn logged_rows(laters: &[test_utils::offer::Later]) -> Result<Vec<String>, String> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let logged = test_utils::offer::judge_laters(
        laters,
        geom_core::COINCIDENCE_RECOURSE,
        crate::test_support::LATER_STORIES_OWNED,
    )?;
    logged
        .into_iter()
        .map(|(key, row)| {
            if root.join(row).is_file() {
                Ok(format!("{key} logs {row}"))
            } else {
                Err(format!("{key}: its owning row {row} is not a file"))
            }
        })
        .collect()
}

/// Runs `f` over `items` on a few threads at a time: each child is a
/// process, and one thread per case spawns every one at once.
fn on_a_few_threads<I: Sync, O: Send>(items: &[I], f: impl Fn(&I) -> O + Sync) -> Vec<O> {
    let next = std::sync::atomic::AtomicUsize::new(0);
    let done = std::sync::Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                loop {
                    let i = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    let Some(item) = items.get(i) else { break };
                    let out = f(item);
                    done.lock().unwrap().push((i, out));
                }
            });
        }
    });
    let mut done = done.into_inner().unwrap();
    done.sort_by_key(|(i, _)| *i);
    done.into_iter().map(|(_, o)| o).collect()
}

/// **Every offered tolerance is true of its decision** (the module docs
/// of `test_utils::offer`), on every case whose arm offers one: its value
/// is its computed margin's, and re-run just below it, the same raise
/// passes (T1) or refuses on a different decision (T2) past which it
/// passes, every refusal met further along telling its own true story or
/// logged under the row that owns it.
#[test]
fn every_offered_tolerance_passes_just_below_it() {
    let cases = cases();
    let valued: Vec<&Case> = cases.iter().filter(|c| c.offer == Valued).collect();
    let verdicts = on_a_few_threads(&valued, |case| {
        execute(
            &row(case),
            case.key,
            crate::test_support::offer_same_decision,
        )
    });
    let mut false_offers = Vec::new();
    for (case, verdict) in valued.iter().zip(verdicts) {
        let Executed { chain, verdict } = match verdict {
            Ok(executed) => executed,
            Err(why) => {
                false_offers.push(why);
                continue;
            }
        };
        let Outcome::Refused { text, .. } = &chain[0].outcome else {
            unreachable!("execute returns a chain that starts with its refusal");
        };
        if let Err(why) = check_value(case, text) {
            false_offers.push(why);
            continue;
        }
        let (kind, logs) = match &verdict {
            Verdict::T1 => ("T1", Vec::new()),
            Verdict::T2 { laters } => match logged_rows(laters) {
                Ok(logs) => ("T2", logs),
                Err(why) => {
                    false_offers.push(format!("{}: {why}", case.name));
                    continue;
                }
            },
        };
        let path: Vec<String> = chain
            .iter()
            .map(|l| match &l.outcome {
                Outcome::Pass => format!("{:e}: pass", l.eps),
                Outcome::Refused { key, .. } => format!("{:e}: {key}", l.eps),
            })
            .collect();
        let door = match case.door {
            Door::Public => "the public Boolean",
            Door::Site(why) => why,
        };
        let stories = match &verdict {
            Verdict::T1 => String::new(),
            Verdict::T2 { laters } => laters
                .iter()
                .map(|l| format!(" {}: {:?};", l.key, l.story))
                .collect(),
        };
        println!(
            "OFFER {} {kind}: {}{stories} {} [{door}]",
            case.name,
            path.join(" -> "),
            logs.join("; ")
        );
    }
    assert!(
        false_offers.is_empty(),
        "false offers:\n{}",
        false_offers.join("\n\n")
    );
}

/// The deciding tolerance of a case's margin at the band its child ran
/// at ([`DESIGN_EPS`], the default `K`), `|m|/K`
/// (`Band::tolerance_deciding`): what a withdrawn arm's offer would sit
/// at, untold, were it valued.
fn would_offer(case: &Case) -> f64 {
    design_band().tolerance_deciding(case.margin)
}

/// **A withdrawn tolerance stays withdrawn**: each case whose arm offers
/// none refuses on its decision at [`DESIGN_EPS`], quoting its computed
/// margin with no tolerance; re-run just below the value that margin
/// gives, it meets what its [`Because`] states.
#[test]
fn every_withdrawn_tolerance_stays_withdrawn() {
    for case in cases() {
        let Offer::Withdrawn(because) = case.offer else {
            continue;
        };
        let Outcome::Refused { key, defect, text } = run(&row(&case), DESIGN_EPS) else {
            panic!("{}: passes at the design tolerance", case.name);
        };
        assert_eq!(key, case.key, "{}: {text}", case.name);
        assert!(!defect, "{}: {text}", case.name);
        check_value(&case, &text).unwrap_or_else(|why| panic!("{why}"));
        assert!(
            !text.contains("tighten"),
            "{}: offers a tolerance: {text}",
            case.name
        );
        let eps = test_utils::offer::BELOW * would_offer(&case);
        let below = run(&row(&case), eps);
        let met = match (&below, because) {
            (Outcome::Refused { key, .. }, Because::Refuses(want)) => key == want,
            (Outcome::Refused { key, text, .. }, Because::Desyncs(what)) => {
                key == "JoinDesync" && text.contains(what)
            }
            (Outcome::Refused { key, text, .. }, Because::MarchRefuses(what)) => {
                key == "GermSectionUnbuilt" && text.contains(what)
            }
            (Outcome::Pass, Because::Passes) => true,
            _ => false,
        };
        assert!(
            met,
            "{}: at {eps:e} the withdrawn offer meets {because:?}: {below:?}",
            case.name
        );
    }
}

/// The band every case's first raise runs at.
fn design_band() -> Band {
    geom_core::test_support::default_k_band(DESIGN_EPS)
}

/// Every refusal of `kind` that quotes a margin of its own, at `diag`'s
/// margin: an exhaustive match, so a new kind is a compile error here
/// until it is placed.
fn quoting(kind: BooleanErrorKind, diag: Indeterminate) -> Vec<BooleanError> {
    use geom_brep::recourse::{Classified, Refused};
    let zero = || Classified {
        margin: diag.margin,
        band: diag.band,
    };
    let refused = || {
        [
            Refused::Zero(zero()),
            Refused::Negative {
                margin: diag.margin,
            },
        ]
    };
    let (operand, face) = (Operand::A, crate::entity::FaceKey::default());
    match kind {
        BooleanErrorKind::Escalated => every_decision()
            .into_iter()
            .map(|decision| BooleanError::Escalated { decision, diag })
            .collect(),
        BooleanErrorKind::CurvedPierceEscalated => every_decision()
            .into_iter()
            .map(|decision| BooleanError::CurvedPierceEscalated {
                operand,
                face,
                edge: crate::entity::EdgeKey::default(),
                decision,
                diag,
            })
            .collect(),
        BooleanErrorKind::CoplanarNeighbours => vec![BooleanError::CoplanarNeighbours {
            operand,
            faces: [face, face],
            offset: diag,
        }],
        BooleanErrorKind::SpheresMeet => refused()
            .into_iter()
            .map(|verdict| BooleanError::SpheresMeet {
                operand,
                face,
                verdict,
            })
            .collect(),
        BooleanErrorKind::JoinPartnersTied => vec![BooleanError::JoinPartnersTied],
        BooleanErrorKind::JoinPairsTied => vec![BooleanError::JoinPairsTied],
        // Every regularity reading is a magnitude: a distance from a
        // singularity, a wedge, a sagitta. It refuses on no negative.
        BooleanErrorKind::JoinUndecided => [BooleanError::JoinUndecided(crate::JoinUndecided {
            vertex: crate::entity::VertexKey::default(),
            reading: crate::JoinReading::Regularity(diag),
        })]
        .into_iter()
        .filter(|e| quoted_margin(&e.render(geom_brep::recourse::Reading::Build)).is_some_and(|m| m >= 0.0))
        .collect(),
        BooleanErrorKind::CurvedSectorSideUnsupported => refused()
            .into_iter()
            .map(|verdict| BooleanError::CurvedSectorSideUnsupported { verdict })
            .collect(),
        BooleanErrorKind::DegenerateTorus => [
            geom_brep::TorusConvention::Tube,
            geom_brep::TorusConvention::Ring,
        ]
        .into_iter()
        .flat_map(|convention| {
                refused().map(|verdict| BooleanError::DegenerateTorus {
                    operand,
                    face,
                    convention,
                    verdict,
                })
            })
            .collect(),
        // Quote no margin: a frontier, a declaration refused, a kernel
        // invariant, or a range fault.
        BooleanErrorKind::Band
        | BooleanErrorKind::CurvedBooleanUnsupported
        | BooleanErrorKind::CurvedPierceUnsupported
        | BooleanErrorKind::JunctionEndUnread
        | BooleanErrorKind::CrossingAtConeApex
        | BooleanErrorKind::NormalAtConeApex
        | BooleanErrorKind::VertexPairAtConeApex
        | BooleanErrorKind::VertexNearConeAxis
        | BooleanErrorKind::ApexSection
        | BooleanErrorKind::NormalAtSplineCrease
        | BooleanErrorKind::PierceLeverUnread
        | BooleanErrorKind::EdgeCarrierUnsupported
        | BooleanErrorKind::SplineCrossingUnsettled
        | BooleanErrorKind::PointSplitCarrierUnsupported
        | BooleanErrorKind::GermEdgeCarrierUnsupported
        | BooleanErrorKind::ArcLoopContainmentUnsupported
        | BooleanErrorKind::PointInFaceRefused
        | BooleanErrorKind::CarryRefused
        | BooleanErrorKind::InsideOutOperand
        | BooleanErrorKind::NonMaximalFaces
        | BooleanErrorKind::NonFiniteSectorChord
        | BooleanErrorKind::UnderflowedSectorChord
        | BooleanErrorKind::TangencyUnsupported
        | BooleanErrorKind::RimCuspArmUnbuilt
        | BooleanErrorKind::RimOverlapArmUnbuilt
        | BooleanErrorKind::HeldPierceUnbuilt
        | BooleanErrorKind::InvalidInput
        | BooleanErrorKind::PairingMismatch
        | BooleanErrorKind::SharedVertexCrossings
        | BooleanErrorKind::PinchRaysInAFace
        | BooleanErrorKind::CrossingsAlongAContactLine
        | BooleanErrorKind::LineMaterialUnread
        | BooleanErrorKind::VertexReadTwice
        | BooleanErrorKind::PartnerAlongFace
        | BooleanErrorKind::TouchesItself
        | BooleanErrorKind::ToolSeatUnread
        | BooleanErrorKind::ToolFuseRefused
        | BooleanErrorKind::ClassificationInvariant
        | BooleanErrorKind::CurvedPairUnsupported
        | BooleanErrorKind::NurbsExtentUnsupported
        | BooleanErrorKind::FallbackExtentUnsupported
        | BooleanErrorKind::GermFrameUnsupported
        | BooleanErrorKind::GermSectionUnbuilt
        | BooleanErrorKind::GermSectionOpenConic
        | BooleanErrorKind::NodeUnbuilt
        | BooleanErrorKind::JoinDesync
        | BooleanErrorKind::Carve
        | BooleanErrorKind::LineageRow
        | BooleanErrorKind::SplitLineage
        | BooleanErrorKind::EdgeUndescribed
        | BooleanErrorKind::MixedSeam
        | BooleanErrorKind::JoinCarrierUnsupported
        | BooleanErrorKind::TornComponent
        | BooleanErrorKind::ShellWitnessExhausted
        | BooleanErrorKind::CoincidentShell
        | BooleanErrorKind::SeamOrientation
        | BooleanErrorKind::ZipCorrespondence
        | BooleanErrorKind::ResultInvalid
        | BooleanErrorKind::PoisonedCarrierDatum
        | BooleanErrorKind::UnrepresentableResult
        | BooleanErrorKind::NonManifoldResult
        // Nest another module's refusal, whose offers are that module's
        // to execute: this census does not reach them.
        | BooleanErrorKind::CrossingInsertion
        | BooleanErrorKind::Containment
        | BooleanErrorKind::Merge
        | BooleanErrorKind::Euler
        | BooleanErrorKind::OneRecordUncertified
        | BooleanErrorKind::Join
        | BooleanErrorKind::GraftRecertify
        | BooleanErrorKind::Pieces
        | BooleanErrorKind::Revert
        | BooleanErrorKind::EdgeInFace
        | BooleanErrorKind::SlitLineCrossed
        | BooleanErrorKind::SlitFaceGlued
        | BooleanErrorKind::CurvedFaceClosesAcrossSlit
        | BooleanErrorKind::CutOutlineUndecided
        | BooleanErrorKind::SlitFaceClosesMidSlit
        | BooleanErrorKind::LineWedges => Vec::new(),
    }
}

/// The keys and sides the Boolean's refusals render a valued tolerance
/// on: every kind that quotes a margin of its own ([`quoting`]), every
/// decision ([`every_decision`]) among them, at a point margin in band
/// and in the zero band on each side.
fn offering_arms() -> std::collections::BTreeSet<(String, bool)> {
    let band = design_band();
    let mut out = std::collections::BTreeSet::new();
    for kind in <BooleanErrorKind as strum::IntoEnumIterator>::iter() {
        for m in [D, -D, Z, -Z] {
            let diag = Indeterminate {
                margin: MarginDiag::value(m),
                band,
                // UNDECIDED-NAME: the cause every BooleanErrorKind is quoted on to read its offers
                predicate: Some("census"),
                terminal_sliver: false,
            };
            for err in quoting(kind, diag) {
                if test_utils::offer::offered_below(
                    &err.render(geom_brep::recourse::Reading::Build),
                )
                .is_some()
                {
                    out.insert((crate::test_support::offer_key(&err).0, m > 0.0));
                }
            }
        }
    }
    out
}

/// **The census**: every decision arm the table renders a valued
/// tolerance on has a case that executes it, here or in `sweep`, and
/// every case stands for such an arm.
#[test]
fn every_arm_that_offers_a_value_has_an_executed_case() {
    let offering = offering_arms();
    let mut executed: std::collections::BTreeSet<(String, bool)> = cases()
        .iter()
        .filter(|c| c.offer == Valued)
        .map(|c| (c.key.to_owned(), c.positive()))
        .collect();
    executed.extend(
        crate::test_support::OFFERS_EXECUTED_IN_SWEEP
            .iter()
            .map(|&(key, positive, _)| (key.to_owned(), positive)),
    );
    let missing: Vec<_> = offering.difference(&executed).collect();
    let stale: Vec<_> = executed.difference(&offering).collect();
    assert!(
        missing.is_empty() && stale.is_empty(),
        "offering arms with no executed case: {missing:?}\ncases standing for no offering arm: \
         {stale:?}"
    );
}

// ------------------------------------------------------------------
// The site census (the coincfr4 review's MY5).
// ------------------------------------------------------------------

/// **Every decision a Boolean site names, keyed per site**: each mention
/// of a `Coincide`, `BooleanDecision`, `LeverArm`, `SphereQuestion` or
/// `SelfCheck` variant in the Boolean's production code, and each
/// [`Parallelism`] reading passed, as its coincidence, by file and
/// enclosing function, with its count. The executed census above is keyed
/// per decision, so a site that raises one decision under another
/// decision's key (MY5: the declared-`Tangent` witness's `TangentLocus`
/// raised as `Rim`) keeps every case green; here it moves a row. A new
/// or moved site is a row to add here, and the per-site table of the PR
/// that adds it.
#[test]
fn every_site_names_the_decision_it_raises() {
    use test_utils::source::{code_only, rust_sources};
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/boolean");
    let mut got: std::collections::BTreeMap<(String, String, String), usize> = Default::default();
    for path in rust_sources(&dir) {
        let file = path
            .strip_prefix(&dir)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        if file == "refusal_routes.rs" || file == "offer_rows.rs" {
            continue;
        }
        let source = without_test_modules(&code_only(&std::fs::read_to_string(&path).unwrap()));
        let mut function = String::from("-");
        for line in source.lines() {
            if let Some(name) = top_level_fn(line) {
                function = name;
            }
            // A site that passes a parallelism reading raises its
            // coincidence: `sectors::parallel_same_as` names none of its own.
            if !line.trim_start().starts_with("use ") {
                for (name, reading) in PARALLEL_READINGS {
                    let passed = line
                        .match_indices(name)
                        .filter(|&(at, _)| {
                            let ident = |c: char| c.is_alphanumeric() || c == '_';
                            !line[..at].ends_with(ident)
                                && !line[at + name.len()..].starts_with(ident)
                        })
                        .count();
                    if passed > 0 {
                        *got.entry((
                            file.clone(),
                            function.clone(),
                            format!("Coincide::{:?}", reading.coincide),
                        ))
                        .or_default() += passed;
                    }
                }
            }
            for (at, _) in line.match_indices("::") {
                let head = &line[..at];
                let ty = head
                    .rsplit(|c: char| !(c.is_alphanumeric() || c == '_'))
                    .next()
                    .unwrap_or("");
                if !SITE_TYPES.contains(&ty) {
                    continue;
                }
                let variant: String = line[at + 2..]
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                *got.entry((file.clone(), function.clone(), format!("{ty}::{variant}")))
                    .or_default() += 1;
            }
        }
    }
    let want: std::collections::BTreeMap<(String, String, String), usize> = SITES
        .iter()
        .map(|&(f, func, d, n)| ((f.to_owned(), func.to_owned(), d.to_owned()), n))
        .collect();
    let moved: Vec<String> = got
        .iter()
        .filter(|(k, n)| want.get(*k) != Some(n))
        .map(|((f, func, d), n)| format!("(\"{f}\", \"{func}\", \"{d}\", {n}),"))
        .chain(
            want.iter()
                .filter(|(k, _)| !got.contains_key(*k))
                .map(|((f, func, d), n)| format!("gone: ({f}, {func}, {d}, {n})")),
        )
        .collect();
    assert!(
        moved.is_empty(),
        "sites whose decision moved:\n{}",
        moved.join("\n")
    );
}

/// The [`Parallelism`] readings by the names a site passes them under.
const PARALLEL_READINGS: [(&str, Parallelism); 2] = [
    ("BOUNDS_PARALLEL", BOUNDS_PARALLEL),
    ("RAY_COLLINEAR", RAY_COLLINEAR),
];

/// **The census sees every parallelism reading**: each of
/// [`PARALLELISMS`] is named in [`PARALLEL_READINGS`], so a site that
/// passes one is credited with its coincidence.
#[test]
fn the_census_names_every_parallelism_reading() {
    for reading in PARALLELISMS {
        assert!(
            PARALLEL_READINGS
                .iter()
                .any(|(_, named)| named.predicate == reading.predicate),
            "{reading:?} is passed under no name the census reads"
        );
    }
}

/// The decision types a site names.
const SITE_TYPES: &[&str] = &[
    "Coincide",
    "BooleanDecision",
    "LeverArm",
    "SphereQuestion",
    "SelfCheck",
];

/// `code` (a [`test_utils::source::code_only`] view) with every
/// `#[cfg(test)]` module's body removed.
fn without_test_modules(code: &str) -> String {
    use test_utils::source::balanced_end;
    let mut out = String::new();
    let mut from = 0;
    while let Some(at) = code[from..].find("#[cfg(test)]").map(|i| from + i) {
        // Past the attribute and any after it, to the item.
        let mut item = at;
        while code[item..].trim_start().starts_with("#[") {
            let open = item + code[item..].find('[').unwrap();
            item = balanced_end(code, open).unwrap() + 1;
        }
        let head = code[item..].trim_start();
        let head = head
            .strip_prefix("pub(crate) ")
            .or_else(|| head.strip_prefix("pub "))
            .unwrap_or(head);
        let body = head
            .strip_prefix("mod ")
            .and_then(|rest| {
                let name_end = rest.find(|c: char| !(c.is_alphanumeric() || c == '_'))?;
                rest[name_end..].trim_start().starts_with('{').then_some(())
            })
            .and_then(|()| code[item..].find('{').map(|i| item + i));
        match body.and_then(|open| balanced_end(code, open)) {
            Some(close) => {
                out.push_str(&code[from..at]);
                from = close + 1;
            }
            None => {
                out.push_str(&code[from..item]);
                from = item;
            }
        }
    }
    out.push_str(&code[from..]);
    out
}

/// The name of a function `line` opens at the top level or in an `impl`
/// (indented at most four spaces).
fn top_level_fn(line: &str) -> Option<String> {
    let body = line.trim_start();
    if line.len() - body.len() > 4 {
        return None;
    }
    let mut rest = body;
    if let Some(scoped) = rest.strip_prefix("pub(") {
        rest = scoped.split_once(") ").map_or(rest, |(_, after)| after);
    }
    for prefix in ["pub ", "const "] {
        rest = rest.strip_prefix(prefix).unwrap_or(rest);
    }
    let rest = rest.strip_prefix("fn ")?;
    Some(
        rest.chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_')
            .collect(),
    )
}

/// The per-site table, as the census reads it: `(file, function,
/// decision, mentions)`.
const SITES: &[(&str, &str, &str, usize)] = &[
    (
        "carrier_cross.rs",
        "meeting",
        "BooleanDecision::BoundaryMeeting",
        1,
    ),
    (
        "carrier_cross.rs",
        "meeting",
        "BooleanDecision::CurveMeeting",
        1,
    ),
    (
        "carrier_cross.rs",
        "escalated",
        "BooleanDecision::Crossing",
        1,
    ),
    (
        "carrier_ladder_rows.rs",
        "a_torus_off_its_ring_ends_in_its_halfs_lever_at_the_boolean",
        "BooleanDecision::Torus",
        1,
    ),
    (
        "factored_crossing.rs",
        "factored_crossing",
        "BooleanDecision::Coincidence",
        1,
    ),
    (
        "factored_crossing.rs",
        "factored_crossing",
        "Coincide::EdgeOnCurvedFace",
        2,
    ),
    (
        "factored_crossing.rs",
        "lying_in_bisector",
        "BooleanDecision::Coincidence",
        1,
    ),
    (
        "factored_crossing.rs",
        "lying_in_bisector",
        "Coincide::EdgeOnCurvedFace",
        2,
    ),
    (
        "factored_crossing.rs",
        "lying_in_bisector",
        "Coincide::VertexOnCurvedFace",
        1,
    ),
    (
        "factored_crossing.rs",
        "passes",
        "BooleanDecision::Coincidence",
        1,
    ),
    (
        "factored_crossing.rs",
        "passes",
        "Coincide::EdgeOnCurvedFace",
        1,
    ),
    (
        "factored_crossing.rs",
        "plane_reads",
        "BooleanDecision::VertexOnVertex",
        1,
    ),
    (
        "factored_crossing.rs",
        "factored_crossing",
        "Coincide::VertexOnCurvedFace",
        1,
    ),
    (
        "factored_crossing.rs",
        "on_face",
        "Coincide::VertexOnCurvedFace",
        1,
    ),
    (
        "factored_crossing.rs",
        "passes",
        "BooleanDecision::VertexOnVertex",
        1,
    ),
    (
        "factored_crossing.rs",
        "node_landing",
        "BooleanDecision::Containment",
        1,
    ),
    ("fan.rs", "face_side_code", "Coincide::Sectors", 1),
    ("fan.rs", "fan_within_signs", "Coincide::Sectors", 1),
    ("fan.rs", "fans_overlap", "Coincide::Sectors", 1),
    ("fan.rs", "fan_meeting", "Coincide::Sectors", 1),
    ("fan.rs", "meeting", "Coincide::CornerCrossing", 1),
    ("fan.rs", "meeting", "Coincide::Sectors", 1),
    ("fan.rs", "unglued_parallel", "Coincide::CornerCrossing", 1),
    ("fan.rs", "nappe_classes", "Coincide::Sectors", 1),
    ("fan.rs", "one_cone", "Coincide::Sectors", 1),
    ("fan.rs", "plane_fan", "Coincide::Sectors", 1),
    ("fate.rs", "contained", "BooleanDecision::Containment", 1),
    ("fate.rs", "corner_refused", "Coincide::Sectors", 1),
    (
        "fate.rs",
        "ring_winding",
        "BooleanDecision::CutRingWinding",
        1,
    ),
    ("glue.rs", "distinct", "Coincide::Rim", 1),
    ("insert.rs", "beside_order", "Coincide::Sectors", 1),
    ("insert.rs", "germ_dir", "BooleanDecision::SelfCheck", 1),
    ("insert.rs", "germ_dir", "SelfCheck::GermLine", 1),
    ("insert.rs", "record_germ_dir", "Coincide::TangentLocus", 2),
    ("insert.rs", "walk_faces_first", "Coincide::Sectors", 1),
    ("insert.rs", "walks_after", "Coincide::Sectors", 1),
    (
        "join.rs",
        "section_unbuilt",
        "BooleanDecision::CylinderAxes",
        1,
    ),
    ("join.rs", "cone_apex_plane", "Coincide::Section", 1),
    ("join.rs", "section_unbuilt", "BooleanDecision::Radius", 1),
    (
        "join.rs",
        "section_undecided",
        "BooleanDecision::Coincidence",
        1,
    ),
    ("join.rs", "section_undecided", "Coincide::Section", 1),
    ("join.rs", "join_escalate", "Coincide::Join", 1),
    ("join.rs", "of_join", "BooleanDecision::EdgeOnFaces", 1),
    (
        "join.rs",
        "ring_winding_order",
        "BooleanDecision::SelfCheck",
        1,
    ),
    ("join.rs", "ring_winding_order", "SelfCheck::RingWinding", 1),
    (
        "join.rs",
        "rotational_sense",
        "BooleanDecision::SelfCheck",
        1,
    ),
    ("join.rs", "rotational_sense", "SelfCheck::ArcFacing", 1),
    ("join.rs", "section", "BooleanDecision::Coincidence", 1),
    ("join.rs", "section", "Coincide::Section", 1),
    ("join.rs", "section_refusal", "BooleanDecision::Torus", 1),
    ("join.rs", "segment_arm", "Coincide::Section", 1),
    ("join.rs", "stands_on", "Coincide::Sectors", 1),
    ("mod.rs", "coincidence", "BooleanDecision::Coincidence", 1),
    ("mod.rs", "unglued_corner", "Coincide::CornerBound", 1),
    ("mod.rs", "torus_refusal_at", "BooleanDecision::Torus", 1),
    ("mod.rs", "rim_unread", "Coincide::Rim", 1),
    (
        "mod.rs",
        "decision_words",
        "BooleanDecision::CONTAINMENT_UNNAMED",
        1,
    ),
    (
        "mod.rs",
        "decision_words",
        "BooleanDecision::PierceOnFace",
        1,
    ),
    ("mod.rs", "decision_words", "BooleanDecision::LineWedges", 1),
    (
        "mod.rs",
        "decision_words",
        "BooleanDecision::PartingOrder",
        1,
    ),
    (
        "mod.rs",
        "decision_words",
        "BooleanDecision::LineSpanPrecision",
        1,
    ),
    ("mod.rs", "decision_words", "Coincide::EdgeOnCurvedFace", 2),
    ("mod.rs", "decision_words", "Coincide::EdgeOnPlane", 3),
    (
        "mod.rs",
        "decision_words",
        "Coincide::VertexOnCurvedFace",
        1,
    ),
    ("mod.rs", "decision_words", "Coincide::Sectors", 1),
    ("mod.rs", "decision_words", "Coincide::VertexOnFace", 1),
    ("mod.rs", "decision_words", "Coincide::VertexOnSection", 1),
    ("mod.rs", "of_lever_rung", "BooleanDecision::of_lever", 1),
    (
        "mod.rs",
        "of_pierced_normal",
        "BooleanDecision::of_normal",
        1,
    ),
    (
        "mod.rs",
        "plane_identity",
        "BooleanDecision::of_plane_rung",
        1,
    ),
    ("mod.rs", "route_rim", "Coincide::Rim", 1),
    (
        "mod.rs",
        "locus_through_both_faces",
        "Coincide::TangentLocus",
        1,
    ),
    ("mod.rs", "verify_distinct", "Coincide::Contact", 1),
    ("mod.rs", "verify_distinct", "LeverArm::TangentLocus", 1),
    ("mod.rs", "verify_distinct", "Coincide::Rim", 1),
    ("mod.rs", "verify_distinct", "Coincide::TangentLocus", 1),
    ("ops.rs", "apply_cut_ins", "BooleanDecision::Sphere", 1),
    ("ops.rs", "apply_cut_ins", "SphereQuestion::CutIn", 1),
    ("ops.rs", "sphere_pair_cut", "BooleanDecision::Sphere", 1),
    ("ops.rs", "sphere_pair_cut", "SphereQuestion::CutIn", 1),
    (
        "ops.rs",
        "plane_cut_of_sphere",
        "BooleanDecision::Sphere",
        1,
    ),
    (
        "ops.rs",
        "plane_cut_of_sphere",
        "SphereQuestion::AgainstPlane",
        1,
    ),
    (
        "ops/interior_cuts.rs",
        "closing_meridians",
        "BooleanDecision::Sphere",
        1,
    ),
    (
        "ops/interior_cuts.rs",
        "closing_meridians",
        "SphereQuestion::CutIn",
        1,
    ),
    (
        "ops/interior_cuts.rs",
        "loop_cut_in",
        "BooleanDecision::Sphere",
        1,
    ),
    (
        "ops/interior_cuts.rs",
        "loop_cut_in",
        "SphereQuestion::CutIn",
        1,
    ),
    ("ops.rs", "of_describe", "BooleanDecision::EdgeOnFaces", 1),
    (
        "ops.rs",
        "collinear_escalated",
        "BooleanDecision::LineEdges",
        1,
    ),
    (
        "ops.rs",
        "collinear_escalated",
        "BooleanDecision::LineSpanPrecision",
        1,
    ),
    (
        "ops.rs",
        "coincident_wedges_disjoint",
        "BooleanDecision::LineWedges",
        1,
    ),
    ("ops.rs", "seam_refusal", "BooleanDecision::SeamJet", 1),
    ("ops.rs", "seam_refusal", "LeverArm::Seam", 1),
    ("ops.rs", "sphere_extent_scan", "BooleanDecision::Sphere", 1),
    (
        "ops.rs",
        "sphere_extent_scan",
        "SphereQuestion::AgainstPlane",
        1,
    ),
    ("ops.rs", "sphere_extent_scan", "SphereQuestion::Apart", 1),
    ("ops.rs", "sphere_extent_scan", "SphereQuestion::Nested", 1),
    (
        "ops.rs",
        "vertices_meet",
        "BooleanDecision::VertexOnVertex",
        1,
    ),
    ("ops.rs", "piece_reads", "BooleanDecision::Containment", 1),
    (
        "planar_lane_rows.rs",
        "two_roots_within_the_band_of_each_other_on_the_face_refuse",
        "BooleanDecision::of_plane_coincidence",
        1,
    ),
    ("recl.rs", "recl_edges", "Coincide::EdgeOnEdge", 2),
    ("recl.rs", "recl_sectors", "Coincide::TangentSide", 1),
    (
        "recl.rs",
        "resolve_edge_edge",
        "Coincide::CurvedFlankSense",
        1,
    ),
    ("recl.rs", "resolve_edge_edge", "Coincide::FlankSense", 1),
    ("recl.rs", "resolve_edge_edge", "Coincide::SectorSide", 1),
    ("recl.rs", "resolve_edge_edge", "Coincide::Sectors", 1),
    ("recl.rs", "resolve_edge_edge", "Coincide::TangentSide", 1),
    ("recl.rs", "resolve_edge_sector", "Coincide::TangentSide", 1),
    (
        "reduce.rs",
        "arc_chain_reaches",
        "Coincide::EdgeOnCurvedFace",
        1,
    ),
    (
        "reduce.rs",
        "curved_face_arm",
        "Coincide::ArcOnCoveredFace",
        1,
    ),
    (
        "reduce.rs",
        "curved_face_arm",
        "Coincide::VertexOnCoveredFace",
        3,
    ),
    (
        "reduce.rs",
        "curved_face_arm",
        "Coincide::VertexOnCurvedFace",
        3,
    ),
    (
        "face_reading.rs",
        "ball_off_face",
        "BooleanDecision::Containment",
        1,
    ),
    (
        "face_reading.rs",
        "face_crossings",
        "BooleanDecision::Crossing",
        1,
    ),
    (
        "reduce.rs",
        "crossing_decision",
        "BooleanDecision::ArcConeRoots",
        1,
    ),
    (
        "reduce.rs",
        "crossing_decision",
        "BooleanDecision::ArcCylinderRoots",
        1,
    ),
    (
        "reduce.rs",
        "crossing_decision",
        "BooleanDecision::ArcSphereRoots",
        1,
    ),
    (
        "reduce.rs",
        "crossing_decision",
        "BooleanDecision::ArcTorusRoots",
        1,
    ),
    (
        "reduce.rs",
        "crossing_decision",
        "BooleanDecision::ConeRoots",
        1,
    ),
    (
        "reduce.rs",
        "crossing_decision",
        "BooleanDecision::SphereRoots",
        1,
    ),
    (
        "reduce.rs",
        "crossing_decision",
        "BooleanDecision::TorusRoots",
        1,
    ),
    (
        "reduce.rs",
        "crossing_decision",
        "BooleanDecision::WallRoots",
        1,
    ),
    ("reduce.rs", "esc", "BooleanDecision::Containment", 1),
    ("reduce.rs", "interior", "BooleanDecision::CurveMeeting", 1),
    (
        "reduce.rs",
        "junction_end_window",
        "BooleanDecision::JunctionEndOrder",
        1,
    ),
    (
        "reduce.rs",
        "junction_end_window",
        "BooleanDecision::JunctionEndSide",
        1,
    ),
    (
        "reduce.rs",
        "junction_window",
        "BooleanDecision::JunctionEndOnRim",
        1,
    ),
    ("reduce.rs", "lying_on", "BooleanDecision::CurveMeeting", 1),
    ("reduce.rs", "plane_refusal", "BooleanDecision::Crossing", 2),
    (
        "reduce.rs",
        "sweep_direction",
        "BooleanDecision::of_plane_coincidence",
        1,
    ),
    (
        "reduce.rs",
        "twin_edge",
        "BooleanDecision::VertexOnVertex",
        1,
    ),
    (
        "reduce.rs",
        "split_other_at_point",
        "BooleanDecision::SplitPointOnCircle",
        1,
    ),
    ("reduce.rs", "sweep_direction", "Coincide::EdgeOnPlane", 1),
    (
        "reduce.rs",
        "vertex_on_curved_face_at",
        "BooleanDecision::VertexOnVertex",
        1,
    ),
    (
        "reduce.rs",
        "cone_nappe",
        "BooleanDecision::CONTAINMENT_UNNAMED",
        1,
    ),
    (
        "reduce.rs",
        "landing_held",
        "BooleanDecision::Containment",
        1,
    ),
    ("reduce.rs", "sheets_part", "Coincide::Sectors", 1),
    ("reduce.rs", "vertex_refusal", "Coincide::SectorSide", 1),
    ("reduce.rs", "vertex_refusal", "Coincide::VertexOnFace", 1),
    (
        "reduce.rs",
        "vertex_refusal",
        "Coincide::VertexOnSection",
        1,
    ),
    (
        "reduce.rs",
        "span_verdict",
        "BooleanDecision::ArcConeRoots",
        1,
    ),
    ("reduce.rs", "span_verdict", "BooleanDecision::ConeRoots", 1),
    (
        "reduce.rs",
        "spline_plane_crossings",
        "BooleanDecision::Crossing",
        1,
    ),
    (
        "reduce.rs",
        "spline_wall_event",
        "BooleanDecision::Crossing",
        1,
    ),
    (
        "reduce.rs",
        "spline_wall_event",
        "BooleanDecision::ConeRoots",
        1,
    ),
    (
        "reduce.rs",
        "spline_wall_event",
        "Coincide::VertexOnCoveredFace",
        1,
    ),
    (
        "reduce.rs",
        "spline_wall_event",
        "Coincide::VertexOnCurvedFace",
        1,
    ),
    (
        "reduce.rs",
        "spline_interior",
        "BooleanDecision::Crossing",
        1,
    ),
    (
        "sectors.rs",
        "read_refusal",
        "BooleanDecision::ConicBend",
        1,
    ),
    (
        "sectors.rs",
        "bisector_zero_refusal",
        "BooleanDecision::BisectorSide",
        1,
    ),
    ("sectors.rs", "star_fault", "Coincide::Sectors", 1),
    (
        "sectors.rs",
        "order_fault",
        "BooleanDecision::DirectionSense",
        1,
    ),
    ("sectors.rs", "order_fault", "Coincide::Sectors", 1),
    ("sectors.rs", "sector_fault", "BooleanDecision::Corner", 1),
    ("sectors.rs", "coincident_run", "Coincide::Sectors", 1),
    ("sectors.rs", "crescent", "Coincide::Sectors", 3),
    (
        "sectors.rs",
        "direction_sense",
        "BooleanDecision::DirectionSense",
        1,
    ),
    ("sectors.rs", "on_planar_face", "Coincide::EdgeOnPlane", 1),
    (
        "sectors.rs",
        "bound_refusal",
        "BooleanDecision::PierceCurvature",
        1,
    ),
    ("sectors.rs", "read_refusal", "Coincide::SectorSide", 1),
    ("sectors.rs", "read_refusal", "LeverArm::SectorCurving", 1),
    ("sectors.rs", "read_refusal", "LeverArm::SectorSide", 1),
    ("sectors.rs", "runs_into", "Coincide::Sectors", 2),
    ("sectors.rs", "first_order_overlap", "Coincide::Sectors", 1),
    ("sectors.rs", "junction_bound_side", "Coincide::Rim", 1),
    ("sectors.rs", "junction_lump", "Coincide::Rim", 1),
    ("sectors.rs", "tangent_lump", "Coincide::TangentLocus", 1),
    ("sectors.rs", "tangent_lump", "Coincide::TangentSide", 1),
    (
        "sectors.rs",
        "tangent_relative_side",
        "LeverArm::SectorCurving",
        1,
    ),
    ("sectors.rs", "within_half_turn", "Coincide::Sectors", 1),
    ("sectors.rs", "within_signs", "Coincide::Sectors", 1),
    (
        "slit.rs",
        "crossing_escalated",
        "BooleanDecision::Crossing",
        1,
    ),
    (
        "slit.rs",
        "conic_or_line_on",
        "Coincide::EdgeOnCurvedFace",
        2,
    ),
    ("slit.rs", "conic_or_line_on", "Coincide::EdgeOnPlane", 2),
    ("slit.rs", "coplanar_wall_inside", "Coincide::Sectors", 1),
    (
        "slit.rs",
        "parting_order",
        "BooleanDecision::PartingOrder",
        1,
    ),
    ("slit.rs", "pole_beyond", "BooleanDecision::Sphere", 1),
    ("slit.rs", "pole_beyond", "SphereQuestion::CutIn", 1),
    (
        "slit.rs",
        "spiric_on_curved",
        "Coincide::EdgeOnCurvedFace",
        1,
    ),
    ("slit.rs", "spline_floor", "BooleanDecision::Containment", 1),
    ("slit.rs", "spline_floor", "BooleanDecision::of_normal", 1),
    (
        "slit.rs",
        "villarceau_certificate",
        "Coincide::EdgeOnCurvedFace",
        1,
    ),
    ("slit.rs", "walls_inside", "BooleanDecision::of_normal", 1),
    ("slit.rs", "walls_inside", "Coincide::Sectors", 1),
    (
        "standing_rows.rs",
        "each_class_and_each_delegate_reads_as_its_doc_states",
        "Coincide::Sectors",
        1,
    ),
    (
        "torus_frame_rows.rs",
        "a_torus_off_its_ring_is_refused_as_the_pierce_refuses_it",
        "BooleanDecision::Torus",
        1,
    ),
    (
        "vtxfac.rs",
        "read_vertex_on_face",
        "BooleanDecision::ConicBend",
        1,
    ),
    ("vtxfac.rs", "bend_refusal", "BooleanDecision::ConicBend", 1),
    (
        "vtxfac.rs",
        "read_vertex_on_face",
        "Coincide::TangentSide",
        2,
    ),
    (
        "vtxfac.rs",
        "held_reads",
        "BooleanDecision::PierceCurvature",
        1,
    ),
    ("vtxfac.rs", "held_reads", "Coincide::Sectors", 1),
    ("vtxfac.rs", "held_reads", "Coincide::VertexOnFace", 1),
    (
        "vtxfac.rs",
        "faces_holding_pierce",
        "BooleanDecision::VertexOnVertex",
        1,
    ),
    ("vtxfac.rs", "germ_order", "Coincide::Sectors", 1),
    ("node.rs", "wall_sense", "Coincide::Sectors", 1),
    (
        "node.rs",
        "bisector_datum",
        "Coincide::VertexOnCurvedFace",
        1,
    ),
    ("vtxfac.rs", "pierce_germ_dir", "Coincide::Sectors", 1),
    ("vtxfac.rs", "pierce_apex_germ", "Coincide::Sectors", 1),
    (
        "vtxfac.rs",
        "ring_groups",
        "BooleanDecision::VertexOnVertex",
        1,
    ),
    ("vtxfac.rs", "read_site", "Coincide::Sectors", 1),
    ("vtxfac.rs", "mint_node", "Coincide::Sectors", 1),
    ("vtxfac.rs", "ring_struts", "Coincide::Sectors", 1),
    (
        "zip.rs",
        "one_vertex_sense",
        "BooleanDecision::SelfCheck",
        1,
    ),
    ("zip.rs", "one_vertex_sense", "SelfCheck::SeamSense", 1),
];

// ------------------------------------------------------------------
// The levers the withdrawn arms name, executed (the coincfr4 review's
// MINOR-2 and C3).
// ------------------------------------------------------------------

/// Declares the lever rows: one `#[ignore]`d child each, run at
/// [`DESIGN_EPS`] by [`every_withdrawn_arms_lever_passes_or_it_ends_as_its_frontier`],
/// with the outcome it must have (`None`: it passes).
macro_rules! lever_rows {
    ($($name:ident: $want:expr => $raise:expr;)*) => {
        $(
            #[test]
            #[ignore = "a child row: every_withdrawn_arms_lever_passes_or_it_ends_as_its_frontier runs it"]
            fn $name() {
                report(stringify!($name), &outcome($raise));
            }
        )*
        const LEVER_ROWS: &[(&str, Option<&str>)] = &[$((stringify!($name), $want)),*];
    };
}

lever_rows! {
    // `CurvedFlankSense`: the faces along the edge reshaped to planes that
    // only touch there, at a clear arm.
    curved_flank_reshaped_to_touching_planes: None => planar_flank_membership_at(true, false, 1e-3);
    // `VertexOnCoveredFace` and `ArcOnCoveredFace`: the vertex on the
    // face the door glued it to touch (the arc's ends with it) passes. A
    // wall moved clear of it is a pair the door does not glue, so no
    // covered arm reads it.
    covered_vertex_on_its_glued_face: None => arc_on_its_glued_wall();
    // `FlankSense`, overlapping and undeclared: lengthened, the sense
    // decides and the coplanar pair, which no glue door glued here,
    // refuses next on its own sector, whose own story is the
    // declaration, which passes.
    overlapping_flanks_lengthened: Some("Coincidence(CornerBound)") =>
        planar_flank_membership_at(false, false, 1e-3);
    overlapping_flanks_lengthened_declared_rest: None =>
        planar_flank_membership_at(false, true, 1e-3);
    touching_flanks_lengthened: None => planar_flank_membership_at(true, false, 1e-3);
    // `VertexOnFace`: the vertices moved clearly off the face.
    vertex_moved_clearly_above_a_face: None => block_on_a_block(1.0 + 1e-3);
    vertex_moved_clearly_into_a_face: None => block_on_a_block(1.0 - 1e-3);
}

/// **Every lever a withdrawn arm names passes, or the arm ends as its
/// frontier**: each row moves the parts as a withdrawn arm's lever says
/// and runs at [`DESIGN_EPS`]; it passes, or refuses on the decision its
/// row names, which is the frontier or the next decision's own story.
#[test]
fn every_withdrawn_arms_lever_passes_or_it_ends_as_its_frontier() {
    let module = module_path!()
        .split_once("::")
        .map_or(module_path!(), |(_, m)| m);
    for &(name, want) in LEVER_ROWS {
        let got = run(&format!("{module}::{name}"), DESIGN_EPS);
        let met = match (&got, want) {
            (Outcome::Pass, None) => true,
            (Outcome::Refused { key, defect, .. }, Some(want)) => key == want && !defect,
            _ => false,
        };
        assert!(met, "{name}: wants {want:?}: {got:?}");
    }
}

// ------------------------------------------------------------------
// The harness's own rule, on synthetic children.
// ------------------------------------------------------------------

mod harness {
    use geom_core::Tol;
    use test_utils::offer::{Executed, Outcome, Story, Verdict, execute, judge_laters, report};

    /// The tolerance a synthetic child runs at, as the process
    /// committed it.
    fn eps() -> f64 {
        Tol::witness().eps()
    }

    /// A refusal of `key` offering `below` (none where `None`), its text
    /// `menu` appended.
    fn refused(key: &str, below: Option<f64>, menu: &str) -> Outcome {
        Outcome::Refused {
            key: key.into(),
            defect: false,
            text: below.map_or_else(
                || format!("x is undecided. Recourse: move it{menu}"),
                |v| {
                    format!(
                        "x is undecided. Recourse: move it, or tighten the tolerance below {v:e} m"
                    )
                },
            ),
        }
    }

    /// Declares synthetic child rows: each reports what its closure makes
    /// of the tolerance it runs at.
    macro_rules! synthetic {
        ($($name:ident => $at:expr;)*) => {
            $(
                #[test]
                #[ignore = "a child row: execute_tells_each_offer_by_the_rule runs it"]
                fn $name() {
                    let at: fn(f64) -> Outcome = $at;
                    report(stringify!($name), &at(eps()));
                }
            )*
        };
    }

    synthetic! {
        // Passes below its offer.
        synthetic_t1 => |e| if e > 6e-10 { refused("K", Some(5e-10), "") } else { Outcome::Pass };
        // Its own decision refuses below its offer.
        synthetic_f1 => |e| refused("K", Some(e / 2.0), "");
        // A defect below its offer.
        synthetic_f2 => |e| if e > 6e-10 {
            refused("K", Some(5e-10), "")
        } else {
            Outcome::Refused { key: "D".into(), defect: true, text: "defect".into() }
        };
        // A different decision below its offer, which no tolerance passes.
        synthetic_f3 => |e| if e > 6e-10 {
            refused("K", Some(5e-10), "")
        } else {
            refused("Frontier", None, "")
        };
        // A different decision below its offer, offering no value but an
        // unvalued menu, and a pass a decade down.
        synthetic_t2_menu => |e| if e > 6e-10 {
            refused("K", Some(5e-10), "")
        } else if e > 1e-10 {
            refused("Other", None, ", or lower the tolerance")
        } else {
            Outcome::Pass
        };
        // A different decision below its offer whose own offer is false.
        synthetic_t2_false_later => |e| if e > 6e-10 {
            refused("K", Some(5e-10), "")
        } else if e > 3e-10 {
            refused("L", Some(e), "")
        } else if e > 1e-11 {
            refused("M", None, "")
        } else {
            Outcome::Pass
        };
    }

    /// **`execute` tells each offer by the rule** (the module docs), on
    /// synthetic children whose outcomes are fixed functions of the
    /// tolerance: T1; F1, F2 and F3 refused; T2 with each later story
    /// recorded, and `judge_laters` asking an owner for an untrue one.
    #[test]
    fn execute_tells_each_offer_by_the_rule() {
        let module = module_path!()
            .split_once("::")
            .map_or(module_path!(), |(_, m)| m);
        let row = |name: &str| format!("{module}::{name}");
        let same = |a: &str, b: &str| a == b;
        assert!(matches!(
            execute(&row("synthetic_t1"), "K", same),
            Ok(Executed {
                verdict: Verdict::T1,
                ..
            })
        ));
        for (name, why) in [
            ("synthetic_f1", "F1"),
            ("synthetic_f2", "F2"),
            ("synthetic_f3", "F3"),
        ] {
            let got = execute(&row(name), "K", same);
            assert!(
                got.as_ref().is_err_and(|e| e.contains(why)),
                "{name}: {got:?}"
            );
        }
        let Ok(Executed {
            verdict: Verdict::T2 { laters },
            ..
        }) = execute(&row("synthetic_t2_menu"), "K", same)
        else {
            panic!("a different decision, then a pass");
        };
        assert_eq!(
            laters
                .iter()
                .map(|l| (l.key.as_str(), l.story))
                .collect::<Vec<_>>(),
            [("Other", Story::NoValue)]
        );
        let menu = "lower the tolerance";
        assert!(judge_laters(&laters, menu, &[]).is_err());
        assert_eq!(
            judge_laters(&laters, menu, &[("Other", "work/row.md")]),
            Ok(vec![("Other".to_owned(), "work/row.md")])
        );
        let Ok(Executed {
            verdict: Verdict::T2 { laters },
            ..
        }) = execute(&row("synthetic_t2_false_later"), "K", same)
        else {
            panic!("a different decision, then a pass");
        };
        assert_eq!(
            laters
                .iter()
                .map(|l| (l.key.as_str(), l.story))
                .collect::<Vec<_>>(),
            [("L", Story::FalseOffer), ("M", Story::NoValue)]
        );
        assert!(judge_laters(&laters, menu, &[]).is_err());
    }
}
