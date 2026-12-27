//! SP-008 as a property: whatever is done to the categories, the rules and the
//! movements, every list and every report equals the movements added up here,
//! one at a time and by nothing of the product.

use std::collections::BTreeMap;

use axum::http::StatusCode;
use bank_classifier::testing::statements::Pseudorandom;
use serde_json::{json, Value};

use crate::report_model::month_text;
use crate::sp001_protection::assert_problem;
use crate::sp003_import::body;
use crate::sp003_upload::new_account;
use crate::sp004_contract::{SUMMARY, TRANSACTIONS};
use crate::sp006_contract::{category_of, RULE_PREVIEW};
use crate::sp006_rules::Teaching;
use crate::sp010_contract::rule_address;
use crate::sp019_contract::EVOLUTION;
use crate::sp020_contract::{category_address, CATEGORIES};

const WORDS: [&str; 7] = [
    "LOJA",
    "AZUL",
    "MAR",
    "CLUBE",
    // Texts of starting rules.
    "CONTINENTE",
    "LIDL",
    "VENCIMENTO",
];
const KINDS: [&str; 3] = ["income", "spending", "internal_transfer"];
const DIRECTIONS: [&str; 3] = ["in", "out", "both"];
const MONTHS: usize = 6;

#[derive(Debug, Clone, PartialEq)]
struct Category {
    id: String,
    name: String,
    kind: String,
    is_fixed: bool,
}

#[derive(Debug, Clone, PartialEq)]
struct Rule {
    id: String,
    text: String,
    direction: String,
    category: String,
}

impl Rule {
    fn matches(&self, movement: &Movement) -> bool {
        let direction = if movement.cents < 0 { "out" } else { "in" };
        let fits = self.direction == "both" || self.direction == direction;
        fits && movement.description.contains(&self.text.to_uppercase())
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Source {
    Manual,
    Rule(String),
    Default,
}

#[derive(Debug, Clone, PartialEq)]
struct Movement {
    /// Different in every movement.
    description: String,
    account: usize,
    month: usize,
    cents: i64,
    category: String,
    source: Source,
}

/// What everything must be.
struct Model {
    app: Teaching,
    random: Pseudorandom,
    accounts: Vec<String>,
    categories: Vec<Category>,
    /// The oldest first.
    rules: Vec<Rule>,
    movements: Vec<Movement>,
    /// The identifier of the uncategorized category.
    none: String,
    names_given: usize,
}

fn text(value: &Value) -> String {
    value.as_str().unwrap().to_string()
}

fn sum<'a>(movements: impl IntoIterator<Item = &'a &'a Movement>) -> i64 {
    movements.into_iter().map(|one| one.cents).sum()
}

/// As the API tells the movements set by hand that a rule leaves behind.
fn left_by_hand(movements: &[Movement]) -> Value {
    let mut texts: Vec<_> = movements.iter().map(|one| &one.description).collect();
    if texts.is_empty() {
        return Value::Null;
    }
    texts.sort();
    let examples = texts
        .iter()
        .take(5)
        .map(|text| json!({ "description": text, "count": 1 }));
    json!({ "transaction_count": texts.len(), "examples": examples.collect::<Vec<_>>() })
}

impl Model {
    async fn start(seed: u64) -> Self {
        let app = Teaching::with(&[]).await;
        let second = new_account(&app.app.running, "Conta 2").await;
        let read = app.get(CATEGORIES).await;
        let categories: Vec<_> = read
            .as_array()
            .unwrap()
            .iter()
            .map(|one| Category {
                id: text(&one["id"]),
                name: text(&one["name"]),
                kind: text(&one["kind"]),
                is_fixed: one["fixed_commitment"].as_bool().unwrap(),
            })
            .collect();
        let rules = app.rules().await;
        let rules = rules
            .iter()
            .map(|one| Rule {
                id: text(&one["id"]),
                text: text(&one["text"]),
                direction: text(&one["direction"]),
                category: text(&one["category_id"]),
            })
            .collect();
        let mut none = categories.iter().filter(|one| one.kind == "uncategorized");
        Model {
            random: Pseudorandom::new(seed),
            accounts: vec![app.app.account.clone(), second],
            none: none.next().unwrap().id.clone(),
            categories,
            rules,
            movements: Vec::new(),
            names_given: 0,
            app,
        }
    }

    fn category(&self, id: &str) -> &Category {
        self.categories.iter().find(|one| one.id == id).unwrap()
    }

    fn pick_category(&mut self) -> Category {
        let index = self.random.below(self.categories.len());
        self.categories[index].clone()
    }

    /// Any but the uncategorized one, and half the times one with movements.
    fn pick_own(&mut self) -> Category {
        let with_movements = self.random.below(2) == 0;
        let own: Vec<_> = self
            .categories
            .iter()
            .filter(|one| one.id != self.none)
            .filter(|one| {
                let mut all = self.movements.iter();
                !with_movements || all.any(|movement| movement.category == one.id)
            })
            .cloned()
            .collect();
        match own.len() {
            0 => self.categories.iter().find(|one| one.id != self.none),
            many => own.get(self.random.below(many)),
        }
        .unwrap()
        .clone()
    }

    fn new_name(&mut self) -> String {
        self.names_given += 1;
        format!("Nome {}", self.names_given)
    }

    fn is_income(&self, movement: &Movement) -> bool {
        match self.category(&movement.category).kind.as_str() {
            "income" => true,
            "uncategorized" => movement.cents >= 0,
            _ => false,
        }
    }

    fn is_transfer(&self, movement: &Movement) -> bool {
        self.category(&movement.category).kind == "internal_transfer"
    }

    /// The oldest rule that matches, and its category.
    fn decided(&self, movement: &Movement) -> (String, Source) {
        match self.rules.iter().find(|rule| rule.matches(movement)) {
            Some(rule) => (rule.category.clone(), Source::Rule(rule.id.clone())),
            None => (self.none.clone(), Source::Default),
        }
    }

    /// Evaluates again those that `open` accepts and were not set by hand; how
    /// many are of another category.
    fn evaluate(&mut self, open: impl Fn(&Movement) -> bool) -> usize {
        let after: Vec<_> = self
            .movements
            .iter()
            .map(|one| match one.source {
                Source::Manual => (one.category.clone(), Source::Manual),
                _ if open(one) => self.decided(one),
                _ => (one.category.clone(), one.source.clone()),
            })
            .collect();
        let mut changed = 0;
        for (movement, (category, source)) in self.movements.iter_mut().zip(after) {
            changed += usize::from(movement.category != category);
            (movement.category, movement.source) = (category, source);
        }
        changed
    }

    async fn import(&mut self, count: usize) {
        let account = self.random.below(2);
        let first = self.movements.len();
        let mut rows = Vec::new();
        for number in first..first + count {
            let mut words: Vec<_> = (0..2)
                .map(|_| WORDS[self.random.below(WORDS.len())])
                .collect();
            words.dedup();
            let cents = match self.random.below(4) {
                0 => self.random.below(50_000) as i64 + 1,
                _ => -(self.random.below(90_000) as i64) - 1,
            };
            rows.push(Movement {
                description: format!("{} N{number:03}", words.join(" ")),
                account,
                month: self.random.below(MONTHS),
                cents,
                category: String::new(),
                source: Source::Default,
            });
        }
        // Mostly money out, or the product asks.
        rows[0].cents = -200_000;
        let file = rows
            .iter()
            .fold("Data;Descrição;Montante\n".to_string(), |file, one| {
                let (sign, cents) = (if one.cents < 0 { "-" } else { "" }, one.cents.abs());
                let month = month_text(one.month);
                let (year, month) = month.split_once('-').unwrap();
                file + &format!(
                    "10-{month}-{year};{};{sign}{},{:02}\n",
                    one.description,
                    cents / 100,
                    cents % 100
                )
            });
        self.app.app.account = self.accounts[account].clone();
        let result = self.app.app.import_as_proposed(file.into_bytes()).await;
        assert_eq!(result["import"]["added_count"], count);
        for mut one in rows {
            (one.category, one.source) = self.decided(&one);
            self.movements.push(one);
        }
    }

    /// Does one thing at random, in the product and here.
    async fn act(&mut self) -> &'static str {
        match self.random.below(12) {
            0 => {
                let count = 3 + self.random.below(5);
                self.import(count).await;
                "import"
            }
            1 => self.create_category().await,
            2 => self.rename_category().await,
            3 | 4 => self.change_kind().await,
            5 | 6 => self.delete_category().await,
            7 | 8 => self.correct().await,
            9 => self.create_rule().await,
            10 => self.change_rule().await,
            _ => self.delete_rule().await,
        }
    }

    async fn create_category(&mut self) -> &'static str {
        let kind = KINDS[self.random.below(3)];
        let is_fixed = kind == "spending" && self.random.below(2) == 0;
        let name = self.new_name();
        let input = json!({ "name": name, "kind": kind, "fixed_commitment": is_fixed });
        let created = self.app.create_category(&input).await;
        self.categories.push(Category {
            id: text(&created["id"]),
            name,
            kind: kind.into(),
            is_fixed,
        });
        // The same name again.
        let refused = self.app.app.running.post(CATEGORIES, &input).await;
        assert_problem(&refused, StatusCode::CONFLICT, "name_taken");
        "create a category"
    }

    async fn rename_category(&mut self) -> &'static str {
        let category = self.pick_category();
        let name = self.new_name();
        let change = json!({ "name": name });
        self.app.change_category(&category.name, &change).await;
        self.of(&category.id).name = name;
        "rename"
    }

    fn of(&mut self, id: &str) -> &mut Category {
        self.categories.iter_mut().find(|one| one.id == id).unwrap()
    }

    /// The kind, the mark or both.
    async fn change_kind(&mut self) -> &'static str {
        let category = self.pick_own();
        let kind = KINDS[self.random.below(3)];
        let mark = self.random.below(2) == 0;
        let change = match self.random.below(3) {
            0 => json!({ "kind": kind }),
            1 => json!({ "fixed_commitment": mark }),
            _ => json!({ "kind": kind, "fixed_commitment": mark }),
        };
        let after = change["kind"]
            .as_str()
            .unwrap_or(&category.kind)
            .to_string();
        let asked = change["fixed_commitment"].as_bool();
        if asked == Some(true) && after != "spending" {
            let address = category_address(&category.id);
            let refused = self.app.app.running.patch(&address, &change).await;
            let status = StatusCode::UNPROCESSABLE_ENTITY;
            assert_problem(&refused, status, "validation_failed");
            return "a mark that is refused";
        }
        self.app.change_category(&category.name, &change).await;
        let is_fixed = asked.unwrap_or(category.is_fixed) && after == "spending";
        let here = self.of(&category.id);
        (here.kind, here.is_fixed) = (after, is_fixed);
        "change the kind or the mark"
    }

    async fn delete_category(&mut self) -> &'static str {
        let (category, receiver) = (self.pick_own(), self.pick_category());
        if category == receiver {
            return "nothing";
        }
        let rules = ["", "&rules=move", "&rules=delete"][self.random.below(3)];
        let are_moved = rules != "&rules=delete" && receiver.id != self.none;
        let answer = self
            .app
            .delete_category_and(&category.name, &receiver.name, rules)
            .await;
        let mut moved = 0;
        for movement in &mut self.movements {
            if movement.category != category.id {
                continue;
            }
            moved += 1;
            movement.category = receiver.id.clone();
            movement.source = match movement.source.clone() {
                Source::Manual if receiver.id != self.none => Source::Manual,
                // The rule that decided it gives the other category now.
                Source::Rule(id) if are_moved => Source::Rule(id),
                _ => Source::Default,
            };
        }
        assert_eq!(answer["moved_transactions"], moved);
        let of_it = self.rules.iter_mut();
        let of_it = of_it.filter(|rule| are_moved && rule.category == category.id);
        let moved_rules = of_it.map(|rule| rule.category = receiver.id.clone());
        assert_eq!(answer["moved_rules"], moved_rules.count());
        let deleted = answer["deleted_rules"].as_array().unwrap().iter();
        let deleted: Vec<_> = deleted.map(|rule| text(&rule["id"])).collect();
        let (gone, left): (Vec<_>, Vec<_>) = std::mem::take(&mut self.rules)
            .into_iter()
            .partition(|rule| rule.category == category.id);
        self.rules = left;
        let gone: Vec<_> = gone.into_iter().map(|rule| rule.id).collect();
        assert_eq!(deleted, gone, "the oldest first");
        self.categories.retain(|one| one.id != category.id);
        match are_moved {
            true => "join a category with its rules",
            false => "delete a category",
        }
    }

    async fn correct(&mut self) -> &'static str {
        let index = self.random.below(self.movements.len());
        let category = match self.random.below(4) {
            0 => self.none.clone(),
            _ => self.pick_category().id,
        };
        let description = self.movements[index].description.clone();
        let id = text(&self.app.transaction(&description).await["id"]);
        let input = json!({ "category_id": category });
        let answer = self.app.app.running.put(&category_of(&id), &input).await;
        answer.assert_status_ok();
        self.movements[index].source = match category == self.none {
            true => Source::Default,
            false => Source::Manual,
        };
        self.movements[index].category = category;
        "correct"
    }

    fn rule_input(&mut self) -> (String, &'static str, Category) {
        let word = WORDS[self.random.below(WORDS.len())];
        let text = match self.random.below(3) {
            0 => format!("{word} {}", WORDS[self.random.below(WORDS.len())]),
            _ => word.to_string(),
        };
        let direction = DIRECTIONS[self.random.below(3)];
        (text, direction, self.pick_own())
    }

    async fn create_rule(&mut self) -> &'static str {
        let (rule_text, direction, category) = self.rule_input();
        let outcome = self.app.teach(&rule_text, direction, &category.name).await;
        assert!(outcome.get("left_by_hand").is_none());
        let rule = Rule {
            id: text(&outcome["rule"]["id"]),
            text: rule_text,
            direction: direction.into(),
            category: category.id,
        };
        self.rules.push(rule.clone());
        let changed = self.evaluate(|one| rule.matches(one));
        assert_eq!(outcome["changed_count"], changed);
        "create a rule"
    }

    /// One that decides movements, when there is one, or any.
    fn pick_rule(&mut self) -> usize {
        let deciding: Vec<_> = (0..self.rules.len())
            .filter(|index| {
                let id = Source::Rule(self.rules[*index].id.clone());
                self.movements.iter().any(|one| one.source == id)
            })
            .collect();
        match deciding.len() {
            0 => self.random.below(self.rules.len()),
            many => deciding[self.random.below(many)],
        }
    }

    async fn change_rule(&mut self) -> &'static str {
        let index = self.pick_rule();
        let before = self.rules[index].clone();
        let (rule_text, direction, category) = self.rule_input();
        let mut after = before.clone();
        let mut change = json!({});
        // Any of the seven ways.
        let members = 1 + self.random.below(7);
        if members & 1 != 0 {
            change["text"] = json!(rule_text);
            after.text = rule_text;
        }
        if members & 2 != 0 {
            change["direction"] = json!(direction);
            after.direction = direction.into();
        }
        if members & 4 != 0 {
            change["category_id"] = json!(category.id);
            after.category = category.id;
        }
        let input = json!({ "text": after.text, "direction": after.direction,
                            "category_id": after.category, "rule_id": after.id });
        let preview = self.app.app.running.post(RULE_PREVIEW, &input).await;
        preview.assert_status_ok();
        let preview = body(&preview);
        let outcome = self.app.change(&after.id, &change).await;

        let decided = Source::Rule(before.id.clone());
        let held: Vec<_> = self
            .movements
            .iter()
            .map(|one| one.source == decided)
            .collect();
        self.rules[index] = after.clone();
        let changed = self.evaluate(|one| one.source == decided || after.matches(one));
        assert_eq!(outcome["changed_count"], changed);
        let released = self.movements.iter().zip(held);
        let released = released.filter(|(one, held)| *held && one.source != decided);
        assert_eq!(preview["released_count"], released.count(), "{input}");
        let left: Vec<_> = self
            .movements
            .iter()
            .filter(|one| one.source == Source::Manual && one.category == before.category)
            .filter(|one| before.matches(one))
            .filter(|one| after.category != before.category || !after.matches(one))
            .cloned()
            .collect();
        assert_eq!(outcome["left_by_hand"], left_by_hand(&left), "{change}");
        "change a rule"
    }

    async fn delete_rule(&mut self) -> &'static str {
        let rule = {
            let index = self.pick_rule();
            self.rules.remove(index)
        };
        let answer = self.app.app.running.delete(&rule_address(&rule.id)).await;
        answer.assert_status_ok();
        let decided = Source::Rule(rule.id.clone());
        let changed = self.evaluate(|one| one.source == decided);
        assert_eq!(body(&answer)["changed_count"], changed);
        let left: Vec<_> = self
            .movements
            .iter()
            .filter(|one| one.source == Source::Manual && one.category == rule.category)
            .filter(|one| rule.matches(one))
            .cloned()
            .collect();
        assert_eq!(body(&answer)["left_by_hand"], left_by_hand(&left));
        "delete a rule"
    }

    /// Income, spending, the fixed part of it, and internal transfers.
    fn figures(&self, movements: &[&Movement]) -> [i64; 4] {
        let of = |accepts: &dyn Fn(&Movement) -> bool| {
            sum(movements.iter().filter(|movement| accepts(movement)))
        };
        let is_spending = |one: &Movement| !self.is_income(one) && !self.is_transfer(one);
        [
            of(&|one| self.is_income(one)),
            -of(&is_spending),
            -of(&|one| self.category(&one.category).is_fixed),
            of(&|one| self.is_transfer(one)),
        ]
    }

    async fn check(&self, after: &str) {
        self.check_categories_and_rules(after).await;
        self.check_lists(after).await;
        let all: Vec<_> = self.movements.iter().collect();
        self.check_summary("", &all, after).await;
        for (index, account) in self.accounts.iter().enumerate() {
            let of_one: Vec<_> = all
                .iter()
                .filter(|one| one.account == index)
                .copied()
                .collect();
            let query = format!("account_id={account}");
            self.check_summary(&query, &of_one, after).await;
        }
        for month in 0..MONTHS {
            let of_month: Vec<_> = all
                .iter()
                .filter(|one| one.month == month)
                .copied()
                .collect();
            let month = month_text(month);
            let query = format!("from={month}&to={month}");
            self.check_summary(&query, &of_month, after).await;
        }
        self.check_evolution(after).await;
    }

    async fn check_categories_and_rules(&self, after: &str) {
        let read = self.app.get(CATEGORIES).await;
        let told: BTreeMap<_, _> = read
            .as_array()
            .unwrap()
            .iter()
            .map(|one| (text(&one["id"]), one.clone()))
            .collect();
        assert_eq!(told.len(), self.categories.len(), "{after}");
        for one in &self.categories {
            let movements = self.movements.iter();
            let rules = self.rules.iter();
            let expected = json!({
                "id": one.id, "name": one.name, "kind": one.kind,
                "fixed_commitment": one.is_fixed,
                "is_system": one.id == self.none,
                "transaction_count": movements.filter(|it| it.category == one.id).count(),
                "rule_count": rules.filter(|rule| rule.category == one.id).count()
            });
            assert_eq!(told[&one.id], expected, "{after}");
        }
        let rules: Vec<_> = self
            .app
            .rules()
            .await
            .iter()
            .map(|one| {
                let names = ["id", "text", "direction", "category_id", "category_name"];
                let mut texts = names.map(|name| text(&one[name])).to_vec();
                texts.push(one["decided_count"].to_string());
                texts
            })
            .collect();
        let expected: Vec<_> = self
            .rules
            .iter()
            .map(|rule| {
                let source = Source::Rule(rule.id.clone());
                let decided = self.movements.iter().filter(|one| one.source == source);
                vec![
                    rule.id.clone(),
                    rule.text.clone(),
                    rule.direction.clone(),
                    rule.category.clone(),
                    self.category(&rule.category).name.clone(),
                    decided.count().to_string(),
                ]
            })
            .collect();
        assert_eq!(rules, expected, "{after}");
    }

    async fn check_lists(&self, after: &str) {
        let page = self.app.get(&format!("{TRANSACTIONS}?limit=200")).await;
        let told: BTreeMap<_, _> = page["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|one| {
                let names = [
                    "category_id",
                    "category_name",
                    "category_kind",
                    "source",
                    "account_id",
                ];
                let texts = names.map(|name| text(&one[name]));
                let cents = one["amount_cents"].as_i64().unwrap();
                (text(&one["description"]), (texts, cents))
            })
            .collect();
        let expected: BTreeMap<_, _> = self
            .movements
            .iter()
            .map(|one| {
                let category = self.category(&one.category);
                let source = match one.source {
                    Source::Manual => "manual",
                    Source::Rule(_) => "rule",
                    Source::Default => "default",
                };
                let texts = [
                    category.id.clone(),
                    category.name.clone(),
                    category.kind.clone(),
                    source.to_string(),
                    self.accounts[one.account].clone(),
                ];
                (one.description.clone(), (texts, one.cents))
            })
            .collect();
        assert_eq!(told, expected, "nothing is lost: {after}");

        let mut lists: Vec<(String, Vec<&Movement>)> = Vec::new();
        for category in &self.categories {
            let all = self.movements.iter();
            let of_it = all.filter(|one| one.category == category.id).collect();
            lists.push((format!("category_id={}", category.id), of_it));
        }
        type Accepts<'a> = &'a dyn Fn(&Movement) -> bool;
        let filters: [(&str, Accepts<'_>); 6] = [
            ("counted_as=income", &|one| self.is_income(one)),
            ("counted_as=spending", &|one| {
                !self.is_income(one) && !self.is_transfer(one)
            }),
            ("counted_as=counted", &|one| !self.is_transfer(one)),
            ("counted_as=internal_transfer", &|one| self.is_transfer(one)),
            ("fixed_commitment=true", &|one| {
                self.category(&one.category).is_fixed
            }),
            ("fixed_commitment=false", &|one| {
                !self.category(&one.category).is_fixed
            }),
        ];
        for (query, accepts) in filters {
            let all = self.movements.iter();
            lists.push((query.into(), all.filter(|one| accepts(one)).collect()));
        }
        for (query, movements) in lists {
            let list = self
                .app
                .get(&format!("{TRANSACTIONS}?limit=1&{query}"))
                .await;
            assert_eq!(
                (&list["total_count"], &list["sum_cents"]),
                (&json!(movements.len()), &json!(sum(&movements))),
                "{after}: {query}"
            );
        }
    }

    async fn check_summary(&self, query: &str, movements: &[&Movement], after: &str) {
        let told = self.app.get(&format!("{SUMMARY}?{query}")).await;
        let [income, spending, fixed, transfers] = self.figures(movements);
        for (name, expected) in [
            ("income_cents", income),
            ("spending_cents", spending),
            ("balance_cents", income - spending),
            ("fixed_commitments_cents", fixed),
            ("other_spending_cents", spending - fixed),
        ] {
            assert_eq!(told[name], expected, "{after}: {name} of {query:?}");
        }
        // Every cent of the movements is in one figure and in one only.
        let all = sum(movements);
        assert_eq!(income - spending + transfers, all);
        let apart = |name: &str, accepts: &dyn Fn(&Movement) -> bool| {
            let apart: Vec<_> = movements.iter().filter(|one| accepts(one)).collect();
            let of_sign = |is_in: bool| -> i64 {
                let one_way = apart.iter().filter(|one| (one.cents >= 0) == is_in);
                one_way.map(|one| one.cents.abs()).sum()
            };
            let expected = json!({ "transaction_count": apart.len(),
                                   "in_cents": of_sign(true), "out_cents": of_sign(false) });
            assert_eq!(told[name], expected, "{after}: {name} of {query:?}");
        };
        apart("internal_transfers", &|one| self.is_transfer(one));
        apart("uncategorized", &|one| one.category == self.none);

        for (side, is_income) in [
            ("income_by_category", true),
            ("spending_by_category", false),
        ] {
            let mut expected: BTreeMap<&str, (i64, usize)> = BTreeMap::new();
            for one in movements {
                if self.is_transfer(one) || self.is_income(one) != is_income {
                    continue;
                }
                let line = expected.entry(&one.category).or_default();
                line.0 += if is_income { one.cents } else { -one.cents };
                line.1 += 1;
            }
            let lines: BTreeMap<_, _> = told[side]
                .as_array()
                .unwrap()
                .iter()
                .map(|line| (text(&line["category_id"]), line.clone()))
                .collect();
            assert_eq!(lines.len(), expected.len(), "{after}: {side} of {query:?}");
            for (id, (total, count)) in expected {
                let (category, line) = (self.category(id), &lines[id]);
                assert_eq!(line["total_cents"], total, "{after}: {side}");
                assert_eq!(line["transaction_count"], count);
                assert_eq!(line["category_name"], category.name);
                assert_eq!(line["category_kind"], category.kind);
                assert_eq!(line["fixed_commitment"], category.is_fixed);
            }
        }
    }

    async fn check_evolution(&self, after: &str) {
        let range = format!("from={}&to={}", month_text(0), month_text(MONTHS - 1));
        let of_month = |month: usize| -> Vec<&Movement> {
            let all = self.movements.iter();
            all.filter(|one| one.month == month).collect()
        };
        let told = self.app.get(&format!("{EVOLUTION}?{range}")).await;
        for month in 0..MONTHS {
            let [income, spending, ..] = self.figures(&of_month(month));
            let expected = json!({ "month": month_text(month), "income_cents": income,
                                   "spending_cents": spending,
                                   "balance_cents": income - spending });
            assert_eq!(told["points"][month], expected, "{after}");
        }
        for category in &self.categories {
            let query = format!("{EVOLUTION}?{range}&category_id={}", category.id);
            let sign = match category.kind.as_str() {
                "income" => 1,
                "spending" => -1,
                // Not followed.
                _ => {
                    let refused = self.app.app.running.get(&query).await;
                    let status = StatusCode::UNPROCESSABLE_ENTITY;
                    assert_problem(&refused, status, "validation_failed");
                    continue;
                }
            };
            let told = self.app.get(&query).await;
            for month in 0..MONTHS {
                let mut of_it = of_month(month);
                of_it.retain(|one| one.category == category.id);
                let total = sign * sum(&of_it);
                let point = &told["points"][month]["category_total_cents"];
                assert_eq!(*point, total, "{after}: {}", category.name);
            }
        }
    }
}

// S-004/AC-3 to AC-6 and AC-11, SP-008/TC-1 and TC-2.
#[tokio::test]
async fn sp008_every_report_equals_its_movements_after_any_change() {
    let mut done: BTreeMap<&str, usize> = BTreeMap::new();
    for seed in 1..=4 {
        let mut model = Model::start(seed).await;
        for _ in 0..3 {
            model.import(12).await;
        }
        model.check("the first imports").await;
        for step in 0..40 {
            let action = model.act().await;
            *done.entry(action).or_default() += 1;
            let after = format!("seed {seed}, step {step}, {action}");
            model.check(&after).await;
        }
    }
    // Otherwise it proves less than it says.
    for action in [
        "import",
        "create a category",
        "rename",
        "change the kind or the mark",
        "a mark that is refused",
        "delete a category",
        "join a category with its rules",
        "correct",
        "create a rule",
        "change a rule",
        "delete a rule",
    ] {
        assert!(
            done.get(action).is_some_and(|times| *times >= 3),
            "{done:?}"
        );
    }
}
