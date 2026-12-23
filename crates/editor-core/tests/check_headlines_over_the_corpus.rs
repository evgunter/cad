//! **The headlines real documents' findings get**: every finding the
//! checks report over the corpus says a headline within its budget, each
//! entity in it within an entity's, and no two entities shown alike.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::blocks::run;
use crate::corpus;
use editor_core::coincide::{NamedCell, cells_apart};
use editor_core::{CheckEvidence, CheckFinding, ChecksConfig, Speaker};
use geom_core::Tol;
use test_utils::refusal::{ENTITY_BUDGET, HEADLINE_BUDGET};

/// `text` as the Checks window shows it: with no id.
fn as_shown(text: &str) -> String {
    let mut shown = String::new();
    for word in text.split(' ') {
        let id = word.trim_matches(|c: char| !c.is_ascii_alphanumeric());
        if id.len() == 12 && id.bytes().all(|b| b.is_ascii_hexdigit()) {
            // An id in parentheses goes with them; what follows it stands
            // against the word before.
            let aside = word.strip_prefix('(');
            let rest = aside.unwrap_or(word).trim_start_matches(id);
            shown.push_str(match aside {
                Some(_) => rest.trim_start_matches(')'),
                None => rest,
            });
        } else {
            if !shown.is_empty() {
                shown.push(' ');
            }
            shown.push_str(word);
        }
    }
    shown
}

/// The cells `finding`'s headline names, each as it says it; none for a
/// finding about whole bodies.
fn cells(finding: &CheckFinding, by: Speaker<'_>) -> Vec<(NamedCell, String)> {
    let part = finding.subject.through_a_part();
    match &finding.evidence {
        CheckEvidence::UnprovenCoincidence { row, .. } => {
            let cells: Vec<&NamedCell> = row.cells.iter().collect();
            let said = cells_apart(&cells, part, by);
            row.cells
                .iter()
                .cloned()
                .zip(said.iter().map(ToString::to_string))
                .collect()
        }
        CheckEvidence::CarriedCoincidence { finding } => {
            self::cells(&finding.finding, Speaker::of(&**finding.doc.get()))
        }
        _ => Vec::new(),
    }
}

/// **What `finding`'s headline has too much of**, said by `by`: words of
/// its own past [`HEADLINE_BUDGET`], each entity counted as one, an entity
/// past [`ENTITY_BUDGET`], and two different entities shown alike.
pub(crate) fn overlong(name: &str, finding: &CheckFinding, by: Speaker<'_>) -> Vec<String> {
    let headline = finding.headline(by).to_string();
    let words = |text: &str| as_shown(text).split_whitespace().count();
    let cells = cells(finding, by);
    let mut problems = Vec::new();
    let mut own = headline.clone();
    // Longest first: one entity's words can open another's.
    let mut said: Vec<&str> = cells.iter().map(|(_, said)| said.as_str()).collect();
    said.sort_by_key(|said| core::cmp::Reverse(said.len()));
    for said in said {
        assert!(headline.contains(said), "{name}: {said:?} in {headline}");
        own = own.replace(said, "ENTITY");
        if words(said) > ENTITY_BUDGET {
            problems.push(format!(
                "{name}: an entity of {} words, over {ENTITY_BUDGET}: {said}",
                words(said)
            ));
        }
    }
    if words(&own) > HEADLINE_BUDGET {
        problems.push(format!(
            "{name}: a headline of {} words of its own, over {HEADLINE_BUDGET}: {headline}",
            words(&own)
        ));
    }
    for (i, (cell, said)) in cells.iter().enumerate() {
        for (other, theirs) in &cells[..i] {
            if other != cell && as_shown(theirs) == as_shown(said) {
                problems.push(format!("{name}: two entities shown alike: {headline}"));
            }
        }
    }
    problems
}

/// The corpus is dealt over this many tests: its checks cost minutes.
const PARTS: usize = 4;

/// [`overlong`] over the findings of every corpus document at an index
/// congruent to `part` mod [`PARTS`].
fn the_headlines_over_the_corpus(part: usize) {
    let documents = corpus::documents()
        .into_iter()
        .chain(corpus::stage6_beside_the_registry());
    let (mut problems, mut read) = (Vec::new(), 0);
    for (_, doc) in documents.enumerate().filter(|(i, _)| i % PARTS == part) {
        let Ok(report) = editor_core::run_checks(
            &doc.doc,
            &run(&doc.doc),
            &ChecksConfig::default(),
            &editor_core::Stop::default(),
            Tol::witness(),
        ) else {
            continue;
        };
        let by = Speaker::of(&doc.doc);
        for finding in &report.findings {
            read += 1;
            eprintln!(
                "HEADLINE {}: {}",
                doc.name,
                as_shown(&finding.headline(by).to_string())
            );
            problems.extend(overlong(doc.name, finding, by));
        }
    }
    assert!(read > 0, "the deal holds a document with a finding");
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// **Every finding the checks report over the corpus has a headline
/// within its budget** ([`overlong`]), names and all.
///
/// *Breaks if* a headline says what its fold holds, an entity is said
/// with the history its name carries, or two entities only an id parts
/// are said alike.
#[test]
fn every_corpus_findings_headline_fits_part_0() {
    the_headlines_over_the_corpus(0);
}

/// [`every_corpus_findings_headline_fits_part_0`], the second deal.
#[test]
fn every_corpus_findings_headline_fits_part_1() {
    the_headlines_over_the_corpus(1);
}

/// The third deal.
#[test]
fn every_corpus_findings_headline_fits_part_2() {
    the_headlines_over_the_corpus(2);
}

/// The fourth deal.
#[test]
fn every_corpus_findings_headline_fits_part_3() {
    the_headlines_over_the_corpus(3);
}
