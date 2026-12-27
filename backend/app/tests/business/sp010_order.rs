//! SP-010/TC-5 (API side): what repeats most comes first. Invented names.

use serde_json::Value;

use crate::sp003_import::IMPORT;
use crate::sp003_upload::new_account;
use crate::sp004_contract::TRANSACTIONS;
use crate::sp006_rules::{Teaching, UNCATEGORIZED};

async fn descriptions(app: &Teaching, query: &str) -> Vec<String> {
    let page = app.get(&format!("{TRANSACTIONS}?{query}")).await;
    let items = page["items"].as_array().unwrap().iter();
    let text = |item: &Value| item["description"].as_str().unwrap().to_string();
    items.map(text).collect()
}

/// Five of a gym, three of a glazier and one alone, on different days and with
/// different numbers, with one that has a category.
async fn three_places() -> Teaching {
    let app = Teaching::with(&[]).await;
    for (date, movements) in [
        ("09-03-2026", &[("COMPRA 9001 SITIO SOZINHO", -100)][..]),
        (
            "08-03-2026",
            &[
                ("COMPRA 1001 VIDRARIA AZUL", -100),
                ("COMPRA 2001 GINASIO FITUP", -100),
                ("COMPRA CONTINENTE", -100),
            ],
        ),
        (
            "07-03-2026",
            &[
                ("COMPRA 2002 Ginásio Fitup", -100),
                ("COMPRA 1002 VIDRARIA AZUL", -100),
                ("COMPRA 2003 GINASIO FITUP", -100),
            ],
        ),
        (
            "06-03-2026",
            &[
                ("COMPRA 2004 GINASIO FITUP", -100),
                ("COMPRA 2005 GINASIO FITUP", -100),
                ("COMPRA 1003 VIDRARIA AZUL", -100),
            ],
        ),
    ] {
        app.import(date, movements).await;
    }
    app
}

// SP-010/TC-5
#[tokio::test]
async fn sp010_tc5_what_repeats_most_comes_first_over_every_page() {
    let app = three_places().await;
    let without_category = format!("category_id={}", app.category(UNCATEGORIZED).await);
    let expected = [
        "COMPRA 2001 GINASIO FITUP",
        "COMPRA 2002 Ginásio Fitup",
        "COMPRA 2003 GINASIO FITUP",
        "COMPRA 2004 GINASIO FITUP",
        "COMPRA 2005 GINASIO FITUP",
        "COMPRA 1001 VIDRARIA AZUL",
        "COMPRA 1002 VIDRARIA AZUL",
        "COMPRA 1003 VIDRARIA AZUL",
        "COMPRA 9001 SITIO SOZINHO",
    ];
    let ordered = format!("{without_category}&order=most_repeated");
    assert_eq!(descriptions(&app, &ordered).await, expected);
    for limit in [1, 2, 4] {
        let mut seen = Vec::new();
        for offset in (0..12).step_by(limit) {
            let query = format!("{ordered}&limit={limit}&offset={offset}");
            seen.extend(descriptions(&app, &query).await);
        }
        assert_eq!(seen, expected, "pages of {limit}");
    }

    let by_date = [
        "COMPRA 9001 SITIO SOZINHO",
        "COMPRA 1001 VIDRARIA AZUL",
        "COMPRA 2001 GINASIO FITUP",
        "COMPRA 2002 Ginásio Fitup",
        "COMPRA 1002 VIDRARIA AZUL",
        "COMPRA 2003 GINASIO FITUP",
        "COMPRA 2004 GINASIO FITUP",
        "COMPRA 2005 GINASIO FITUP",
        "COMPRA 1003 VIDRARIA AZUL",
    ];
    for query in [
        &without_category,
        &format!("{without_category}&order=newest"),
    ] {
        assert_eq!(descriptions(&app, query).await, by_date);
    }
}

// Behavior 9: the order changes nothing else, with any filter.
#[tokio::test]
async fn sp010_the_order_keeps_the_filters_the_count_and_the_sum() {
    let app = three_places().await;
    let other = new_account(&app.app.running, "Outra").await;
    let mut there = Teaching { app: app.app };
    let mine = std::mem::replace(&mut there.app.account, other.clone());
    let movements = [
        ("COMPRA 3001 VIDRARIA AZUL", 700),
        ("COMPRA 3002 VIDRARIA AZUL", -900),
        ("TRF DE VENCIMENTO", 5_000),
        ("DD MEO", -4_000),
        ("OUTRO SITIO", -1),
    ];
    there.import("10-04-2026", &movements).await;
    let app = there;
    let groceries = app.category("Supermercado").await;
    let mut lists = Vec::new();
    for filter in [
        "".to_string(),
        format!("account_id={mine}"),
        format!("account_id={other}"),
        "from=2026-04".into(),
        "to=2026-03".into(),
        format!("category_id={groceries}"),
        "direction=in".into(),
        "direction=out".into(),
        "fixed_commitment=true".into(),
        "fixed_commitment=false".into(),
        "counted_as=income".into(),
        "counted_as=spending".into(),
        "counted_as=counted".into(),
        "counted_as=internal_transfer".into(),
        "from=2030-01".into(),
    ] {
        let get = async |order: &str| {
            let address = format!("{TRANSACTIONS}?limit=200&{filter}{order}");
            let mut page = app.get(&address).await;
            let items = page["items"].as_array_mut().unwrap();
            items.sort_by_key(|item| item["id"].to_string());
            page
        };
        let newest = get("&order=newest").await;
        assert_eq!(get("&order=most_repeated").await, newest, "{filter}");
        lists.push(newest["total_count"].as_u64().unwrap());
    }
    // The filters are filters: account, month, direction, commitment, side.
    assert_eq!(lists, [15, 10, 5, 5, 10, 1, 2, 13, 1, 14, 2, 13, 15, 0, 0]);

    // Each direction is a set of its own: three and one out, one in.
    let first = descriptions(&app, "order=most_repeated&limit=9").await;
    assert!(first[..5]
        .iter()
        .all(|text| text.contains("FITUP") || text.contains("Fitup")));
    assert_eq!(
        first[5], "COMPRA 3002 VIDRARIA AZUL",
        "the newest of its set"
    );
    let last = format!("order=most_repeated&direction=in&account_id={other}");
    assert_eq!(
        descriptions(&app, &last).await,
        ["TRF DE VENCIMENTO", "COMPRA 3001 VIDRARIA AZUL"],
        "as many of each: by the text"
    );
    assert_eq!(app.get(IMPORT).await["total_count"], 5);
}
