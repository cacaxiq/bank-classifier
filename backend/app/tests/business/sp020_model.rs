//! SP-020 and SP-021 as a property: which accounts are behind, which bill
//! proves it, which months before a card are in doubt and which have nothing of
//! the checking accounts, over random calendars, against the same said here
//! from the movements, day by day and by nothing of the product.

use std::collections::{BTreeMap, BTreeSet};

use bank_classifier::testing::statements::Pseudorandom;
use rusqlite::{params, Connection};
use serde_json::{json, Value};

use crate::sp001_protection::Running;
use crate::sp003_import::body;
use crate::sp004_contract::SUMMARY;
use crate::sp019_contract::EVOLUTION;

const BILL: &str = "Pagamento do cartão de crédito";
/// The days of the calendars, from 1 December 2027: 2028 is a leap year.
const DAYS: i64 = 500;

struct Account {
    id: String,
    is_card: bool,
    /// Each with its amount when it is a payment of a card, or 0.
    movements: Vec<(i64, i64)>,
    imported_on: Vec<i64>,
}

impl Account {
    fn first(&self) -> Option<i64> {
        self.movements.iter().map(|(day, _)| *day).min()
    }

    fn last(&self) -> Option<i64> {
        self.movements.iter().map(|(day, _)| *day).max()
    }
}

/// The date of each day, `2027-12-01`, and after them those that end the month.
fn calendar() -> Vec<String> {
    let mut dates = Vec::new();
    for (year, february) in [(2027, 28), (2028, 29), (2029, 28)] {
        let lengths = [31, february, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
        for (month, length) in (1..).zip(lengths) {
            for day in 1..=length {
                dates.push(format!("{year}-{month:02}-{day:02}"));
            }
        }
    }
    let start = dates.iter().position(|date| date == "2027-12-01").unwrap();
    dates.split_off(start)
}

fn random_accounts(random: &mut Pseudorandom) -> Vec<Account> {
    let mut accounts = Vec::new();
    let mut ends = Vec::new();
    for is_card in [false, true] {
        for _ in 0..1 + random.below(3) - usize::from(random.below(4) == 0) {
            let number = accounts.len();
            let mut start = random.below(200) as i64;
            // Half the times a card begins about when another one stops: 35
            // days are the limit. The others are in use at the same time.
            let before = accounts.iter().rev().find(|one: &&Account| one.is_card);
            let stopped = before.and_then(Account::last);
            if let Some(stopped) = stopped.filter(|_| is_card && random.below(2) == 0) {
                start = (stopped - 38 + random.below(77) as i64).max(0);
            }
            // Often near the end of another one: the limits are there.
            let end = match (ends.len(), random.below(3)) {
                (0, _) | (_, 0) => start + random.below(250) as i64,
                (many, _) => {
                    let near: i64 = ends[random.below(many)];
                    let apart = random.below(110) as i64 % 48 - 5;
                    match random.below(2) {
                        0 => near + apart,
                        _ => near - apart,
                    }
                    .max(start)
                }
            };
            let (start, end) = (start.min(DAYS), end.min(DAYS));
            ends.push(end);
            let mut movements = vec![(start, 0), (end, 0)];
            for _ in 0..random.below(4) {
                movements.push((start + random.below((end - start + 1) as usize) as i64, 0));
            }
            // A month with several movements, around the 5 that tell a month in
            // use, more than once and with months without any between them.
            for _ in 0..if is_card { 0 } else { random.below(4) } {
                let day = start + random.below((end - start + 1) as usize) as i64;
                for _ in 0..3 + random.below(4) {
                    movements.push(((day + random.below(6) as i64).min(end), 0));
                }
            }
            let imports = 1 + random.below(3);
            accounts.push(Account {
                id: format!("00000000-0000-4000-8000-{number:012}"),
                is_card,
                movements,
                // Three days to be the same as another one, more often.
                imported_on: (0..imports).map(|_| random.below(3) as i64).collect(),
            });
        }
    }
    if !accounts.is_empty() && random.below(5) == 0 {
        // One that has nothing yet.
        let index = random.below(accounts.len());
        accounts[index].movements.clear();
    }
    if random.below(2) == 0 {
        // All brought together, as after a visit to the bank.
        accounts
            .iter_mut()
            .for_each(|one| one.imported_on = vec![1]);
    }
    add_bills(&mut accounts, random);
    accounts
}

/// Bills of different amounts, some with their other side on a card.
fn add_bills(accounts: &mut [Account], random: &mut Pseudorandom) {
    let payers: Vec<_> = (0..accounts.len())
        .filter(|index| !accounts[*index].is_card && !accounts[*index].movements.is_empty())
        .collect();
    let cards: Vec<_> = (0..accounts.len())
        .filter(|index| accounts[*index].is_card && !accounts[*index].movements.is_empty())
        .collect();
    if payers.is_empty() {
        return;
    }
    let begins = cards.iter().filter_map(|index| accounts[*index].first());
    let begins = begins.max().unwrap_or(0);
    let stops = cards.iter().filter_map(|index| accounts[*index].last());
    let stops: Vec<_> = stops.collect();
    for amount in 1..=random.below(6) as i64 {
        let payer = &mut accounts[payers[random.below(payers.len())]];
        let (first, last) = (payer.first().unwrap(), payer.last().unwrap());
        let day = match random.below(4) {
            // Or after one of them stops, where a bill proves it.
            1 | 2 if !stops.is_empty() => {
                let stop: i64 = stops[random.below(stops.len())];
                (stop - 2 + random.below(25) as i64).clamp(first, last)
            }
            // Just after the latest card begins, where the limits are.
            0 => (begins + random.below(70) as i64).clamp(first, last),
            _ => first + random.below((last - first + 1) as usize) as i64,
        };
        payer.movements.push((day, -amount));
        if !cards.is_empty() && random.below(2) == 0 {
            // 17 days before to 17 days after: 15 are the most.
            let day = day - 17 + random.below(35) as i64;
            let card = &mut accounts[cards[random.below(cards.len())]];
            card.movements.push((day.max(0), amount));
        }
    }
}

fn write(store: &mut Connection, accounts: &[Account], dates: &[String]) {
    let unit = store.transaction().unwrap();
    unit.execute("DELETE FROM accounts", []).unwrap();
    for account in accounts {
        let id = &account.id;
        let account_type = match account.is_card {
            true => "credit_card",
            false => "checking",
        };
        unit.execute(
            "INSERT INTO accounts
             SELECT ?1, owner_id, ?1, ?1, ?2, 'now' FROM categories LIMIT 1",
            params![id, account_type],
        )
        .unwrap();
        for (number, day) in account.imported_on.iter().enumerate() {
            // Any hour: only the day counts.
            let hour = (number * 11 + 7) % 24;
            let instant = format!("2029-12-{:02}T{hour:02}:00:00Z", day + 1);
            unit.execute(
                "INSERT INTO imports
                 SELECT ?1, owner_id, id, 'a.csv', ?2, 0, 0, 0 FROM accounts WHERE id = ?3",
                [&format!("{id} {number}"), &instant, id],
            )
            .unwrap();
        }
        for (row, (day, amount)) in (1_i64..).zip(&account.movements) {
            let (movement, import) = (format!("{id} m{row}"), format!("{id} 0"));
            unit.execute(
                "INSERT INTO transactions
                 SELECT ?1, owner_id, id, ?2, ?3, ?4, 'X', 'x', ?5 FROM accounts WHERE id = ?6",
                params![
                    movement,
                    import,
                    row,
                    dates[*day as usize],
                    if *amount == 0 { -7 } else { *amount },
                    id
                ],
            )
            .unwrap();
            let category = if *amount == 0 { "Compras" } else { BILL };
            unit.execute(
                "INSERT INTO category_assignments
                 SELECT ?1, id, 'default', NULL FROM categories WHERE name = ?2",
                [movement.as_str(), category],
            )
            .unwrap();
        }
    }
    unit.commit().unwrap();
}

/// The days of the bills that no card has. Every amount is of one bill only.
fn unanswered(accounts: &[Account]) -> Vec<i64> {
    let all = |is_card: bool| {
        let of_type = accounts.iter().filter(move |one| one.is_card == is_card);
        of_type.flat_map(|one| one.movements.iter().copied())
    };
    all(false)
        .filter(|(_, amount)| *amount < 0)
        .filter(|(day, amount)| {
            !all(true).any(|(other, received)| received == -amount && (other - day).abs() <= 15)
        })
        .map(|(day, _)| day)
        .collect()
}

/// The same, without the recent ones: their other side can still come.
fn due(accounts: &[Account]) -> Vec<i64> {
    let cards = || accounts.iter().filter(|one| one.is_card);
    let latest_first = cards().filter_map(Account::first).max();
    let latest_last = cards().filter_map(Account::last).max();
    let mut bills = unanswered(accounts);
    bills.retain(|day| {
        latest_first.is_some_and(|first| *day < first)
            || latest_last.is_some_and(|last| last - day >= 15)
    });
    bills
}

/// The last day of a bill that a complete statement of the card would answer:
/// from the day after the card stops to the fifteenth before the last day of
/// the checking accounts.
fn proof(card: &Account, accounts: &[Account]) -> Option<i64> {
    let checking = accounts.iter().filter(|one| !one.is_card);
    let end = checking.filter_map(Account::last).max()?;
    let open = card.last()? + 1..=end - 15;
    let bills = unanswered(accounts).into_iter();
    bills.filter(|day| open.contains(day)).max()
}

/// The months of a range in which the checking accounts have nothing, between
/// two in use: walked in each direction to the first month with something.
fn without_checking(accounts: &[Account], dates: &[String], months: &[String]) -> Vec<String> {
    let checking = || accounts.iter().filter(|one| !one.is_card);
    let mut all: Vec<_> = dates.iter().map(|date| &date[..7]).collect();
    all.dedup();
    let count = |month: &str| {
        let days = checking().flat_map(|one| &one.movements);
        days.filter(|(day, _)| dates[*day as usize].starts_with(month))
            .count()
    };
    let counts: Vec<_> = all.iter().map(|month| count(month)).collect();
    let mut found = months.to_vec();
    found.retain(|month| {
        let here = all.iter().position(|one| one == month).unwrap();
        let before = counts[..here].iter().rev().find(|many| **many > 0);
        let after = counts[here..].iter().find(|many| **many > 0);
        counts[here] == 0 && before >= Some(&5) && after >= Some(&5)
    });
    found
}

/// Its last day, its first month in doubt and the bill that proves it.
type Told = (String, String, Option<String>);
type Behind = BTreeMap<String, Told>;

/// The accounts behind, each with what is told of it.
/// In `replaced`, the cards that would be if another had not taken their place.
fn behind(accounts: &[Account], dates: &[String], replaced: &mut BTreeSet<String>) -> Behind {
    let bills = unanswered(accounts);
    let mut behind = BTreeMap::new();
    for account in accounts {
        let Some(last) = account.last() else {
            continue;
        };
        let others: Vec<_> = accounts
            .iter()
            .filter(|other| other.id != account.id && !(account.is_card && other.is_card))
            .filter(|other| other.last().is_some())
            .collect();
        // The days on which another one still has movements.
        let after = |other: &Account| other.last().unwrap() - last;
        let ahead: Vec<_> = others.iter().filter(|other| after(other) >= 7).collect();
        let Some(farthest) = ahead.iter().map(|other| after(other)).max() else {
            continue;
        };
        let is_alone = !account.is_card && others.iter().all(|other| other.is_card);
        let is_paid = account.is_card && bills.iter().any(|day| day - last > 50);
        if farthest >= 90 && !is_alone && !is_paid {
            continue;
        }
        // Another card took its place, and no bill is left that could be of it.
        let goes_on_in = |other: &Account| {
            let (Some(first), Some(end)) = (other.first(), other.last()) else {
                return false;
            };
            other.is_card && (last - 35..=last + 35).contains(&first) && end > last
        };
        let is_replaced = account.is_card && accounts.iter().any(goes_on_in);
        if is_replaced && !due(accounts).iter().any(|day| *day > last) {
            replaced.insert(account.id.clone());
            continue;
        }
        // Brought when all of those were, or later, and nothing more was there.
        let brought = |one: &Account| one.imported_on.iter().copied().max().unwrap();
        let is_as_new = ahead.iter().all(|other| brought(other) <= brought(account));
        let proof = match account.is_card {
            true => proof(account, accounts),
            false => None,
        };
        // A bill that should be there says that the file is not complete.
        if is_as_new && farthest <= 35 && proof.is_none() {
            continue;
        }
        let date = &dates[last as usize];
        let mut rest = dates[last as usize + 1..].iter();
        let left = rest.clone().filter(|one| one[..7] == date[..7]).count();
        let month = match left {
            7.. => date,
            _ => rest.find(|one| one[..7] != date[..7]).unwrap(),
        };
        let proof = proof.map(|day| dates[day as usize].clone());
        let told = (date.clone(), month[..7].to_string(), proof);
        behind.insert(account.id.clone(), told);
    }
    behind
}

/// The months without some purchases because a card begins later.
fn before_card(accounts: &[Account], dates: &[String], months: &[String]) -> Vec<String> {
    let cards: Vec<_> = accounts
        .iter()
        .filter(|one| one.is_card && one.last().is_some())
        .collect();
    let bills = due(accounts);
    let mut marked = months.to_vec();
    marked.retain(|month| {
        let days: Vec<_> = (0_i64..)
            .zip(dates)
            .filter(|(_, date)| date.starts_with(month.as_str()))
            .map(|(day, _)| day)
            .collect();
        // Seven days or more without what the card would have.
        let is_cut = cards.iter().any(|card| {
            let first = card.first().unwrap();
            days.iter().filter(|day| **day < first).count() >= 7
        });
        // A bill is of purchases of the 50 days before it.
        let is_paid = bills
            .iter()
            .any(|bill| (bill - 50..=*bill).any(|day| days.contains(&day)));
        is_cut && (cards.len() == 1 || is_paid)
    });
    marked
}

#[tokio::test]
async fn sp020_what_may_be_missing_is_told_from_the_days_and_nothing_else() {
    let running = Running::start();
    let dates = calendar();
    let mut months: Vec<_> = dates[..DAYS as usize + 60]
        .iter()
        .map(|date| date[..7].to_string())
        .collect();
    months.dedup();
    let mut store = Connection::open(running.app.data_dir.join("bank-classifier.sqlite")).unwrap();
    store.execute_batch("PRAGMA foreign_keys = ON").unwrap();
    let mut random = Pseudorandom::new(20);
    // How many are told, and how many calendars only for a new rule have fewer.
    let (mut told_behind, mut told_before, mut as_new, mut whole) = (0, 0, 0, 0);
    let (mut replaced, mut in_parallel) = (0, 0);
    let (mut told_empty, mut proved) = (0, 0);
    for round in 0..1_200 {
        let accounts = random_accounts(&mut random);
        write(&mut store, &accounts, &dates);
        let first = random.below(months.len());
        let last = first + random.below(months.len() - first);
        for (from, to) in [(0, months.len() - 1), (first, last)] {
            let query = format!("from={}&to={}", months[from], months[to]);
            let get = |route: &str| {
                let address = format!("{route}?{query}");
                let running = &running;
                async move { body(&running.get(&address).await) }
            };
            let (summary, evolution) = (get(SUMMARY).await, get(EVOLUTION).await);
            let mut expected = behind(&accounts, &dates, &mut BTreeSet::new());
            expected.retain(|_, (_, month, _)| *month <= months[to]);
            for told in [&summary, &evolution] {
                let text = |one: &Value, name: &str| one[name].as_str().unwrap().to_string();
                let told: BTreeMap<_, _> = told["accounts_behind"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|one| {
                        let day = text(one, "last_movement_date");
                        let bill = one["unmatched_payment_date"].as_str();
                        let told = (day, text(one, "in_doubt_from"), bill.map(String::from));
                        (text(one, "account_id"), told)
                    })
                    .collect();
                assert_eq!(told, expected, "calendar {round}, {query}");
            }
            let marked = before_card(&accounts, &dates, &months[from..=to]);
            assert_eq!(
                evolution["months_before_card"],
                json!(marked),
                "calendar {round}, {query}"
            );
            let empty = without_checking(&accounts, &dates, &months[from..=to]);
            assert_eq!(
                evolution["months_without_checking"],
                json!(empty),
                "calendar {round}, {query}"
            );
            told_empty += empty.len();
            told_behind += expected.len();
            told_before += marked.len();
        }
        // Without the day of the imports, and with the first card only.
        let mut never_again = accounts;
        let mut by_another = BTreeSet::new();
        let told = behind(&never_again, &dates, &mut by_another);
        let without = told.len();
        // Told only because of a bill: as new as the others, and near them.
        proved += told
            .iter()
            .filter(|(id, (_, _, bill))| {
                let account = never_again.iter().find(|one| one.id == **id).unwrap();
                let checking = || never_again.iter().filter(|one| !one.is_card);
                let end = checking().filter_map(Account::last).max();
                let brought = |one: &Account| one.imported_on.iter().copied().max();
                bill.is_some()
                    && end.is_some_and(|end| end - account.last().unwrap() <= 35)
                    && checking().all(|one| brought(one) <= brought(account))
            })
            .count();
        replaced += by_another.len();
        // A card is told although another one goes on.
        in_parallel += never_again
            .iter()
            .filter(|one| one.is_card && told.contains_key(&one.id))
            .filter(|one| {
                let mut cards = never_again.iter().filter(|other| other.is_card);
                cards.any(|other| other.last() > one.last())
            })
            .count();
        for account in &mut never_again {
            account.imported_on = vec![account.last().unwrap_or(0)];
        }
        as_new += usize::from(behind(&never_again, &dates, &mut by_another).len() > without);
        let cards = never_again.iter().filter(|one| one.is_card);
        let is_cut = cards
            .filter_map(Account::first)
            .any(|first| dates[first as usize] >= dates[31]);
        whole += usize::from(is_cut && before_card(&never_again, &dates, &months).is_empty());
    }
    // Otherwise it proves less than it says.
    let seen = [
        told_behind,
        told_before,
        as_new,
        whole,
        replaced,
        in_parallel,
        told_empty,
        proved,
    ];
    println!("{seen:?}");
    assert!(seen.iter().all(|times| *times >= 20), "{seen:?}");
}
