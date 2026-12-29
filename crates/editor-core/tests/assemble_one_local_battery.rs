//! **The at-rest gates pay tier 3′ once per aggregate: each member's
//! tier 3 where the member finished, the census at the gather.** The member's
//! finish asks the embedding question too, which tier 3′ does not and no
//! gather repeats; what is counted here is tier 3.
//!
//! The gather carries its finished members' tier-3 verdicts
//! (`topo::Assembled::carries_its_arrivals`), runs tier 3′'s census over
//! the aggregate and keeps both on the product; the at-rest check reads
//! the kept census and runs no predicate. The witness is the `probe`
//! sample log, which records every predicate decision the at-rest passes
//! make. The product here is one finished member (a union of two blocks)
//! placed at the identity, so a standalone tier-3 pass over the member's
//! own body is what the member paid when it finished, bit for bit. The
//! gather's samples must be, as a multiset, exactly a standalone tier-3′
//! pass's over the assembled body less that member pass: the census and
//! nothing of tier 3. The member pass and the gather's share no sample,
//! and the at-rest check's are none. A gather that derived its members'
//! tier 3 again records the member pass a second time; a gather that
//! skipped the census loses the census's; a check that re-ran the
//! battery or the census records its samples a second time.
#![cfg(feature = "probe")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::fixture::{place, two_blocks_and_their_union};

use editor_core::test_support::evaluate;
use editor_core::{CancelToken, EvalOptions, product_recorded};
use geom_core::Tol;
use geom_core::k_stats::{self, MarginSample, Probe};

/// One sample by its bits, sortable: the two passes' orders differ
/// (tier 3 makes check 7 after checks 8 and 9, tier 3′ before), so the
/// comparison is of multisets.
type Bits = (geom_core::Predicate, u64, u64, u64, String);

fn bits(s: &MarginSample) -> Bits {
    (
        s.predicate,
        s.margin.to_bits(),
        s.band_zero.to_bits(),
        s.band_escalate.to_bits(),
        format!("{:?}", s.outcome),
    )
}

fn recorded<R>(f: impl FnOnce() -> R) -> (R, Vec<Bits>) {
    k_stats::start_recording();
    let out = f();
    let mut samples: Vec<_> = k_stats::take_samples().iter().map(bits).collect();
    samples.sort();
    (out, samples)
}

#[test]
fn the_census_at_the_gather_and_the_members_own_tier_3_pay_tier_3_prime_once() {
    let tol = Tol::witness();
    let (doc, union) = two_blocks_and_their_union("assemble-one-local-battery");
    let (doc, _) = place(doc, union);
    let (ev, evaluated) = recorded(|| {
        evaluate::<Probe>(
            &doc,
            None,
            &CancelToken::new(),
            &EvalOptions::default(),
            tol,
        )
    });
    let (product, gather) = recorded(|| product_recorded(&doc, &ev, tol));
    let product = product.expect("the union gathers");
    let at_rest_only = editor_core::ChecksConfig {
        connectedness: editor_core::Advisory::Off,
        unproven_coincidence: editor_core::Advisory::Off,
        ..editor_core::ChecksConfig::default()
    };
    let (report, gate) = recorded(|| {
        editor_core::run_checks_on(
            &doc,
            &ev,
            editor_core::Subject::Product(&product),
            &at_rest_only,
            &editor_core::Stop::default(),
            tol,
        )
    });
    report.expect("the at-rest check runs over the product");
    let (whole, pass) =
        recorded(|| topo::validate_pseudomanifold(&product.body, product.contacts(), tol));
    whole.expect("the assembled body passes tier 3′");
    // The member's own tier 3, run standalone over its finished body: what
    // the member paid where it finished, and what the gather carries.
    let member = ev
        .value(union)
        .and_then(|v| v.payload.one_body().flatten())
        .expect("the union holds one body")
        .holding()
        .finished(tol)
        .expect("the union is finished");
    let finish = || topo::finish(topo::Built::of(topo::Body::clone(&member)), tol);
    let (again, member_pass) = recorded(|| topo::test_support::answered_unasked(finish));
    again.expect("the member's body finishes from values");
    assert!(
        !member_pass.is_empty() && !gather.is_empty(),
        "the member's tier 3 recorded {} samples and the gather {}: the split below would \
         see nothing",
        member_pass.len(),
        gather.len()
    );
    assert!(
        gate.is_empty(),
        "the at-rest check recorded {} samples: it reads the gather's census and runs none",
        gate.len()
    );
    assert!(
        gather.iter().all(|g| member_pass.binary_search(g).is_err()),
        "the gather recorded a sample of the member's tier 3: it carries that verdict and \
         runs none of it"
    );
    // What the gather carries was paid: the member's finish, inside the
    // evaluation, recorded every sample of its tier 3.
    let mut left = evaluated.clone();
    for sample in &member_pass {
        let at = left.binary_search(sample).unwrap_or_else(|_| {
            panic!("the evaluation never recorded the member's tier-3 sample {sample:?}")
        });
        left.remove(at);
    }
    let mut paid = gather.clone();
    paid.extend(member_pass.iter().cloned());
    paid.sort();
    assert_eq!(
        paid.len(),
        pass.len(),
        "the gather recorded {} samples and the member's tier 3 {}, tier 3′ {}: the two must \
         pay tier 3′ once between them",
        gather.len(),
        member_pass.len(),
        pass.len()
    );
    assert!(
        paid == pass,
        "the gather's samples and the member's are not tier 3′'s, sample for sample"
    );
}
