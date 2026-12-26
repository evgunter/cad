//! **Every use that a product makes of a part has to have a place.**
//!
//! A use answers to a placement of its own: one that puts a representation
//! of the part into a representation of the product that uses it, and that
//! the file links to this use or to none. A link to another use is that
//! one's, however many it has, and one that has more than it is uses is
//! said. A product that no representation is of has nothing to place: each
//! of its uses is one of its parts', by the product that holds it.
//!
//! A use with none is a copy that the shape returned lacks, so it refuses,
//! with two exceptions, which are said. Where it is the part's one use and
//! nothing moves the part, the copy returned is that use, with no place
//! stated. And of a part that no shape read is known to be of, nothing can
//! be counted.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use super::kinds::{self, QUANTIFIED, Relation};
use super::{Read, Standing};
use crate::entities::{Edge, Resolver, as_real, instance_name};
use crate::error::StepImportError;
use crate::parse::{Instance, StepFile, Value};
use crate::{PassedOver, PassedOverWhy};

/// **The definition that each relationship is linked to**, by
/// `CONTEXT_DEPENDENT_SHAPE_REPRESENTATION(#relationship, #shape)` and
/// `PRODUCT_DEFINITION_SHAPE(name, description, #definition)`: the use that
/// a placement is of. The link is description, so a file that omits it or
/// writes it in another form links nothing, and does not refuse.
fn links(file: &StepFile) -> BTreeMap<u64, u64> {
    let of = |shape: u64| file.data.get(&shape).and_then(kinds::shape_of);
    let mut links = BTreeMap::new();
    for (kw, args) in file.data.values().flat_map(|i| &i.records) {
        if let ("CONTEXT_DEPENDENT_SHAPE_REPRESENTATION", [Value::Ref(rel), Value::Ref(shape)]) =
            (kw.as_str(), args.as_slice())
            && let Some(of) = of(*shape)
        {
            links.insert(*rel, of);
        }
    }
    links
}

/// The use of a part that each relationship is linked to, for the A7
/// record.
pub(in crate::entities) fn linked(file: &StepFile) -> BTreeMap<u64, u64> {
    let mut links = links(file);
    links.retain(|_, of| relates(file, *of) == Some(Relation::Use));
    links
}

/// What the relationship `id` says, if the file has it and it is known.
fn relates(file: &StepFile, id: u64) -> Option<Relation> {
    file.data.get(&id).and_then(kinds::relation)
}

/// **Which representations are of which product**, and which of them state
/// one shape in one frame.
///
/// A relationship with no transformation ties two representations. It ties
/// a part's own shape to another statement of it, and as well a part's to
/// that of the assembly that holds it, so it carries a product's name only
/// onto representations that are shown as no product's.
///
/// Where no record shows a shape of a part, a placement linked to a use of it
/// does: what it places is that part's. That holds however else the file
/// says it, as by another definition of the same part. In the same way it
/// shows which representation is the holder's, if that one is shown as no
/// other's.
pub(super) struct Ties {
    /// The least id of the tied representations that each unshown one is
    /// of.
    group: BTreeMap<u64, u64>,
    /// The groups that each group is tied to and states one shape with.
    beside: BTreeMap<u64, BTreeSet<u64>>,
    /// The product definitions that each group is of.
    products: BTreeMap<u64, BTreeSet<u64>>,
    /// The product definitions that some representation is of.
    showing: BTreeSet<u64>,
}

impl Ties {
    pub(super) fn of(file: &StepFile, edges: &[Edge]) -> Self {
        let mut shown: BTreeMap<u64, BTreeSet<u64>> = BTreeMap::new();
        let mut tied: Vec<(u64, u64)> = Vec::new();
        for instance in file.data.values() {
            if let Some((shape, rep)) = kinds::stated_by(instance)
                && let Some(product) = file.data.get(&shape).and_then(kinds::shape_of)
            {
                shown.entry(rep).or_default().insert(product);
            }
            let moves = (instance.records.iter())
                .any(|(kw, _)| kw == "REPRESENTATION_RELATIONSHIP_WITH_TRANSFORMATION");
            let ties = !moves && kinds::relation(instance) == Some(Relation::Tie);
            for (_, args) in &instance.records {
                if let [_, _, Value::Ref(one), Value::Ref(other)] = args.as_slice()
                    && ties
                {
                    tied.push((*one, *other));
                }
            }
        }
        let by_record = Self::by(&shown, &tied);
        let links = links(file);
        let mut by_link = Vec::new();
        for edge in edges {
            let Some((whole, part)) = (links.get(&edge.id))
                .and_then(|of| file.data.get(of))
                .filter(|of| kinds::relation(of) == Some(Relation::Use))
                .and_then(ends)
            else {
                continue;
            };
            if !by_record.shows(part) {
                by_link.push((edge.rep, part));
            }
            if !by_record.shows(whole) && by_record.products(edge.into).is_none() {
                by_link.push((edge.into, whole));
            }
        }
        if by_link.is_empty() {
            return by_record;
        }
        for (rep, product) in by_link {
            shown.entry(rep).or_default().insert(product);
        }
        Self::by(&shown, &tied)
    }

    /// The ties `tied` between representations, of which `shown` are shown
    /// as these products'.
    fn by(shown: &BTreeMap<u64, BTreeSet<u64>>, tied: &[(u64, u64)]) -> Self {
        // The unshown ones that are tied through one another are one group,
        // and each shown one is a group of its own.
        let mut among: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
        for &(one, other) in tied {
            if !shown.contains_key(&one) && !shown.contains_key(&other) {
                among.entry(one).or_default().push(other);
                among.entry(other).or_default().push(one);
            }
        }
        let mut group: BTreeMap<u64, u64> = BTreeMap::new();
        for &least in among.keys() {
            let mut left = vec![least];
            while let Some(rep) = left.pop() {
                if let Entry::Vacant(new) = group.entry(rep) {
                    new.insert(least);
                    left.extend(among.get(&rep).into_iter().flatten());
                }
            }
        }
        let mut ties = Self {
            group,
            beside: BTreeMap::new(),
            products: shown.clone(),
            showing: BTreeSet::new(),
        };
        for &(one, other) in tied {
            let (a, b) = (ties.group_of(one), ties.group_of(other));
            let one_shape = match (shown.get(&one), shown.get(&other)) {
                (Some(a), Some(b)) => !a.is_disjoint(b),
                _ => true,
            };
            if a == b || !one_shape {
                continue;
            }
            for (from, to) in [(a, b), (b, a)] {
                ties.beside.entry(from).or_default().insert(to);
                if let Some(products) = shown.get(&from) {
                    ties.products.entry(to).or_default().extend(products);
                }
            }
        }
        ties.showing = shown.values().flatten().copied().collect();
        ties
    }

    fn group_of(&self, rep: u64) -> u64 {
        self.group.get(&rep).copied().unwrap_or(rep)
    }

    /// Whether the file ties `one` and `other` as one shape in one frame.
    pub(super) fn tied(&self, one: u64, other: u64) -> bool {
        let (one, other) = (self.group_of(one), self.group_of(other));
        one == other || self.beside.get(&one).is_some_and(|b| b.contains(&other))
    }

    /// The products that `rep` is of.
    fn products(&self, rep: u64) -> Option<&BTreeSet<u64>> {
        self.products.get(&self.group_of(rep))
    }

    /// Whether some representation is `product`'s.
    fn shows(&self, product: u64) -> bool {
        self.showing.contains(&product)
    }

    /// Whether `rep` can be `product`'s: it is, or it is shown as no
    /// product's.
    fn may_be(&self, rep: u64, product: u64) -> bool {
        self.products(rep).is_none_or(|of| of.contains(&product))
    }
}

/// The entries that [`holders`] makes in all.
// work-bound: cap — past it the products left are read as holding their own parts, whose uses then lack a place and refuse
const HOLDERS: usize = 1 << 16;

/// **Which products hold what each product with no representation holds**,
/// and how many times each does: up from it by its uses, through any that
/// have none either. Nothing can be placed into such a product, so what
/// places its parts places them into one of these. `uses` are the uses, each as many as is said beside it.
///
/// A product that nothing uses is a top, and one that is used within itself
/// has no top above it: neither is here.
fn holders(uses: &[(Use, usize)], ties: &Ties) -> BTreeMap<u64, BTreeMap<u64, usize>> {
    let mut used_by: BTreeMap<u64, Vec<(u64, usize)>> = BTreeMap::new();
    let mut parts_of: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
    for (of, many) in uses {
        if !ties.shows(of.part) {
            used_by.entry(of.part).or_default().push((of.whole, *many));
            parts_of.entry(of.whole).or_default().push(of.part);
        }
    }
    // Each once all that use it are done.
    let mut waits: BTreeMap<u64, usize> = (used_by.iter())
        .map(|(&part, by)| {
            let bare = by.iter().filter(|(whole, _)| used_by.contains_key(whole));
            (part, bare.count())
        })
        .collect();
    let mut left: Vec<u64> = (waits.iter())
        .filter(|(_, waits)| **waits == 0)
        .map(|(&part, _)| part)
        .collect();
    let mut holders: BTreeMap<u64, BTreeMap<u64, usize>> = BTreeMap::new();
    let mut made = 0_usize;
    while let Some(part) = left.pop() {
        let mut above: BTreeMap<u64, usize> = BTreeMap::new();
        for &(whole, many) in used_by.get(&part).into_iter().flatten() {
            let own = BTreeMap::from([(whole, 1)]);
            for (&top, &times) in holders.get(&whole).unwrap_or(&own) {
                let sum = above.entry(top).or_default();
                *sum = sum.saturating_add(many.saturating_mul(times));
                made += 1;
            }
            if made > HOLDERS {
                return holders;
            }
        }
        holders.insert(part, above);
        for below in parts_of.get(&part).into_iter().flatten() {
            if let Some(waits) = waits.get_mut(below) {
                *waits -= 1;
                if *waits == 0 {
                    left.push(*below);
                }
            }
        }
    }
    holders
}

/// One use of `part` by `whole`.
#[derive(Clone, Copy, Debug)]
struct Use {
    id: u64,
    whole: u64,
    part: u64,
    /// The measure of how many it is, if it states one.
    quantity: Option<u64>,
}

/// What the file's relationships between products say.
#[derive(Default)]
struct Uses {
    all: Vec<Use>,
    /// The parts of each product.
    parts_of: BTreeMap<u64, Vec<u64>>,
}

impl Uses {
    /// Every use, in the file's order. A relationship between two products,
    /// or between two representations, of a kind that is not known is
    /// reported.
    fn of(r: &Resolver<'_>, file: &StepFile) -> Self {
        let mut uses = Self::default();
        for (&id, instance) in &file.data {
            let unknown = match kinds::relation(instance) {
                Some(Relation::Use) => match ends(instance) {
                    Some((whole, part)) => {
                        uses.parts_of.entry(whole).or_default().push(part);
                        uses.all.push(Use {
                            id,
                            whole,
                            part,
                            quantity: stated_quantity(instance),
                        });
                        false
                    }
                    None => true,
                },
                Some(_) => false,
                None => ends(instance).is_some_and(|(one, other)| {
                    let both = |is: &dyn Fn(&Instance) -> bool| {
                        [one, other]
                            .iter()
                            .all(|end| file.data.get(end).is_some_and(is))
                    };
                    both(&is_product) || both(&|i| kinds::representation(file, i).is_some())
                }),
            };
            if unknown {
                say(r, id, instance, PassedOverWhy::Unknown);
            }
        }
        uses
    }

    /// The products whose own shape, or a part's of theirs at any depth, was
    /// read.
    fn with_content(&self, read: &Read<'_>, ties: &Ties) -> BTreeSet<u64> {
        let mut wholes: BTreeMap<u64, Vec<u64>> = BTreeMap::new();
        for (&whole, parts) in &self.parts_of {
            for &part in parts {
                wholes.entry(part).or_default().push(whole);
            }
        }
        let own = (read.roots.reps.keys()).filter_map(|&rep| ties.products(rep));
        let mut left: Vec<u64> = own.flatten().copied().collect();
        let mut found = BTreeSet::new();
        while let Some(product) = left.pop() {
            if found.insert(product) {
                left.extend(wholes.get(&product).into_iter().flatten());
            }
        }
        found
    }
}

/// The two things that a relationship relates: the first two references
/// that follow the texts it begins with.
fn ends(instance: &Instance) -> Option<(u64, u64)> {
    instance.records.iter().find_map(|(_, args)| {
        let texts = (args.iter())
            .take_while(|v| matches!(v, Value::Str(_) | Value::Null))
            .count();
        match args.get(texts..) {
            Some([Value::Ref(one), Value::Ref(other), ..]) if texts >= 2 => Some((*one, *other)),
            _ => None,
        }
    })
}

/// Whether `instance` is a product definition.
fn is_product(instance: &Instance) -> bool {
    instance.records.iter().any(|(kw, _)| {
        matches!(
            kw.as_str(),
            "PRODUCT_DEFINITION" | "PRODUCT_DEFINITION_WITH_ASSOCIATED_DOCUMENTS"
        )
    })
}

/// The quantity that a use states, which is its record's last attribute
/// whether the record is simple or complex.
fn stated_quantity(instance: &Instance) -> Option<u64> {
    (instance.records.iter()).find_map(|(kw, args)| match (kw.as_str(), args.last()) {
        (QUANTIFIED, Some(Value::Ref(quantity))) => Some(*quantity),
        _ => None,
    })
}

/// Puts `instance` on the report.
fn say(r: &Resolver<'_>, id: u64, instance: &Instance, why: PassedOverWhy) {
    r.pass_over(PassedOver {
        id,
        keyword: instance_name(&instance.records),
        representation: None,
        why,
    });
}

/// **Matches every use to its placements** (module docs).
///
/// A use is as many as the quantity that it states ([`quantity()`]), and one
/// where it states none. Those of a product with no representation are its
/// parts' ([`holders`]). A `SPECIFIED_HIGHER_USAGE_OCCURRENCE` is none: it
/// picks one use out of a sub-assembly, by the use of the sub-assembly and
/// the one in it, and both are counted already. A placement of its own would
/// move that one use from where the other two put it, which is no more
/// copies, so it refuses.
///
/// # Errors
///
/// [`StepImportError::UsesUnplaced`], and what [`quantity()`] and a placed
/// higher use refuse as.
pub(super) fn matched(
    read: &Read<'_>,
    ties: &Ties,
    standing: &Standing,
) -> Result<(), StepImportError> {
    let Read { r, file, edges, .. } = *read;
    let links = links(file);
    for edge in edges {
        let of = links.get(&edge.id).and_then(|&of| relates(file, of));
        if of == Some(Relation::Picked) {
            return Err(StepImportError::Structure {
                id: edge.id,
                what: "a placement of one use of a part within a sub-assembly, which the \
                       sub-assembly's own placements put somewhere already — it moves that \
                       use and adds none, which this importer does not read",
            });
        }
    }
    let uses = Uses::of(r, file);
    if uses.all.is_empty() {
        return Ok(());
    }
    let with_content = uses.with_content(read, ties);

    let mut counted: Vec<(Use, usize)> = Vec::new();
    for &of in &uses.all {
        if with_content.contains(&of.part) {
            let many = of.quantity.map_or(Ok(1), |q| quantity(r, of.id, q))?;
            counted.push((of, many));
        } else {
            let part = r.instance(of.part, of.id)?;
            say(r, of.id, part, PassedOverWhy::NoShapeRead);
        }
    }
    let holders = holders(&counted, ties);
    let mut wanted: Vec<(Use, usize)> = Vec::new();
    for (of, many) in counted {
        if holders.contains_key(&of.part) {
            continue;
        }
        let Some(above) = holders.get(&of.whole) else {
            wanted.push((of, many));
            continue;
        };
        wanted.extend(
            (above.iter())
                .map(|(&whole, &times)| (Use { whole, ..of }, many.saturating_mul(times))),
        );
    }

    // Each use's own links first. The rest of its number is left over to
    // the placements that are linked to no use.
    let every: BTreeSet<u64> = uses.all.iter().map(|of| of.id).collect();
    let mut by_id: BTreeMap<u64, Vec<usize>> = BTreeMap::new();
    for (at, (of, _)) in wanted.iter().enumerate() {
        by_id.entry(of.id).or_default().push(at);
    }
    let mut answered = vec![0_usize; wanted.len()];
    let mut unlinked: Vec<&Edge> = Vec::new();
    for edge in edges {
        let Some(of) = links.get(&edge.id).filter(|of| every.contains(of)) else {
            unlinked.push(edge);
            continue;
        };
        let fits = |at: &usize| {
            let (of, _) = wanted[*at];
            ties.may_be(edge.rep, of.part) && ties.may_be(edge.into, of.whole)
        };
        let fitting = || by_id.get(of).into_iter().flatten().copied().filter(fits);
        // One that lacks a place still, if any does.
        let lacks = fitting().find(|&at| answered[at] < wanted[at].1);
        if let Some(at) = lacks.or_else(|| fitting().next()) {
            answered[at] += 1;
        }
    }
    // A relationship with no transform says that the part stands in its
    // holder where it stands in its own representation.
    let unmoved: BTreeSet<u64> = (links.iter())
        .filter(|(rel, _)| relates(file, **rel) == Some(Relation::Tie))
        .map(|(_, &of)| of)
        .collect();

    let mut counts: BTreeMap<u64, usize> = BTreeMap::new();
    let mut lacking: Vec<(Use, usize)> = Vec::new();
    let mut spare = Spare::default();
    let mut over: BTreeSet<u64> = BTreeSet::new();
    for (&(of, many), &answered) in wanted.iter().zip(&answered) {
        let total = counts.entry(of.part).or_default();
        *total = total.saturating_add(many);
        if answered > many && over.insert(of.id) {
            let part = r.instance(of.part, of.id)?;
            say(r, of.id, part, PassedOverWhy::PlacedMoreOften);
        }
        let left = many.saturating_sub(answered);
        if left > 0 {
            spare.wants(of, left);
            lacking.push((of, left));
        }
    }
    let mut given = spare.dealt(&unlinked, ties);

    let mut unplaced: BTreeMap<u64, (u64, usize)> = BTreeMap::new();
    for (of, left) in lacking {
        let given = given.entry((of.whole, of.part)).or_default();
        let missing = left.saturating_sub(*given);
        *given = given.saturating_sub(left);
        if missing > 0 {
            let part = unplaced.entry(of.part).or_insert((of.id, 0));
            part.1 = part.1.saturating_add(missing);
        }
    }
    let stands = Stands::of(read, ties, standing, &counts);
    let mut first_missing: Option<StepImportError> = None;
    for (&part, &(id, unplaced)) in &unplaced {
        let uses = counts.get(&part).copied().unwrap_or(unplaced);
        if uses > 1 || !stands.for_its_one_use(part) {
            first_missing.get_or_insert(StepImportError::UsesUnplaced {
                id,
                part,
                uses,
                unplaced,
            });
        } else if !unmoved.contains(&id) {
            say(r, id, r.instance(part, id)?, PassedOverWhy::StatesNoPlace);
        }
    }
    first_missing.map_or(Ok(()), Err)
}

/// The products whose shape cannot be their one use's: something places a
/// representation of theirs, so that no copy stands where it does, or
/// another product that is used has it too.
struct Stands(BTreeSet<u64>);

impl Stands {
    fn of(
        read: &Read<'_>,
        ties: &Ties,
        standing: &Standing,
        counts: &BTreeMap<u64, usize>,
    ) -> Self {
        let mut not = BTreeSet::new();
        let holders = read.edges.iter().map(|e| e.into);
        let filled: BTreeSet<u64> = read.roots.reps.keys().copied().chain(holders).collect();
        for rep in filled {
            let of = ties.products(rep).into_iter().flatten();
            let used: Vec<u64> = of.filter(|p| counts.contains_key(p)).copied().collect();
            if used.len() > 1 || standing.placed.contains(&rep) {
                not.extend(used);
            }
        }
        Self(not)
    }

    fn for_its_one_use(&self, part: u64) -> bool {
        !self.0.contains(&part)
    }
}

/// The uses that the placements linked to none may answer for, by the
/// product and its part.
#[derive(Default)]
struct Spare {
    wanted: BTreeMap<Pair, usize>,
    /// The products that lack a place for a part, by the part.
    wholes: BTreeMap<u64, BTreeSet<u64>>,
}

/// A product that lacks a place for a part, and the part.
type Pair = (u64, u64);

/// An edge that would move to a pair, and the pair that it would leave.
type Step = (usize, Option<Pair>);

/// How [`Spare::dealt`] has dealt the placements so far.
#[derive(Default)]
struct Dealt {
    /// The placements that each pair has.
    to: BTreeMap<Pair, Vec<usize>>,
    /// The pairs from which no placement can be moved on to one that lacks
    /// some. A pair once here stays: whatever could free it was tried.
    full: BTreeSet<Pair>,
}

impl Spare {
    fn wants(&mut self, of: Use, many: usize) {
        let wanted = self.wanted.entry((of.whole, of.part)).or_default();
        *wanted = wanted.saturating_add(many);
        self.wholes.entry(of.part).or_default().insert(of.whole);
    }

    /// **How many of `edges` each pair is given**, each edge to one pair
    /// that it fits and as many edges as can be. Which pair an edge goes to
    /// matters only where it fits several, since a representation is shown
    /// as two products' or as none's: then an edge dealt already is moved on
    /// where that lets one more be.
    fn dealt(&self, edges: &[&Edge], ties: &Ties) -> BTreeMap<Pair, usize> {
        let fits: Vec<Vec<Pair>> = (edges.iter())
            .map(|edge| {
                let parts = ties.products(edge.rep).into_iter().flatten();
                let mut fits = Vec::new();
                for &part in parts {
                    let Some(wholes) = self.wholes.get(&part) else {
                        continue;
                    };
                    match ties.products(edge.into) {
                        Some(into) => fits.extend(
                            (into.iter())
                                .filter(|whole| wholes.contains(whole))
                                .map(|&whole| (whole, part)),
                        ),
                        None => fits.extend(wholes.iter().map(|&whole| (whole, part))),
                    }
                }
                fits
            })
            .collect();
        let mut dealt = Dealt::default();
        for edge in 0..edges.len() {
            self.deal(edge, &fits, &mut dealt);
        }
        (dealt.to.into_iter())
            .map(|(pair, edges)| (pair, edges.len()))
            .collect()
    }

    /// Gives `edge` to a pair, moving others on where it has to.
    fn deal(&self, edge: usize, fits: &[Vec<Pair>], dealt: &mut Dealt) {
        // The pairs reached, each from the edge that would move to it; that
        // edge's own pair is the one it leaves.
        let mut reached: BTreeMap<Pair, Step> = BTreeMap::new();
        let mut left = VecDeque::from([(edge, None)]);
        while let Some((moving, leaves)) = left.pop_front() {
            for &pair in &fits[moving] {
                if dealt.full.contains(&pair) || reached.contains_key(&pair) {
                    continue;
                }
                reached.insert(pair, (moving, leaves));
                let has = dealt.to.entry(pair).or_default();
                if has.len() < self.wanted.get(&pair).copied().unwrap_or(0) {
                    // Every edge on the way here moves one pair on.
                    let mut to = Some(pair);
                    while let Some(pair) = to {
                        let Some(&(moving, leaves)) = reached.get(&pair) else {
                            break;
                        };
                        dealt.to.entry(pair).or_default().push(moving);
                        if let Some(from) = leaves {
                            dealt.to.entry(from).or_default().retain(|&e| e != moving);
                        }
                        to = leaves;
                    }
                    return;
                }
                left.extend(has.iter().map(|&other| (other, Some(pair))));
            }
        }
        dealt.full.extend(reached.into_keys());
    }
}

/// **How many uses the measure `id` of `occurrence` states**: a whole
/// number, one at least.
///
/// # Errors
///
/// [`StepImportError::MalformedRecord`] for a quantity that counts nothing,
/// such as a mass or half a part: how many copies it asks for is a guess.
fn quantity(r: &Resolver<'_>, occurrence: u64, id: u64) -> Result<usize, StepImportError> {
    let expected = "a count of the part's copies: MEASURE_WITH_UNIT(COUNT_MEASURE(n), #unit), \
                    n a whole number, one at least";
    let refuse = StepImportError::MalformedRecord { id, expected };
    let stated = r
        .instance(occurrence, id)?
        .records
        .iter()
        .find_map(|(kw, args)| match (kw.as_str(), args.first()) {
            ("MEASURE_WITH_UNIT", Some(Value::Typed(measure, value)))
                if matches!(measure.as_str(), "COUNT_MEASURE" | "NUMERIC_MEASURE") =>
            {
                value.first()
            }
            _ => None,
        });
    let Some(value) = stated else {
        return Err(refuse);
    };
    let n = as_real(id, value, expected)?;
    // Past any number of placements that a file could state, all are alike.
    if n >= 1.0 && n.fract() == 0.0 {
        Ok(n as usize)
    } else {
        Err(refuse)
    }
}
