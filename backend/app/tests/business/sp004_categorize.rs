//! S-001/AC-4 and AC-5, SP-004/TC-2 and TC-3: the rules give each imported
//! transaction its category. Invented names, with the wording of real exports.

use bank_classifier::testing::statements::Statement;
use rusqlite::params;
use serde_json::Value;

use crate::sp003_import::{body, mapping, Importing};
use crate::sp004_contract::TRANSACTIONS;

/// Description, category and what decided it, as the list shows them.
async fn listed(app: &Importing) -> Vec<(String, String, String)> {
    let page = body(&app.running.get(TRANSACTIONS).await);
    let text = |item: &Value, name: &str| item[name].as_str().unwrap().to_string();
    page["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|item| {
            (
                text(item, "description"),
                text(item, "category_name"),
                text(item, "source"),
            )
        })
        .collect()
}

fn line(description: &str, category: &str, source: &str) -> (String, String, String) {
    (description.into(), category.into(), source.into())
}

// S-001/AC-4 and AC-5
#[tokio::test]
async fn s001_ac4_ac5_an_imported_file_arrives_categorized_by_the_starting_rules() {
    let app = Importing::start().await;
    let file = "Data;Descrição;Montante\n\
                05-03-2026;COMPRA CONTINENTE MATOSINHOS;-45,10\n\
                04-03-2026;TRF ORDENADO EMPRESA X;1.500,00\n\
                03-03-2026;NADA QUE SE CONHEÇA;-3,00\n";
    app.import(file.into(), &mapping(1, "Data", "Descrição", "Montante"))
        .await;
    assert_eq!(
        listed(&app).await,
        [
            line("COMPRA CONTINENTE MATOSINHOS", "Supermercado", "rule"),
            line("TRF ORDENADO EMPRESA X", "Salário", "rule"),
            line("NADA QUE SE CONHEÇA", "Por categorizar", "default"),
        ]
    );
    let agrees: bool = app
        .store()
        .query_row(
            "SELECT count(*) = 2 AND min(rules.category_id = category_assignments.category_id)
             FROM category_assignments JOIN rules ON rules.id = rule_id",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert!(agrees, "the rule that decided is kept, with its category");
}

// SP-004/TC-2
#[tokio::test]
async fn sp004_tc2_of_two_rules_that_match_the_oldest_decides() {
    for (short, long, expected) in [(1_001, 1_002, "Compras"), (1_002, 1_001, "Viagens")] {
        let app = Importing::start().await;
        let store = app.store();
        for (id, text, sequence, category) in [
            ("short", "loja", short, "Compras"),
            ("long", "loja inventada", long, "Viagens"),
        ] {
            store
                .execute(
                    "INSERT INTO rules
                     SELECT ?1, owner_id, ?2, ?2, 'both', id, 'own', ?3, '2026-01-01T00:00:00Z'
                     FROM categories WHERE name = ?4",
                    params![id, text, sequence, category],
                )
                .unwrap();
        }
        let file = Statement::checking()
            .movement("05-03-2026", "COMPRA 0000 LOJA INVENTADA", -100)
            .exported();
        app.import_as_proposed(file).await;
        assert_eq!(
            listed(&app).await,
            [line("COMPRA 0000 LOJA INVENTADA", expected, "rule")]
        );
    }
}

// SP-004/TC-3
#[tokio::test]
async fn sp004_tc3_the_wording_of_the_real_exports_is_recognised() {
    let expected = [
        ("COM.MAN.CONTA PACOTE", -520, "Comissões bancárias"),
        ("IMPOSTO SELO", -21, "Comissões bancárias"),
        ("JUR DEVEDORES", -3, "Comissões bancárias"),
        ("LEV ATM 0000 RUA INVENTADA", -2_000, "Levantamentos"),
        (
            "VIS PAGAMENTO CARTAO DE CREDITO",
            -30_000,
            "Pagamento do cartão de crédito",
        ),
        ("TRF DE VENCIMENTO", 150_000, "Salário"),
        (
            "PAG BXVAL- 0000 VIAVERDE",
            -245,
            "Transportes e combustível",
        ),
        ("TRF P/ NOME INVENTADO", -1_000, "Por categorizar"),
        ("TRF MB WAY P/ NOME INVENTADO", -500, "Por categorizar"),
        ("COMPRA 0000 LOJA INVENTADA", -999, "Por categorizar"),
    ];
    let app = Importing::start().await;
    let file = expected
        .iter()
        .fold(Statement::checking(), |file, (description, cents, _)| {
            file.movement("05-03-2026", description, *cents)
        });
    app.import_as_proposed(file.exported()).await;
    let lines: Vec<_> = expected
        .iter()
        .map(|(description, _, category)| {
            let is_default = *category == "Por categorizar";
            line(
                description,
                category,
                if is_default { "default" } else { "rule" },
            )
        })
        .collect();
    assert_eq!(listed(&app).await, lines);
}
