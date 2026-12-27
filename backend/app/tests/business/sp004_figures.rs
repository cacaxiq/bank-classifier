//! S-001/AC-6 (the figures) and SP-004/TC-1: the list and the summary agree
//! with the file and with each other, to the cent.

use bank_classifier::testing::statements::{Pseudorandom, Statement};
use rusqlite::{params, Connection};
use serde_json::{json, Value};

use crate::sp003_import::{body, Importing};
use crate::sp003_upload::new_account;
use crate::sp004_contract::{SUMMARY, TRANSACTIONS};

pub struct Movement<'a> {
    pub date: &'a str,
    pub cents: i64,
    pub category: &'a str,
}

/// Writes movements and their assignments straight to the store, as one
/// import, without any rule.
pub fn write(store: &mut Connection, account: &str, movements: &[Movement<'_>]) {
    let unit = store.transaction().unwrap();
    let import = format!("{account}-import");
    unit.execute(
        "INSERT INTO imports SELECT ?1, owner_id, id, 'a.csv', '2026-01-01T00:00:00Z', 0, 0, 0
         FROM accounts WHERE id = ?2",
        [&import, account],
    )
    .unwrap();
    {
        let mut transaction = unit
            .prepare(
                "INSERT INTO transactions
                 SELECT ?1, owner_id, id, ?2, ?3, ?4, ?5, ?5, ?6 FROM accounts WHERE id = ?7",
            )
            .unwrap();
        let mut assignment = unit
            .prepare(
                "INSERT INTO category_assignments
                 SELECT ?1, id, 'default', NULL FROM categories WHERE name = ?2",
            )
            .unwrap();
        for (row, movement) in (1..).zip(movements) {
            let id = format!("{account}-{row}");
            let text = format!("movimento {row}");
            transaction
                .execute(params![
                    id,
                    import,
                    row,
                    movement.date,
                    text,
                    movement.cents,
                    account
                ])
                .unwrap();
            let written = assignment.execute(params![id, movement.category]).unwrap();
            assert_eq!(written, 1, "the category {:?}", movement.category);
        }
    }
    unit.commit().unwrap();
}

async fn get(app: &Importing, address: &str) -> Value {
    let answer = app.running.get(address).await;
    answer.assert_status_ok();
    body(&answer)
}

async fn sum_of(app: &Importing, query: &str) -> i64 {
    get(app, &format!("{TRANSACTIONS}?limit=1&{query}")).await["sum_cents"]
        .as_i64()
        .unwrap()
}

// S-001/AC-6
#[tokio::test]
async fn s001_ac6_the_figures_equal_the_file_to_the_cent() {
    let app = Importing::start().await;
    let rows = [
        ("COMPRA CONTINENTE", -4_510),
        ("COMPRA CONTINENTE", 1_005),
        ("TRF DE VENCIMENTO", 150_033),
        ("VIS PAGAMENTO CARTAO DE CREDITO", -30_001),
        ("COMPRA 0000 LOJA INVENTADA", -999),
        ("DEP NUMERARIO INVENTADO", 77),
        ("DD MEO", -4_207),
    ];
    let file = rows
        .iter()
        .fold(Statement::checking(), |file, (description, cents)| {
            file.movement("05-03-2026", description, *cents)
        });
    app.import_as_proposed(file.exported()).await;
    let in_file: i64 = rows.iter().map(|(_, cents)| cents).sum();
    assert_eq!(sum_of(&app, "").await, in_file);

    let mut summary = get(&app, SUMMARY).await;
    // Identifiers are generated; the names say enough.
    for side in ["income_by_category", "spending_by_category"] {
        for line in summary[side].as_array_mut().unwrap() {
            line.as_object_mut().unwrap().remove("category_id").unwrap();
        }
    }
    for group in summary["top_spending_groups"].as_array_mut().unwrap() {
        for name in ["group_id", "category_id"] {
            group.as_object_mut().unwrap().remove(name).unwrap();
        }
    }
    let group = |name: &str, rule_text: &str, category: &str, total: i64| {
        json!({ "name": name, "rule_text": rule_text, "category_name": category, "transaction_count": 1,
                "total_cents": total, "average_cents": total })
    };
    let line = |name: &str, total: i64, share: i64, count: u32, fixed: bool| {
        let kind = match name {
            "Salário" => "income",
            "Por categorizar" => "uncategorized",
            _ => "spending",
        };
        json!({ "category_name": name, "category_kind": kind, "total_cents": total, "share_basis_points": share,
                "transaction_count": count, "fixed_commitment": fixed })
    };
    assert_eq!(
        summary,
        json!({
            "first_movement_date": "2026-03-05",
            "last_movement_date": "2026-03-05",
            "income_cents": 150_110,
            "spending_cents": 8_711,
            "balance_cents": 141_399,
            "income_by_category": [
                line("Salário", 150_033, 9_995, 1, false),
                line("Por categorizar", 77, 5, 1, false),
            ],
            "spending_by_category": [
                line("Contas da casa", 4_207, 4_829, 1, true),
                line("Supermercado", 3_505, 4_024, 2, false),
                line("Por categorizar", 999, 1_147, 1, false),
            ],
            "fixed_commitments_cents": 4_207,
            "other_spending_cents": 4_504,
            "fixed_commitments_share_of_income_basis_points": 280,
            "internal_transfers":
                { "transaction_count": 1, "in_cents": 0, "out_cents": 30_001 },
            "accounts_behind": [],
            "uncategorized": { "transaction_count": 2, "in_cents": 77, "out_cents": 999 },
            "top_spending_groups": [
                group("COMPRA CONTINENTE", "COMPRA CONTINENTE", "Supermercado", 4_510),
                group("DD MEO", "DD MEO", "Contas da casa", 4_207),
                group("COMPRA LOJA INVENTADA", "LOJA INVENTADA", "Por categorizar", 999),
            ]
        })
    );
    // What is not in the balance is only the payment of the card.
    assert_eq!(summary["balance_cents"], in_file + 30_001);
}

// S-001/AC-6: the list.
#[tokio::test]
async fn s001_ac6_the_list_is_newest_first_and_then_in_the_order_of_the_file() {
    let app = Importing::start().await;
    let file = Statement::checking()
        .movement("05-03-2026", "B", -200)
        .movement("06-03-2026", "A", -100)
        .movement("05-03-2026", "C", 300)
        .movement("28-02-2026", "D", -400);
    app.import_as_proposed(file.exported()).await;
    let page = get(&app, TRANSACTIONS).await;
    let texts = |page: &Value| -> Vec<String> {
        page["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|item| item["description"].as_str().unwrap().to_string())
            .collect()
    };
    assert_eq!(texts(&page), ["A", "B", "C", "D"]);
    let first = &page["items"][0];
    let known = |name: &str| first[name].as_str().is_some_and(|id| id.len() == 36);
    assert!(known("id") && known("import_id") && known("category_id"));
    assert_eq!(
        *first,
        json!({
            "id": first["id"],
            "account_id": app.account,
            "account_name": "Conta à ordem",
            "import_id": first["import_id"],
            "movement_date": "2026-03-06",
            "description": "A",
            "amount_cents": -100,
            "direction": "out",
            "category_id": first["category_id"],
            "category_name": "Por categorizar",
            "category_kind": "uncategorized",
            "source": "default"
        })
    );

    let piece = get(&app, &format!("{TRANSACTIONS}?limit=2&offset=1")).await;
    assert_eq!(texts(&piece), ["B", "C"]);
    assert_eq!(piece["total_count"], 4, "of everything, not of the page");
    assert_eq!(piece["sum_cents"], -400, "of everything, not of the page");
    let beyond = get(&app, &format!("{TRANSACTIONS}?offset=4")).await;
    assert_eq!(texts(&beyond), [""; 0]);
    assert_eq!(beyond["total_count"], 4);
}

// Behavior 3
#[tokio::test]
async fn sp004_each_filter_limits_the_list_and_filters_add_up() {
    let app = Importing::start().await;
    let other = new_account(&app.running, "Outra").await;
    let movement = |date, cents, category| Movement {
        date,
        cents,
        category,
    };
    write(
        &mut app.store(),
        &app.account,
        &[
            movement("2025-12-31", -1, "Supermercado"),
            movement("2026-01-01", -10, "Seguros"),
            movement("2026-01-31", 100, "Supermercado"),
            movement("2026-02-01", 1_000, "Salário"),
            movement("2026-02-28", -10_000, "Por categorizar"),
            movement("2026-03-01", 100_000, "Por categorizar"),
        ],
    );
    let elsewhere = [movement(
        "2026-01-15",
        -1_000_000,
        "Pagamento do cartão de crédito",
    )];
    write(&mut app.store(), &other, &elsewhere);
    let categories = get(&app, "/api/categories").await;
    let groceries = categories
        .as_array()
        .unwrap()
        .iter()
        .find(|category| category["name"] == "Supermercado")
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_string();
    let everything = 91_089 - 1_000_000;
    for (query, expected) in [
        (String::new(), everything),
        (format!("account_id={}", app.account), 91_089),
        (format!("account_id={}", other.to_uppercase()), -1_000_000),
        ("from=2026-01".into(), everything + 1),
        ("to=2026-01".into(), 89 - 1_000_000),
        ("from=2026-01&to=2026-01".into(), 90 - 1_000_000),
        ("from=2026-02&to=2026-01".into(), 0),
        (format!("category_id={groceries}"), 99),
        (format!("category_id={groceries}&direction=out"), -1),
        ("direction=in".into(), 101_100),
        ("fixed_commitment=true".into(), -10),
        ("fixed_commitment=false".into(), everything + 10),
        ("counted_as=income".into(), 101_000),
        ("counted_as=spending".into(), -9_911),
        ("counted_as=spending&fixed_commitment=false".into(), -9_901),
        ("counted_as=counted".into(), 91_089),
        ("counted_as=internal_transfer".into(), -1_000_000),
        (format!("account_id={groceries}"), 0),
    ] {
        assert_eq!(sum_of(&app, &query).await, expected, "{query}");
    }
}

/// Every figure of the summary equals the list behind it.
async fn assert_agrees(app: &Importing, scope: &str) {
    let summary = get(app, &format!("{SUMMARY}?{scope}")).await;
    let cents = |value: &Value| value.as_i64().unwrap();
    let total = |name: &str| cents(&summary[name]);
    let counted = sum_of(app, &format!("{scope}&counted_as=counted")).await;
    assert_eq!(total("balance_cents"), counted, "{scope}");
    let income = sum_of(app, &format!("{scope}&counted_as=income")).await;
    assert_eq!(total("income_cents"), income);
    let spending = sum_of(app, &format!("{scope}&counted_as=spending")).await;
    assert_eq!(total("spending_cents"), -spending);
    let fixed = sum_of(app, &format!("{scope}&fixed_commitment=true")).await;
    assert_eq!(total("fixed_commitments_cents"), -fixed);
    let apart = &summary["internal_transfers"];
    let transfers = sum_of(app, &format!("{scope}&counted_as=internal_transfer")).await;
    assert_eq!(
        cents(&apart["in_cents"]) - cents(&apart["out_cents"]),
        transfers
    );

    for (side, sign, name) in [
        ("income_by_category", 1, "income_cents"),
        ("spending_by_category", -1, "spending_cents"),
    ] {
        let lines = summary[side].as_array().unwrap();
        let mut shares = 0;
        let mut sum = 0;
        for line in lines {
            let id = line["category_id"].as_str().unwrap();
            // "Por categorizar" has a line on each side.
            let counted_as = if sign == 1 { "income" } else { "spending" };
            let query = format!("{scope}&category_id={id}&counted_as={counted_as}");
            assert_eq!(
                cents(&line["total_cents"]),
                sign * sum_of(app, &query).await
            );
            shares += cents(&line["share_basis_points"]);
            sum += cents(&line["total_cents"]);
        }
        assert_eq!(sum, total(name));
        let expected = if sum == 0 { 0 } else { 10_000 };
        assert_eq!(shares, expected, "the shares of {side}");
        assert!(lines
            .windows(2)
            .all(|pair| cents(&pair[0]["total_cents"]) >= cents(&pair[1]["total_cents"])));
    }
}

// SP-004/TC-1
#[tokio::test]
async fn sp004_tc1_every_figure_equals_the_list_behind_it() {
    const CATEGORIES: [&str; 9] = [
        "Supermercado",
        "Compras",
        "Seguros",
        "Habitação",
        "Salário",
        "Reembolsos",
        "Pagamento do cartão de crédito",
        "Por categorizar",
        "Por categorizar",
    ];
    const DATES: [&str; 4] = ["2025-12-31", "2026-01-01", "2026-01-31", "2026-02-10"];
    for seed in 0..12 {
        let mut random = Pseudorandom::new(seed);
        let app = Importing::start().await;
        let size = [0, 1, 2, 60][seed as usize % 4];
        let movements: Vec<_> = (0..size)
            .map(|_| Movement {
                date: DATES[random.below(DATES.len())],
                cents: random.below(200_001) as i64 - 120_000,
                category: CATEGORIES[random.below(CATEGORIES.len())],
            })
            .collect();
        write(&mut app.store(), &app.account, &movements);
        for scope in ["", "from=2026-01", "from=2026-01&to=2026-01"] {
            assert_agrees(&app, scope).await;
        }
        let with_account = format!("to=2026-01&account_id={}", app.account);
        assert_agrees(&app, &with_account).await;
    }
}

// Every query filters by the owner.
#[tokio::test]
async fn sp004_the_movements_of_somebody_else_are_in_no_figure() {
    let app = Importing::start().await;
    app.store()
        .execute_batch(
            "INSERT INTO accounts VALUES ('a2', 'second', 'Alheia', 'alheia', 'checking', 'now');
             INSERT INTO categories VALUES ('c2', 'second', 'Lazer', 'lazer', 'spending', 0, 0);
             INSERT INTO imports VALUES ('i2', 'second', 'a2', 'a.csv', 'now', 1, 0, 0);
             INSERT INTO transactions
                 VALUES ('t2', 'second', 'a2', 'i2', 1, '2026-03-05', 'X', 'x', -100);
             INSERT INTO category_assignments VALUES ('t2', 'c2', 'default', NULL);",
        )
        .unwrap();
    assert_eq!(get(&app, TRANSACTIONS).await["total_count"], 0);
    assert_eq!(get(&app, SUMMARY).await["spending_cents"], 0);
}

// Behavior 3: movements of different files can have the same date and row
// number. Their id decides, so that no page repeats or misses one.
#[tokio::test]
async fn sp004_rows_that_tie_on_date_and_row_number_are_ordered_by_id() {
    let app = Importing::start().await;
    // Written in an order that is neither the one of the ids nor its reverse.
    for id in ["tie-3", "tie-1", "tie-4", "tie-2"] {
        app.store()
            .execute_batch(&format!(
                "INSERT INTO imports
                     SELECT 'import-{id}', owner_id, id, 'a.csv', '2026-01-01T00:00:00Z', 1, 0, 0
                     FROM accounts WHERE id = '{account}';
                 INSERT INTO transactions
                     SELECT '{id}', owner_id, id, 'import-{id}', 1, '2026-03-05', 'X', 'x', -100
                     FROM accounts WHERE id = '{account}';
                 INSERT INTO category_assignments
                     SELECT '{id}', id, 'default', NULL FROM categories WHERE name = 'Compras';",
                account = app.account
            ))
            .unwrap();
    }
    let ids = |page: &Value| -> Vec<String> {
        let items = page["items"].as_array().unwrap();
        items
            .iter()
            .map(|item| item["id"].as_str().unwrap().to_string())
            .collect()
    };
    let expected = ["tie-1", "tie-2", "tie-3", "tie-4"];
    assert_eq!(ids(&get(&app, TRANSACTIONS).await), expected);
    let mut one_by_one = Vec::new();
    for offset in 0..expected.len() {
        let page = get(&app, &format!("{TRANSACTIONS}?limit=1&offset={offset}")).await;
        one_by_one.extend(ids(&page));
    }
    assert_eq!(one_by_one, expected);
}
