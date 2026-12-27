//! Optional: the private exports in `BANK_CLASSIFIER_SAMPLES_DIR`, read by
//! the product into a temporary store (SP-003, SP-004, SP-006, SP-010, SP-011,
//! SP-009, SP-012, SP-013 and SP-016, "Tests").
//!
//! Nothing of a file is ever printed: a message has the position of the file
//! in the folder, line numbers and counts. For the same reason every check is
//! a plain boolean, never an assertion that prints what it compares.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::process::Stdio;

use axum::http::StatusCode;
use axum_test::multipart::{MultipartForm, Part};
use bank_classifier::testing::read_lines;
use bank_classifier_core::shared::normalize;
use rusqlite::Connection;
use serde_json::{json, Value};

use crate::process::{command, data_folder, RunningProcess};
use crate::sp001_protection::Running;
use crate::sp003_import::mapping_shown;
use crate::sp003_upload::{new_account, new_account_of};

/// The column that only the export of a checking account has.
const BALANCE: &str = "Saldo";
/// The category of both sides of the payment of a card.
const BILL: &str = "Pagamento do cartão de crédito";

#[tokio::test]
async fn real_samples() {
    let Some(folder) = std::env::var_os("BANK_CLASSIFIER_SAMPLES_DIR") else {
        println!("skipped: BANK_CLASSIFIER_SAMPLES_DIR not set");
        return;
    };
    let mut files: Vec<PathBuf> = std::fs::read_dir(folder)
        .unwrap_or_else(|_| panic!("the folder cannot be read"))
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("csv"))
        })
        .collect();
    files.sort();
    assert!(!files.is_empty(), "the folder has no CSV file");
    let (mut checking, mut cards) = (Vec::new(), Vec::new());
    for (position, path) in (1..).zip(&files) {
        let content = std::fs::read(path).unwrap_or_else(|_| panic!("file {position}: not read"));
        check(position, &content).await;
        if has_balances(&content) {
            checking.push((position, content));
        } else {
            cards.push((position, content));
        }
    }
    check_that_nothing_counts_twice(&checking, &cards).await;
    check_the_reports(&checking, &cards);
    check_together(&checking).await;
    checking.reverse();
    check_together(&checking).await;
    teach_a_rule(&checking);
    delete_and_import_again(&checking);
    teach_everything(&checking);
}

/// On the real process, with every checking file: corrects one movement and
/// creates the rule proposed. The counts told must be the counts found
/// (S-003/AC-2 and AC-3).
fn teach_a_rule(files: &[(usize, Vec<u8>)]) {
    let folder = data_folder();
    let process = RunningProcess::start(folder.path());
    let input = json!({ "name": "Conta", "type": "checking" });
    let (_, account) = process.send_json("POST", "/api/accounts", &input);
    for (_, file) in files {
        process.import(account["id"].as_str().unwrap_or_default(), file);
    }
    let (_, categories) = process.send_json("GET", "/api/categories", &Value::Null);
    let category = |matches: fn(&Value) -> bool| {
        let mut all = categories.as_array().into_iter().flatten();
        let found = all.find(|one| matches(one));
        found.map_or(Value::Null, |one| one["id"].clone())
    };
    let uncategorized = category(|one| one["kind"] == "uncategorized");
    let chosen = category(|one| one["name"] == "Outras despesas");
    let id = |value: &Value| value.as_str().unwrap_or_default().to_string();
    let count_in = |query: &str| {
        let address = format!("/api/transactions?limit=1&{query}");
        let (_, page) = process.send_json("GET", &address, &Value::Null);
        page["total_count"].as_u64().unwrap_or(u64::MAX)
    };
    let without_category = format!("category_id={}", id(&uncategorized));
    let (total, before) = (count_in(""), count_in(&without_category));

    // The description that repeats most, whatever its numbers.
    let mut alike: HashMap<String, (usize, String)> = HashMap::new();
    for offset in (0..before).step_by(200) {
        let address = format!("/api/transactions?limit=200&offset={offset}&{without_category}");
        let (_, page) = process.send_json("GET", &address, &Value::Null);
        for item in page["items"].as_array().into_iter().flatten() {
            let text = id(&item["description"]).to_lowercase();
            let name = text.replace(|one: char| one.is_ascii_digit(), "");
            let entry = alike.entry(name).or_insert((0, id(&item["id"])));
            entry.0 += 1;
        }
    }
    let Some((repeated, corrected)) = alike.into_values().max() else {
        println!("nothing is uncategorized");
        return;
    };
    let address = format!("/api/transactions/{corrected}/category");
    let input = json!({ "category_id": chosen });
    let (status, correction) = process.send_json("PUT", &address, &input);
    assert!(status == 200, "the correction is refused: {status}");
    let proposal = &correction["rule_proposal"];
    let count = |value: &Value| value.as_u64().unwrap_or(u64::MAX);
    let matching = count(&proposal["preview"]["match_count"]);
    let applies = count(&proposal["preview"]["applies_count"]);
    let rule = json!({
        "text": proposal["text"], "direction": proposal["direction"], "category_id": chosen
    });
    let (status, outcome) = process.send_json("POST", "/api/rules", &rule);
    assert!(status == 201, "the rule is refused: {status}");
    let changed = count(&outcome["changed_count"]);
    let after = count_in(&without_category);
    let held_back: u64 = outcome["held_back"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|one| count(&one["transaction_count"]))
        .sum();
    assert!(changed == applies && matching == applies + held_back);
    assert!(
        after == before - 1 - changed,
        "{before}, {changed}, {after}"
    );
    println!(
        "{} files, {total} movements: of {repeated} alike 1 corrected, {matching} others matched, \
         {changed} changed, {held_back} held back; uncategorized {before} before, {after} after",
        files.len()
    );
}

/// All the files of one checking account, in this order: each movement is
/// there once, and any file again adds nothing (S-002/AC-12).
async fn check_together(files: &[(usize, Vec<u8>)]) {
    if files.is_empty() {
        println!("no file with balances to import together");
        return;
    }
    let running = Running::start();
    let account = new_account(&running, "Conta").await;
    let mut movements = HashSet::new();
    let mut totals = [0; 2];
    for (position, file) in files {
        let preview = preview(&running, &account, *position, file).await;
        let [added, skipped, rejected] =
            import(&running, &account, *position, file, Some(&preview)).await;
        let rows = data_rows(file, &preview);
        let is_whole = added + skipped + rejected == rows.len() as u64;
        assert!(is_whole, "file {position}: a row is not accounted for");
        totals = [totals[0] + added, totals[1] + skipped];
        let columns = movement_columns(&preview);
        movements.extend(rows.values().map(|fields| {
            columns.map(|column| {
                let text = fields.get(column).map_or("", String::as_str);
                text.split_whitespace().collect::<Vec<_>>().join(" ")
            })
        }));
    }
    let [added, skipped] = totals;
    let (held, different) = (stored_amounts(&running).len(), movements.len());
    assert!(
        held == different && added == held as u64,
        "{held} transactions of {different} different movements"
    );
    for (position, file) in files {
        let preview = preview(&running, &account, *position, file).await;
        let [added, ..] = import(&running, &account, *position, file, Some(&preview)).await;
        assert!(added == 0, "file {position}: {added} added again");
    }
    println!(
        "{} files together: {added} added, {skipped} skipped, {different} different movements",
        files.len()
    );
}

/// On the real process, with every checking file: removes each import in turn
/// and imports all the files again. Every movement is back, once, and the
/// other imports kept theirs (S-008/AC-1 and AC-2, SP-016/TC-3).
fn delete_and_import_again(files: &[(usize, Vec<u8>)]) {
    let folder = data_folder();
    let process = RunningProcess::start(folder.path());
    let account = process.new_account("Conta");
    for (_, file) in files {
        process.import(&account, file);
    }
    let get = |address: &str| process.send_json("GET", address, &Value::Null).1;
    let number = |value: &Value| value.as_u64().unwrap_or(u64::MAX);
    let whole = || {
        let page = get("/api/transactions?limit=1");
        (number(&page["total_count"]), page["sum_cents"].as_i64())
    };
    let history = || get("/api/imports")["items"].as_array().cloned();
    let before = whole();
    for (position, import) in history().unwrap_or_default().iter().enumerate() {
        let address = format!("/api/imports/{}", import["id"].as_str().unwrap_or_default());
        let (status, answer) = process.send_json("DELETE", &address, &Value::Null);
        assert!(status == 200, "the deletion is refused: {status}");
        let removed = number(&answer["removed_transactions"]);
        assert!(removed == number(&import["transaction_count"]));
        let left = whole().0;
        assert!(left == before.0 - removed, "{left} left of {}", before.0);
        let held: u64 = history()
            .into_iter()
            .flatten()
            .map(|one| number(&one["transaction_count"]))
            .sum();
        assert!(held == left, "{held} in the history, {left} in the list");
        let added: u64 = files
            .iter()
            .map(|(_, file)| number(&process.import(&account, file)["import"]["added_count"]))
            .sum();
        assert!(added == removed && whole() == before);
        println!(
            "import {position} deleted: {} movements, {left} left, {added} back",
            before.0
        );
    }
}

/// On the real process, with every checking file: corrects movements until all
/// have a category, each time the first of the list with the most repeated
/// first, and accepts every rule as it is proposed. How good the proposals
/// are, in counts.
fn teach_everything(files: &[(usize, Vec<u8>)]) {
    let folder = data_folder();
    // Nobody reads its log here, and one that fills would stop the process.
    let mut quiet = command(folder.path());
    quiet.stdout(Stdio::null());
    let process = RunningProcess::spawn(quiet, folder.path());
    let account = process.new_account("Conta");
    for (_, file) in files {
        process.import(&account, file);
    }
    let get = |address: &str| process.send_json("GET", address, &Value::Null).1;
    let categories = get("/api/categories");
    let category = |matches: fn(&Value) -> bool| {
        let mut all = categories.as_array().into_iter().flatten();
        let found = all.find(|one| matches(one));
        found.and_then(|one| one["id"].as_str()).unwrap_or_default()
    };
    let uncategorized = category(|one| one["kind"] == "uncategorized");
    let chosen = category(|one| one["name"] == "Outras despesas");
    let next = || {
        let address =
            format!("/api/transactions?limit=1&order=most_repeated&category_id={uncategorized}");
        let page = get(&address);
        let left = page["total_count"].as_u64().unwrap_or(u64::MAX) as usize;
        (left, page["items"][0]["id"].as_str().map(str::to_string))
    };
    let total = get("/api/transactions?limit=1")["total_count"]
        .as_u64()
        .unwrap_or(0) as usize;

    let (mut corrections, mut catching, mut refused) = (0, 0, 0);
    let mut reached = Vec::new();
    loop {
        let (remaining, first) = next();
        for percent in [25, 10, 0] {
            let is_new = !reached.iter().any(|(known, _)| *known == percent);
            if is_new && remaining * 100 <= total * percent {
                reached.push((percent, corrections));
            }
        }
        let Some(id) = first else { break };
        let address = format!("/api/transactions/{id}/category");
        let input = json!({ "category_id": chosen });
        let (status, correction) = process.send_json("PUT", &address, &input);
        assert!(status == 200, "the correction is refused: {status}");
        corrections += 1;
        let proposal = &correction["rule_proposal"];
        let rule = json!({
            "text": proposal["text"], "direction": proposal["direction"], "category_id": chosen
        });
        let (status, outcome) = process.send_json("POST", "/api/rules", &rule);
        if status == 201 {
            catching += usize::from(outcome["changed_count"] != 0);
            let agrees = outcome["changed_count"] == proposal["preview"]["applies_count"];
            assert!(agrees, "the preview and the rule differ");
        } else {
            refused += 1;
        }
    }
    println!(
        "{total} movements, corrections to have 25%, 10% and 0% left: {reached:?}; {catching} \
         rules caught more than the movement corrected, {refused} proposals were refused"
    );
}

/// Every checking file in one account and every card file in another: each
/// payment of the card made from the checking account, inside the period of the
/// card, has the opposite amount on the card at most 15 days before; and no
/// total has a payment (S-005/AC-4 and AC-5).
async fn check_that_nothing_counts_twice(
    checking: &[(usize, Vec<u8>)],
    cards: &[(usize, Vec<u8>)],
) {
    if checking.is_empty() || cards.is_empty() {
        println!("no files of both kinds of account");
        return;
    }
    let running = Running::start();
    let mut accounts = Vec::new();
    for (files, account_type) in [(checking, "checking"), (cards, "credit_card")] {
        let account = new_account_of(&running, account_type, account_type).await;
        for (position, file) in files {
            let preview = preview(&running, &account, *position, file).await;
            import(&running, &account, *position, file, Some(&preview)).await;
        }
        accounts.push(account);
    }
    let store = Connection::open(running.app.data_dir.join("bank-classifier.sqlite")).unwrap();
    let payments = |account: &str| -> Vec<(i64, i64)> {
        store
            .prepare(
                "SELECT CAST(julianday(movement_date) AS INTEGER), amount_cents
                 FROM categorized_transactions WHERE account_id = ?1 AND category_name = ?2
                 ORDER BY movement_date",
            )
            .unwrap()
            .query_map([account, BILL], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    };
    let (paid, mut received) = (payments(&accounts[0]), payments(&accounts[1]));
    let [first, last]: [i64; 2] = store
        .query_row(
            "SELECT CAST(julianday(min(movement_date)) AS INTEGER),
                 CAST(julianday(max(movement_date)) AS INTEGER)
             FROM transactions WHERE account_id = ?1",
            [&accounts[1]],
            |row| Ok([row.get(0)?, row.get(1)?]),
        )
        .unwrap();
    let (mut paired, mut outside, mut alone) = (0, 0, 0);
    for (day, cents) in &paid {
        let pair = received
            .iter()
            .position(|(before, other)| *other == -cents && (0..=15).contains(&(day - before)));
        match pair {
            Some(index) => {
                received.remove(index);
                paired += 1;
            }
            None if (first..=last).contains(day) => alone += 1,
            None => outside += 1,
        }
    }
    println!(
        "payments of the card: {paired} on both sides, {outside} only on the checking account and \
         outside the period of the card, {} only on the card",
        received.len()
    );
    assert!(alone == 0, "{alone} payments have no pair on the card");
    let summary = parse(&running.get("/api/reports/summary").await.text(), 0);
    let older = &summary["older_card_payments"]["transaction_count"];
    let is_told = older.as_u64().unwrap_or(0) == outside;
    assert!(is_told, "the older payments told are not {outside}");
    // Each file in the other account: told, and refused without the answer.
    for (files, other) in [(checking, &accounts[1]), (cards, &accounts[0])] {
        for (position, file) in files {
            let preview = running
                .post_form("/api/imports/preview", form(other, file))
                .await;
            let preview = parse(&preview.text(), *position);
            let is_found = preview["found_in_other_account"].is_object();
            assert!(is_found, "file {position}: the wrong account is not told");
        }
    }

    let count = |condition: &str| -> i64 {
        let query = format!(
            "SELECT coalesce(sum(amount_cents), 0) FROM categorized_transactions WHERE {condition}"
        );
        store.query_row(&query, [], |row| row.get(0)).unwrap()
    };
    let told = |name: &str| summary[name].as_i64().unwrap_or(i64::MIN);
    let uncategorized = "category_kind = 'uncategorized' AND amount_cents";
    let spending = -count("category_kind = 'spending'") - count(&format!("{uncategorized} < 0"));
    let income = count("category_kind = 'income'") + count(&format!("{uncategorized} >= 0"));
    assert!(told("spending_cents") == spending && told("income_cents") == income);
}

/// On the real process, with every file in an account of its type: the figures
/// of every month, of all accounts and of each, are the sums of the movements
/// of the list, and each point of the evolution is the summary of its month
/// (S-007/AC-1, AC-8 and AC-9). Says only counts.
fn check_the_reports(checking: &[(usize, Vec<u8>)], cards: &[(usize, Vec<u8>)]) {
    let folder = data_folder();
    let mut quiet = command(folder.path());
    quiet.stdout(Stdio::null());
    let process = RunningProcess::spawn(quiet, folder.path());
    let mut scopes = vec![String::new()];
    for (files, account_type) in [(checking, "checking"), (cards, "credit_card")] {
        let input = json!({ "name": account_type, "type": account_type });
        let (_, account) = process.send_json("POST", "/api/accounts", &input);
        let account = account["id"].as_str().unwrap_or_default();
        for (_, file) in files {
            process.import(account, file);
        }
        scopes.push(format!("&account_id={account}"));
    }
    let get = |address: &str| {
        let (status, body) = process.send_json("GET", address, &Value::Null);
        assert!(status == 200, "a report is refused: {status}");
        body
    };
    let number = |value: &Value| value.as_i64().unwrap_or(i64::MIN);
    let everything_of = |query: &str| {
        let mut found: Vec<Value> = Vec::new();
        loop {
            let offset = found.len();
            let page = get(&format!(
                "/api/transactions?limit=200&offset={offset}&{query}"
            ));
            let items = page["items"].as_array().cloned().unwrap_or_default();
            if items.is_empty() {
                return found;
            }
            found.extend(items);
        }
    };
    let sum =
        |items: &[&Value]| -> i64 { items.iter().map(|one| number(&one["amount_cents"])).sum() };

    for (position, account) in scopes.iter().enumerate() {
        let told = get(&format!("/api/reports/months?{account}"));
        let months: Vec<String> = told["months"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|month| month.as_str().unwrap_or_default().to_string())
            .collect();
        let movements = everything_of(account);
        let mut dated: Vec<_> = movements
            .iter()
            .map(|one| one["movement_date"].as_str().unwrap_or_default()[..7].to_string())
            .collect();
        dated.sort();
        dated.dedup();
        dated.reverse();
        assert!(months == dated, "scope {position}: other months");

        let (mut groups, mut counted) = (Vec::new(), 0);
        for (index, month) in months.iter().enumerate() {
            let scope = format!("from={month}&to={month}{account}");
            let summary = get(&format!("/api/reports/summary?{scope}"));
            let of_month: Vec<_> = movements
                .iter()
                .filter(|one| {
                    let date = one["movement_date"].as_str().unwrap_or_default();
                    date.starts_with(month.as_str())
                })
                .collect();
            let is_in = |one: &Value| number(&one["amount_cents"]) >= 0;
            let on_side = |kind: &str, money_in: bool| -> Vec<&Value> {
                let is_there = |one: &&&Value| {
                    let its_kind = &one["category_kind"];
                    *its_kind == kind || (*its_kind == "uncategorized" && is_in(one) == money_in)
                };
                of_month.iter().filter(is_there).copied().collect()
            };
            let (income, spending) = (on_side("income", true), on_side("spending", false));
            let holds = number(&summary["income_cents"]) == sum(&income)
                && number(&summary["spending_cents"]) == -sum(&spending)
                && number(&summary["balance_cents"]) == sum(&income) + sum(&spending);
            assert!(holds, "scope {position}, month {index}: not its movements");
            for (side, sign, items) in [
                ("income_by_category", 1, &income),
                ("spending_by_category", -1, &spending),
            ] {
                let lines = summary[side].as_array().cloned().unwrap_or_default();
                let mut held = 0;
                for line in &lines {
                    let of_it: Vec<_> = items
                        .iter()
                        .filter(|one| one["category_id"] == line["category_id"])
                        .copied()
                        .collect();
                    held += of_it.len();
                    let holds = number(&line["total_cents"]) == sign * sum(&of_it);
                    assert!(holds, "scope {position}, month {index}: a category");
                }
                assert!(held == items.len(), "scope {position}: a line is missing");
            }
            let told = summary["top_spending_groups"].as_array();
            for group in told.into_iter().flatten() {
                let id = group["group_id"].as_str().unwrap_or_default();
                let list = everything_of(&format!(
                    "{scope}&group_id={id}&direction=out&counted_as=counted"
                ));
                let holds = number(&group["total_cents"]) == -sum(&list.iter().collect::<Vec<_>>())
                    && number(&group["transaction_count"]) == list.len() as i64;
                assert!(holds, "scope {position}, month {index}: a group");
            }
            groups.push(told.map_or(0, Vec::len));
            counted += of_month.len();
        }
        assert!(counted == movements.len());

        let (Some(newest), Some(oldest)) = (months.first(), months.last()) else {
            continue;
        };
        let evolution = get(&format!(
            "/api/reports/evolution?from={oldest}&to={newest}{account}"
        ));
        let points = evolution["points"].as_array().cloned().unwrap_or_default();
        for (index, point) in points.iter().enumerate() {
            let month = point["month"].as_str().unwrap_or_default();
            let summary = get(&format!(
                "/api/reports/summary?from={month}&to={month}{account}"
            ));
            let names = ["income_cents", "spending_cents", "balance_cents"];
            let holds = names.iter().all(|name| point[name] == summary[name]);
            assert!(holds, "scope {position}, point {index}: not its month");
        }
        for direction in ["out", "in"] {
            let of_direction = format!("direction={direction}{account}");
            let mut groups: Vec<Value> = Vec::new();
            loop {
                let offset = groups.len();
                let page = get(&format!(
                    "/api/reports/groups?limit=200&offset={offset}&{of_direction}"
                ));
                let items = page["items"].as_array().cloned().unwrap_or_default();
                if items.is_empty() {
                    assert!(number(&page["total_count"]) == groups.len() as i64);
                    break;
                }
                groups.extend(items);
            }
            let lists: Vec<_> = groups
                .iter()
                .map(|group| {
                    let id = group["group_id"].as_str().unwrap_or_default();
                    everything_of(&format!("group_id={id}&counted_as=counted&{of_direction}"))
                })
                .collect();
            let counted = everything_of(&format!("counted_as=counted&{of_direction}"));
            check_the_groups(position, direction, &groups, &lists, &counted);
        }
        let behind = evolution["accounts_behind"].as_array().cloned();
        say_who_is_behind(position, &behind.unwrap_or_default(), &points, &movements);
        say_what_is_before_a_card(position, &evolution, &points, &movements);
        let account = ["all accounts", "checking", "card"][position];
        println!(
            "reports of {account}: {} months with data, each equal to its movements ({counted}); \
             {} points equal to their month; groups for each month: {groups:?}",
            months.len(),
            points.len()
        );
    }
}

/// S-006/AC-1 to AC-6 on the real files: every group is its list to the cent,
/// and every movement that counts is in exactly one. Says how many places there
/// are, before and after SP-009, Behavior 1a, how well a rule from a group fits
/// it, and how many groups may be the same place written in two ways. Counts
/// only: no name, no text and no amount.
fn check_the_groups(
    position: usize,
    direction: &str,
    groups: &[Value],
    lists: &[Vec<Value>],
    counted: &[Value],
) {
    let number = |value: &Value| value.as_i64().unwrap_or(i64::MIN);
    let text = |value: &Value| normalize(value.as_str().unwrap_or_default());
    let mut seen = HashSet::new();
    let mut before = u64::MAX;
    for (group, list) in groups.iter().zip(lists) {
        let sum: i64 = list.iter().map(|one| number(&one["amount_cents"])).sum();
        let holds = number(&group["total_cents"]) == sum.abs()
            && number(&group["transaction_count"]) == list.len() as i64
            && list.iter().all(|one| seen.insert(one["id"].to_string()));
        assert!(holds, "scope {position}, {direction}: a group");
        let total = group["total_cents"].as_u64().unwrap_or(u64::MAX);
        assert!(total <= before, "scope {position}, {direction}: the order");
        before = total;
    }
    assert!(seen.len() == counted.len(), "scope {position}: a movement");

    // As the key was in cycle 09: only the digits out.
    let letters = |value: &Value| -> String {
        let left = text(value).replace(|one: char| one.is_ascii_digit(), "");
        left.split_whitespace().collect::<Vec<_>>().join(" ")
    };
    let has_letter = |key: &str| key.chars().any(char::is_alphabetic);
    let old: HashSet<_> = counted
        .iter()
        .map(|one| match letters(&one["description"]) {
            key if has_letter(&key) => key,
            _ => text(&one["description"]),
        })
        .collect();
    let by_number = groups.iter().filter(|group| {
        let name = group["name"].as_str().unwrap_or_default();
        name.chars().any(|one| one.is_ascii_digit())
    });
    let repeated = || lists.iter().filter(|list| list.len() > 1);
    let in_repeated: usize = repeated().map(Vec::len).sum();
    // The rule of a group looks for its text in each description.
    let takes = |group: &Value, list: &[Value]| {
        let rule = text(&group["rule_text"]);
        list.iter()
            .filter(|one| text(&one["description"]).contains(&rule))
            .count()
    };
    let pairs = || groups.iter().zip(lists);
    let whole = pairs()
        .filter(|(group, list)| takes(group, list) == list.len())
        .count();
    let more = pairs()
        .filter(|(group, list)| takes(group, counted) > takes(group, list))
        .count();
    // The same place, as far as a script can tell: another group proposes the
    // same rule; or its name goes on where the one of this group ends.
    let others = |index: usize| (0..groups.len()).filter(move |other| *other != index);
    let same_rule = (0..groups.len())
        .filter(|index| {
            let rule = text(&groups[*index]["rule_text"]);
            others(*index).any(|other| text(&groups[other]["rule_text"]) == rule)
        })
        .count();
    let longer = (0..groups.len())
        .filter(|index| {
            let name = format!("{} ", letters(&groups[*index]["name"]));
            others(*index).any(|other| letters(&groups[other]["name"]).starts_with(&name))
        })
        .count();
    println!(
        "SP-009, scope {position}, money {direction}: {} groups ({} before, {} told by a number) \
         of {} movements, each equal to its list; {} of them, with {in_repeated} movements, have \
         two or more; the rule of {whole} takes all of its group and that of {more} something \
         else too; {same_rule} propose the rule of another one, {longer} begin as another one",
        groups.len(),
        old.len(),
        by_number.count(),
        counted.len(),
        repeated().count(),
    );
}

/// How many months are marked because the only card begins later: those before
/// it, and the one where it begins when a week of it is missing. Only counts.
fn say_what_is_before_a_card(
    position: usize,
    evolution: &Value,
    points: &[Value],
    movements: &[Value],
) {
    let marked = evolution["months_before_card"]
        .as_array()
        .map_or(0, Vec::len);
    let of_card = movements
        .iter()
        .filter(|one| one["account_name"] == "credit_card");
    let first = of_card
        .filter_map(|one| one["movement_date"].as_str())
        .min();
    let expected = match first {
        Some(first) if position == 0 => points
            .iter()
            .filter_map(|point| point["month"].as_str())
            .filter(|month| *month < &first[..7] || (*month == &first[..7] && &first[8..] >= "08"))
            .count(),
        _ => 0,
    };
    assert!(marked == expected, "scope {position}: months before a card");
    println!("SP-020: {marked} of {} months before a card", points.len());
}

/// How many months are in doubt and by which case of SP-020, Behavior 1 and 2.
/// Only counts: neither the account nor a date.
fn say_who_is_behind(position: usize, behind: &[Value], points: &[Value], movements: &[Value]) {
    assert!(position == 0 || behind.is_empty(), "one account is behind");
    if position > 0 {
        return;
    }
    // Without the days themselves: in which case of the spec each account is.
    let date = |one: &Value| {
        one["movement_date"]
            .as_str()
            .unwrap_or_default()
            .to_string()
    };
    let days_of = |date: String| -> i64 {
        let connection = Connection::open_in_memory().unwrap();
        connection
            .query_row("SELECT unixepoch(?1) / 86400", [date], |row| row.get(0))
            .unwrap_or_default()
    };
    let newest = |of: &dyn Fn(&Value) -> bool| {
        let dates = movements.iter().filter(|one| of(one)).map(date);
        dates.max().map(days_of)
    };
    let mut accounts: Vec<_> = movements.iter().map(|one| &one["account_name"]).collect();
    accounts.sort_by_key(|name| name.as_str());
    accounts.dedup();
    for name in accounts {
        let its_own = newest(&|one| one["account_name"] == *name);
        let of_others = newest(&|one| one["account_name"] != *name);
        let case = match its_own.zip(of_others).map(|(last, others)| others - last) {
            None => "alone",
            Some(..=-1) => "ends after the others",
            Some(0..=6) => "stops less than 7 days before",
            Some(7..=89) => "stops 7 to 89 days before",
            Some(90..) => "stops 90 days or more before",
        };
        // The name is the type, given by this test.
        println!(
            "SP-020: the {} account: {case}",
            name.as_str().unwrap_or_default()
        );
    }
    println!("SP-020: {} accounts behind", behind.len());
    for account in behind {
        let text = |name: &str| account[name].as_str().unwrap_or_default();
        let (from, last) = (text("in_doubt_from"), text("last_movement_date"));
        let marked = points
            .iter()
            .filter(|point| point["month"].as_str().is_some_and(|month| month >= from))
            .count();
        // Days with movements of the other accounts after it stopped, and none
        // of its own: what the product says is checked apart from it.
        let is_its_own = |one: &&Value| one["account_id"] == account["account_id"];
        let holds = movements
            .iter()
            .filter(is_its_own)
            .all(|one| date(one).as_str() <= last)
            && movements.iter().any(|one| date(one).as_str() > last);
        assert!(holds, "an account behind did not stop before the others");
        println!(
            "SP-020: a {} is behind: {marked} of {} months in doubt, the month where it stops {}",
            text("account_type"),
            points.len(),
            if last.starts_with(from) {
                "included"
            } else {
                "not included"
            }
        );
    }
}

/// Whether the file is the export of a checking account: the one of a card has
/// no balances.
fn has_balances(file: &[u8]) -> bool {
    let lines = read_lines(file).unwrap_or_default();
    lines
        .iter()
        .any(|(_, fields)| fields.iter().any(|field| field == BALANCE))
}

/// Where the date, the amount, the description and the balance are.
fn movement_columns(preview: &Value) -> [usize; 4] {
    let mapping = mapping_shown(preview);
    let mapped = |name: &str| mapping[name].as_str().unwrap_or_default();
    [
        mapped("date_column"),
        mapped("amount_column"),
        mapped("description_column"),
        BALANCE,
    ]
    .map(|name| column_of(preview, name).unwrap_or_else(|| panic!("a column is missing")))
}

/// Reads and imports one file into a store of its own, in an account of its
/// type.
async fn check(position: usize, file: &[u8]) {
    let running = Running::start();
    let account_type = match has_balances(file) {
        true => "checking",
        false => "credit_card",
    };
    let account = new_account_of(&running, "Conta", account_type).await;
    let preview = preview(&running, &account, position, file).await;
    let [added, skipped, rejected] =
        import(&running, &account, position, file, Some(&preview)).await;

    let rows = data_rows(file, &preview);
    let count = rows.len() as u64;
    assert!(count > 0, "file {position}: no data row");
    assert!(rejected == 0, "file {position}: {rejected} rows rejected");
    assert!(
        added == count && skipped == 0,
        "file {position}: {added} imported of {count} rows"
    );
    let balance_column = column_of(&preview, BALANCE);
    let pairs = balance_column.map_or(0, |column| {
        check_balances(position, &stored_amounts(&running), &rows, column)
    });
    // With the mapping remembered.
    let [added_again, ..] = import(&running, &account, position, file, None).await;
    assert!(added_again == 0, "file {position}: added again");

    let header = &preview["header_row"];
    let sign = &mapping_shown(&preview)["positive_is_spending"];
    println!(
        "file {position}: header on line {header}, {count} rows read, {rejected} rejected, \
         {added} imported, {pairs} pairs of balances checked, positive is spending: {sign}"
    );
}

async fn preview(running: &Running, account: &str, position: usize, file: &[u8]) -> Value {
    let answer = running
        .post_form("/api/imports/preview", form(account, file))
        .await;
    let is_read = answer.status_code() == StatusCode::OK;
    assert!(is_read, "file {position}: the preview is refused");
    let preview = parse(&answer.text(), position);
    let mapping = mapping_shown(&preview);
    assert!(mapping.is_object(), "file {position}: no mapping is shown");
    let is_card = column_of(&preview, BALANCE).is_none();
    let is_inverted = mapping["positive_is_spending"] == is_card;
    assert!(is_inverted, "file {position}: the sign is not the expected");
    let is_asked = preview["mostly_money_in"] == true;
    assert!(!is_asked, "file {position}: read as mostly money in");
    let is_told = preview["sign_undecided"] == true
        || preview["mapping_not_remembered"].is_string()
        || preview["found_in_other_account"].is_object();
    assert!(!is_told, "file {position}: a warning in the right account");
    preview
}

/// Added, skipped and rejected. With the mapping the preview shows, or else
/// with the remembered one.
async fn import(
    running: &Running,
    account: &str,
    position: usize,
    file: &[u8],
    preview: Option<&Value>,
) -> [u64; 3] {
    let form = form(account, file);
    let form = match preview {
        Some(preview) => form.add_text("mapping", mapping_shown(preview).to_string()),
        None => form,
    };
    let answer = running.post_form("/api/imports", form).await;
    let is_imported = answer.status_code() == StatusCode::CREATED;
    assert!(is_imported, "file {position}: the import is refused");
    let result = parse(&answer.text(), position);
    ["added_count", "skipped_count", "rejected_count"]
        .map(|name| result["import"][name].as_u64().unwrap_or(u64::MAX))
}

fn form(account: &str, file: &[u8]) -> MultipartForm {
    MultipartForm::new()
        .add_text("account_id", account)
        .add_part("file", Part::bytes(file.to_vec()).file_name("sample.csv"))
}

/// The rows of the table, by line number.
fn data_rows(file: &[u8], preview: &Value) -> HashMap<u32, Vec<String>> {
    let header = preview["header_row"].as_u64().unwrap_or(0);
    read_lines(file)
        .unwrap_or_default()
        .into_iter()
        .filter(|(number, _)| u64::from(*number) > header)
        .filter(|(_, fields)| fields.iter().filter(|field| !field.is_empty()).count() >= 2)
        .collect()
}

fn column_of(preview: &Value, name: &str) -> Option<usize> {
    let columns = preview["columns"].as_array()?;
    columns.iter().position(|column| column == name)
}

/// The newer balance is the older one plus the newer amount, for every pair
/// of neighbours: no row was lost, repeated or misread.
fn check_balances(
    position: usize,
    amounts: &[(u32, i64)],
    rows: &HashMap<u32, Vec<String>>,
    column: usize,
) -> usize {
    let balance = |number: u32| {
        rows.get(&number)
            .and_then(|fields| cents(fields.get(column)?))
            .unwrap_or_else(|| panic!("file {position}: no balance on line {number}"))
    };
    for pair in amounts.windows(2) {
        let ((newer, amount), (older, _)) = (pair[0], pair[1]);
        let holds = balance(newer) == balance(older) + amount;
        assert!(holds, "file {position}: line {newer} breaks the balance");
    }
    amounts.len() - 1
}

/// Line number and amount of every transaction, in the order of the file.
fn stored_amounts(running: &Running) -> Vec<(u32, i64)> {
    Connection::open(running.app.data_dir.join("bank-classifier.sqlite"))
        .unwrap()
        .prepare("SELECT row_number, amount_cents FROM transactions ORDER BY row_number")
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap()
}

/// Apart from the parser of the product, so that one checks the other.
fn cents(text: &str) -> Option<i64> {
    let (whole, decimals) = text.split_once('.')?;
    if decimals.len() != 2 {
        return None;
    }
    format!("{whole}{decimals}").parse().ok()
}

/// Without the message of the library, which may quote the answer.
fn parse(text: &str, position: usize) -> Value {
    serde_json::from_str(text).unwrap_or_else(|_| panic!("file {position}: the answer is no JSON"))
}
