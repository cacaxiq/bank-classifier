//! The starting data file, inside the executable (architecture 3.4).

use bank_classifier_core::categorization::{
    self, CategoryKind, FindCardPaymentCategories, LoadStartingData, LoadStartingDataError,
    StartingData, StartingDataFlaw, StartingDataSource,
};
use serde::Deserialize;

use crate::platform::application::Application;
use crate::platform::store::UnitOfWork;

const PT_PT: &str = include_str!("../../starting_data/starting-data.pt-PT.json");

pub struct EmbeddedStartingData;

impl StartingDataSource for EmbeddedStartingData {
    fn read(&self) -> Result<StartingData, StartingDataFlaw> {
        parse(PT_PT)
    }
}

/// Gives the starting categories and rules to an owner who has none.
pub fn load(application: &Application) -> Result<(), LoadStartingDataError> {
    application.store.unit_of_work(|unit| {
        LoadStartingData {
            categories: unit,
            rules: unit,
            source: &EmbeddedStartingData,
            current_owner: &application.current_owner,
            clock: &application.clock,
            ids: &application.ids,
        }
        .run()
    })
}

/// The key, in the starting data, of the category of both sides of the payment
/// of a card. The store does not keep the keys.
const CARD_PAYMENT: &str = "pagamento_do_cartao_de_credito";

/// Answers which categories have the payments of a card now.
pub fn card_payment_categories<'a>(unit: &'a UnitOfWork<'a>) -> FindCardPaymentCategories<'a> {
    FindCardPaymentCategories {
        categories: unit,
        rules: unit,
        data: parse(PT_PT).expect("the embedded file is checked by a test"),
        category_key: CARD_PAYMENT,
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    categories: Vec<CategoryEntry>,
    rules: Vec<RuleEntry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CategoryEntry {
    key: String,
    name: String,
    kind: Kind,
    #[serde(default)]
    fixed_commitment: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Kind {
    Income,
    Spending,
    InternalTransfer,
    Uncategorized,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RuleEntry {
    text: String,
    direction: Direction,
    category_key: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum Direction {
    In,
    Out,
    Both,
}

fn parse(text: &str) -> Result<StartingData, StartingDataFlaw> {
    let file: File = serde_json::from_str(text).map_err(|_| StartingDataFlaw::Unreadable)?;
    Ok(StartingData {
        categories: file
            .categories
            .into_iter()
            .map(|entry| categorization::StartingCategory {
                key: entry.key,
                name: entry.name,
                kind: match entry.kind {
                    Kind::Income => CategoryKind::Income,
                    Kind::Spending => CategoryKind::Spending,
                    Kind::InternalTransfer => CategoryKind::InternalTransfer,
                    Kind::Uncategorized => CategoryKind::Uncategorized,
                },
                fixed_commitment: entry.fixed_commitment,
            })
            .collect(),
        rules: file
            .rules
            .into_iter()
            .map(|entry| categorization::StartingRule {
                text: entry.text,
                direction: match entry.direction {
                    Direction::In => categorization::RuleDirection::In,
                    Direction::Out => categorization::RuleDirection::Out,
                    Direction::Both => categorization::RuleDirection::Both,
                },
                category_key: entry.category_key,
            })
            .collect(),
    })
}

#[cfg(test)]
mod tests {
    use bank_classifier_core::shared::normalize;

    use super::*;

    /// Common given names and surnames in Portugal: none may hide a rule.
    const COMMON_NAMES: &str = "
        Maria João José António Manuel Francisco Ana Carlos Paulo Pedro Luís Rui Fernando Jorge
        Miguel Ricardo Nuno Tiago Diogo André Bruno Hugo Filipe Gonçalo Duarte Afonso Martim Tomás
        Rodrigo Santiago Vasco Vítor Sérgio Mário Joaquim Domingos Augusto Américo Humberto Huberto
        Alberto Roberto Gilberto Norberto Romeu Romeo Simão Salvador Lourenço Henrique Eduardo
        Leonor Matilde Beatriz Carolina Mariana Inês Sofia Catarina Joana Teresa Isabel Helena
        Fernanda Margarida Cristina Sandra Patrícia Susana Paula Carla Sónia Mónica Cláudia Marta
        Raquel Rita Sara Alice Clara Luísa Rosa Fátima Conceição Graça Lurdes Olívia Zara Íris
        Camila Francisca Madalena Benedita Vitória Júlia Laura Eva Gabriela Rafaela Daniela
        Silva Santos Ferreira Pereira Oliveira Costa Rodrigues Martins Jesus Sousa Fernandes
        Gonçalves Gomes Lopes Marques Alves Almeida Ribeiro Pinto Carvalho Teixeira Moreira Correia
        Mendes Nunes Soares Vieira Monteiro Cardoso Rocha Raposo Neves Coelho Cruz Cunha Pires
        Ramos Reis Simões Antunes Matos Fonseca Morais Machado Tavares Barbosa Azevedo Figueiredo
        Araújo Lourenço Castro Freitas Baptista Melo Guerreiro Campos Pinheiro Barros Moura Amaral
        Magalhães Miranda Nogueira Esteves Faria Prior Serrano Leal Loureiro Macedo Branco Brito
        Abreu Vaz Valente Vicente Torres Salgado Queirós Peixoto Paiva Pacheco Noronha Damásio
        Carriço Galvão Escobar Padrão Patrício Falcão Garcia Guimarães Leite Lima Maia Mota
    ";

    // SP-002/TC-6
    #[test]
    fn the_category_of_the_payments_of_a_card_is_there() {
        let data = parse(PT_PT).unwrap();
        let category = data.categories.iter().find(|one| one.key == CARD_PAYMENT);
        assert_eq!(category.unwrap().kind, CategoryKind::InternalTransfer);
        let mut rules = data.rules.iter();
        assert!(rules.any(|one| one.category_key == CARD_PAYMENT));
    }

    #[test]
    fn sp002_tc6_the_starting_data_file_is_valid() {
        let data = parse(PT_PT).unwrap();
        assert_eq!(data.check(), Ok(()));
        assert_eq!(data.categories.len(), 27);
        assert_eq!(data.rules.len(), 171);
    }

    // SP-002/TC-6
    #[test]
    fn sp002_tc6_a_general_rule_placed_first_makes_the_file_invalid() {
        let file = r#"{
            "categories": [
                {"key": "fuel", "name": "Fuel", "kind": "spending"},
                {"key": "food", "name": "Food", "kind": "spending"},
                {"key": "none", "name": "None", "kind": "uncategorized"}
            ],
            "rules": [
                {"text": "CONTINENTE", "direction": "both", "category_key": "food"},
                {"text": "CONTINENTE COMBUSTIVEL", "direction": "out", "category_key": "fuel"}
            ]
        }"#;
        let message = parse(file).unwrap().check().unwrap_err().to_string();
        assert!(message.contains("\"CONTINENTE\""));
        assert!(message.contains("\"CONTINENTE COMBUSTIVEL\""));
    }

    #[test]
    fn a_file_in_another_format_is_refused() {
        for broken in [
            "",
            "{}",
            r#"{"categories": []}"#,
            r#"{"categories": [], "rules": [], "more": 1}"#,
            r#"{"categories": [{"key": "a", "name": "A", "kind": "other"}], "rules": []}"#,
            r#"{"categories": [], "rules": [{"text": "ABC", "category_key": "a"}]}"#,
            r#"{"categories": [], "rules": [{"text": "ABC", "direction": "up", "category_key": "a"}]}"#,
        ] {
            assert_eq!(parse(broken), Err(StartingDataFlaw::Unreadable), "{broken}");
        }
    }

    // SP-002/TC-8
    #[test]
    fn sp002_tc8_no_rule_hides_in_a_name_or_catches_every_movement() {
        let names: Vec<_> = COMMON_NAMES.split_whitespace().map(normalize).collect();
        assert!(names.len() >= 100);
        let movements = [
            "TRF P/ NOME INVENTADO",
            "TRF MB WAY P/ NOME INVENTADO",
            "COMPRA 4821 GINASIO FITUP PORTO",
        ]
        .map(normalize);
        let operations = ["COMPRA", "TRF", "DD", "PAG", "MBW"].map(normalize);
        for rule in parse(PT_PT).unwrap().rules {
            let text = normalize(&rule.text);
            for name in &names {
                assert!(!name.contains(&text), "{text} is in the name {name}");
            }
            for movement in &movements {
                assert!(!movement.contains(&text), "{text} matches {movement}");
            }
            assert!(!operations.contains(&text), "{text} is a bare operation");
        }
    }
}
