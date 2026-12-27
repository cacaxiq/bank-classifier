//! S-001/AC-1 (API side) and SP-002/TC-1, TC-3, TC-4 and TC-6: the starting
//! data, the accounts and the categories, one owner at a time.

use axum::http::StatusCode;
use rusqlite::Connection;
use serde_json::{json, Value};

use crate::sp001_protection::{assert_problem, Running};

const STARTING_DATA: &str = include_str!("../../starting_data/starting-data.pt-PT.json");

fn store(running: &Running) -> Connection {
    Connection::open(running.app.data_dir.join("bank-classifier.sqlite")).unwrap()
}

fn body(response: &axum_test::TestResponse) -> Value {
    serde_json::from_str(&response.text()).unwrap()
}

async fn list(running: &Running, path: &str) -> Vec<Value> {
    let response = running.get(path).await;
    response.assert_status_ok();
    body(&response).as_array().unwrap().clone()
}

fn names(items: &[Value]) -> Vec<&str> {
    items
        .iter()
        .map(|item| item["name"].as_str().unwrap())
        .collect()
}

// S-001/AC-1 (API side)
#[tokio::test]
async fn s001_ac1_the_first_account_is_created_by_giving_it_a_name() {
    let running = Running::start();
    assert!(list(&running, "/api/accounts").await.is_empty());

    let created = running
        .post(
            "/api/accounts",
            &json!({ "name": "  Conta à ordem CGD ", "type": "checking" }),
        )
        .await;
    created.assert_status(StatusCode::CREATED);
    let account = body(&created);
    assert_eq!(
        account,
        json!({
            "id": account["id"],
            "name": "Conta à ordem CGD",
            "type": "checking",
            "has_mapping": false,
            "transaction_count": 0
        })
    );
    assert_eq!(account["id"].as_str().unwrap().len(), 36);
    assert_eq!(list(&running, "/api/accounts").await, [account]);
}

// SP-002, Behavior 7
#[tokio::test]
async fn sp002_accounts_are_listed_by_name() {
    let running = Running::start();
    for (name, account_type) in [
        ("Zebra", "checking"),
        ("água", "credit_card"),
        ("Banco", "checking"),
    ] {
        running
            .post(
                "/api/accounts",
                &json!({ "name": name, "type": account_type }),
            )
            .await
            .assert_status(StatusCode::CREATED);
    }
    let accounts = list(&running, "/api/accounts").await;
    assert_eq!(names(&accounts), ["água", "Banco", "Zebra"]);
    assert_eq!(accounts[0]["type"], "credit_card");
}

// SP-002/TC-4
#[tokio::test]
async fn sp002_tc4_a_name_that_differs_only_in_case_accents_and_spaces_is_taken() {
    let running = Running::start();
    let create = |name: &'static str| {
        let input = json!({ "name": name, "type": "checking" });
        let running = &running;
        async move { running.post("/api/accounts", &input).await }
    };
    create("Conta à ordem CGD")
        .await
        .assert_status(StatusCode::CREATED);
    let taken = create(" conta à ORDEM cgd ").await;
    assert_problem(&taken, StatusCode::CONFLICT, "name_taken");
    assert_eq!(list(&running, "/api/accounts").await.len(), 1);
}

// SP-002, Behavior 7
#[tokio::test]
async fn sp002_an_account_that_is_not_valid_is_refused() {
    let running = Running::start();
    for input in [
        json!({ "name": "", "type": "checking" }),
        json!({ "name": "   ", "type": "checking" }),
        json!({ "name": "a".repeat(81), "type": "checking" }),
        json!({ "name": "Conta", "type": "savings" }),
        json!({ "name": "Conta" }),
        json!({ "type": "checking" }),
        json!({ "name": 1, "type": "checking" }),
        json!({ "name": null, "type": "checking" }),
        json!([]),
        json!("Conta"),
    ] {
        let refused = running.post("/api/accounts", &input).await;
        assert_problem(
            &refused,
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation_failed",
        );
    }
    assert!(list(&running, "/api/accounts").await.is_empty());
    running
        .post(
            "/api/accounts",
            &json!({ "name": "ã".repeat(80), "type": "checking" }),
        )
        .await
        .assert_status(StatusCode::CREATED);
}

// SP-002/TC-1; the list of PRD section 9
#[tokio::test]
async fn sp002_tc1_a_fresh_folder_has_the_27_starting_categories() {
    let running = Running::start();
    let categories = list(&running, "/api/categories").await;
    assert_eq!(categories.len(), 27);

    let of = |kind: &str, fixed_commitment: bool| -> Vec<&str> {
        let mut found: Vec<_> = categories
            .iter()
            .filter(|one| one["kind"] == kind && one["fixed_commitment"] == fixed_commitment)
            .map(|one| one["name"].as_str().unwrap())
            .collect();
        found.sort_unstable();
        found
    };
    let sorted = |list: &'static str| -> Vec<&str> {
        let mut names: Vec<_> = list.split(" · ").collect();
        names.sort_unstable();
        names
    };
    assert_eq!(
        of("spending", false),
        sorted(
            "Supermercado · Restauração · Transportes e combustível · Saúde · Educação · \
             Lazer e cultura · Compras · Viagens · Levantamentos · Comissões bancárias · \
             Impostos e Estado · Transferências enviadas · Outras despesas"
        )
    );
    assert_eq!(
        of("spending", true),
        sorted("Habitação · Contas da casa · Prestações e créditos · Seguros · Subscrições")
    );
    assert_eq!(
        of("income", false),
        sorted(
            "Salário · Pensões e prestações sociais · Reembolsos · Transferências recebidas · \
             Juros e rendimentos · Outras receitas"
        )
    );
    assert_eq!(
        of("internal_transfer", false),
        sorted("Pagamento do cartão de crédito · Transferência entre contas próprias")
    );
    assert_eq!(of("uncategorized", false), ["Por categorizar"]);

    for category in &categories {
        let is_system = category["name"] == "Por categorizar";
        assert_eq!(category["is_system"], is_system, "{category}");
        assert_eq!(category["transaction_count"], 0);
    }
    let rule_count: u64 = categories
        .iter()
        .map(|one| one["rule_count"].as_u64().unwrap())
        .sum();
    assert_eq!(rule_count, 171);
}

// SP-002/TC-6
#[tokio::test]
async fn sp002_tc6_starting_rules_are_as_old_as_their_place_in_the_file() {
    let running = Running::start();
    let connection = store(&running);
    let mut statement = connection
        .prepare(
            "SELECT rules.sequence, rules.text, rules.direction, categories.name, rules.origin
             FROM rules JOIN categories ON categories.id = rules.category_id
             ORDER BY rules.sequence",
        )
        .unwrap();
    let stored: Vec<(usize, String, String, String, String)> = statement
        .query_map([], |row| {
            Ok((
                row.get::<_, u32>(0)? as usize,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
            ))
        })
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();

    let file: Value = serde_json::from_str(STARTING_DATA).unwrap();
    let name_of = |key: &Value| {
        let categories = file["categories"].as_array().unwrap();
        let category = categories.iter().find(|one| one["key"] == *key).unwrap();
        category["name"].as_str().unwrap().to_string()
    };
    let expected: Vec<_> = file["rules"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
        .map(|(index, rule)| {
            (
                index + 1,
                rule["text"].as_str().unwrap().to_string(),
                rule["direction"].as_str().unwrap().to_string(),
                name_of(&rule["category_key"]),
                "starting".to_string(),
            )
        })
        .collect();
    assert_eq!(stored, expected);
}

// SP-002, Behavior 6
#[test]
fn sp002_an_owner_who_has_categories_is_not_touched_at_the_next_start() {
    use crate::process::data_folder;
    use bank_classifier::testing::start_in;

    let folder = data_folder();
    drop(start_in(folder.path()));
    let open = || Connection::open(folder.path().join("bank-classifier.sqlite")).unwrap();
    open()
        .execute_batch(
            "DELETE FROM rules;
             DELETE FROM categories WHERE kind <> 'uncategorized';
             UPDATE categories SET name = 'Por ver', normalized_name = 'por ver';",
        )
        .unwrap();
    drop(start_in(folder.path()));
    let left: String = open()
        .query_row(
            "SELECT group_concat(name) || (SELECT count(*) FROM rules) FROM categories",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(left, "Por ver0");
}

// SP-002/TC-3
#[tokio::test]
async fn sp002_tc3_nothing_of_a_second_owner_is_returned_or_counted() {
    let running = Running::start();
    running
        .post(
            "/api/accounts",
            &json!({ "name": "Minha conta", "type": "checking" }),
        )
        .await
        .assert_status(StatusCode::CREATED);
    let accounts = list(&running, "/api/accounts").await;
    let categories = list(&running, "/api/categories").await;

    store(&running)
        .execute_batch(
            "PRAGMA foreign_keys = ON;
             INSERT INTO accounts VALUES ('a2', 'second', 'Alheia', 'alheia', 'checking', 'now');
             INSERT INTO imports VALUES ('i2', 'second', 'a2', 'synthetic.csv', 'now', 1, 0, 0);
             INSERT INTO transactions VALUES
                 ('t2', 'second', 'a2', 'i2', 1, '2026-02-28', 'LOJA', 'loja', -1050);
             INSERT INTO categories VALUES
                 ('c2', 'second', 'Categoria alheia', 'categoria alheia', 'spending', 0, 0);
             INSERT INTO rules VALUES
                 ('r2', 'second', 'LOJA', 'loja', 'both', 'c2', 'own', 1, 'now');
             INSERT INTO category_assignments VALUES ('t2', 'c2', 'rule', 'r2');
             -- Even pointing at what belongs to the first owner.
             INSERT INTO imports SELECT 'i3', 'second', id, 'synthetic.csv', 'now', 1, 0, 0
                 FROM accounts WHERE name = 'Minha conta';
             INSERT INTO transactions SELECT 't3', 'second', id, 'i3', 1, '2026-02-28', 'LOJA',
                 'loja', -1050 FROM accounts WHERE name = 'Minha conta';
             INSERT INTO rules SELECT 'r3', 'second', 'OUTRA', 'outra', 'both', id, 'own', 2, 'now'
                 FROM categories WHERE name = 'Compras';",
        )
        .unwrap();

    assert_eq!(list(&running, "/api/accounts").await, accounts);
    assert_eq!(list(&running, "/api/categories").await, categories);
    // The name of somebody else's account is free.
    running
        .post(
            "/api/accounts",
            &json!({ "name": "Alheia", "type": "checking" }),
        )
        .await
        .assert_status(StatusCode::CREATED);
}

// SP-002, Behavior 7: what belongs to the owner is counted.
#[tokio::test]
async fn sp002_counts_and_the_mapping_mark_follow_the_store() {
    let running = Running::start();
    running
        .post(
            "/api/accounts",
            &json!({ "name": "Cartão", "type": "credit_card" }),
        )
        .await
        .assert_status(StatusCode::CREATED);
    store(&running)
        .execute_batch(
            "PRAGMA foreign_keys = ON;
             INSERT INTO column_mappings SELECT id, 1, 'Data', 'Descrição', 'signed', 'Montante',
                 NULL, NULL, 1, 'now' FROM accounts;
             INSERT INTO imports SELECT 'i', owner_id, id, 'synthetic.csv', 'now', 2, 0, 0
                 FROM accounts;
             INSERT INTO transactions SELECT 't1', owner_id, id, 'i', 1, '2026-02-28', 'LOJA',
                 'loja', -1050 FROM accounts;
             INSERT INTO transactions SELECT 't2', owner_id, id, 'i', 2, '2026-02-28', 'LOJA',
                 'loja', -1050 FROM accounts;
             INSERT INTO category_assignments SELECT 't1', id, 'manual', NULL
                 FROM categories WHERE name = 'Compras';
             INSERT INTO category_assignments SELECT 't2', id, 'default', NULL
                 FROM categories WHERE name = 'Por categorizar';",
        )
        .unwrap();
    let account = &list(&running, "/api/accounts").await[0];
    assert_eq!(account["has_mapping"], true);
    assert_eq!(account["transaction_count"], 2);
    for category in list(&running, "/api/categories").await {
        let expected =
            u32::from(["Compras", "Por categorizar"].contains(&category["name"].as_str().unwrap()));
        assert_eq!(category["transaction_count"], expected, "{category}");
    }
}

// SP-002, Behavior 7
#[tokio::test]
async fn sp002_health_and_the_api_say_when_the_store_does_not_answer() {
    let running = Running::start();
    let file = running.app.data_dir.join("bank-classifier.sqlite");
    let good = std::fs::read(&file).unwrap();
    std::fs::write(&file, "x".repeat(good.len())).unwrap();

    let health = running.get("/api/health").await;
    assert_problem(&health, StatusCode::SERVICE_UNAVAILABLE, "unexpected_error");
    for path in ["/api/accounts", "/api/categories"] {
        let failed = running.get(path).await;
        assert_problem(
            &failed,
            StatusCode::INTERNAL_SERVER_ERROR,
            "unexpected_error",
        );
    }

    std::fs::write(&file, good).unwrap();
    running.get("/api/health").await.assert_status_ok();
}

// SP-002, Behavior 7; SR-8: the cause is logged, what was sent is not.
#[cfg(unix)]
#[test]
fn sp002_failures_are_logged_by_code_and_without_the_name() {
    use crate::process::{data_folder, logged, RunningProcess};

    let folder = data_folder();
    let running = RunningProcess::start(folder.path());
    let (port, token) = (running.port, running.token());
    let post = |body: &str| {
        let answer = running.send(&format!(
            "POST /api/accounts HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\
             Origin: http://127.0.0.1:{port}\r\nAuthorization: Bearer {token}\r\n\
             Content-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        ));
        answer[9..12].to_string()
    };
    let valid = r#"{"name":"Secret Name","type":"checking"}"#;
    assert_eq!(post(valid), "201");
    assert_eq!(post(valid), "409");
    assert_eq!(
        post(r#"{"name":"Secret Name","type":"secret-type"}"#),
        "422"
    );
    let file = folder.path().join("bank-classifier.sqlite");
    let size = std::fs::metadata(&file).unwrap().len() as usize;
    std::fs::write(&file, "x".repeat(size)).unwrap();
    assert_eq!(post(valid), "500");

    let output = running.stop("INT");
    assert!(output.stderr.is_empty());
    let text = String::from_utf8(output.stdout.clone()).unwrap();
    assert!(!text.to_lowercase().contains("secret"));
    let causes: Vec<_> = logged(&output.stdout)
        .iter()
        .filter(|line| line["method"] == "POST")
        .map(|line| {
            assert_eq!(line["route"], "/api/accounts");
            line["cause"].as_str().map(str::to_string)
        })
        .collect();
    assert_eq!(
        causes,
        [
            None,
            Some("name_taken".to_string()),
            Some("validation_failed".to_string()),
            Some("store_unavailable".to_string())
        ]
    );
}
