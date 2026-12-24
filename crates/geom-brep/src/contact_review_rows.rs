// Review rows of PR 10533 (this branch only, never merged), included in
// `contact::tests::review_rows`. The search draws its seed and prints it;
// `R_SEED` replays one.

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1_u64 << 53) as f64
    }
    fn below(&mut self, n: u64) -> u64 {
        self.next() % n
    }
}

struct Above<T: Real>(Lever<T>);
impl<T: Real> crate::ReadAbove<T> for Above<T> {
    fn above(&self) -> Option<Lever<T>> {
        Some(self.0)
    }
}

/// One drawn cover: each piece's sine as `(lo, hi)` coefficients, and a
/// ruling's scale at its two ends where the edge is one.
struct Drawn {
    pieces: Vec<Vec<(f64, f64)>>,
    /// A ruling over the lone piece, its apex at the start or the finish.
    apex: Option<End>,
    norm: [f64; 2],
    arm: f64,
    reach: f64,
}

type Said = (String, String, Vec<(geom_core::Predicate, Sign)>, usize);

fn read<T: Decide + Debug>(d: &Drawn, at: impl Fn((f64, f64)) -> T) -> Said {
    let lever = |x: f64| geom_core::test_support::fixture_lever(c::<T>(x));
    let above = Above(lever(d.reach));
    let arms = ContactArms {
        crossing: LazyArm::known(lever(d.arm)),
        touching: crate::ReachBounds::lazy(lever(d.arm), &above),
    };
    let pieces: Vec<Piece<T>> = (0_u32..)
        .zip(&d.pieces)
        .map(|(k, form)| {
            let mut piece = Piece::first(
                k,
                ParamMap::Affine(T::one(), c(f64::from(k))),
                Bern(form.iter().map(|&x| at(x)).collect()),
                (
                    vec![Bern::line(c(d.norm[0]), c(d.norm[1]))],
                    vec![Bern::constant(T::one())],
                ),
                Regular::ByConstruction,
            );
            if let Some(end) = d.apex {
                let (a, b) = match end {
                    End::Start => (T::zero(), T::one()),
                    End::Finish => (T::one(), T::zero()),
                };
                piece.rulings.push(Ruling {
                    scale: Bern::line(a, b),
                    arm: lever(d.arm),
                    apex: Some(end),
                });
            }
            piece
        })
        .collect();
    let planes = [floor::<T>(), floor::<T>()];
    let carrier = line::<T>([0.0; 3], [1.0, 0.0, 0.0]);
    let faces = AlongFaces {
        faces: [&planes[0], &planes[1]],
        carrier: &carrier,
        span: (T::zero(), c(d.pieces.len() as f64)),
    };
    let bracket = geom_core::k_stats::Bracket::open();
    let got = decide_cover(pieces, arms, Some(faces), band());
    let log = bracket.finish();
    let class = match &got {
        Ok(Contact::Crossing(Crossed { sign, .. })) => format!("crossing {sign:?}"),
        Ok(Contact::Touching) => "touching".into(),
        Ok(Contact::Mixed { .. }) => "mixed".into(),
        Ok(Contact::Crossings { .. }) => "jump".into(),
        Err(_) => "open".into(),
    };
    let closes = match &got {
        Ok(Contact::Crossing(Crossed { closes, .. })) => format!("{closes:?}"),
        _ => String::new(),
    };
    let said = log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect();
    (class, closes, said, log.escalations.len())
}

/// **A box and its member that both cross record alike and close at the same
/// ends**, over a cone's ruling and over norms that vary along the piece, as
/// over the lone sine.
#[test]
fn a_box_and_its_member_that_cross_record_alike_over_rulings_and_norms() {
    let seed: u64 = std::env::var("R_SEED")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or_else(|| {
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
            now.unwrap().as_nanos() as u64
        });
    println!("R_SEED={seed}");
    let mut r = Rng(seed);
    let (z, e) = (band().zero(), band().escalate());
    let mut tally = std::collections::BTreeMap::<String, [usize; 2]>::new();
    let mut differ = Vec::new();
    let mut touches = 0;
    for _ in 0..4_000 {
        let apex = [None, Some(End::Start), Some(End::Finish)][r.below(3) as usize];
        let count = if apex.is_some() { 1 } else { 1 + r.below(2) };
        let flip = if r.below(2) == 0 { 1.0 } else { -1.0 };
        let mut pieces = Vec::new();
        for k in 0..count {
            let n = 1 + r.below(6) as usize;
            let mut b: Vec<f64> = (0..=n)
                .map(|_| {
                    let lean = if r.below(6) == 0 { -0.3 } else { 1.0 };
                    lean * [1.0, 10.0 * e][usize::from(r.below(5) == 0)] * (0.2 + r.unit())
                })
                .collect();
            // Either end of the edge vanishing, or about the band.
            let mut near = |r: &mut Rng, i: usize, next: Option<usize>| {
                b[i] = [0.0, z * r.unit(), 2.0 * e * r.unit()][r.below(3) as usize];
                if let Some(j) = next.filter(|_| r.below(2) == 0) {
                    b[j] = [0.0, 1.5 * z * r.unit(), 4.0 * e * r.unit()][r.below(3) as usize];
                }
            };
            if k == 0 && r.below(2) == 0 {
                near(&mut r, 0, (n > 1).then_some(1));
            }
            if k + 1 == count && r.below(2) == 0 {
                near(&mut r, n, (n > 1).then(|| n - 1));
            }
            pieces.push(
                b.iter()
                    .map(|&x| {
                        let w =
                            [0.0, 0.3 * x.abs(), 0.3 * r.unit(), z * r.unit()][r.below(4) as usize];
                        (flip * x - w, flip * x + w)
                    })
                    .collect(),
            );
        }
        let d = Drawn {
            pieces,
            apex,
            norm: [0.3 + r.unit(), 0.3 + r.unit()],
            arm: 0.3 + r.unit(),
            reach: 0.0,
        };
        let d = Drawn {
            reach: d.arm * (1.0 + 5.0 * r.unit()),
            ..d
        };
        let whole = read(&d, |(lo, hi)| Interval::from_bounds(lo, hi));
        let picks: Vec<u64> = (0..64).map(|_| r.below(3)).collect();
        let k = core::cell::Cell::new(0);
        let member = read::<f64>(&d, |(lo, hi)| {
            k.set(k.get() + 1);
            [lo, hi, 0.5 * (lo + hi)][picks[k.get() % 64] as usize]
        });
        if whole.3 > 0 || whole.0 == "open" || member.0 == "open" {
            continue;
        }
        let key = format!("{} / {} apex {}", whole.0, member.0, d.apex.is_some());
        let row = tally.entry(key).or_default();
        row[0] += 1;
        let same = whole.2 == member.2 && whole.1 == member.1;
        row[1] += usize::from(!same);
        if !same && whole.0.starts_with("crossing") && member.0 == whole.0 {
            differ.push(format!(
                "{:?} {:?} {:?}\n  {whole:?}\n  {member:?}",
                d.pieces, d.apex, d.norm
            ));
        }
        if !same && whole.0 == "touching" && member.0 == "touching" {
            touches += 1;
            if touches == 1 {
                println!(
                    "{:?} {:?} {:?} arm {} reach {}\n  {whole:?}\n  {member:?}",
                    d.pieces, d.apex, d.norm, d.arm, d.reach
                );
            }
        }
        if whole.0 == "mixed" && member.0 != "mixed" {
            assert_ne!(whole.2, member.2, "two classes on one record");
        }
    }
    println!("{tally:#?}\ntouches that part: {touches}");
    assert!(differ.is_empty(), "{}: {}", differ.len(), differ[0]);
}
