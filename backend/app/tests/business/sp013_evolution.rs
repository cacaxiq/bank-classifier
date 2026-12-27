//! S-007/AC-9 to AC-12 (API side), SP-013/TC-2 (API side) and TC-3: the
//! figures month by month.

use std::time::Instant;

use axum::http::StatusCode;
use bank_classifier::testing::statements::{Pseudorandom, Statement};
use serde_json::{json, Value};

use crate::process::{data_folder, RunningProcess};
use crate::report_model::{
    dates, month_text, sides, total_of, Kind, Ledger, Movement, Scope, CATEGORIES,
};
use crate::sp001_protection::{assert_problem, Running};
use crate::sp003_import::{mapping_shown, Importing};
use crate::sp003_upload::new_account_of;
use crate::sp004_contract::{SUMMARY, TRANSACTIONS};
use crate::sp010_contract::NOBODY;
use crate::sp012_report::get;
use crate::sp019_contract::{EVOLUTION, MONTHS};

const GROCERIES: usize = 0;
const SALARY: usize = 4;
const BILLS: usize = 6;
const UNCATEGORIZED: usize = 8;

fn movement(number: usize, account: usize, month: &str, cents: i64, category: usize) -> Movement {
    Movement {
        id: format!("00000000-0000-4000-8000-{number:012}"),
        account,
        month: month.into(),
        day: 10,
        cents,
        category,
        place: 0,
    }
}

fn members(evolution: &Value, name: &str) -> Vec<Value> {
    let points = evolution["points"].as_array().unwrap().iter();
    points.map(|point| point[name].clone()).collect()
}

/// The first and the last month told, and how many.
fn range(evolution: &Value) -> (String, String, usize) {
    let months = members(evolution, "month");
    let text = |month: Option<&Value>| month.unwrap().as_str().unwrap().to_string();
    (text(months.first()), text(months.last()), months.len())
}

/// Fourteen months, from January 2025 to February 2026, in two accounts and a
/// card.
async fn fourteen_months(running: &Running) -> Ledger {
    let mut movements = Vec::new();
    for index in 0..14 {
        let month = month_text(48 + index);
        let number = index * 4;
        let cents = 1_000 * (index as i64 + 1);
        movements.push(movement(number, 0, &month, 150_000, SALARY));
        movements.push(movement(number + 1, 0, &month, -cents, GROCERIES));
        movements.push(movement(number + 2, 2, &month, -500, GROCERIES));
        movements.push(movement(number + 3, 0, &month, -70_000, BILLS));
    }
    Ledger::write(running, movements).await
}

// S-007/AC-9 and AC-12
#[tokio::test]
async fn s007_ac9_ac12_the_last_twelve_months_of_all_accounts_or_of_one() {
    let running = Running::start();
    let ledger = fourteen_months(&running).await;
    let all = get(&running, EVOLUTION).await;
    assert_eq!(range(&all), ("2025-03".into(), "2026-02".into(), 12));
    assert_eq!(
        all["points"][0],
        json!({ "month": "2025-03", "income_cents": 150_000, "spending_cents": 3_500,
                "balance_cents": 146_500 })
    );
    assert_eq!(all["first_movement_date"], "2025-03-10");
    assert_eq!(all["last_movement_date"], "2026-02-10");
    assert!(all.get("category_id").is_none());

    let card = format!("{EVOLUTION}?account_id={}", ledger.accounts[2]);
    let card = get(&running, &card).await;
    assert_eq!(range(&card).2, 12);
    assert_eq!(members(&card, "spending_cents"), vec![json!(500); 12]);
    assert_eq!(members(&card, "income_cents"), vec![json!(0); 12]);
    let empty = format!("{EVOLUTION}?account_id={}", ledger.accounts[1]);
    assert_eq!(
        get(&running, &empty).await,
        json!({
            "accounts_behind": [], "months_before_card": [],
            "months_without_checking": [], "points": []
        })
    );

    // A range that she chooses.
    let chosen = format!("{EVOLUTION}?from=2025-01&to=2026-02");
    assert_eq!(range(&get(&running, &chosen).await).2, 14);
    let one = format!("{EVOLUTION}?from=2025-05&to=2025-05");
    assert_eq!(
        members(&get(&running, &one).await, "spending_cents"),
        [5_500]
    );
}

// S-007/AC-9 for a short history, and AC-11
#[tokio::test]
async fn s007_ac9_ac11_a_short_history_begins_with_its_first_month_and_has_no_gap() {
    let running = Running::start();
    let movements = vec![
        movement(1, 0, "2025-11", -100, GROCERIES),
        movement(2, 0, "2026-02", -300, GROCERIES),
    ];
    Ledger::write(&running, movements).await;
    let told = get(&running, EVOLUTION).await;
    let months = ["2025-11", "2025-12", "2026-01", "2026-02"];
    assert_eq!(members(&told, "month"), months);
    assert_eq!(members(&told, "spending_cents"), [100, 0, 0, 300]);
    assert_eq!(members(&told, "income_cents"), [0; 4]);
    assert_eq!(members(&told, "balance_cents"), [-100, 0, 0, -300]);
}

// S-007/AC-10
#[tokio::test]
async fn s007_ac10_a_category_is_followed_with_its_changes() {
    let running = Running::start();
    let movements = vec![
        movement(1, 0, "2025-11", -10_000, GROCERIES),
        movement(2, 0, "2025-12", -11_000, GROCERIES),
        movement(3, 0, "2025-12", 500, GROCERIES),
        movement(4, 0, "2026-02", -300, GROCERIES),
        movement(5, 2, "2026-02", -200, GROCERIES),
        movement(6, 0, "2026-02", 90_000, SALARY),
    ];
    let ledger = Ledger::write(&running, movements).await;
    let follow = |category: usize| format!("category_id={}", ledger.category_ids[category]);
    let address = format!("{EVOLUTION}?{}", follow(GROCERIES));
    let told = get(&running, &address).await;
    assert_eq!(told["category_id"], ledger.category_ids[GROCERIES]);
    assert_eq!(
        members(&told, "category_total_cents"),
        [10_000, 10_500, 0, 500]
    );
    let changes = members(&told, "category_change_cents");
    assert_eq!(
        changes,
        [json!(null), json!(500), json!(-10_500), json!(500)]
    );
    let shares = members(&told, "category_change_basis_points");
    // Nothing can be said of a change from zero.
    let expected = [json!(null), json!(500), json!(-10_000), json!(null)];
    assert_eq!(shares, expected);
    assert!(told["points"][0].get("category_change_cents").is_none());
    assert!(told["points"][3]
        .get("category_change_basis_points")
        .is_none());

    // Of one account; and of a category that has nothing in the range, which
    // it does not change.
    let card = format!("{address}&account_id={}", ledger.accounts[2]);
    let card = get(&running, &card).await;
    assert_eq!(members(&card, "category_total_cents"), [200]);
    let salary = format!("{EVOLUTION}?{}&to=2025-12", follow(SALARY));
    let salary = get(&running, &salary).await;
    assert_eq!(members(&salary, "category_total_cents"), [0, 0]);
    assert_eq!(members(&salary, "month"), ["2025-11", "2025-12"]);
}

// Behavior 1
#[tokio::test]
async fn sp013_what_cannot_be_followed_or_is_too_long_is_refused() {
    let running = Running::start();
    let ledger = fourteen_months(&running).await;
    let id = |category: usize| &ledger.category_ids[category];
    for query in [
        "from=2026-02&to=2026-01".to_string(),
        "from=2021-01&to=2026-01".into(),
        // Up to the most recent month with data.
        "from=2021-02".into(),
        format!("category_id={}", id(BILLS)),
        format!("category_id={}", id(UNCATEGORIZED)),
        format!("category_id={NOBODY}"),
    ] {
        let refused = running.get(&format!("{EVOLUTION}?{query}")).await;
        assert_eq!(refused.status_code(), 422, "{query}");
        let status = StatusCode::UNPROCESSABLE_ENTITY;
        assert_problem(&refused, status, "validation_failed");
    }
    let longest = get(&running, &format!("{EVOLUTION}?from=2021-02&to=2026-01")).await;
    assert_eq!(range(&longest).2, 60);
    assert_eq!(
        range(&get(&running, &format!("{EVOLUTION}?from=2021-03")).await).2,
        60
    );
}

// SP-013/TC-2 (API side)
#[tokio::test]
async fn sp013_tc2_the_dates_covered_and_the_bills_without_purchases_are_told() {
    let mut app = Importing::start().await;
    let bill = "VIS PAGAMENTO CARTAO DE CREDITO";
    let file = Statement::checking()
        .movement("14-03-2026", "LOJA INVENTADA", -100)
        .movement("15-01-2026", bill, -20_000)
        .movement("15-12-2025", bill, -10_000);
    app.import_as_proposed(file.exported()).await;
    app.account = new_account_of(&app.running, "Cartão", "credit_card").await;
    let file = Statement::card()
        .movement("12-03-2026", "LOJA INVENTADA", 1_000)
        .movement("01-02-2026", "LOJA INVENTADA", 1_000)
        .exported();
    let preview = app.preview(file.clone(), None).await;
    let mut chosen = mapping_shown(&preview).clone();
    chosen["positive_is_spending"] = json!(true);
    app.import(file, &chosen).await;

    let all = get(&app.running, EVOLUTION).await;
    assert_eq!(all["first_movement_date"], "2025-12-15");
    assert_eq!(all["last_movement_date"], "2026-03-14");
    for query in ["from=2025-12&to=2026-03", "from=2026-01&to=2026-01"] {
        let evolution = get(&app.running, &format!("{EVOLUTION}?{query}")).await;
        let summary = get(&app.running, &format!("{SUMMARY}?{query}")).await;
        let name = "older_card_payments";
        assert!(summary[name].is_object());
        assert_eq!(evolution[name], summary[name], "{query}");
    }
    assert_eq!(all["older_card_payments"]["transaction_count"], 2);
    let later = get(&app.running, &format!("{EVOLUTION}?from=2026-02")).await;
    assert!(later.get("older_card_payments").is_none());
}

/// What the evolution must be, from the movements one by one.
fn expected(ledger: &Ledger, scope: &Scope, months: &[String], category: Option<usize>) -> Value {
    let mut before: Option<i64> = None;
    let points: Vec<_> = months
        .iter()
        .map(|month| {
            let of_month = Scope {
                account: scope.account,
                from: Some(month.clone()),
                to: Some(month.clone()),
            };
            let movements = ledger.in_scope(&of_month);
            let [income, spending] = sides(&movements);
            let mut point = json!({ "month": month, "income_cents": income,
                                    "spending_cents": spending,
                                    "balance_cents": income - spending });
            if let Some(category) = category {
                let total = total_of(&movements, category);
                point["category_total_cents"] = json!(total);
                if let Some(before) = before {
                    point["category_change_cents"] = json!(total - before);
                    if before != 0 {
                        let share = (total - before) as f64 * 10_000.0 / before.abs() as f64;
                        // A half goes up, as in every share.
                        let share = (share + 0.5).floor() as i64;
                        point["category_change_basis_points"] = json!(share);
                    }
                }
                before = Some(total);
            }
            point
        })
        .collect();
    json!(points)
}

// S-007/AC-9 to AC-12 as a property: every point is the sum of its movements
// and the summary of its month.
#[tokio::test]
async fn sp013_every_point_equals_the_movements_and_the_summary_of_its_month() {
    for (seed, size, months) in [(11, 60, 5), (12, 300, 20), (13, 500, 30)] {
        let running = Running::start();
        let ledger = Ledger::random(&running, seed, size, months).await;
        let mut random = Pseudorandom::new(seed);
        for account in [None, Some(0), Some(1), Some(2)] {
            let with_data = ledger.months(account);
            let (newest, oldest) = (&with_data[0], with_data.last().unwrap());
            for round in 0..6 {
                let category = (round % 2 == 1).then(|| random.below(6));
                let (first, last) = if round < 2 {
                    (None, None)
                } else {
                    let first = random.below(months);
                    (Some(first), Some(first + random.below(months)))
                };
                let scope = Scope {
                    account,
                    from: first.map(month_text),
                    to: last.map(month_text),
                };
                let mut query = ledger.query(&scope);
                if let Some(category) = category {
                    assert_ne!(CATEGORIES[category].1, Kind::Transfer);
                    query += &format!("&category_id={}", ledger.category_ids[category]);
                }
                let told = get(&running, &format!("{EVOLUTION}?{query}")).await;

                let every_month: Vec<_> = (0..months * 2).map(month_text).collect();
                let covered: Vec<_> = match (&scope.from, &scope.to) {
                    (Some(from), Some(to)) => every_month
                        .into_iter()
                        .filter(|month| month >= from && month <= to)
                        .collect(),
                    _ => {
                        let up_to_now = every_month.into_iter();
                        let mut kept: Vec<_> = up_to_now
                            .filter(|month| month >= oldest && month <= newest)
                            .collect();
                        kept.split_off(kept.len().saturating_sub(12))
                    }
                };
                let expected = expected(&ledger, &scope, &covered, category);
                assert_eq!(told["points"], expected, "{query}");
                let of_range = Scope {
                    account,
                    from: covered.first().cloned(),
                    to: covered.last().cloned(),
                };
                let in_range = ledger.in_scope(&of_range);
                let told_dates = |name: &str| told[name].as_str().map(str::to_string);
                assert_eq!(
                    (
                        told_dates("first_movement_date"),
                        told_dates("last_movement_date")
                    ),
                    dates(&in_range).unzip()
                );
                for point in told["points"].as_array().unwrap() {
                    let month = point["month"].as_str().unwrap().to_string();
                    let of_month = Scope {
                        account,
                        from: Some(month.clone()),
                        to: Some(month),
                    };
                    let query = ledger.query(&of_month);
                    let summary = get(&running, &format!("{SUMMARY}?{query}")).await;
                    for name in ["income_cents", "spending_cents", "balance_cents"] {
                        assert_eq!(point[name], summary[name], "{query}");
                    }
                }
            }
        }
    }
}

// SP-013/TC-3: measured and printed, not a gate.
// `cargo test --release --test business sp013_tc3 -- --nocapture`
#[tokio::test]
async fn sp013_tc3_times() {
    let running = Running::start();
    let ledger = Ledger::random(&running, 9, 20_000, 60).await;
    let summary = get(&running, SUMMARY).await;
    let group = summary["top_spending_groups"][0]["group_id"].clone();
    // On the real process, with a copy of that store.
    let folder = data_folder();
    let name = "bank-classifier.sqlite";
    std::fs::copy(running.app.data_dir.join(name), folder.path().join(name)).unwrap();
    let process = RunningProcess::start(folder.path());

    let group = format!("{TRANSACTIONS}?group_id={}", group.as_str().unwrap());
    let all = format!("{EVOLUTION}?from={}&to={}", month_text(0), month_text(59));
    let category = format!("{all}&category_id={}", ledger.category_ids[GROCERIES]);
    let month = ledger.months(None)[0].clone();
    let of_month = format!("{SUMMARY}?from={month}&to={month}");
    for (name, address) in [
        ("months", MONTHS),
        ("summary of a month", &of_month),
        ("summary of everything", SUMMARY),
        ("evolution of 60 months", &all),
        ("evolution of a category", &category),
        ("first page of the list", TRANSACTIONS),
        ("list of a group", &group),
        (
            "list of a group, most repeated",
            &format!("{group}&order=most_repeated"),
        ),
    ] {
        let started = Instant::now();
        let (status, told) = process.send_json("GET", address, &Value::Null);
        let taken = started.elapsed();
        assert_eq!(status, 200, "{name}");
        if address.starts_with(EVOLUTION) {
            assert_eq!(range(&told).2, 60);
        }
        println!("{name}, 20 000 movements over 60 months: {taken:?} (target 2 s)");
    }
}
