//! Invented movements in several accounts, written straight to the store, and
//! what every figure of them must be, added up here one movement at a time and
//! by nothing of the product.

use std::collections::BTreeMap;

use bank_classifier::testing::statements::Pseudorandom;
use rusqlite::{params, Connection};
use serde_json::Value;

use crate::sp001_protection::Running;
use crate::sp003_import::body;
use crate::sp003_upload::{new_account, new_account_of};
use crate::sp009_model::proposed;

/// What a category does to the figures.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Income,
    Spending,
    Fixed,
    Transfer,
    Uncategorized,
}

pub const CATEGORIES: [(&str, Kind); 9] = [
    ("Supermercado", Kind::Spending),
    ("Compras", Kind::Spending),
    ("Seguros", Kind::Fixed),
    ("Habitação", Kind::Fixed),
    ("Salário", Kind::Income),
    ("Reembolsos", Kind::Income),
    ("Pagamento do cartão de crédito", Kind::Transfer),
    ("Transferência entre contas próprias", Kind::Transfer),
    ("Por categorizar", Kind::Uncategorized),
];

/// The place, a description of it and the name of a group that has it as the
/// most recent one.
const PLACES: [(usize, &str, &str); 24] = [
    (0, "COMPRA 1234 PINGO DOCE GAIA", "COMPRA PINGO DOCE GAIA"),
    (0, "Compra 5521 Pingo Doce Gaia", "Compra Pingo Doce Gaia"),
    (
        0,
        "COMPRA 77  PINGO   DOCE GAIA 3",
        "COMPRA PINGO DOCE GAIA",
    ),
    (1, "FARMÁCIA SÃO JOÃO", "FARMÁCIA SÃO JOÃO"),
    (1, "farmacia 12 sao joao", "farmacia sao joao"),
    // Only numbers: each is its own place.
    (2, "123456", "123456"),
    (3, "654321", "654321"),
    (4, "12/03 99", "12/03 99"),
    (5, "LOJA1", "LOJA"),
    (5, "LOJA22", "LOJA"),
    (6, "LOJA B", "LOJA B"),
    (7, "LOJA C", "LOJA C"),
    (8, "LOJA D", "LOJA D"),
    (9, "LOJA E", "LOJA E"),
    (10, "LOJA F", "LOJA F"),
    (11, "LOJA G", "LOJA G"),
    (12, "LOJA H", "LOJA H"),
    (13, "LOJA I", "LOJA I"),
    (14, "LOJA J", "LOJA J"),
    (15, "LOJA K", "LOJA K"),
    (16, "LOJA L", "LOJA L"),
    (17, "LOJA M", "LOJA M"),
    (18, "LOJA N", "LOJA N"),
    (
        19,
        "VIS PAGAMENTO CARTAO DE CREDITO",
        "VIS PAGAMENTO CARTAO DE CREDITO",
    ),
];

#[derive(Debug, Clone)]
pub struct Movement {
    pub id: String,
    /// Position in `Ledger::accounts`.
    pub account: usize,
    pub month: String,
    pub day: u8,
    pub cents: i64,
    pub category: usize,
    pub place: usize,
}

impl Movement {
    pub fn kind(&self) -> Kind {
        CATEGORIES[self.category].1
    }

    fn date(&self) -> String {
        format!("{}-{:02}", self.month, self.day)
    }

    fn is_income(&self) -> bool {
        let is_uncategorized_in = self.kind() == Kind::Uncategorized && self.cents >= 0;
        self.kind() == Kind::Income || is_uncategorized_in
    }

    fn is_spending(&self) -> bool {
        self.kind() != Kind::Transfer && !self.is_income()
    }
}

pub fn month_text(index: usize) -> String {
    format!("{:04}-{:02}", 2021 + index / 12, index % 12 + 1)
}

/// The movements of two checking accounts and a card.
pub struct Ledger {
    pub accounts: Vec<String>,
    pub movements: Vec<Movement>,
    /// The identifier of each of `CATEGORIES`.
    pub category_ids: Vec<String>,
}

/// Which movements a figure is of.
#[derive(Debug, Clone, Default)]
pub struct Scope {
    pub account: Option<usize>,
    pub from: Option<String>,
    pub to: Option<String>,
}

impl Ledger {
    /// `size` movements in some of the `months` months from January 2021 on:
    /// about one month in four has none.
    pub async fn random(running: &Running, seed: u64, size: usize, months: usize) -> Self {
        let mut random = Pseudorandom::new(seed);
        let with_data: Vec<_> = (0..months).filter(|_| random.below(4) > 0).collect();
        let movements = (0..size)
            .filter(|_| !with_data.is_empty())
            .map(|number| Movement {
                // Neither the order of the dates nor that of the file.
                id: format!("{:08x}-0000-4000-8000-{number:012}", random.below(1 << 30)),
                account: random.below(3),
                month: month_text(with_data[random.below(with_data.len())]),
                day: random.below(28) as u8 + 1,
                // Refunds and corrections in any category, and some zeros.
                cents: match random.below(20) {
                    0 => 0,
                    1..=5 => random.below(90_000) as i64,
                    _ => -(random.below(60_000) as i64),
                },
                category: random.below(CATEGORIES.len()),
                place: random.below(PLACES.len()),
            })
            .collect();
        Self::write(running, movements).await
    }

    pub async fn write(running: &Running, movements: Vec<Movement>) -> Self {
        let accounts = vec![
            new_account(running, "Conta à ordem").await,
            new_account(running, "Conta 2").await,
            new_account_of(running, "Cartão", "credit_card").await,
        ];
        let categories = body(&running.get("/api/categories").await);
        let id_of = |name: &str| {
            let mut all = categories.as_array().unwrap().iter();
            let found = all.find(|one| one["name"] == name).unwrap();
            found["id"].as_str().unwrap().to_string()
        };
        let ledger = Ledger {
            accounts,
            movements,
            category_ids: CATEGORIES.map(|(name, _)| id_of(name)).to_vec(),
        };
        ledger.store(running);
        ledger
    }

    fn store(&self, running: &Running) {
        let file = running.app.data_dir.join("bank-classifier.sqlite");
        let mut store = Connection::open(file).unwrap();
        let unit = store.transaction().unwrap();
        for account in &self.accounts {
            unit.execute(
                "INSERT INTO imports
                 SELECT ?1, owner_id, id, 'a.csv', '2026-01-01T00:00:00Z', 0, 0, 0
                 FROM accounts WHERE id = ?1",
                [account],
            )
            .unwrap();
        }
        for (row, movement) in (1_i64..).zip(&self.movements) {
            let text = PLACES[movement.place].1;
            unit.execute(
                "INSERT INTO transactions
                 SELECT ?1, owner_id, id, id, ?2, ?3, ?4, lower(?4), ?5
                 FROM accounts WHERE id = ?6",
                params![
                    movement.id,
                    row,
                    movement.date(),
                    text,
                    movement.cents,
                    self.accounts[movement.account]
                ],
            )
            .unwrap();
            unit.execute(
                "INSERT INTO category_assignments VALUES (?1, ?2, 'default', NULL)",
                [&movement.id, &self.category_ids[movement.category]],
            )
            .unwrap();
        }
        unit.commit().unwrap();
    }

    pub fn in_scope(&self, scope: &Scope) -> Vec<&Movement> {
        let movements = self.movements.iter();
        movements
            .filter(|one| scope.account.is_none_or(|account| account == one.account))
            .filter(|one| scope.from.as_ref().is_none_or(|from| one.month >= *from))
            .filter(|one| scope.to.as_ref().is_none_or(|to| one.month <= *to))
            .collect()
    }

    /// The parameters of an address with this scope.
    pub fn query(&self, scope: &Scope) -> String {
        let account = scope.account.map(|account| &self.accounts[account]);
        [
            ("account_id", account),
            ("from", scope.from.as_ref()),
            ("to", scope.to.as_ref()),
        ]
        .into_iter()
        .filter_map(|(name, value)| Some(format!("{name}={}", value?)))
        .collect::<Vec<_>>()
        .join("&")
    }

    /// The months with data, the newest first.
    pub fn months(&self, account: Option<usize>) -> Vec<String> {
        let scope = Scope {
            account,
            ..Scope::default()
        };
        let mut months: Vec<_> = self
            .in_scope(&scope)
            .iter()
            .map(|one| one.month.clone())
            .collect();
        months.sort();
        months.dedup();
        months.reverse();
        months
    }
}

fn sum<'a>(movements: impl IntoIterator<Item = &'a &'a Movement>) -> i64 {
    movements.into_iter().map(|one| one.cents).sum()
}

/// Income and spending, spending as a positive amount.
pub fn sides(movements: &[&Movement]) -> [i64; 2] {
    [
        sum(movements.iter().filter(|one| one.is_income())),
        -sum(movements.iter().filter(|one| one.is_spending())),
    ]
}

/// The total of a category in the sense of its kind.
pub fn total_of(movements: &[&Movement], category: usize) -> i64 {
    let total = sum(movements.iter().filter(|one| one.category == category));
    match CATEGORIES[category].1 {
        Kind::Income => total,
        _ => -total,
    }
}

/// First and last date.
pub fn dates(movements: &[&Movement]) -> Option<(String, String)> {
    let dates = || movements.iter().map(|one| one.date());
    Some((dates().min()?, dates().max()?))
}

/// The ten places with most money out, as the API tells them.
pub fn top_groups(movements: &[&Movement], ledger: &Ledger) -> Vec<Value> {
    // A rule looks at every account, month and category.
    let spent = ledger.movements.iter().filter(|one| one.cents < 0);
    let names: Vec<_> = PLACES.iter().map(|place| place.0.to_string()).collect();
    let all: Vec<_> = spent
        .map(|one| (PLACES[one.place].1, names[one.place].as_str()))
        .collect();
    let mut places: BTreeMap<usize, Vec<&Movement>> = BTreeMap::new();
    for movement in movements {
        if movement.kind() != Kind::Transfer && movement.cents < 0 {
            let place = PLACES[movement.place].0;
            places.entry(place).or_default().push(movement);
        }
    }
    let mut groups: Vec<_> = places
        .into_values()
        .map(|movements| {
            // The most recent and, of the same day, the lowest id.
            let newest = movements.iter().map(|one| one.date()).max().unwrap();
            let of_that_day = movements.iter().filter(|one| one.date() == newest);
            let first = of_that_day.min_by_key(|one| &one.id).unwrap();
            let total = -movements.iter().map(|one| one.cents).sum::<i64>();
            let name = PLACES[first.place].2;
            let mut group = serde_json::json!({
                "group_id": first.id, "name": name,
                "rule_text": proposed(PLACES[first.place].1, &names[first.place], &all),
                "transaction_count": movements.len(), "total_cents": total,
                "average_cents": (total as f64 / movements.len() as f64).round() as i64
            });
            if movements.iter().all(|one| one.category == first.category) {
                group["category_id"] = ledger.category_ids[first.category].clone().into();
                group["category_name"] = CATEGORIES[first.category].0.into();
            }
            let folded = name.to_lowercase().replace(['á', 'ã'], "a");
            ((-total, folded), group)
        })
        .collect();
    groups.sort_by(|one, other| one.0.cmp(&other.0));
    groups
        .into_iter()
        .take(10)
        .map(|(_, group)| group)
        .collect()
}
