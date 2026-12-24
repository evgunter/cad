//! The palette's own invariants — the rows that hold whatever colours
//! a theme happens to state.
//!
//! `viewer::theme` names no toolkit, so the palette is asserted on in
//! ordinary headless CI with neither `egui` nor `wgpu` compiled. A row
//! that measures a colour against the chrome egui draws reads egui's
//! own `Visuals`, and is gated on the `app` feature.
//!
//! The colourblind check lives at the bottom, in [`cvd`]. It runs
//! only over themes that CLAIM [`Safety::ColorblindSafe`] — a palette
//! that makes no claim is not lesser and is not measured — and it
//! measures the **composited** colour a mark produces over the body
//! under shading, never the raw tint, because the raw tint is not
//! what any eye receives.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]

use viewer::theme::{Mark, MixFraction, Safety, Theme, from_linear, linear};

/// No mix at all, and the whole of it — the two endpoints the rows
/// below build marks at.
///
/// Through the public door, because that is the door a caller has:
/// the literal constructor these two stand in for is `theme.rs`'s own
/// and private to it.
fn fraction(value: f32) -> MixFraction {
    MixFraction::new(value).expect("an endpoint of [0, 1] is a mix fraction")
}

/// **The weights a shader mixes with cannot be built out of anything
/// else.**
///
/// `Mark::strength` and `Theme::ambient` are written into uniform
/// lanes by `viewer::gpu` and consumed by WGSL arithmetic that cannot
/// refuse: a `mix` weight that is not a number spreads over the whole
/// colour, and the sRGB encode after it has no guarantee about one
/// either. The type is where that is stopped, so this is the row that
/// says the type stops it.
///
/// **A refusal row alone would say nothing here.** `MixFraction::new`
/// returning `None` for everything passes it, and a door that refuses
/// every palette is the same defect as one that refuses none — which
/// is why `every_weight_in_range_is_a_mix_fraction` is half of this
/// pair rather than a second opinion. Nor would a difference
/// assertion do the work: a `NaN` differs from every value including
/// itself, so `assert_ne!` against one is answered by the broken
/// door's own output.
#[test]
fn nothing_outside_the_unit_interval_is_a_mix_fraction() {
    for refused in [
        f32::NAN,
        -f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        -0.000_001,
        -1.0,
        1.000_001,
        2.0,
        f32::MAX,
        f32::MIN,
    ] {
        assert_eq!(
            MixFraction::new(refused),
            None,
            "{refused} is not a fraction of a mix and the door admitted it",
        );
    }
}

/// **And every weight a palette could legitimately state is
/// answered** — the other half of the pair above.
///
/// The endpoints, the subnormal either side of zero and one, and
/// every weight the registry itself states: a door that refused any
/// of these would take a shipped palette out of the build, which is
/// the failure a refusal-only row cannot see.
#[test]
fn every_weight_in_range_is_a_mix_fraction() {
    let mut accepted: Vec<f32> = vec![
        0.0,
        -0.0,
        f32::MIN_POSITIVE,
        0.5,
        1.0,
        1.0 - f32::EPSILON,
        f32::EPSILON,
    ];
    for theme in Theme::ALL {
        accepted.push(theme.ambient.get());
        for (_, mark) in theme.marks() {
            accepted.push(mark.strength.get());
        }
    }
    for value in accepted {
        assert_eq!(
            MixFraction::new(value).map(MixFraction::get),
            Some(value),
            "{value} is a fraction of a mix and the door refused it",
        );
    }
}

/// A theme's name is how `--theme` and a preferences file will reach
/// it, so two themes sharing one is a theme nobody can select.
#[test]
fn registered_names_are_unique() {
    let mut names: Vec<&str> = Theme::ALL.iter().map(|theme| theme.name).collect();
    names.sort_unstable();
    let before = names.len();
    names.dedup();
    assert_eq!(names.len(), before, "two registered themes share a name");
}

/// The registry and the lookup are one set: every theme in `ALL` is
/// reachable by its own name, and nothing else is.
#[test]
fn by_name_round_trips_every_registered_theme() {
    for theme in Theme::ALL {
        assert_eq!(
            Theme::by_name(theme.name),
            Some(*theme),
            "{} is registered but not reachable by name",
            theme.name,
        );
    }
    assert_eq!(Theme::by_name("no-such-theme"), None);
    // Not a fallback: an unrecognised `--theme` is a typo, and
    // opening the default in silence would hide it.
    assert_eq!(Theme::by_name(""), None);
}

/// The default has to be one of the themes the registry checks.
#[test]
fn default_is_registered() {
    assert!(
        Theme::ALL.contains(&Theme::DEFAULT),
        "the default theme is not in the registry, so nothing here checks it",
    );
}

/// Strengths and the ambient term are mix fractions.
///
/// **The BACKSTOP for the registry's own door, which is the only part
/// of [`MixFraction`]'s bound that nothing else holds.** Every
/// fraction a caller outside `theme.rs` can build comes through
/// `MixFraction::new` and is refused there, with its own two rows
/// above. The registry's twelve strengths and three ambients are
/// written as literals through a private `const fn` whose `assert!`
/// the compiler evaluates, so a bad one fails the build — and
/// **nothing reds if that `assert!` is deleted**: measured, 18 of 18
/// rows here stay green. This row is what turns the combined edit —
/// the assertion removed *and* a bad literal written — back into a
/// failure. It says nothing about the assertion on its own, and
/// nothing about the palettes' prose, which it does not read.
#[test]
fn mix_fractions_are_in_range() {
    for theme in Theme::ALL {
        assert!(
            (0.0..=1.0).contains(&theme.ambient.get()),
            "{}: ambient {} outside [0, 1]",
            theme.name,
            theme.ambient.get(),
        );
        for (which, mark) in theme.marks() {
            assert!(
                (0.0..=1.0).contains(&mark.strength.get()),
                "{}: {which} strength {} outside [0, 1]",
                theme.name,
                mark.strength.get(),
            );
        }
    }
}

/// sRGB → linear → sRGB is the identity on all 256 codes.
///
/// The palette and the document both state colour in 8-bit sRGB and
/// the shader shades in linear, so this pair is the one crossing
/// every colour makes. A round trip that lost a code would move a
/// theme's colours by a step each time one was composited — and
/// [`Mark::over`] composites in linear and answers in sRGB, so the
/// loss would compound.
#[test]
fn srgb_linear_round_trip_is_exact() {
    for code in 0..=u8::MAX {
        let color = editor_core::appearance::Rgba8::opaque(code, code, code);
        assert_eq!(
            from_linear(linear(color)),
            Some(color),
            "code {code} did not survive the round trip",
        );
    }
}

/// The mix endpoints are the two colours it mixes.
///
/// Strength 0 leaves the body untouched and strength 1 replaces it —
/// which is what the doc comment on [`Mark::strength`] promises, and
/// what makes the composited colour the honest subject of a
/// legibility check rather than the raw tint.
#[test]
fn a_mark_at_its_endpoints_is_body_or_tint() {
    for theme in Theme::ALL {
        for (which, mark) in theme.marks() {
            let none = Mark {
                tint: mark.tint,
                strength: fraction(0.0),
            };
            assert_eq!(
                none.over(theme.body),
                Some(theme.body),
                "{}: {which} at strength 0 moved the body colour",
                theme.name,
            );
            let full = Mark {
                tint: mark.tint,
                strength: fraction(1.0),
            };
            assert_eq!(
                full.over(theme.body),
                Some(mark.tint),
                "{}: {which} at strength 1 did not reach its tint",
                theme.name,
            );
        }
    }
}

/// A mark actually moves the body colour it is mixed over.
///
/// The weakest registered mark is the focus tint at 0.24, and a
/// palette whose marks composited to the body colour would draw a
/// highlight nobody can see — the failure this row exists to catch is
/// a theme edited to a tint too close to its own body.
#[test]
fn every_mark_is_visible_against_its_body() {
    for theme in Theme::ALL {
        for (which, mark) in theme.marks() {
            assert_ne!(
                mark.over(theme.body),
                Some(theme.body),
                "{}: {which} composites to the body colour and marks nothing",
                theme.name,
            );
        }
    }
}

/// **A theme's ground stays off its own swatches.**
///
/// The ground is what the viewport is filled with where no geometry
/// is drawn, so every silhouette in the picture is a swatch meeting
/// it. A ground that landed on one of the theme's own colours would
/// erase exactly that outline — the shading-independent half of the
/// legibility question the marks check answers, and the one a
/// toolkit's default background used to decide behind the palette's
/// back.
///
/// Measured under the vision types each theme's own claim covers:
/// every one for a [`Safety::ColorblindSafe`] palette, normal vision
/// for a palette that claims nothing. Same bar, same metric — a
/// ground is not a different kind of colour.
#[test]
fn a_themes_ground_stays_off_its_own_swatches() {
    for theme in Theme::ALL {
        let (worst, at) = cvd::worst_against_ground(theme);
        assert!(
            worst >= cvd::MIN_SEPARATION,
            "{}: the ground is only {worst:.4} from {at}, under the {:.4} bar — a \
             silhouette there is invisible",
            theme.name,
            cvd::MIN_SEPARATION,
        );
    }
}

/// **A body outside the product is told from one inside it**, in every
/// palette, under the vision types the palette's own claim covers,
/// across the shading range: the outside mark composited over the body
/// against the bare body. A tint too close to the body draws every
/// construction as though the product held it.
#[test]
fn a_body_outside_the_product_is_told_from_the_product() {
    for theme in Theme::ALL {
        let (worst, at) = cvd::worst_outside_separation(theme);
        assert!(
            worst >= cvd::MIN_SEPARATION,
            "{}: a body outside the product is only {worst:.4} from one inside it, {at}, \
             under the {:.4} bar",
            theme.name,
            cvd::MIN_SEPARATION,
        );
    }
}

/// **A stand-in is told from the body, from a body outside the
/// product, and from a body under each of the four marks**, in every
/// palette, under the vision types the palette's own claim covers,
/// across the shading range. A stand-in close to the body draws a
/// failed union of two overlapping parts as a union that worked; one
/// close to the outside tint says the product does not reach what it
/// would be built from; one close to a mark reads as selected or
/// hovered.
#[test]
fn a_stand_in_is_told_from_the_body_the_outside_tint_and_the_marks() {
    for theme in Theme::ALL {
        let against = [("the body", None), ("a body outside", Some(theme.outside))]
            .into_iter()
            .chain(theme.marks().map(|(name, mark)| (name, Some(mark))));
        for (other, against) in against {
            let (worst, at) = cvd::worst_body_separation(theme, Some(theme.stand_in), against);
            assert!(
                worst >= cvd::MIN_SEPARATION,
                "{}: a stand-in is only {worst:.4} from {other}, {at}, under the {:.4} bar",
                theme.name,
                cvd::MIN_SEPARATION,
            );
        }
    }
}

/// **A selected or hovered stand-in is told from a selected or hovered
/// body**, under the vision types a palette's claim covers, across the
/// shading range: the state mark mixed over the stand-in against the
/// same mark over the bare body. Otherwise a stand-in under the cursor
/// reads as a healthy body under it.
///
/// Not held for `colorblind-safe`: its selection and hover marks are
/// mixed at 0.75 and 0.70, so they leave a quarter of what is under
/// them, and no stand-in tint keeps the pair apart under all three
/// dichromacies (the best, a near-black at 0.9, measures 0.041). There
/// a selected stand-in is told by the hover's words and its reader's
/// node row, not by colour.
#[test]
fn a_stand_in_under_a_state_mark_is_told_from_a_body_under_it() {
    for theme in Theme::ALL
        .iter()
        .filter(|theme| theme.safety != Safety::ColorblindSafe)
    {
        for (name, mark) in [("selected", theme.selected), ("hovered", theme.hovered)] {
            let (worst, at) =
                cvd::worst_layered_separation(theme, &[theme.stand_in, mark], &[mark]);
            assert!(
                worst >= cvd::MIN_SEPARATION,
                "{}: a {name} stand-in is only {worst:.4} from a {name} body, {at}, under the \
                 {:.4} bar",
                theme.name,
                cvd::MIN_SEPARATION,
            );
        }
    }
}

/// What a site-lit stand-in must be told from, each named: the stand-in
/// it is mixed over, the body, a body outside the product, a body under
/// each of the four marks, and a stand-in under each of them. A site
/// close to its stand-in lights nothing; one close to a mark reads as
/// selected or hovered; one close to the body or the outside tint reads
/// as a body the failure does not touch.
fn site_against(theme: &Theme) -> Vec<(String, Vec<Mark>)> {
    let mut against = vec![
        ("the stand-in".to_string(), vec![theme.stand_in]),
        ("the body".to_string(), vec![]),
        ("a body outside".to_string(), vec![theme.outside]),
    ];
    for (name, mark) in theme.marks() {
        against.push((format!("a {name} body"), vec![mark]));
        against.push((format!("a {name} stand-in"), vec![theme.stand_in, mark]));
    }
    against
}

/// The worst separation of a site-lit stand-in from everything
/// [`site_against`] names, and what binds.
fn worst_site_separation(theme: &Theme) -> (f64, String) {
    site_against(theme)
        .into_iter()
        .map(|(other, marks)| {
            let (worst, at) =
                cvd::worst_layered_separation(theme, &[theme.stand_in, theme.site], &marks);
            (worst, format!("from {other}, {at}"))
        })
        .fold((f64::INFINITY, String::new()), |a, b| {
            if b.0 < a.0 { b } else { a }
        })
}

/// **A failure's site is told on its stand-in**, in every palette,
/// under the vision types the palette's own claim covers, across the
/// shading range: the site mixed over the stand-in against the stand-in
/// itself, the body, a body outside the product, and a body or a
/// stand-in under each of the four marks.
#[test]
fn a_failures_site_is_told_on_its_stand_in() {
    for theme in Theme::ALL {
        let (worst, at) = worst_site_separation(theme);
        assert!(
            worst >= cvd::MIN_SEPARATION,
            "{}: a site-lit stand-in is only {worst:.4} {at}, under the {:.4} bar",
            theme.name,
            cvd::MIN_SEPARATION,
        );
    }
}

/// **A selected or hovered site is told from a selected or hovered
/// stand-in**, the state mark mixed over both. Not held for
/// `colorblind-safe`, for the reason
/// [`a_stand_in_under_a_state_mark_is_told_from_a_body_under_it`] is
/// not: its selection and hover leave a quarter of what is under them
/// (`work/vgeom/a-colorblind-safe-stand-in-under-a-state-mark-reads-as-a-body.md`).
/// There the hover's words say the site.
#[test]
fn a_site_under_a_state_mark_is_told_from_a_stand_in_under_it() {
    for theme in Theme::ALL
        .iter()
        .filter(|theme| theme.safety != Safety::ColorblindSafe)
    {
        for (name, mark) in [("selected", theme.selected), ("hovered", theme.hovered)] {
            let (worst, at) = cvd::worst_layered_separation(
                theme,
                &[theme.stand_in, theme.site, mark],
                &[theme.stand_in, mark],
            );
            assert!(
                worst >= cvd::MIN_SEPARATION,
                "{}: a {name} site is only {worst:.4} from a {name} stand-in, {at}, under the \
                 {:.4} bar",
                theme.name,
                cvd::MIN_SEPARATION,
            );
        }
    }
}

/// **A site is told under the other layers the shader draws it
/// with**, in every palette its claim covers, across the shading range:
/// a free-moved site-lit stand-in (stand-in, probe, site) from a
/// free-moved stand-in (stand-in, probe), and a focused site-lit
/// stand-in (stand-in, site, focus) from a focused stand-in (stand-in,
/// focus), in `fs_main`'s order. Otherwise a site moved freely or under
/// a focused feature lights nothing.
#[test]
fn a_site_is_told_under_the_probe_and_the_focus() {
    for theme in Theme::ALL {
        for (name, site, plain) in [
            (
                "free-moved",
                vec![theme.stand_in, theme.probe, theme.site],
                vec![theme.stand_in, theme.probe],
            ),
            (
                "focused",
                vec![theme.stand_in, theme.site, theme.focus],
                vec![theme.stand_in, theme.focus],
            ),
        ] {
            let (worst, at) = cvd::worst_layered_separation(theme, &site, &plain);
            assert!(
                worst >= cvd::MIN_SEPARATION,
                "{}: a {name} site is only {worst:.4} from a {name} stand-in, {at}, under the \
                 {:.4} bar",
                theme.name,
                cvd::MIN_SEPARATION,
            );
        }
    }
}

/// **A site's edge is told from a held, a hovered and a selected
/// edge**, each lane's tint over the plain edge colour
/// (`gpu::lane_colour_wgsl`), in every palette its claim covers, across
/// the shading range; a held edge wears the selection's colour
/// (`Theme::held`). Otherwise a lit site edge reads as one a tool holds
/// or the cursor is on.
#[test]
fn a_site_edge_is_told_from_the_pick_lanes() {
    for theme in Theme::ALL {
        for (name, lane) in [
            ("held", theme.held()),
            ("hovered", theme.hovered),
            ("selected", theme.selected),
        ] {
            let (worst, at) = cvd::worst_layered_separation(theme, &[theme.site], &[lane]);
            assert!(
                worst >= cvd::MIN_SEPARATION,
                "{}: a site edge is only {worst:.4} from a {name} edge, {at}, under the {:.4} bar",
                theme.name,
                cvd::MIN_SEPARATION,
            );
        }
    }
}

/// What binds each of a palette's two pair marks: every state and layer
/// it can lie beside ([`site_against`]), a site, the lines the picture
/// draws of profiles, the ground, and the other mark of the pair.
fn pair_separations(theme: &Theme) -> Vec<(f64, String)> {
    let [first, second] = theme.pair;
    let mut out = Vec::new();
    for (role, mark) in [("the first", first), ("the second", second)] {
        let beside = site_against(theme)
            .into_iter()
            .chain([("a failure's site".to_string(), vec![theme.site])]);
        for (other, marks) in beside {
            let (worst, at) = cvd::worst_layered_separation(theme, &[mark], &marks);
            out.push((worst, format!("{role} from {other}, {at}")));
        }
        let (worst, at) = cvd::worst_mark_line_separation(theme, mark);
        out.push((worst, format!("{role}'s line from {at}")));
        let (worst, at) = cvd::mark_against_ground(theme, mark);
        out.push((worst, format!("{role} from the ground, {at}")));
    }
    let (worst, at) = cvd::worst_layered_separation(theme, &[first], &[second]);
    out.push((worst, format!("the first from the second, {at}")));
    out
}

/// **A pair's two marks are told from each other and from everything
/// they are drawn beside**, in every palette, under the vision types the
/// palette's own claim covers, across the shading range. Otherwise an
/// entity a mate names reads as selected, or as the other role.
#[test]
fn a_pairs_marks_are_told_from_each_other_and_from_the_rest() {
    for theme in Theme::ALL {
        for (worst, at) in pair_separations(theme) {
            assert!(
                worst >= cvd::MIN_SEPARATION,
                "{}: a pair's mark is only {worst:.4} apart, {at}, under the {:.4} bar",
                theme.name,
                cvd::MIN_SEPARATION,
            );
        }
    }
}

/// **A pair's marks stand on everything they are drawn on**: the panel
/// their swatches are on, the viewport's ground and the body, each at a
/// contrast of [`GRAPHIC_CONTRAST`] or more, in every palette. A line is
/// told from a pale body by its colour and still lost on a dark panel by
/// its lightness, which no separation above measures.
#[cfg(feature = "app")]
#[test]
fn a_pairs_marks_stand_on_the_panel_the_ground_and_the_body() {
    for theme in Theme::ALL {
        let [(_, panel), ..] = cvd::chrome_voices(theme);
        for (role, mark) in [("first", theme.pair[0]), ("second", theme.pair[1])] {
            let drawn = mark.over(theme.body);
            assert!(
                drawn.is_some(),
                "{}: the {role} mark composites",
                theme.name
            );
            for (on, under) in [
                ("the panel", panel),
                ("the ground", theme.ground),
                ("the body", theme.body),
            ] {
                let measured = contrast(drawn.unwrap_or(theme.body), under);
                println!("{}: the {role} on {on}: {measured:.2}", theme.name);
                assert!(
                    measured >= GRAPHIC_CONTRAST,
                    "{}: the {role} mark on {on} is {measured:.2}:1, under {GRAPHIC_CONTRAST}:1",
                    theme.name,
                );
            }
        }
    }
}

/// The contrast a graphic is held to against what it is drawn on (WCAG
/// 2.1's 1.4.11).
#[cfg(feature = "app")]
const GRAPHIC_CONTRAST: f64 = 3.0;

/// The contrast ratio of two colours, by their relative luminance
/// (WCAG 2.1).
#[cfg(feature = "app")]
fn contrast(a: editor_core::appearance::Rgba8, b: editor_core::appearance::Rgba8) -> f64 {
    let luminance = |c| {
        let [r, g, b] = linear(c).map(f64::from);
        0.2126 * r + 0.7152 * g + 0.0722 * b
    };
    let (a, b) = (luminance(a), luminance(b));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

/// **A committed profile is told from the preview drawn over it, by
/// colour, in every palette and under every dichromacy the suite
/// simulates.**
///
/// Held for every palette rather than only the one that claims
/// colourblind safety, because the separation is what the lanes were
/// introduced for and a profile that reads as its own preview is the
/// defect whichever palette it happens in.
#[test]
fn a_profile_is_told_from_the_preview() {
    for theme in Theme::ALL {
        let (worst, at) = cvd::worst_profile_separation(theme);
        assert!(
            worst >= cvd::MIN_SEPARATION,
            "{}: the profile colour is only {worst:.4} from {at}, under the {:.4} bar",
            theme.name,
            cvd::MIN_SEPARATION,
        );
    }
}

/// **A fused step's construction is told from the preview drawn over
/// it, the committed profile under it and the selected and hovered
/// edges beside it**, by colour, in every
/// palette and under every dichromacy the suite simulates — for
/// [`a_profile_is_told_from_the_preview`]'s reason.
#[test]
fn a_construction_is_told_from_the_lines_beside_it() {
    for theme in Theme::ALL {
        let (worst, at) = cvd::worst_construction_separation(theme);
        assert!(
            worst >= cvd::MIN_SEPARATION,
            "{}: the construction colour is only {worst:.4} from {at}, under the {:.4} bar",
            theme.name,
            cvd::MIN_SEPARATION,
        );
    }
}

/// Every theme that claims colourblind safety is actually checked.
///
/// The registry and the claim are the only inputs, so a theme added
/// with the claim is measured without anyone remembering to add it
/// here — and a theme that drops the claim stops being measured, by
/// its own statement rather than by an edit to this file.
#[test]
fn a_claimed_theme_keeps_its_marks_apart_under_dichromacy() {
    let claimed: Vec<&Theme> = Theme::ALL
        .iter()
        .filter(|theme| theme.safety == Safety::ColorblindSafe)
        .collect();
    assert!(
        !claimed.is_empty(),
        "no theme claims colourblind safety, so this check measures nothing — \
         if the claim was deliberately dropped, drop this row with it",
    );
    for theme in claimed {
        let (worst, at) = cvd::worst_separation(theme);
        assert!(
            worst >= cvd::MIN_SEPARATION,
            "{}: {at} separated by only {worst:.4} in OKLab, under the {:.4} this \
             theme's own claim requires",
            theme.name,
            cvd::MIN_SEPARATION,
        );
    }
}

/// A theme that makes no claim is not measured — including today's
/// default, which would fail if it were.
///
/// This is the row that keeps the claim meaningful in both
/// directions. Were the check silently applied to everything, the
/// neutral palettes would have to be redesigned to satisfy a promise
/// they never made; were it applied to nothing, the claim would be
/// decoration. The number here is also the honest measure of what
/// claiming costs: the default's marks are far closer together than
/// a claimed theme may be.
#[test]
fn an_unclaimed_theme_is_not_held_to_the_bar() {
    let default = Theme::DEFAULT;
    assert_eq!(default.safety, Safety::Unchecked);
    let (worst, _) = cvd::worst_separation(&default);
    assert!(
        worst < cvd::MIN_SEPARATION,
        "the default theme now meets the bar ({worst:.4}) — if that is deliberate, \
         have it claim Safety::ColorblindSafe rather than meeting the bar in silence",
    );
}

/// **A claimed palette shows SHAPE as well as an unclaimed one
/// does.**
///
/// The safety check measures how far apart the marks are — state
/// contrast — and a palette can pass it while being a poor thing to
/// look at a solid on, which is exactly what happened: the claimed
/// theme's first body was sRGB 120, and the shading term had 0.143 of
/// OKLab lightness to describe a part with where the light neutral
/// theme had 0.201. The part read dark and flat beside a palette in
/// the same menu, on the same ground.
///
/// So the two contrasts are both held, and this is the second one. It
/// is stated as a RELATION to `light-neutral` rather than as an
/// absolute number because that is the comparison a user actually
/// makes — the two themes are one menu apart — and because an
/// absolute floor would go stale the moment either palette's ambient
/// term moved.
#[test]
fn a_claimed_theme_has_as_much_shading_range_as_the_light_neutral_one() {
    // Found by walking the registry rather than unwrapped out of
    // `by_name`: this suite is one of the few here without the
    // `expect_used` allowance, and a missing reference deserves the
    // sentence below rather than a panic message.
    let mut bar = 0.0_f64;
    for theme in Theme::ALL {
        if theme.name == "light-neutral" {
            bar = cvd::shading_range(theme);
        }
    }
    assert!(
        bar > 0.0,
        "the light-neutral palette is the reference this row measures against, and it \
         is not in the registry — if it was renamed, rename it here too",
    );
    for theme in Theme::ALL
        .iter()
        .filter(|theme| theme.safety == Safety::ColorblindSafe)
    {
        let span = cvd::shading_range(theme);
        assert!(
            span >= bar * 0.95,
            "{}: {span:.4} of lightness between an unlit and a lit face, against \
             light-neutral's {bar:.4} — a palette this flat reads as a silhouette, \
             whatever its marks do",
            theme.name,
        );
    }
}

/// **The loud row stays loud for every reader its theme claims.**
///
/// [`Theme::actionable`] is the one chrome colour a palette states,
/// and what it carries is salience, not meaning: the row to act on is
/// drawn in it, and a row showing someone else's failure is drawn in
/// egui's weak text beside ordinary text. So it is measured against
/// the three things it is seen with: the panel behind it, plain text
/// and weak text, each read from egui's own `Visuals` for the theme's
/// polarity rather than copied into the palette, and weak text
/// composited over the panel, since egui states it translucent.
///
/// Under the vision types the theme claims ([`cvd`]'s `kinds_of`): a
/// [`Safety::ColorblindSafe`] palette under all three dichromacies,
/// any other palette under normal vision only.
#[cfg(feature = "app")]
#[test]
fn the_actionable_voice_is_told_from_the_panel_and_both_text_voices() {
    for theme in Theme::ALL {
        let measured = cvd::actionable_against_the_chrome(theme);
        for (pair, d) in &measured {
            println!("{}: actionable/{pair}: {d:.4}", theme.name);
        }
        for (pair, d) in measured {
            assert!(
                d >= cvd::MIN_SEPARATION,
                "{}: actionable/{pair} separated by only {d:.4} in OKLab, under the \
                 suite's {:.4} bar",
                theme.name,
                cvd::MIN_SEPARATION,
            );
        }
    }
}

/// **The recipe graph's marks stay apart from each other and from
/// what the graph draws them on**: the three cone marks and the
/// selected and hovered borders, against each other and against the
/// canvas, a box's fill, a plain box's border, an arrow outside every
/// cone and the actionable indicator; and the cone marks on a box
/// nothing uses, composited at `viewer::graph::UNUSED_OPACITY` over that
/// dimmed box, against each other, the dimmed box and the canvas.
/// egui's colours are read from its own `Visuals` for the theme's
/// polarity. Under the vision types the theme claims, as
/// [`the_actionable_voice_is_told_from_the_panel_and_both_text_voices`]
/// is.
#[cfg(feature = "app")]
#[test]
fn the_graphs_marks_are_told_apart_and_from_what_they_are_drawn_on() {
    for theme in Theme::ALL {
        for (pair, d) in cvd::graph_marks_against_the_graph(theme) {
            assert!(
                d >= cvd::MIN_SEPARATION,
                "{}: {pair} separated by only {d:.4} in OKLab, under the suite's {:.4} bar",
                theme.name,
                cvd::MIN_SEPARATION,
            );
        }
    }
}

/// The simulation, and the rows that check the oracle before the
/// oracle is used to check anything else.
///
/// `perceive-cvd` is a 0.1.0 with one release. It is a
/// dev-dependency, so it ships in nothing — but a palette measured
/// through a broken model would pass this suite while failing on
/// somebody's screen, which is the failure the rows below exist to
/// make impossible. They assert PROPERTIES the Brettel/Viénot
/// construction must have rather than pasted reference numbers: a
/// property that holds is checkable here, where a number copied out
/// of a paper is only a second thing to get wrong.
mod cvd {
    use editor_core::appearance::Rgba8;
    use perceive_color::Color;
    use perceive_cvd::{CvdType, Severity, simulate};
    use viewer::theme::{Mark, Safety, Theme, linear};

    /// How far apart two swatches must stay, in OKLab.
    ///
    /// An engineering threshold, not a standard: OKLab's lightness
    /// runs 0…1 and a just-noticeable difference on a large field is
    /// around 0.02, so this is roughly three JNDs — comfortably
    /// visible, and low enough that a palette has somewhere to live.
    /// The claimed theme clears it by about a quarter, which is the
    /// headroom that stops an incidental edit from flipping CI.
    pub(super) const MIN_SEPARATION: f64 = 0.06;

    /// Every vision type the claim covers, at full severity — the
    /// worst case, and the only severity a claim can honestly be
    /// about.
    ///
    /// **`CvdType::Achromat` is deliberately absent, and this is the
    /// scope of the claim rather than an oversight.** Total colour
    /// blindness leaves lightness and nothing else, so it would
    /// require all five swatches on a lightness ladder with no help
    /// from hue at all. Measured against the claimed palette,
    /// selection and focus land 0.0014 apart under achromatopsia —
    /// they are separated by the blue/amber axis, which
    /// achromatopsia removes entirely. Buying that back means pulling
    /// focus roughly 0.09 in lightness away from selection, which
    /// makes the quietest mark in the vocabulary a loud one for every
    /// viewer, to serve a condition orders of magnitude rarer than
    /// the three below. The trade was declined on purpose; a palette
    /// that wants it is a different palette, and may make a larger
    /// claim when someone builds one.
    const KINDS: [Option<CvdType>; 4] = [
        None,
        Some(CvdType::Protan),
        Some(CvdType::Deutan),
        Some(CvdType::Tritan),
    ];

    fn name_of(kind: Option<CvdType>) -> &'static str {
        match kind {
            None => "normal vision",
            Some(CvdType::Protan) => "protanopia",
            Some(CvdType::Deutan) => "deuteranopia",
            _ => "tritanopia",
        }
    }

    /// `color` as this vision type receives it.
    fn seen(color: Color, kind: Option<CvdType>) -> Color {
        match kind {
            None => color,
            Some(kind) => simulate(color, kind, Severity::FULL),
        }
    }

    /// OKLab, Cartesian — `perceive-color` states OKLCH, and a
    /// distance wants the rectangular form.
    fn oklab(color: Color) -> [f64; 3] {
        let p = color.to_oklch();
        let h = p.h.to_radians();
        [p.l, p.c * h.cos(), p.c * h.sin()]
    }

    /// Euclidean OKLab distance — the whole point of the space is
    /// that this is a perceptual one.
    pub(super) fn distance(a: Color, b: Color) -> f64 {
        let (x, y) = (oklab(a), oklab(b));
        ((x[0] - y[0]).powi(2) + (x[1] - y[1]).powi(2) + (x[2] - y[2]).powi(2)).sqrt()
    }

    /// A theme's swatches at one shading level: the bare body, and
    /// each mark composited over it.
    ///
    /// **Shaded, and that is the point.** The fragment shader
    /// multiplies the composited colour by `ambient + (1 - ambient) *
    /// lambert`, so what an eye receives on an unlit face is the
    /// whole palette scaled toward black — where separations are
    /// smallest and a claim fails first.
    /// **What the GROUND is measured against**: every swatch, plus
    /// the two line colours.
    ///
    /// `Theme::profile` and `Theme::construction` are not marks — they
    /// shade with nothing and tint nothing — so they are absent from
    /// [`swatches`] and from the marks check. They are still DRAWN IN
    /// THE VIEWPORT, though, which is
    /// the whole of what the ground check is about: a line the colour
    /// of the surround is a line nobody can see. Each is measured
    /// unshaded, once, because a line is not lit.
    pub(super) fn against_ground(theme: &Theme, shade: f64) -> Vec<(&'static str, Color)> {
        let mut out = swatches(theme, shade);
        for (label, line) in [
            ("profile", theme.profile),
            ("construction", theme.construction),
        ] {
            let [r, g, b] = linear(line);
            out.push((label, Color::new(f64::from(r), f64::from(g), f64::from(b))));
        }
        out
    }

    fn swatches(theme: &Theme, shade: f64) -> Vec<(&'static str, Color)> {
        let scale = |c: [f32; 3]| {
            Color::new(
                f64::from(c[0]) * shade,
                f64::from(c[1]) * shade,
                f64::from(c[2]) * shade,
            )
        };
        let mut out = vec![("body", scale(linear(theme.body)))];
        for (label, mark) in theme.marks() {
            // **A mark that does not composite is not measured as
            // black.** `Mark::over` carries `from_linear`'s refusal
            // up, and this walk is where a palette's safety CLAIM is
            // checked: taking `None` as a colour would put pure black
            // into every distance below, which is the most legible
            // answer there is and would certify the palette on a
            // value nothing computed. `MixFraction` is what makes the
            // arm unreachable from here; this is the row that
            // measures rather than assumes it.
            let composited = mark.over(theme.body);
            assert!(
                composited.is_some(),
                "{}: {label} does not composite",
                theme.name,
            );
            out.extend(composited.map(|c| (label, scale(linear(c)))));
        }
        // **A short list would still measure.** `extend` over an
        // `Option` drops rather than refusing, so if the row above is
        // ever relaxed the separation below would be taken over fewer
        // swatches and pass for having less to compare. The length is
        // the structural half of that guard; the row above names which
        // mark, which a length cannot.
        assert_eq!(
            out.len(),
            theme.marks().len() + 1,
            "{}: the swatch walk lost a mark",
            theme.name,
        );
        out
    }

    /// The vision types a theme's own claim covers: all of them for a
    /// claimed palette, normal vision alone for one that claims
    /// nothing. The mark check does not need this — it runs only over
    /// claimed themes — but the ground check runs over the whole
    /// registry, and holding an unclaimed palette to a dichromatic
    /// bar would be measuring a promise it never made.
    /// The closest a theme's committed-profile colour comes to the
    /// line colour it is drawn beside, under EVERY vision type in
    /// [`KINDS`] whatever the palette claims: the preview, the probe
    /// mark over the body, drawn unshaded as the edge pass draws it.
    pub(super) fn worst_profile_separation(theme: &Theme) -> (f64, String) {
        worst_line_separation(theme, theme.profile, &[])
    }

    /// The closest a theme's construction colour comes to the lines it
    /// is drawn beside — the preview over it, the committed profile
    /// under it, and a selected or hovered edge beside it (each mark
    /// over the body, as the edge pass tints it; the held mark is the
    /// selected one) — measured as [`worst_profile_separation`] is.
    pub(super) fn worst_construction_separation(theme: &Theme) -> (f64, String) {
        let edge = |label: &'static str, mark: viewer::theme::Mark| {
            let composited = mark.over(theme.body);
            assert!(
                composited.is_some(),
                "{}: {label} does not composite",
                theme.name
            );
            (label, composited.unwrap_or(theme.body))
        };
        worst_line_separation(
            theme,
            theme.construction,
            &[
                ("the committed profile", theme.profile),
                edge("a selected edge", theme.selected),
                edge("a hovered edge", theme.hovered),
            ],
        )
    }

    /// The worst separation of an edge drawn in `mark` from the other
    /// lines of the picture, and what binds.
    pub(super) fn worst_mark_line_separation(theme: &Theme, mark: Mark) -> (f64, String) {
        let line = mark.over(theme.body);
        assert!(
            line.is_some(),
            "{}: the mark does not composite",
            theme.name
        );
        worst_line_separation(
            theme,
            line.unwrap_or(theme.body),
            &[
                ("a committed profile", theme.profile),
                ("a construction", theme.construction),
            ],
        )
    }

    /// The closest `line` comes to the preview and to each of `lines`,
    /// under every vision type in [`KINDS`].
    fn worst_line_separation(
        theme: &Theme,
        line: Rgba8,
        lines: &[(&'static str, Rgba8)],
    ) -> (f64, String) {
        let color = |c: Rgba8| {
            let [r, g, b] = linear(c);
            Color::new(f64::from(r), f64::from(g), f64::from(b))
        };
        let profile = color(line);
        // `swatches`' reason for asserting rather than defaulting: a
        // mark that does not composite measured as black would pass
        // every distance on a value nothing computed.
        let composited = theme.probe.over(theme.body);
        assert!(
            composited.is_some(),
            "{}: the probe mark does not composite",
            theme.name
        );
        let preview = composited.unwrap_or(theme.body);
        let neighbours = std::iter::once(("the preview", color(preview)))
            .chain(lines.iter().map(|(name, c)| (*name, color(*c))));
        let mut worst = (f64::INFINITY, String::new());
        for (name, neighbour) in neighbours {
            for kind in KINDS {
                let d = distance(seen(profile, kind), seen(neighbour, kind));
                if d < worst.0 {
                    worst = (d, format!("{name} under {}", name_of(kind)));
                }
            }
        }
        worst
    }

    /// The closest a theme's body outside the product comes to its body,
    /// over the shading range and the vision types its claim covers.
    pub(super) fn worst_outside_separation(theme: &Theme) -> (f64, String) {
        worst_body_separation(theme, Some(theme.outside), None)
    }

    /// The closest the body under mark `a` comes to the body under mark
    /// `b` (`None`: the bare body), over the shading range and the
    /// vision types the theme's claim covers.
    pub(super) fn worst_body_separation(
        theme: &Theme,
        a: Option<Mark>,
        b: Option<Mark>,
    ) -> (f64, String) {
        worst_layered_separation(theme, a.as_slice(), b.as_slice())
    }

    /// The closest the body under the marks `a` comes to the body under
    /// the marks `b`, each list mixed over the body in order (the
    /// shader's order: a body mark first, a state mark over it).
    pub(super) fn worst_layered_separation(theme: &Theme, a: &[Mark], b: &[Mark]) -> (f64, String) {
        let under = |marks: &[Mark]| {
            let composited = marks
                .iter()
                .try_fold(theme.body, |base, mark| mark.over(base));
            assert!(
                composited.is_some(),
                "{}: a body mark does not composite",
                theme.name
            );
            linear(composited.unwrap_or(theme.body))
        };
        let (outside, body) = (under(a), under(b));
        let ambient = f64::from(theme.ambient.get());
        let mut worst = (f64::INFINITY, String::new());
        for shade in [ambient, ambient + (1.0 - ambient) * 0.5, 1.0] {
            let scale = |c: [f32; 3]| {
                Color::new(
                    f64::from(c[0]) * shade,
                    f64::from(c[1]) * shade,
                    f64::from(c[2]) * shade,
                )
            };
            for kind in kinds_of(theme) {
                let d = distance(seen(scale(body), *kind), seen(scale(outside), *kind));
                if d < worst.0 {
                    worst = (d, format!("under {} at shade {shade:.2}", name_of(*kind)));
                }
            }
        }
        worst
    }

    fn kinds_of(theme: &Theme) -> &'static [Option<CvdType>] {
        match theme.safety {
            Safety::ColorblindSafe => &KINDS,
            // Stated, not sliced out of `KINDS`: "normal vision" is
            // `None`, and a slice would only be that for as long as
            // `None` happened to stay first in that list.
            Safety::Unchecked => &[None],
        }
    }

    /// **How much lightness the shading term has to work with** on a
    /// theme's own body: the OKLab distance between an unlit face
    /// (the ambient floor) and a fully lit one.
    ///
    /// Lightness alone, not the full OKLab distance, because scaling
    /// a colour by the shading term moves it almost entirely along
    /// that axis — and because it is lightness that a reader resolves
    /// a facet by.
    pub(super) fn shading_range(theme: &Theme) -> f64 {
        let body = linear(theme.body);
        let at = |shade: f64| {
            oklab(Color::new(
                f64::from(body[0]) * shade,
                f64::from(body[1]) * shade,
                f64::from(body[2]) * shade,
            ))[0]
        };
        at(1.0) - at(f64::from(theme.ambient.get()))
    }

    /// The closest a theme's GROUND comes to any of its swatches,
    /// across the shading range, with the swatch named.
    pub(super) fn worst_against_ground(theme: &Theme) -> (f64, String) {
        let [r, g, b] = linear(theme.ground);
        let ground = Color::new(f64::from(r), f64::from(g), f64::from(b));
        let ambient = f64::from(theme.ambient.get());
        let shades = [ambient, ambient + (1.0 - ambient) * 0.5, 1.0];
        let mut worst = (f64::INFINITY, String::new());
        for shade in shades {
            for (name, swatch) in against_ground(theme, shade) {
                for kind in kinds_of(theme) {
                    let d = distance(seen(ground, *kind), seen(swatch, *kind));
                    if d < worst.0 {
                        worst = (
                            d,
                            format!("{name} under {} at shade {shade:.2}", name_of(*kind)),
                        );
                    }
                }
            }
        }
        worst
    }

    /// The worst separation of the body under `mark` from the ground,
    /// across the shading range, and what binds.
    pub(super) fn mark_against_ground(theme: &Theme, mark: Mark) -> (f64, String) {
        let [r, g, b] = linear(theme.ground);
        let ground = Color::new(f64::from(r), f64::from(g), f64::from(b));
        let composited = mark.over(theme.body);
        assert!(
            composited.is_some(),
            "{}: the mark does not composite",
            theme.name
        );
        let [r, g, b] = linear(composited.unwrap_or(theme.body));
        let ambient = f64::from(theme.ambient.get());
        let mut worst = (f64::INFINITY, String::new());
        for shade in [ambient, ambient + (1.0 - ambient) * 0.5, 1.0] {
            let drawn = Color::new(
                f64::from(r) * shade,
                f64::from(g) * shade,
                f64::from(b) * shade,
            );
            for kind in kinds_of(theme) {
                let d = distance(seen(ground, *kind), seen(drawn, *kind));
                if d < worst.0 {
                    worst = (d, format!("under {} at shade {shade:.2}", name_of(*kind)));
                }
            }
        }
        worst
    }

    /// The closest any two of a theme's swatches come, over every
    /// vision type and across the shading range, with the pair named.
    pub(super) fn worst_separation(theme: &Theme) -> (f64, String) {
        let ambient = f64::from(theme.ambient.get());
        // The shading term's floor, midpoint and ceiling. Three
        // levels rather than a sweep: the term is linear in
        // `lambert`, so the interior holds no surprise the ends miss.
        let shades = [ambient, ambient + (1.0 - ambient) * 0.5, 1.0];
        let mut worst = (f64::INFINITY, String::new());
        for shade in shades {
            let swatches = swatches(theme, shade);
            for kind in KINDS {
                for (i, (a_name, a)) in swatches.iter().enumerate() {
                    for (b_name, b) in &swatches[i + 1..] {
                        let d = distance(seen(*a, kind), seen(*b, kind));
                        if d < worst.0 {
                            worst = (
                                d,
                                format!(
                                    "{a_name}/{b_name} under {} at shade {shade:.2}",
                                    name_of(kind)
                                ),
                            );
                        }
                    }
                }
            }
        }
        worst
    }

    /// The visuals the viewer installs for `theme`
    /// ([`viewer::app::apply_polarity`]), read back off a context.
    #[cfg(feature = "app")]
    fn installed_visuals(theme: &Theme) -> egui::Visuals {
        let ctx = egui::Context::default();
        viewer::app::apply_polarity(&ctx, theme.polarity);
        // The preference takes effect at the next pass.
        ctx.run_ui(egui::RawInput::default(), |_| {})
            .textures_delta
            .clear();
        let visuals = ctx.global_style().visuals.clone();
        assert_eq!(
            visuals.dark_mode,
            theme.polarity == viewer::theme::Polarity::Dark,
            "{}: the ground installed is the theme's",
            theme.name
        );
        visuals
    }

    /// egui's panel, plain text and weak text for `theme`'s polarity,
    /// each as the opaque colour the eye receives over the panel.
    ///
    /// egui states weak text as plain text at a fraction of its alpha,
    /// premultiplied, so it is composited over the panel in the display
    /// encoding, where the gamma-space framebuffer blends it.
    #[cfg(feature = "app")]
    pub(super) fn chrome_voices(theme: &Theme) -> [(&'static str, Rgba8); 3] {
        let visuals = installed_visuals(theme);
        let panel = visuals.panel_fill;
        assert_eq!(panel.a(), 255, "{}: egui's panel is opaque", theme.name);
        let over_panel = |c: egui::Color32| {
            let under = |ch: u8, p: u8| {
                let blended = f32::from(ch) + f32::from(p) * (1.0 - f32::from(c.a()) / 255.0);
                // A premultiplied channel never exceeds its alpha, so
                // this is in [0, 255]; the clamp is the cast's range.
                blended.round().clamp(0.0, 255.0) as u8
            };
            Rgba8::opaque(
                under(c.r(), panel.r()),
                under(c.g(), panel.g()),
                under(c.b(), panel.b()),
            )
        };
        [
            ("panel", over_panel(panel)),
            ("plain text", over_panel(visuals.text_color())),
            ("weak text", over_panel(visuals.weak_text_color())),
        ]
    }

    /// [`Theme::actionable`] against [`chrome_voices`] under each vision
    /// type the theme claims, every pair named.
    #[cfg(feature = "app")]
    pub(super) fn actionable_against_the_chrome(theme: &Theme) -> Vec<(String, f64)> {
        let color = |c: Rgba8| {
            let [r, g, b] = linear(c);
            Color::new(f64::from(r), f64::from(g), f64::from(b))
        };
        let actionable = color(theme.actionable);
        let mut out = Vec::new();
        for (name, against) in chrome_voices(theme) {
            for kind in kinds_of(theme) {
                let d = distance(seen(actionable, *kind), seen(color(against), *kind));
                out.push((format!("{name} under {}", name_of(*kind)), d));
            }
        }
        out
    }

    /// **What the recipe graph draws its marks on and beside**: egui's
    /// canvas (`extreme_bg_color`), a box's fill (the panel), a plain
    /// box's border, an arrow outside every cone (weak text over the
    /// canvas), and the theme's actionable colour.
    #[cfg(feature = "app")]
    fn graph_beside_its_marks(theme: &Theme) -> [(&'static str, Rgba8); 5] {
        let visuals = installed_visuals(theme);
        let opaque = |what: &str, c: egui::Color32| {
            assert_eq!(c.a(), 255, "{}: egui's {what} is opaque", theme.name);
            Rgba8::opaque(c.r(), c.g(), c.b())
        };
        let canvas = visuals.extreme_bg_color;
        let weak = visuals.weak_text_color();
        let over_canvas = |ch: u8, under: u8| {
            let blended = f32::from(ch) + f32::from(under) * (1.0 - f32::from(weak.a()) / 255.0);
            blended.round().clamp(0.0, 255.0) as u8
        };
        [
            ("the canvas", opaque("canvas", canvas)),
            ("a box", opaque("panel", visuals.panel_fill)),
            (
                "a plain box's border",
                opaque("border", visuals.widgets.noninteractive.bg_stroke.color),
            ),
            (
                "an arrow outside the cones",
                Rgba8::opaque(
                    over_canvas(weak.r(), canvas.r()),
                    over_canvas(weak.g(), canvas.g()),
                    over_canvas(weak.b(), canvas.b()),
                ),
            ),
            ("the actionable colour", theme.actionable),
        ]
    }

    /// `color` drawn at `UNUSED_OPACITY` over `under`, as the display
    /// encoding blends it.
    #[cfg(feature = "app")]
    fn dimmed(color: Rgba8, under: Rgba8) -> Rgba8 {
        let a = viewer::graph::UNUSED_OPACITY;
        let mix = |c: u8, u: u8| (f32::from(c) * a + f32::from(u) * (1.0 - a)).round() as u8;
        Rgba8::opaque(
            mix(color.r, under.r),
            mix(color.g, under.g),
            mix(color.b, under.b),
        )
    }

    /// The graph's marks, [`Theme::cones`] and the selected and hovered
    /// borders, against each other and against [`graph_beside_its_marks`];
    /// and the cone marks on a dimmed box against each other, the dimmed
    /// box and the canvas. Under each vision type the theme claims,
    /// every pair named.
    #[cfg(feature = "app")]
    pub(super) fn graph_marks_against_the_graph(theme: &Theme) -> Vec<(String, f64)> {
        let color = |c: Rgba8| {
            let [r, g, b] = linear(c);
            Color::new(f64::from(r), f64::from(g), f64::from(b))
        };
        let mut pairs: Vec<(String, Rgba8, Rgba8)> = Vec::new();
        let mut against = |marks: &[(String, Rgba8)], beside: &[(String, Rgba8)]| {
            for (i, (a, a_color)) in marks.iter().enumerate() {
                for (b, b_color) in marks[i + 1..].iter().chain(beside) {
                    pairs.push((format!("{a}/{b}"), *a_color, *b_color));
                }
            }
        };
        let named = |list: &[(&'static str, Rgba8)]| -> Vec<(String, Rgba8)> {
            list.iter().map(|(n, c)| ((*n).to_owned(), *c)).collect()
        };
        let beside = graph_beside_its_marks(theme);
        let mut marks = named(&theme.cones.named()[..]);
        marks.push(("the selected border".to_owned(), theme.selected.tint));
        marks.push(("the hovered border".to_owned(), theme.hovered.tint));
        against(&marks[..], &named(&beside[..])[..]);

        let [(_, canvas), (_, panel), ..] = beside;
        let dim_box = dimmed(panel, canvas);
        let dim_marks: Vec<(String, Rgba8)> = theme
            .cones
            .named()
            .iter()
            .map(|(n, c)| (format!("{n} on a dimmed box"), dimmed(*c, dim_box)))
            .collect();
        against(
            &dim_marks[..],
            &[
                ("the canvas".to_owned(), canvas),
                ("a dimmed box".to_owned(), dim_box),
            ][..],
        );

        let mut out = Vec::new();
        for (pair, a, b) in pairs {
            for kind in kinds_of(theme) {
                let d = distance(seen(color(a), *kind), seen(color(b), *kind));
                out.push((format!("{pair} under {}", name_of(*kind)), d));
            }
        }
        out
    }

    /// **Weak text is composited as the premultiplied colour it is.**
    /// egui's light visuals draw plain text in grey 80 on a grey 248
    /// panel, and weak text at 0.6 of plain text's alpha, so the eye
    /// gets 80 × 0.6 + 248 × 0.4 = 147.2. Reading egui's premultiplied
    /// bytes as straight alpha would give 128 instead.
    #[cfg(feature = "app")]
    #[test]
    fn weak_text_is_composited_premultiplied_over_the_panel() {
        let light = Theme::ALL
            .iter()
            .find(|theme| theme.polarity == viewer::theme::Polarity::Light)
            .expect("a light theme is registered");
        let [panel, text, weak] = chrome_voices(light);
        assert_eq!(panel, ("panel", Rgba8::opaque(248, 248, 248)));
        assert_eq!(text, ("plain text", Rgba8::opaque(80, 80, 80)));
        assert_eq!(weak, ("weak text", Rgba8::opaque(147, 147, 147)));
    }

    /// No deficiency is no change.
    #[test]
    fn severity_none_is_the_identity() {
        for kind in [CvdType::Protan, CvdType::Deutan, CvdType::Tritan] {
            let color = Color::from_srgb8(200, 120, 40);
            let out = simulate(color, kind, Severity::NONE);
            assert!(
                distance(color, out) < 1.0e-9,
                "{kind:?} at severity 0 moved the colour",
            );
        }
    }

    /// Simulating twice is simulating once.
    ///
    /// A dichromat model PROJECTS onto the surface its two remaining
    /// cone types can span, so the projection is idempotent — a
    /// colour already on that surface has nowhere left to fall. This
    /// is the strongest property available without a reference table,
    /// and a model that got its matrices wrong would almost certainly
    /// fail it.
    ///
    /// The tolerance is loose because the projection can land outside
    /// the sRGB gamut and `Color::new` clamps there, so a second pass
    /// starts from a slightly different colour than the first
    /// produced — measured at 3.4e-4 on the darkest tint in the
    /// claimed palette. That is the clamp, not the model: crossed or
    /// mistyped matrices move a colour by order 0.1, a hundred times
    /// this bar.
    #[test]
    fn simulation_is_a_projection() {
        for kind in [CvdType::Protan, CvdType::Deutan, CvdType::Tritan] {
            for &(r, g, b) in &[
                (250u8, 198u8, 45u8),
                (60, 115, 210),
                (40, 22, 58),
                (222, 232, 245),
                (150, 148, 145),
            ] {
                let once = simulate(Color::from_srgb8(r, g, b), kind, Severity::FULL);
                let twice = simulate(once, kind, Severity::FULL);
                assert!(
                    distance(once, twice) < 2.0e-3,
                    "{kind:?} is not idempotent on ({r}, {g}, {b}): moved {:.6} on the \
                     second pass",
                    distance(once, twice),
                );
            }
        }
    }

    /// Red and green collapse toward each other under the red-green
    /// deficiencies; blue and yellow do not.
    ///
    /// This is the whole reason the claimed palette is built on the
    /// blue/amber axis, so it is worth asserting that the oracle
    /// actually reports it — a simulation with its axes crossed would
    /// send the palette design in exactly the wrong direction while
    /// every other row here still passed.
    #[test]
    fn the_red_green_axis_collapses_and_the_blue_yellow_axis_survives() {
        let red = Color::from_srgb8(200, 40, 40);
        let green = Color::from_srgb8(40, 170, 40);
        let blue = Color::from_srgb8(50, 90, 210);
        let yellow = Color::from_srgb8(230, 200, 50);
        for kind in [CvdType::Protan, CvdType::Deutan] {
            let rg = distance(
                simulate(red, kind, Severity::FULL),
                simulate(green, kind, Severity::FULL),
            );
            let by = distance(
                simulate(blue, kind, Severity::FULL),
                simulate(yellow, kind, Severity::FULL),
            );
            assert!(
                rg < distance(red, green),
                "{kind:?} did not bring red and green closer together",
            );
            assert!(
                by > rg,
                "{kind:?} left blue/yellow ({by:.4}) no further apart than red/green \
                 ({rg:.4}) — the axis this palette is built on",
            );
        }
    }
}

/// **A channel that is not a number is not a channel of anything.**
///
/// `f32::clamp` returns `self` when `self` is a `NaN` — a clamp cannot
/// order the one value that has no order — and `NaN as u8` is `0`, so
/// a poisoned channel used to arrive as a legitimate pure black. The
/// composited colour is what [`cvd`] measures a palette's safety from,
/// and pure black is the far end of every distance it takes: a channel
/// that could not be computed read as the most legible answer there is.
///
/// What this row holds is the DISTINCTION, and it is held against
/// **every** answer the encode gives rather than against black alone.
/// Comparing with the floor only leaves the refusal free to be undone
/// into any other legitimate value — `unwrap_or(255)` in place of the
/// `?` passes a floor-only row and is the same defect at the other end
/// of the ramp. So each channel is checked against the floor, the cap
/// and an ordinary value between them, **substituted into that same
/// channel**: the poisoned answer for lane `i` has to differ from the
/// answer for every real light level in lane `i`, not from some other
/// lane's colour. Each lane in turn, because the encode runs per
/// channel.
#[test]
fn a_channel_that_is_not_a_number_is_not_a_channel() {
    for lane in 0..3 {
        let at = |level: f32| {
            let mut channels = [0.0_f32; 3];
            channels[lane] = level;
            from_linear(channels)
        };
        let legitimate = [at(0.0), at(1.0), at(0.25)];
        let poisoned = at(f32::NAN);
        assert!(
            !legitimate.contains(&poisoned),
            "channel {lane} that is not a number answered {poisoned:?}, \
             which is an answer a real channel gives",
        );
    }
}

/// The three legitimate answers per channel are three different
/// answers, which is what makes the row above a test of anything: an
/// encode that answered one colour for every level would satisfy a
/// difference check against a set whose members had collapsed.
///
/// All three pairs, not two of them — a set of three has three pairs,
/// and checking the two adjacent ones leaves `floor == cap` unread.
#[test]
fn the_legitimate_channel_answers_are_distinct() {
    for lane in 0..3 {
        let at = |level: f32| {
            let mut channels = [0.0_f32; 3];
            channels[lane] = level;
            from_linear(channels)
        };
        let (floor, cap, ordinary) = (at(0.0), at(1.0), at(0.25));
        assert_ne!(
            floor, ordinary,
            "channel {lane}: the floor and an ordinary level"
        );
        assert_ne!(
            ordinary, cap,
            "channel {lane}: an ordinary level and the cap"
        );
        assert_ne!(floor, cap, "channel {lane}: the floor and the cap");
    }
}
