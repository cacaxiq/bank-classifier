//! S-007/AC-1 to AC-6 and AC-8 (API side), SP-012/TC-2 and TC-5: the months,
//! the groups and the lists behind every figure of a month.

use std::time::Instant;

use axum::http::StatusCode;
use bank_classifier::testing::statements::Statement;
use serde_json::{json, Value};

use crate::report_model::{dates, month_text, sides, top_groups, Kind, Ledger, Scope, CATEGORIES};
use crate::sp001_protection::{assert_problem, Running};
use crate::sp003_import::{body, Importing};
use crate::sp003_upload::new_account;
use crate::sp004_contract::{SUMMARY, TRANSACTIONS};
use crate::sp006_contract::category_of;
use crate::sp010_contract::import_address;
use crate::sp019_contract::MONTHS;

pub async fn get(running: &Running, address: &str) -> Value {
    let answer = running.get(address).await;
    answer.assert_status_ok();
    body(&answer)
}

/// The number of movements of a list, and their sum.
async fn list(running: &Running, query: &str) -> (u64, i64) {
    let page = get(running, &format!("{TRANSACTIONS}?limit=1&{query}")).await;
    let count = page["total_count"].as_u64().unwrap();
    (count, page["sum_cents"].as_i64().unwrap())
}

fn cents(value: &Value) -> i64 {
    value.as_i64().unwrap()
}

/// Puts every movement with this description in a category, by hand.
async fn correct(running: &Running, description: &str, category: &str) {
    let categories = get(running, "/api/categories").await;
    let mut categories = categories.as_array().unwrap().iter();
    let category = categories.find(|one| one["name"] == category).unwrap();
    let page = get(running, &format!("{TRANSACTIONS}?limit=200")).await;
    for item in page["items"].as_array().unwrap() {
        if item["description"] == description {
            let address = category_of(item["id"].as_str().unwrap());
            let input = json!({ "category_id": category["id"] });
            running.put(&address, &input).await.assert_status_ok();
        }
    }
}

// S-007/AC-1
#[tokio::test]
async fn s007_ac1_the_months_with_data_are_listed_the_newest_first() {
    let app = Importing::start().await;
    let other = new_account(&app.running, "Outra").await;
    let file = Statement::checking()
        .movement("15-03-2026", "LOJA A", -100)
        .movement("01-03-2026", "LOJA B", -100)
        // Only an internal transfer: a month with data too.
        .movement("20-01-2026", "VIS PAGAMENTO CARTAO DE CREDITO", -100)
        .movement("31-12-2025", "LOJA A", -100);
    app.import_as_proposed(file.exported()).await;
    let all = json!({ "months": ["2026-03", "2026-01", "2025-12"] });
    assert_eq!(get(&app.running, MONTHS).await, all);
    let of = |account: &str| format!("{MONTHS}?account_id={account}");
    assert_eq!(get(&app.running, &of(&app.account)).await, all);
    let none = json!({ "months": [] });
    assert_eq!(get(&app.running, &of(&other)).await, none);
}

// S-007/AC-2, AC-3, AC-4 and AC-5, with the figures of the story.
#[tokio::test]
async fn s007_ac2_ac5_the_report_of_march_has_the_figures_of_the_story() {
    let app = Importing::start().await;
    let file = Statement::checking()
        .movement("30-03-2026", "TRF DE VENCIMENTO", 150_000)
        .movement("20-03-2026", "VIS PAGAMENTO CARTAO DE CREDITO", -30_000)
        .movement("12-03-2026", "SEGURO INVENTADO", -20_000)
        .movement("11-03-2026", "RENDA INVENTADA", -40_000)
        .movement("10-03-2026", "COMPRA CONTINENTE", -40_000)
        .movement("10-02-2026", "COMPRA CONTINENTE", -5_000);
    app.import_as_proposed(file.exported()).await;
    correct(&app.running, "SEGURO INVENTADO", "Seguros").await;
    correct(&app.running, "RENDA INVENTADA", "Habitação").await;
    let march = get(&app.running, &format!("{SUMMARY}?from=2026-03&to=2026-03")).await;
    assert_eq!(march["income_cents"], 150_000);
    assert_eq!(march["spending_cents"], 100_000);
    assert_eq!(march["balance_cents"], 50_000);
    let lines = |side: &str| -> Vec<Value> {
        let line = |one: &Value| {
            json!([
                one["category_name"],
                one["total_cents"],
                one["share_basis_points"]
            ])
        };
        march[side].as_array().unwrap().iter().map(line).collect()
    };
    assert_eq!(
        lines("spending_by_category"),
        [
            json!(["Habitação", 40_000, 4_000]),
            json!(["Supermercado", 40_000, 4_000]),
            json!(["Seguros", 20_000, 2_000]),
        ]
    );
    assert_eq!(
        lines("income_by_category"),
        [json!(["Salário", 150_000, 10_000])]
    );
    assert_eq!(march["fixed_commitments_cents"], 60_000);
    assert_eq!(march["other_spending_cents"], 40_000);
    let share = &march["fixed_commitments_share_of_income_basis_points"];
    assert_eq!(share, 4_000);
    // Spending above income is told as negative.
    let february = get(&app.running, &format!("{SUMMARY}?from=2026-02&to=2026-02")).await;
    assert_eq!(february["balance_cents"], -5_000);
}

// S-007/AC-6 and AC-8, with the three descriptions of S-006/AC-1.
#[tokio::test]
async fn s007_ac6_descriptions_that_differ_only_in_numbers_are_one_group() {
    let app = Importing::start().await;
    let file = Statement::checking()
        .movement("20-03-2026", "Compra 5521 Pingo Doce Gaia", -2_000)
        .movement("19-03-2026", "COMPRA 1234 PINGO DOCE GAIA", -1_000)
        .movement("18-03-2026", "COMPRA 9999 PINGO DOCE GAIA", -500)
        .movement("17-03-2026", "COMPRA 9999 PINGO DOCE GAIA", 300)
        .movement("16-03-2026", "PINGO DOCE PORTO", -9_000)
        .movement("20-02-2026", "COMPRA 1234 PINGO DOCE GAIA", -70);
    app.import_as_proposed(file.exported()).await;
    let running = &app.running;
    let march = get(running, &format!("{SUMMARY}?from=2026-03&to=2026-03")).await;
    let newest = |item: &Value| item["description"] == "Compra 5521 Pingo Doce Gaia";
    let page = get(running, TRANSACTIONS).await;
    let items = page["items"].as_array().unwrap();
    let newest = items.iter().find(|item| newest(item)).unwrap();
    let id = &newest["id"];
    let groups = march["top_spending_groups"].as_array().unwrap();
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[0]["name"], "PINGO DOCE PORTO");
    let expected = json!({ "group_id": id, "name": "Compra Pingo Doce Gaia",
                           "rule_text": "Pingo Doce Gaia", "transaction_count": 3,
                           "total_cents": 3_500, "average_cents": 1_167,
                           "category_id": newest["category_id"], "category_name": "Supermercado" });
    assert_eq!(groups[1], expected);

    // The list of the group, with other filters, pages and both orders.
    let group = format!("group_id={}", id.as_str().unwrap());
    assert_eq!(list(running, &group).await, (5, -3_270));
    let of_march = format!("{group}&from=2026-03&to=2026-03");
    assert_eq!(list(running, &of_march).await, (4, -3_200));
    let behind = format!("{of_march}&direction=out&counted_as=counted");
    assert_eq!(list(running, &behind).await, (3, -3_500));
    for (order, expected) in [
        ("newest", [-2_000, -1_000, -500, 300, -70]),
        // Money out first, because more of it repeats.
        ("most_repeated", [-2_000, -1_000, -500, -70, 300]),
    ] {
        let mut found = Vec::new();
        for offset in 0..6 {
            let address = format!("{TRANSACTIONS}?{group}&order={order}&limit=1&offset={offset}");
            let page = get(running, &address).await;
            assert_eq!(page["total_count"], 5);
            found.extend(
                page["items"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|item| cents(&item["amount_cents"])),
            );
        }
        assert_eq!(found, expected, "{order}");
    }
}

// SP-012/TC-5
#[tokio::test]
async fn sp012_tc5_a_movement_in_an_internal_transfer_is_not_in_its_group() {
    let app = Importing::start().await;
    let file = Statement::checking()
        .movement("20-03-2026", "MBWAY 91 INVENTADO", -2_000)
        .movement("19-03-2026", "MBWAY 92 INVENTADO", -1_000);
    app.import_as_proposed(file.exported()).await;
    let transfer = "Transferência entre contas próprias";
    correct(&app.running, "MBWAY 91 INVENTADO", transfer).await;
    let summary = get(&app.running, SUMMARY).await;
    let groups = summary["top_spending_groups"].as_array().unwrap();
    assert_eq!(groups.len(), 1);
    assert_eq!(groups[0]["transaction_count"], 1);
    assert_eq!(groups[0]["total_cents"], 1_000);
    let id = groups[0]["group_id"].as_str().unwrap();
    let behind = format!("group_id={id}&direction=out&counted_as=counted");
    assert_eq!(list(&app.running, &behind).await, (1, -1_000));
}

// Behavior 2: what somebody else has is like what nobody has.
#[tokio::test]
async fn sp012_a_group_of_another_owner_is_not_found() {
    let app = Importing::start().await;
    let id = "00000000-0000-4000-8000-0000000000aa";
    app.store()
        .execute_batch(&format!(
            "INSERT INTO accounts VALUES ('a2', 'second', 'Alheia', 'alheia', 'checking', 'now');
             INSERT INTO categories VALUES ('c2', 'second', 'Lazer', 'lazer', 'spending', 0, 0);
             INSERT INTO imports VALUES ('i2', 'second', 'a2', 'a.csv', 'now', 1, 0, 0);
             INSERT INTO transactions
                 VALUES ('{id}', 'second', 'a2', 'i2', 1, '2026-03-05', 'X', 'x', -100);
             INSERT INTO category_assignments VALUES ('{id}', 'c2', 'default', NULL);"
        ))
        .unwrap();
    let address = format!("{TRANSACTIONS}?group_id={id}");
    let refused = app.running.get(&address).await;
    assert_problem(&refused, StatusCode::NOT_FOUND, "not_found");
    let months = get(&app.running, MONTHS).await;
    assert_eq!(months, json!({ "months": [] }));
    let summary = get(&app.running, SUMMARY).await;
    assert_eq!(summary["top_spending_groups"], json!([]));
}

// After an import is deleted nothing of it is in a month, a group or a figure.
#[tokio::test]
async fn sp012_a_deleted_import_is_in_no_month_and_in_no_group() {
    let app = Importing::start().await;
    let kept = Statement::checking().movement("20-03-2026", "LOJA 1 INVENTADA", -2_000);
    app.import_as_proposed(kept.exported()).await;
    let before = [
        get(&app.running, SUMMARY).await,
        get(&app.running, MONTHS).await,
    ];
    let file = Statement::checking()
        .movement("21-03-2026", "LOJA 2 INVENTADA", -700)
        .movement("20-02-2026", "OUTRA", -100);
    let import = app.import_as_proposed(file.exported()).await["import"]["id"].clone();
    let with_both = get(&app.running, SUMMARY).await;
    let group = &with_both["top_spending_groups"][0];
    assert_eq!(group["total_cents"], 2_700);
    let deleted = import_address(import.as_str().unwrap());
    app.running.delete(&deleted).await.assert_status_ok();
    assert_eq!(get(&app.running, SUMMARY).await, before[0]);
    assert_eq!(get(&app.running, MONTHS).await, before[1]);
    // The group was named by a movement that is gone.
    let id = group["group_id"].as_str().unwrap();
    let address = format!("{TRANSACTIONS}?group_id={id}");
    let refused = app.running.get(&address).await;
    assert_problem(&refused, StatusCode::NOT_FOUND, "not_found");
}

/// Every figure of the summary against the model, and against the list that
/// Behavior 6 puts behind it.
async fn assert_every_figure(running: &Running, ledger: &Ledger, scope: &Scope) {
    let query = ledger.query(scope);
    let summary = get(running, &format!("{SUMMARY}?{query}")).await;
    let movements = ledger.in_scope(scope);
    let total = |name: &str| cents(&summary[name]);
    let [income, spending] = sides(&movements);
    assert_eq!(total("income_cents"), income, "{query}");
    assert_eq!(total("spending_cents"), spending, "{query}");
    assert_eq!(total("balance_cents"), income - spending, "{query}");
    let covered = dates(&movements).unzip();
    let told = |name: &str| summary[name].as_str().map(str::to_string);
    let told = (told("first_movement_date"), told("last_movement_date"));
    assert_eq!(told, covered, "{query}");

    let behind = |more: String| async move {
        let (count, sum) = list(running, &format!("{}&{more}", ledger.query(scope))).await;
        (count, sum)
    };
    assert_eq!(behind("counted_as=income".into()).await.1, income);
    assert_eq!(behind("counted_as=spending".into()).await.1, -spending);
    let counted = behind("counted_as=counted".into()).await.1;
    assert_eq!(counted, income - spending);

    // Every category, those without a line too, on each side.
    for (category, (name, kind)) in CATEGORIES.iter().enumerate() {
        let id = &ledger.category_ids[category];
        let of_it: Vec<_> = movements
            .iter()
            .filter(|one| one.category == category)
            .collect();
        for (side, sign, direction) in [
            ("income_by_category", 1, "in"),
            ("spending_by_category", -1, "out"),
        ] {
            let mut lines = summary[side].as_array().unwrap().iter();
            let line = lines.find(|line| line["category_id"] == **id);
            let on_side: Vec<_> = of_it
                .iter()
                .filter(|one| match kind {
                    Kind::Income => sign == 1,
                    Kind::Spending | Kind::Fixed => sign == -1,
                    Kind::Uncategorized => (one.cents >= 0) == (sign == 1),
                    Kind::Transfer => false,
                })
                .collect();
            assert_eq!(line.is_some(), !on_side.is_empty(), "{name} {query}");
            let Some(line) = line else { continue };
            let expected = sign * on_side.iter().map(|one| one.cents).sum::<i64>();
            assert_eq!(cents(&line["total_cents"]), expected, "{name} {query}");
            assert_eq!(line["transaction_count"], on_side.len(), "{name}");
            let more = match kind {
                Kind::Uncategorized => format!("category_id={id}&direction={direction}"),
                _ => format!("category_id={id}"),
            };
            let found = behind(more).await;
            assert_eq!(found, (on_side.len() as u64, sign * expected), "{name}");
        }
    }

    let uncategorized = &summary["uncategorized"];
    let of_it = format!("category_id={}", ledger.category_ids[8]);
    let (count, sum) = behind(of_it.clone()).await;
    assert_eq!(uncategorized["transaction_count"], count);
    let [money_in, money_out] = ["in_cents", "out_cents"].map(|name| cents(&uncategorized[name]));
    assert_eq!(money_in - money_out, sum);
    assert_eq!(behind(format!("{of_it}&direction=in")).await.1, money_in);
    assert_eq!(behind(format!("{of_it}&direction=out")).await.1, -money_out);

    let fixed: i64 = movements
        .iter()
        .filter(|one| one.kind() == Kind::Fixed)
        .map(|one| -one.cents)
        .sum();
    for (name, is_fixed, expected) in [
        ("fixed_commitments_cents", true, fixed),
        ("other_spending_cents", false, spending - fixed),
    ] {
        assert_eq!(total(name), expected, "{name} {query}");
        let more = format!("counted_as=spending&fixed_commitment={is_fixed}");
        assert_eq!(behind(more).await.1, -expected, "{name} {query}");
    }

    let transfers = &summary["internal_transfers"];
    let (count, sum) = behind("counted_as=internal_transfer".into()).await;
    assert_eq!(transfers["transaction_count"], count);
    let net = cents(&transfers["in_cents"]) - cents(&transfers["out_cents"]);
    assert_eq!(net, sum);
    let everything: i64 = movements.iter().map(|one| one.cents).sum();
    assert_eq!(income - spending + net, everything);

    let groups = summary["top_spending_groups"].as_array().unwrap();
    assert_eq!(*groups, top_groups(&movements, ledger), "{query}");
    for group in groups {
        let id = group["group_id"].as_str().unwrap();
        let more = format!("group_id={id}&direction=out&counted_as=counted");
        let expected = (
            group["transaction_count"].as_u64().unwrap(),
            -cents(&group["total_cents"]),
        );
        assert_eq!(behind(more).await, expected, "{query}");
    }
}

// S-007/AC-8, over all accounts and each one, month by month, over ranges and
// over everything.
#[tokio::test]
async fn s007_ac8_every_figure_equals_the_movements_behind_it() {
    for (seed, size, months) in [(1, 0, 3), (2, 1, 3), (3, 40, 4), (4, 300, 3), (5, 400, 6)] {
        let running = Running::start();
        let ledger = Ledger::random(&running, seed, size, months).await;
        for account in [None, Some(0), Some(1), Some(2)] {
            let address = format!("{MONTHS}?{}", {
                let account = account.map(|account| &ledger.accounts[account]);
                account.map_or(String::new(), |id| format!("account_id={id}"))
            });
            let told = get(&running, &address).await;
            assert_eq!(told, json!({ "months": ledger.months(account) }));
            let scope = |from: Option<usize>, to: Option<usize>| Scope {
                account,
                from: from.map(month_text),
                to: to.map(month_text),
            };
            // A month without data is there too, before, after and between.
            for month in 0..=months {
                let of_month = scope(Some(month), Some(month));
                assert_every_figure(&running, &ledger, &of_month).await;
            }
            for of_range in [
                scope(None, None),
                scope(Some(1), None),
                scope(None, Some(1)),
                scope(Some(1), Some(2)),
            ] {
                assert_every_figure(&running, &ledger, &of_range).await;
            }
        }
    }
}

// SP-012/TC-2: measured and printed, not a gate.
// `cargo test --release --test business sp012_tc2 -- --nocapture`
#[tokio::test]
async fn sp012_tc2_times() {
    let running = Running::start();
    let ledger = Ledger::random(&running, 7, 20_000, 24).await;
    let month = ledger.months(None)[0].clone();
    let summary = get(&running, SUMMARY).await;
    let group = summary["top_spending_groups"][0]["group_id"].clone();
    for (name, address) in [
        ("months", MONTHS.to_string()),
        (
            "summary of a month",
            format!("{SUMMARY}?from={month}&to={month}"),
        ),
        ("summary of everything", SUMMARY.to_string()),
        (
            "list of a group",
            format!("{TRANSACTIONS}?group_id={}", group.as_str().unwrap()),
        ),
    ] {
        let started = Instant::now();
        running.get(&address).await.assert_status_ok();
        let taken = started.elapsed();
        println!("{name}, 20 000 movements over 24 months: {taken:?} (target 2 s)");
    }
}
