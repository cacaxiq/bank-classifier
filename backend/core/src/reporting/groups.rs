//! Transactions of the same place, whatever numbers their descriptions have
//! (architecture 5.2). Calculated at every reading; the key is never sent.

use std::cmp::Reverse;
use std::collections::HashMap;
use std::ops::Range;

use super::group_text::Descriptions;
use super::{
    CategorizedTransactionReader, CountedAs, ListedTransaction, SummaryFilter, TransactionFilter,
};
use crate::categorization::Rule;
use crate::ports::{CurrentOwner, StoreFailure};
use crate::shared::{normalize, without_invisible, Direction, Money, OwnerId, Page};

/// How many groups a summary tells.
const TOP: u32 = 10;
/// Fewer in a row are a code, and not the name of who was paid.
const MIN_LETTERS_OF_A_NAME: usize = 3;

/// The transactions of one place.
#[derive(Clone, PartialEq, Eq)]
pub struct Group {
    /// The id of its most recent transaction.
    pub id: String,
    pub name: String,
    /// The text to propose for a rule.
    pub rule_text: String,
    pub transaction_count: u32,
    /// As a positive amount.
    pub total: Money,
    /// Of one transaction, to the nearest cent.
    pub average: Money,
    /// The one of all its transactions; absent when they are in several.
    pub category: Option<GroupCategory>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GroupCategory {
    pub id: String,
    pub name: String,
}

pub struct GroupPage {
    pub items: Vec<Group>,
    /// Of all the groups, not of the page.
    pub total_count: u32,
}

/// The places where the money of the current owner went, or came from.
pub struct ListGroups<'a> {
    pub transactions: &'a dyn CategorizedTransactionReader,
    pub current_owner: &'a dyn CurrentOwner,
}

impl ListGroups<'_> {
    pub fn run(
        &self,
        filter: &SummaryFilter,
        direction: Direction,
        page: Page,
    ) -> Result<GroupPage, StoreFailure> {
        let owner = self.current_owner.current_owner();
        groups_of(self.transactions, &owner, filter, direction, page)
    }
}

/// The transactions of one group, as it is listed.
pub struct FindGroup<'a> {
    pub transactions: &'a dyn CategorizedTransactionReader,
    pub current_owner: &'a dyn CurrentOwner,
}

impl FindGroup<'_> {
    /// Their ids. Nothing when the owner has no transaction with the id of the
    /// group.
    pub fn run(
        &self,
        group_id: &str,
        filter: &SummaryFilter,
        direction: Direction,
    ) -> Result<Option<Vec<String>>, StoreFailure> {
        let owner = self.current_owner.current_owner();
        let named = self.transactions.find(&owner, &[group_id.to_string()])?;
        let Some(key) = named.first().map(|one| group_key(&one.description)) else {
            return Ok(None);
        };
        let listed = counted(self.transactions, &owner, filter, direction)?.into_iter();
        let of_group = listed.filter(|one| group_key(&one.description) == key);
        Ok(Some(of_group.map(|one| one.id).collect()))
    }
}

/// The groups where most money went.
pub(super) fn top_spending_groups(
    transactions: &dyn CategorizedTransactionReader,
    owner: &OwnerId,
    filter: &SummaryFilter,
) -> Result<Vec<Group>, StoreFailure> {
    let page = Page {
        limit: TOP,
        offset: 0,
    };
    Ok(groups_of(transactions, owner, filter, Direction::Out, page)?.items)
}

/// Internal transfers are left out: the money is still of the owner.
fn counted(
    transactions: &dyn CategorizedTransactionReader,
    owner: &OwnerId,
    filter: &SummaryFilter,
    direction: Direction,
) -> Result<Vec<ListedTransaction>, StoreFailure> {
    // The list behind the figures of a group.
    let counted = TransactionFilter {
        account_id: filter.account_id.clone(),
        from: filter.from,
        to: filter.to,
        direction: Some(direction),
        counted_as: Some(CountedAs::Counted),
        ..TransactionFilter::default()
    };
    transactions.listed(owner, &counted)
}

fn groups_of(
    transactions: &dyn CategorizedTransactionReader,
    owner: &OwnerId,
    filter: &SummaryFilter,
    direction: Direction,
    page: Page,
) -> Result<GroupPage, StoreFailure> {
    let places = places(counted(transactions, owner, filter, direction)?);
    // The store holds far fewer than this can count.
    let total_count = u32::try_from(places.len()).unwrap_or(u32::MAX);
    let of_page = places.into_iter().skip(page.offset as usize);
    let of_page: Vec<_> = of_page.take(page.limit as usize).collect();
    let mut items = Vec::with_capacity(of_page.len());
    if !of_page.is_empty() {
        let all = TransactionFilter {
            direction: Some(direction),
            ..TransactionFilter::default()
        };
        let all = Descriptions::of(&transactions.listed(owner, &all)?);
        items.extend(of_page.into_iter().map(|place| place.group(&all)));
    }
    Ok(GroupPage { items, total_count })
}

/// The transactions of a group, before its rule text is looked for, which
/// takes longer than all the rest.
struct Place {
    newest: ListedTransaction,
    count: u32,
    total: i64,
    is_in_one_category: bool,
}

/// The largest total first, then by name. `transactions` are all of the same
/// direction.
fn places(transactions: Vec<ListedTransaction>) -> Vec<Place> {
    let mut groups: HashMap<String, Vec<ListedTransaction>> = HashMap::new();
    for transaction in transactions {
        let key = group_key(&transaction.description);
        groups.entry(key).or_default().push(transaction);
    }
    let mut groups: Vec<_> = groups
        .into_iter()
        .map(|(key, transactions)| {
            let total: i64 = transactions.iter().map(|one| one.amount.cents()).sum();
            (Reverse(total.abs()), key, transactions)
        })
        .collect();
    // The key is the name, normalized.
    groups.sort_unstable_by(|one, other| (one.0, &one.1).cmp(&(other.0, &other.1)));
    groups
        .into_iter()
        .filter_map(|(Reverse(total), _, transactions)| Place::of(total, transactions))
        .collect()
}

impl Place {
    /// Nothing without a transaction.
    fn of(total: i64, transactions: Vec<ListedTransaction>) -> Option<Self> {
        // The store holds far fewer than this can count.
        let count = u32::try_from(transactions.len()).unwrap_or(u32::MAX);
        let first = transactions.first()?.category_id.clone();
        let is_in_one_category = transactions.iter().all(|one| one.category_id == first);
        let newest = transactions.into_iter().min_by(|one, other| {
            let by_date = other.movement_date.cmp(&one.movement_date);
            by_date.then_with(|| one.id.cmp(&other.id))
        })?;
        Some(Place {
            newest,
            count,
            total,
            is_in_one_category,
        })
    }

    fn group(self, all: &Descriptions) -> Group {
        let Place { newest, count, .. } = self;
        Group {
            name: group_name(&newest.description),
            rule_text: all.rule_text(&newest.description),
            id: newest.id,
            transaction_count: count,
            total: Money::from_cents(self.total),
            average: Money::from_cents(average(self.total, count.into())),
            category: self.is_in_one_category.then_some(GroupCategory {
                id: newest.category_id,
                name: newest.category_name,
            }),
        }
    }
}

/// To the nearest cent, half a cent away from zero. `count` is not zero.
fn average(total: i64, count: i64) -> i64 {
    let (whole, rest) = (total / count, total % count);
    let is_rounded = rest.abs() >= count - rest.abs();
    whole + if is_rounded { total.signum() } else { 0 }
}

/// What the descriptions of one place have in common: the normalized
/// description without its numbers, but for one that says who was paid, and
/// without the punctuation that was between them. When neither a letter nor
/// such a number is left, the normalized description itself, so that rows that
/// are only a number are not all put together.
pub(super) fn group_key(description: &str) -> String {
    let normalized = normalize(description);
    let left = without_numbers(&normalized);
    let has_name = |piece: &&str| piece.chars().any(char::is_alphanumeric);
    let pieces: Vec<_> = left.split_whitespace().filter(has_name).collect();
    let key = pieces.join(" ");
    if names_a_place(&key) {
        key
    } else {
        normalized
    }
}

/// The name of the group of a transaction: its description as it is written,
/// without the numbers that the key leaves out.
fn group_name(description: &str) -> String {
    let left = without_numbers(&without_invisible(description));
    let name = left.split_whitespace().collect::<Vec<_>>().join(" ");
    if names_a_place(&name) {
        name
    } else {
        description.to_string()
    }
}

/// The first number that says who was paid: with what is written from the
/// number before it, and alone. The first can be the text of a rule.
pub(super) fn kept_number(visible: &str) -> Option<(String, String)> {
    let number = numbers_of_places(visible).into_iter().next()?;
    let before = &visible[..number.kept.start];
    let start = before.rfind(|one: char| one.is_ascii_digit());
    let text = &visible[start.map_or(0, |digit| digit + 1)..number.kept.end];
    // The end is what tells it from the others.
    let too_many = text.chars().count().saturating_sub(Rule::MAX_TEXT_LENGTH);
    let cut: String = text.chars().skip(too_many).collect();
    let is_around = |one: char| !one.is_alphanumeric() && one != '+';
    let written = cut.trim_start_matches(is_around).to_string();
    Some((written, visible[number.kept].to_string()))
}

/// After `without_numbers`: a number is still there only when it was kept.
fn names_a_place(text: &str) -> bool {
    let is_name = |one: char| one.is_alphabetic() || one.is_ascii_digit();
    text.chars().any(is_name)
}

/// Without its digits, but for the numbers that say who was paid.
fn without_numbers(text: &str) -> String {
    let drop_digits = |text: &str| text.replace(|one: char| one.is_ascii_digit(), "");
    let mut left = String::with_capacity(text.len());
    let mut position = 0;
    for number in numbers_of_places(text) {
        left += &drop_digits(&text[position..number.kept.start]);
        left += &text[number.kept.clone()];
        if number.end > number.kept.end {
            // What was between the two numbers kept the rest apart.
            left.push(' ');
        }
        position = number.end;
    }
    left + &drop_digits(&text[position..])
}

/// A number that tells one place from another (SP-009, Behavior 1a). Positions
/// in the text.
struct PlaceNumber {
    kept: Range<usize>,
    /// After the reference too, which is of one payment.
    end: usize,
}

/// The mobile numbers and the entities of payments of services that have no
/// name after them. With one, the name says who was paid and the number can
/// change.
fn numbers_of_places(text: &str) -> Vec<PlaceNumber> {
    let runs = digit_runs(text);
    let mut found = Vec::new();
    let mut next = 0;
    while let Some(run) = runs.get(next) {
        if let Some(reference_runs) = reference_after(text, &runs[next..]) {
            next += reference_runs;
            let end = runs[next].end;
            found.push(PlaceNumber {
                kept: run.clone(),
                end,
            });
        } else if is_mobile(&text[run.clone()]) {
            let has_plus = text[run.clone()].starts_with("351") && text[..run.start].ends_with('+');
            found.push(PlaceNumber {
                kept: run.start - usize::from(has_plus)..run.end,
                end: run.end,
            });
        }
        next += 1;
    }
    found.retain(|number| !has_name(&text[number.end..]));
    found
}

/// Where each sequence of digits is.
fn digit_runs(text: &str) -> Vec<Range<usize>> {
    let mut runs: Vec<Range<usize>> = Vec::new();
    let digits = text
        .bytes()
        .enumerate()
        .filter(|(_, one)| one.is_ascii_digit());
    for (position, _) in digits {
        match runs.last_mut() {
            Some(run) if run.end == position => run.end += 1,
            _ => runs.push(position..position + 1),
        }
    }
    runs
}

/// Nine digits that begin as those of a mobile number in Portugal, alone or
/// after the code of the country.
fn is_mobile(digits: &str) -> bool {
    let number = match digits.len() {
        12 => digits.strip_prefix("351"),
        14 => digits.strip_prefix("00351"),
        _ => Some(digits),
    };
    number.is_some_and(|number| {
        number.len() == 9
            && ["91", "92", "93", "96"]
                .iter()
                .any(|it| number.starts_with(it))
    })
}

/// In how many sequences the reference of nine digits is written, when the
/// first of `runs` is an entity of five and has one after it, with only `/` or
/// spaces between them. Banks write it whole or in three parts.
fn reference_after(text: &str, runs: &[Range<usize>]) -> Option<usize> {
    let between = |one: &Range<usize>, other: &Range<usize>| &text[one.end..other.start];
    let entity = runs.first().filter(|run| run.len() == 5)?;
    let first = runs.get(1)?;
    let is_apart = |one: char| one == '/' || one.is_whitespace();
    if !between(entity, first).chars().all(is_apart) {
        return None;
    }
    let is_in_parts = || {
        runs.get(1..4).is_some_and(|parts| {
            parts.iter().all(|part| part.len() == 3)
                && parts.windows(2).all(|two| between(&two[0], &two[1]) == " ")
        })
    };
    match first.len() {
        9 => Some(1),
        3 if is_in_parts() => Some(3),
        _ => None,
    }
}

/// As the rule text looks for one: a part without digits with enough letters.
fn has_name(text: &str) -> bool {
    text.split(|one: char| one.is_ascii_digit())
        .any(|part| part.chars().filter(|one| one.is_alphabetic()).count() >= MIN_LETTERS_OF_A_NAME)
}

#[cfg(test)]
mod tests {
    use time::{Date, Month};

    use super::*;

    #[test]
    fn sp012_the_key_leaves_out_case_accents_spaces_and_digits() {
        for (description, key) in [
            ("COMPRA 1234 PINGO DOCE GAIA", "compra pingo doce gaia"),
            ("Compra 5521 Pingo  Doce Gaia", "compra pingo doce gaia"),
            ("FARMÁCIA São João 7", "farmacia sao joao"),
            ("LOJA22", "loja"),
            ("12 LOJA 3 AZUL 4", "loja azul"),
            // No letter is left.
            ("123456", "123456"),
            ("12/03  99", "12/03 99"),
            ("***", "***"),
            // One letter is enough.
            ("1234 A", "a"),
        ] {
            assert_eq!(group_key(description), key, "{description:?}");
        }
    }

    #[test]
    fn sp012_the_name_is_the_description_without_its_digits() {
        for (description, name) in [
            ("Compra 5521 Pingo  Doce Gaia", "Compra Pingo Doce Gaia"),
            ("FARMÁCIA 7", "FARMÁCIA"),
            ("123456", "123456"),
            ("12/03 99", "12/03 99"),
        ] {
            assert_eq!(group_name(description), name, "{description:?}");
        }
    }

    #[test]
    fn sp009_the_average_is_rounded_half_away_from_zero() {
        for (total, count, expected) in [
            (200, 2, 100),
            (201, 2, 101),
            (-201, 2, -101),
            (100, 3, 33),
            (200, 3, 67),
            (-100, 3, -33),
            (-200, 3, -67),
            (1, 3, 0),
            (0, 5, 0),
            (7, 1, 7),
            (i64::MAX, 1, i64::MAX),
        ] {
            assert_eq!(average(total, count), expected, "{total} / {count}");
        }
    }

    fn spent(id: &str, day: u8, description: &str, cents: i64) -> ListedTransaction {
        ListedTransaction {
            id: id.into(),
            movement_date: Date::from_calendar_date(2026, Month::March, day).unwrap(),
            description: description.into(),
            amount: Money::from_cents(-cents),
            category_id: "1".into(),
            category_name: "One".into(),
        }
    }

    fn grouped(transactions: Vec<ListedTransaction>) -> Vec<Group> {
        let all = Descriptions::of(&transactions);
        let places = places(transactions).into_iter();
        places.map(|place| place.group(&all)).collect()
    }

    fn told(groups: &[Group]) -> Vec<(&str, &str, u32, i64)> {
        groups
            .iter()
            .map(|one| {
                let total = one.total.cents();
                (&*one.id, &*one.name, one.transaction_count, total)
            })
            .collect()
    }

    #[test]
    fn sp012_a_group_is_named_by_its_most_recent_transaction() {
        let groups = grouped(vec![
            spent("a", 5, "Loja 1", 100),
            spent("c", 9, "loja 2", 10),
            spent("b", 9, "LOJA 3", 1),
        ]);
        assert_eq!(told(&groups), [("b", "LOJA", 3, 111)]);
        assert!(grouped(Vec::new()).is_empty());
    }

    #[test]
    fn sp012_the_largest_come_first_and_equal_ones_go_by_name() {
        let all = ["LOJA B", "água", "LOJA A"].map(|name| spent("x", 5, name, 100));
        let mut all = Vec::from(all);
        all.push(spent("x", 5, "ZEBRA", 101));
        let groups = grouped(all);
        let names: Vec<_> = groups.iter().map(|one| one.name.as_str()).collect();
        assert_eq!(names, ["ZEBRA", "água", "LOJA A", "LOJA B"]);
    }

    // S-006/AC-2
    #[test]
    fn sp009_a_group_has_a_category_only_when_it_has_one() {
        let of = |category: &str| ListedTransaction {
            category_id: category.into(),
            category_name: format!("Category {category}"),
            ..spent("x", 5, "LOJA", 1)
        };
        let category = |transactions| grouped(transactions).remove(0).category;
        let one = GroupCategory {
            id: "1".into(),
            name: "Category 1".into(),
        };
        assert_eq!(category(vec![of("1")]), Some(one.clone()));
        assert_eq!(category(vec![of("1"), of("1")]), Some(one));
        assert_eq!(category(vec![of("1"), of("1"), of("2")]), None);
    }

    #[test]
    fn sp009_money_in_is_told_as_it_is() {
        let groups = grouped(vec![spent("a", 5, "LOJA", -5), spent("b", 4, "LOJA", -2)]);
        assert_eq!(told(&groups), [("a", "LOJA", 2, 7)]);
        // 3,5 cents.
        assert_eq!(groups[0].average.cents(), 4);
        let nothing = grouped(vec![spent("a", 5, "LOJA", 0)]);
        assert_eq!(told(&nothing), [("a", "LOJA", 1, 0)]);
    }

    /// This many digits, put together here: nobody's number.
    fn digits(first: &str, count: usize) -> String {
        format!("{first}{}7", "0".repeat(count - first.len() - 1))
    }

    /// The rule text of a description that is the only one.
    fn alone(description: &str) -> String {
        grouped(vec![spent("a", 1, description, 1)])
            .remove(0)
            .rule_text
    }

    /// Key, name and rule text.
    fn reading(description: &str) -> [String; 3] {
        [
            group_key(description),
            group_name(description),
            alone(description),
        ]
    }

    // SP-009, Behavior 1a
    #[test]
    fn sp009_which_numbers_say_who_was_paid() {
        // 8, 9 and 10 digits, each beginning, with and without the country.
        for (number, is_kept) in [
            (digits("91", 8), false),
            (digits("91", 9), true),
            (digits("91", 10), false),
            (digits("92", 9), true),
            (digits("93", 9), true),
            (digits("96", 9), true),
            (digits("90", 9), false),
            (digits("94", 9), false),
            (digits("95", 9), false),
            (digits("97", 9), false),
            (digits("21", 9), false),
            (digits("35191", 11), false),
            (digits("35191", 12), true),
            (digits("35191", 13), false),
            (digits("35121", 12), false),
            (digits("0035196", 13), false),
            (digits("0035196", 14), true),
            (digits("0035121", 14), false),
            (digits("+35193", 13), true),
        ] {
            let whole = format!("MBWAY {number}");
            let expected = match is_kept {
                true => [whole.to_lowercase(), whole.clone(), whole.clone()],
                false => ["mbway".into(), "MBWAY".into(), "MBWAY".into()],
            };
            assert_eq!(reading(&whole), expected, "{number}");
        }
        // In parts it is no mobile number.
        let apart = format!("MBWAY {} 000 007", "910");
        assert_eq!(group_key(&apart), "mbway");
    }

    // SP-009, Behavior 1a
    #[test]
    fn sp009_a_number_with_a_name_after_it_says_nothing() {
        let (ana, rui) = (digits("91", 9), digits("96", 9));
        let mut seen = 0;
        for (description, key) in [
            (format!("TRF MBWAY {ana} JOANA"), "trf mbway joana".into()),
            (
                format!("TRF MBWAY {ana} 12 JOANA"),
                "trf mbway joana".into(),
            ),
            // Three letters are a name, two are not.
            (format!("MBWAY {ana} ANA"), "mbway ana".into()),
            (format!("MBWAY {ana} AN"), format!("mbway {ana} an")),
            (format!("MBWAY {ana} A1N1A"), format!("mbway {ana} ana")),
            // Before it.
            (format!("JOANA {ana}"), format!("joana {ana}")),
            (format!("REF{ana}"), format!("ref{ana}")),
            // Two of them: both tell.
            (format!("MBWAY {ana} {rui}"), format!("mbway {ana} {rui}")),
            (
                format!("MBWAY {ana} JOANA {rui}"),
                format!("mbway joana {rui}"),
            ),
            // The other numbers go, with what was between their digits.
            (format!("MBWAY 05/03 {ana}"), format!("mbway {ana}")),
            (ana.clone(), ana.clone()),
            ("COMPRA 05/03 ZARA".into(), "compra zara".into()),
            ("COMPRA ZARA".into(), "compra zara".into()),
            ("COMPRA - ZARA & FILHOS".into(), "compra zara filhos".into()),
            (
                "COMPRA 1234 PINGO DOCE GAIA".into(),
                "compra pingo doce gaia".into(),
            ),
        ] {
            assert_eq!(group_key(&description), key, "{description}");
            seen += 1;
        }
        assert_eq!(seen, 15);
    }

    // SP-009, Behavior 1a and TC-2
    #[test]
    fn sp009_the_entity_of_a_payment_of_services_is_the_place() {
        let (one, other) = (digits("50", 9), digits("91", 9));
        let kept = ["pag serv 12345", "PAG SERV 12345", "PAG SERV 12345"];
        for between in ["/", " ", " / ", "  ", " // "] {
            for reference in [&one, &other, "500 000 007"] {
                let written = format!("PAG SERV 12345{between}{reference}");
                assert_eq!(reading(&written), kept, "{written}");
            }
        }
        let other_entity = format!("PAG SERV 12346/{one}");
        assert_eq!(group_key(&other_entity), "pag serv 12346");
        for (description, key) in [
            // Not five, not nine, or something else between them.
            (format!("PAG SERV 1234/{one}"), "pag serv"),
            (format!("PAG SERV 123456/{one}"), "pag serv"),
            (format!("PAG SERV 12345/{}", digits("50", 8)), "pag serv"),
            (format!("PAG SERV 12345/{}", digits("50", 10)), "pag serv"),
            (format!("PAG SERV 12345-{one}"), "pag serv"),
            ("PAG SERV 12345".into(), "pag serv"),
            ("PAG SERV 12345 500 000 07".into(), "pag serv"),
            // The name after it says who.
            (format!("PAG SERV 12345/{one} AGUAS"), "pag serv aguas"),
        ] {
            assert_eq!(group_key(&description), key, "{description}");
        }
        let attached = format!("PAG SERV 12345/{one}AB");
        assert_eq!(group_key(&attached), "pag serv 12345 ab");
    }

    /// The rule text of the place of the first description, the most recent.
    fn proposed(descriptions: &[&str]) -> String {
        let days = (1..=28).rev();
        let all = days.zip(descriptions);
        let all: Vec<_> = all.map(|(day, one)| spent("a", day, one, 1)).collect();
        Descriptions::of(&all).rule_text(descriptions[0])
    }

    // QA of cycle 10, findings 1 and 2: a text that takes the whole group and,
    // of those, the one that takes the least besides.
    #[test]
    fn sp009_the_rule_text_takes_the_whole_group_and_the_fewest_others() {
        for (descriptions, expected) in [
            // The newest has no number, and "COMPRA" is in others.
            (
                &[
                    "COMPRA LOJA AZUL",
                    "COMPRA 1234 LOJA AZUL",
                    "COMPRA 1 OFICINA",
                ][..],
                "LOJA AZUL",
            ),
            (&["COMPRA LOJA AZUL", "COMPRA 1234 LOJA AZUL"], "LOJA AZUL"),
            (&["COMPRA 77 LOJA AZUL", "COMPRA 78 LOJA AZUL"], "LOJA AZUL"),
            (
                &["COMPRA 77 LOJA AZUL", "COMPRA 1214 OFICINA", "COMPRA 3 BAR"],
                "LOJA AZUL",
            ),
            // Codes after it, and nobody else has it: it is the name.
            (
                &[
                    "SEGURO INVENTADO 12345678 AB12345678",
                    "SEGURO INVENTADO 12345679 AB1",
                    "TALHO",
                ],
                "SEGURO INVENTADO",
            ),
            (
                &[
                    "COMPRA 4821 BP 1",
                    "A B",
                    "C D",
                    "E F",
                    "G H",
                    "COMPRA 1234 TALHO",
                ],
                "COMPRA 4821 BP 1",
            ),
            // The operation is not proposed in the place of a name so short.
            (&["COMPRA 12 GAP"], "COMPRA 12 GAP"),
            (&["COMPRA 12 GAP", "COMPRA 13 GAP"], "COMPRA 12 GAP"),
            (
                &[
                    "COMPRA 12 GAP",
                    "COMPRA 13 GAP",
                    "A B",
                    "C D",
                    "E F",
                    "G H",
                    "COMPRA 1 TALHO",
                ],
                "COMPRA 12 GAP",
            ),
            (&["PETISCO 12 SUL", "PETISCO 13 SUL", "TALHO"], "PETISCO"),
            // Before a long number in one other place, it is an operation there
            // and here, however few have it.
            (
                &[
                    "COMPRA 77 LOJA AZUL",
                    "A B",
                    "C D",
                    "E F",
                    "G H",
                    "COMPRA 1234 TALHO",
                ],
                "LOJA AZUL",
            ),
            (&["BAR 12", "BAR 13"], "BAR 12"),
            (
                &["COMPRA 4821 BAR 12", "COMPRA 4821 BAR 13"],
                "COMPRA 4821 BAR 12",
            ),
            (&["COMPRA 1234 GAP 3 COIMBRA"], "COMPRA 1234 GAP 3 COIMBRA"),
            (
                &["COMPRA 1234 GAP 3 COIMBRA", "COMPRA 5521 GAP 3 COIMBRA"],
                "GAP 3 COIMBRA",
            ),
            (
                &["COMPRA 1234 GAP 3 COIMBRA", "COMPRA 5521 GAP 4 COIMBRA"],
                "COMPRA 1234 GAP 3 COIMBRA",
            ),
            (
                &["COMPRA 1234 GAP FARO", "COMPRA 5521 GAP FARO"],
                "GAP FARO",
            ),
            // A name of three letters is inside others, "BARBEARIA": never
            // alone, but with what comes after it when all have it.
            (
                &["COMPRA 4821 BAR 12", "COMPRA 4822 BAR 13", "COMPRA 1 LOJA"],
                "COMPRA 4821 BAR 12",
            ),
            // Not when it takes others and all are written in one way: the number
            // is then of the place, as that of a contract.
            (
                &[
                    "COMPRA 4821 BAR 12",
                    "BARBEARIA",
                    "COMPRA 1 LOJA",
                    "COMPRA 2 CAFE",
                ],
                "COMPRA 4821 BAR 12",
            ),
            (&["COMPRA 4821 BAR 12", "OFICINA"], "COMPRA 4821 BAR 12"),
            (
                &[
                    "PRESTACAO 001234",
                    "PRESTACAO 001234",
                    "PRESTACAO CASA",
                    "A",
                    "B",
                    "C",
                    "D",
                    "E",
                ],
                "PRESTACAO 001234",
            ),
            (
                &[
                    "COMPRA 4821 BAR 12",
                    "COMPRA 4822 BAR 13",
                    "COMPRA 4823 BARBEARIA",
                ],
                "COMPRA 4821 BAR 12",
            ),
            (
                &["DEBITO DIRETO 0012345 NOS", "DEBITO DIRETO 0012346 NOS"],
                "DEBITO DIRETO 0012345 NOS",
            ),
            (
                &["SEGURO INVENTADO 001 12", "SEGURO INVENTADO 002 13"],
                "SEGURO INVENTADO",
            ),
            // The name of a shop with its number, and its city.
            (
                &["LOJA CENTRAL 12 LISBOA", "CAFE LISBOA", "MERCADO LISBOA"],
                "LOJA CENTRAL",
            ),
            (&["LOJA CENTRAL 12 LISBOA"], "LOJA CENTRAL"),
            (
                &["COMPRA 1234 LOJA AZUL", "COMPRA 1234 LOJA AZUL"],
                "LOJA AZUL",
            ),
            // Nothing but the operation: less is better than nearly all.
            (
                &[
                    "COMPRA 4821 BP 1",
                    "COMPRA 4822 BP 2",
                    "COMPRA 1 LOJA",
                    "COMPRA 2 CAFE",
                ],
                "COMPRA 4821 BP 1",
            ),
            (
                &["COMPRA 4821", "COMPRA 1 LOJA", "COMPRA 2 CAFE"],
                "COMPRA 4821",
            ),
            // Three letters, whatever they are.
            (
                &[
                    "TRF 1 AB",
                    "TRF 2 AB",
                    "TRF 9 LOJA",
                    "A B",
                    "C D",
                    "E F",
                    "G H",
                    "I J",
                ],
                "TRF 1 AB",
            ),
            // The review of cycle 10: the first name after a long number is the
            // shop, and what follows it is the city or the way it was paid,
            // whatever is longer or in fewer others today.
            (&["COMPRA 1234 FNAC 3 COIMBRA"], "FNAC"),
            (
                &[
                    "COMPRA 1234 FNAC 3 COIMBRA",
                    "COMPRA 9 FNAC 4 COIMBRA",
                    "TALHO",
                ],
                "FNAC",
            ),
            (
                &[
                    "COMPRA 1234 FNAC 3 COIMBRA",
                    "COMPRA 1 FNAC 7 PORTO",
                    "COMPRA 1 FNAC 8 FARO",
                ],
                "FNAC",
            ),
            (&["COMPRA 1234 LIDL 77 CONTACTLESS"], "LIDL"),
            // Without one, the beginning is the shop unless many others have it.
            (&["CAFE 12 LISBOA", "TALHO", "COMPRA 1 LOJA"], "CAFE"),
            (&["LIDL 77 CONTACTLESS", "TALHO", "COMPRA 1 LOJA"], "LIDL"),
            (
                &[
                    "LIDL 77 CONTACTLESS",
                    "LIDL 1 PORTO",
                    "A B",
                    "C D",
                    "E F",
                    "G H",
                ],
                "LIDL",
            ),
            (
                &[
                    "COMPRA 77 LOJA AZUL 3 COIMBRA",
                    "COMPRA 1 TALHO",
                    "COMPRA 2 LOJA",
                ],
                "LOJA AZUL",
            ),
            // Alone, nothing tells them apart: the longer one.
            (&["COMPRA 77 LOJA AZUL"], "LOJA AZUL"),
            // Only what a long number says to be an operation.
            (
                &["COMPRA 4821 BP 1", "COMPRA 4822 BP 2"],
                "COMPRA 4821 BP 1",
            ),
            (&["PRESTACAO 001234", "PRESTACAO 001235"], "PRESTACAO"),
            (&["loja  Azul 1", "LOJA AZUL 2"], "loja Azul"),
            (&["12345", "123456"], "12345"),
        ] {
            assert_eq!(proposed(descriptions), expected, "{descriptions:?}");
        }
        // The number that says who was paid is in the text, alone when what is
        // around it changes.
        let (ana, rui) = (digits("91", 9), digits("96", 9));
        let two = [format!("MBWAY {ana}"), format!("MBWAY 05/03 {ana}")];
        assert_eq!(proposed(&[&two[0], &two[1]]), ana);
        assert_eq!(proposed(&[&two[0], &format!("MBWAY {rui}")]), two[0]);
        // Never longer than a rule.
        let long = format!("COMPRA 1234 {} {}", "ã".repeat(99), "b".repeat(200));
        assert_eq!(proposed(&[&long]), "ã".repeat(99));
    }

    // SP-009, Behavior 1a
    #[test]
    fn sp009_the_rule_text_goes_from_the_number_before_to_the_end_of_the_kept_one() {
        let (ana, rui) = (digits("91", 9), digits("96", 9));
        for (description, expected) in [
            (
                format!("COMPRA 05/03 - MBWAY {ana}"),
                format!("MBWAY {ana}"),
            ),
            (format!("MBWAY {ana} {rui}"), format!("MBWAY {ana}")),
            (format!("COMPRA 05/03 +351{ana}"), format!("+351{ana}")),
            (format!("COMPRA 05/03 {ana}"), ana.clone()),
            (format!("MB\u{200B}WAY {ana} AN"), format!("MBWAY {ana}")),
            (format!("COMPRA 1234 SERV 12345 {ana}"), "SERV 12345".into()),
            // Without such a number, that of any rule.
            ("COMPRA 1234 LOJA AZUL".into(), "LOJA AZUL".into()),
            (format!("TRF MBWAY {ana} JOANA"), "JOANA".into()),
        ] {
            assert_eq!(alone(&description), expected, "{description}");
        }
        // At most as long as a rule, and the number is never cut.
        let long = format!("{} {ana}", "ã".repeat(150));
        let text = alone(&long);
        assert_eq!(text, format!("{} {ana}", "ã".repeat(90)));
    }

    // Whatever is written: nothing panics, the text is in the description and
    // the key does not depend on case, accents or spaces.
    #[test]
    fn sp009_any_description_has_a_key_and_a_text_that_is_in_it() {
        let (ana, reference) = (digits("91", 9), digits("50", 9));
        let pieces = [
            &ana, &reference, "12345", "351", "00351", "+", "/", " ", " ", "-", "5", "MBWAY", "ãb",
            "\u{200B}", "É", "Ana", "*", "٣",
        ];
        let mut state = 7_u64;
        for _ in 0..20_000 {
            let mut next = |limit: usize| {
                state = state.wrapping_mul(6_364_136_223_846_793_005) + 1;
                (state >> 33) as usize % limit
            };
            let written: String = (0..next(9)).map(|_| pieces[next(pieces.len())]).collect();
            let description = written.split_whitespace().collect::<Vec<_>>().join(" ");
            let [key, name, text] = reading(&description);
            let normalized = normalize(&description);
            assert!(normalized.contains(&normalize(&text)), "{description:?}");
            assert_eq!(group_key(&normalized), key, "{description:?}");
            assert_eq!(key.is_empty(), normalized.is_empty());
            assert_eq!(name.is_empty(), description.is_empty());
            let in_capitals = description.to_uppercase();
            assert_eq!(group_key(&format!("  {in_capitals} ")), key);
        }
    }
}
