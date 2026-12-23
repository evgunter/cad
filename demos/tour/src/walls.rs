//! The shared **wall probe**: a frontier, run live.
//!
//! A scene's "wall" is a shape the model WANTED and the kernel would
//! not state. The rule (lily, `curvedcut::walls`) is that a
//! wall is never a comment: it is ATTEMPTED for real, every run, and
//! pinned by its own typed refusal — so a findings list cannot quietly
//! rot behind a frontier that moved.
//!
//! `lily::wall` is a one-line wrapper over [`wall`] that supplies its
//! scene name.
//!
//! A curved demo join (a boolean a person authors on everyday curved
//! parts) is probed by [`join_wall`] instead, which also names the
//! tracker rows the join stops at today ([`CURVED_JOIN_STOPS`]). Those
//! rows are the umbrella row's `blocked_on`, checked here, so a probe
//! re-pinned onto a new stop cannot leave the umbrella naming the old
//! one, and the tracker's band rule reaches the new stop.

/// Runs one wall probe. Three outcomes, and only one of them is
/// silent:
///
/// - the pinned refusal → narrate it, the findings-list entry holds;
/// - a DIFFERENT refusal → panic: the frontier moved underneath the
///   probe, and the findings list would quietly describe the wrong
///   thing;
/// - success → panic: the wall is gone, so the probe and its
///   findings entry must be retired (`retire` says what to do with
///   the scene once it is).
pub fn wall<T, E: core::fmt::Debug>(
    scene: &str,
    n: u32,
    what: &str,
    outcome: Result<T, E>,
    pinned: impl FnOnce(&E) -> bool,
    retire: &str,
) {
    probe(scene, n, what, outcome, pinned, retire, "");
}

/// Runs one **curved demo join's** wall probe: [`wall`], for a wall
/// with an entry in [`CURVED_JOIN_STOPS`]. The probe names the tracker
/// rows its pinned refusal waits on, and a wall that moves or retires
/// says that its entry, and the umbrella row's `blocked_on`, move with it.
///
/// # Panics
///
/// As [`wall`] does, and when `(scene, n)` has no entry in
/// [`CURVED_JOIN_STOPS`].
pub fn join_wall<T, E: core::fmt::Debug>(
    scene: &str,
    n: u32,
    what: &str,
    outcome: Result<T, E>,
    pinned: impl FnOnce(&E) -> bool,
    retire: &str,
) {
    let stop = CURVED_JOIN_STOPS
        .iter()
        .find(|s| s.scene == scene && s.wall == n)
        .unwrap_or_else(|| {
            panic!(
                "{scene} wall {n} ({what}) is a curved demo join with no entry in \
                 walls::CURVED_JOIN_STOPS: add it, and add its rows to {UMBRELLA}'s blocked_on"
            )
        });
    let note = format!(
        " It stops at {:?} (walls::CURVED_JOIN_STOPS): re-derive that entry, and \
         {UMBRELLA}'s table row and blocked_on, with the probe.",
        stop.rows
    );
    probe(scene, n, what, outcome, pinned, retire, &note);
}

fn probe<T, E: core::fmt::Debug>(
    scene: &str,
    n: u32,
    what: &str,
    outcome: Result<T, E>,
    pinned: impl FnOnce(&E) -> bool,
    retire: &str,
    note: &str,
) {
    match outcome {
        Err(e) if pinned(&e) => println!("   wall {n} — {what}: REFUSED TYPED, {e:?}"),
        Err(e) => panic!(
            "wall {n} ({what}) still refuses, but NOT with the refusal it pins \
             ({e:?}) — the wall MOVED. Re-derive this probe AND its findings-list \
             entry before trusting either.{note}"
        ),
        Ok(_) => panic!(
            "wall {n} ({what}) NO LONGER REFUSES — the {scene} can now say this. \
             Retire the probe and {retire}.{note}"
        ),
    }
}

/// The tracker row that keeps every curved demo join's stop in one
/// place, and whose `blocked_on` is the set of those stops.
pub const UMBRELLA: &str = "work/splice/curved-demo-joins-build.md";

/// One curved demo join's current stop: the scene and wall number its
/// probe narrates, and the ids of the tracker rows its pinned refusal
/// waits on.
///
/// `rows` is the union over the ε rows the probe is measured at. A
/// wall whose stop differs by ε (lily wall 8) lists every
/// ε's rows in one list, and which row stops which ε is said by the
/// probe and by [`UMBRELLA`]'s table, not here: the umbrella's
/// `blocked_on` needs only the union.
#[derive(Debug)]
pub struct JoinStop {
    /// The scene name the probe narrates.
    pub scene: &'static str,
    /// The wall's number in that scene.
    pub wall: u32,
    /// The `work/` item ids the pinned refusal waits on.
    pub rows: &'static [&'static str],
}

/// **The curved demo joins' stops**, one entry per join whose probe is
/// [`join_wall`]. The union of their rows is [`UMBRELLA`]'s
/// `blocked_on`, exactly (the tour suite's
/// `walls::the_umbrella_waits_on_every_join_stop`), so
/// the tracker's band rule (a parked row's blocker carries its band)
/// reaches each stop the moment a probe is re-pinned onto it.
pub const CURVED_JOIN_STOPS: &[JoinStop] = &[
    // The union is joined and stops at the interior-loop guard, or at
    // 1e-12 describing a quarter of the neck's rim
    // (`klein::wall3_pinned`); the subtract is described and stops
    // sorting its pieces, or at 1e-12 at its volume
    // (`klein::wall4_pinned`).
    JoinStop {
        scene: "bottle",
        wall: 3,
        rows: &[
            "a-spline-wall-tangent-to-its-partner-at-a-corner-has-no-listed-section",
            "a-tangent-rims-certificate-refuses-beside-the-node-at-1e-12",
        ],
    },
    JoinStop {
        scene: "bottle",
        wall: 4,
        rows: &[
            "point-in-solid-refuses-a-ruled-face-a-spline-bounds",
            "a-trimmed-faces-round-cost-does-not-count-its-images-own-knots",
        ],
    },
    // At the tour's scalar the union builds and meshes at 1e-6 and
    // 1e-9, and at 1e-9 its volume holds its mesh's
    // (`lily::wall8_measures`). At 1e-6 the built union's volume
    // refuses, on a trim piece's one-way test. At 1e-12 the union stops
    // at its result's volume, on a leaf wall's face under a trim image
    // past the trimmed lane's span limit.
    // The K sweep's scalar, which has no march lane, reads the section
    // one refusal short, and that is the probe's pin, not the scene's
    // stop.
    JoinStop {
        scene: "lily",
        wall: 8,
        rows: &[
            "a-trim-pieces-one-way-test-refuses-two-demo-joins-at-1e-6",
            "a-trimmed-faces-round-cost-does-not-count-its-images-own-knots",
        ],
    },
];
