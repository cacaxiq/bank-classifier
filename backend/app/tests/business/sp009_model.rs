//! SP-009 as a property: random movements of places that are known here before
//! they are written in many ways, imported from files, corrected by hand and
//! taught by rules. The groups are the places, to the cent.

use std::collections::{BTreeMap, BTreeSet};

use axum::http::StatusCode;
use axum_test::TestResponse;
use bank_classifier::testing::statements::{Pseudorandom, Statement};
use serde_json::{json, Value};

use crate::sp001_protection::Running;
use crate::sp003_import::{body, Importing};
use crate::sp003_upload::new_account;
use crate::sp004_contract::{SUMMARY, TRANSACTIONS};
use crate::sp006_contract::{category_of, RULES, RULE_PREVIEW};
use crate::sp012_report::get;
use crate::sp020_contract::CATEGORIES;
use crate::sp021_contract::GROUPS;

/// Nine digits that are nobody's number, never written whole in a file of the
/// project.
pub fn nine(first: &str, last: &str) -> String {
    let zeros = "0".repeat(9 - first.len() - last.len());
    format!("{first}{zeros}{last}")
}

/// A way of writing a place, and what its group is called when it is the most
/// recent one.
struct Written {
    place: &'static str,
    description: String,
    name: String,
    /// When a number says who was paid: what goes before it with it, and the
    /// number alone.
    number: Option<(String, String)>,
}

/// The text that a rule for a place should have: the first name in its most
/// recent description, after the operation, that is in every one of the place.
/// `all` has every description that the rule looks at, with its place.
pub fn proposed(newest: &str, place: &str, all: &[(&str, &str)]) -> String {
    let has = |description: &str, text: &str| folded(description).contains(&folded(text));
    let of_place: Vec<_> = all
        .iter()
        .filter(|one| one.1 == place)
        .map(|one| one.0)
        .collect();
    let others: Vec<_> = all.iter().filter(|one| one.1 != place).collect();
    let places = |taken: &dyn Fn(&str) -> bool| {
        let taken = others.iter().filter(|one| taken(one.0));
        taken.map(|one| one.1).collect::<BTreeSet<_>>().len()
    };
    let all_places = places(&|_| true);
    let letters = |text: &str| text.chars().filter(|one| one.is_alphabetic()).count();
    let is_reference =
        |word: &str| word.chars().filter(char::is_ascii_digit).count() >= 4 && letters(word) == 0;
    // What comes after the first long number, when there is one.
    let after = |description: &str| {
        let mut words = description.split_whitespace();
        words
            .any(is_reference)
            .then(|| words.collect::<Vec<_>>().join(" "))
    };

    // Every sequence of words without a digit that all have, the longest first
    // from each word on, and no two with a word in common.
    let apart = |one: char| match one.is_ascii_digit() {
        true => " 0 ".to_string(),
        false => one.to_string(),
    };
    let cut: String = newest.chars().map(apart).collect();
    let words: Vec<_> = cut.split_whitespace().collect();
    let mut texts: Vec<(usize, String)> = Vec::new();
    let mut first = 0;
    while first < words.len() {
        let found = (first..words.len()).rev().find_map(|last| {
            let text = words[first..=last].join(" ");
            let text = text.trim_matches(|one: char| !one.is_alphanumeric());
            let is_common = !text.contains('0') && of_place.iter().all(|one| has(one, text));
            (is_common && letters(text) >= 3).then(|| (last, text.to_string()))
        });
        if let Some((last, text)) = found {
            texts.push((first, text));
            first = last;
        }
        first += 1;
    }

    // An operation: in more than a quarter of the other places, or just before
    // a long number and a name in one of them.
    let is_everywhere = |text: &str| {
        let just_before = |one: &str| {
            let mut words = one.split_whitespace();
            let before: Vec<_> = words
                .by_ref()
                .take_while(|word| !is_reference(word))
                .collect();
            folded(&before.join(" ")) == folded(text)
                && letters(&words.collect::<Vec<_>>().join(" ")) >= 3
        };
        places(&|one| has(one, text)) * 4 > all_places || places(&just_before) > 0
    };
    let is_operation = |text: &str| {
        let mut rests = of_place.iter().filter_map(|one| after(one));
        rests.any(|rest| !has(&rest, text))
    };
    let whole = newest.split_whitespace().collect::<Vec<_>>().join(" ");
    let names: Vec<_> = texts.iter().map(|one| one.1.as_str()).collect();
    let named: Vec<_> = names
        .iter()
        .copied()
        .filter(|one| !is_operation(one))
        .collect();
    let has_reference = of_place.iter().any(|one| after(one).is_some());
    let begins = texts.first().is_some_and(|one| one.0 == 0) && folded(names[0]) != folded(&whole);
    let is_short = |name: &str| letters(name) < 4;
    let is_short_next = names.get(1).is_some_and(|one| is_short(one));
    let name = if has_reference && !named.is_empty() {
        Some(named[0])
    } else if !begins || is_short(names[0]) {
        names.first().copied()
    } else if all_places == 0 && has_reference && letters(&after(newest).unwrap_or_default()) > 0 {
        // An operation, and nothing after it that is a name.
        None
    } else if all_places == 0 {
        let longest = names.iter().map(|one| letters(one)).max();
        let mut names = names.iter().copied();
        names.find(|one| Some(letters(one)) == longest && !is_short_next)
    } else if is_everywhere(names[0]) || (is_short_next && places(&|one| has(one, names[0])) > 0) {
        names.get(1).copied()
    } else {
        Some(names[0])
    };

    let taken = |text: &str| others.iter().filter(|one| has(one.0, text)).count();
    let is_common = |text: &str| of_place.iter().all(|one| has(one, text));
    match name {
        // Three letters: with whole words around it, one after it at least.
        Some(name) if is_short(name) => {
            let words: Vec<_> = whole.split(' ').collect();
            let its = |word: &str| word.contains(name);
            let at = words.iter().position(|word| its(word)).unwrap();
            let mut around = Vec::new();
            for first in 0..=at {
                for last in at..words.len() {
                    let goes_on = last > at || words[at].contains(|one: char| one.is_ascii_digit());
                    let text = words[first..=last].join(" ");
                    if goes_on && is_common(&text) {
                        around.push(text);
                    }
                }
            }
            around.into_iter().max_by_key(String::len).unwrap_or(whole)
        }
        // The whole description, when any rule would have it, because the first
        // name after the long number is short: only if it takes fewer others.
        Some(name) => {
            let rest = after(&whole).unwrap_or_else(|| whole.clone());
            let mut parts = rest.split(|one: char| one.is_ascii_digit()).map(letters);
            let is_unnamed = parts.find(|many| *many >= 3).unwrap_or(0) < 4;
            let has_digit = whole.contains(|one: char| one.is_ascii_digit());
            match is_unnamed && has_digit && is_common(&whole) && taken(&whole) < taken(name) {
                true => whole,
                false => name.to_string(),
            }
        }
        None => whole,
    }
}

fn ways_of_writing() -> Vec<Written> {
    let (ana, rui) = (nine("91", "7"), nine("96", "4"));
    let (one, another) = (nine("50", "1"), nine("91", "2"));
    let way = |place, description: &str, name: &str| Written {
        place,
        description: description.into(),
        name: name.into(),
        number: None,
    };
    let same = |place, text: &str| way(place, text, text);
    let card = |place, number: &str, name: &str| {
        let (whole, short) = (format!("COMPRA {number} {name}"), format!("COMPRA {name}"));
        way(place, &whole, &short)
    };
    // No number of these says who was paid.
    let unknown = |number: &str| way("a mobile unknown", &format!("MBWAY {number}"), "MBWAY");
    // These do: the operation just before the number, and the number.
    let paid_to = |place, operation: &str, number: &str| {
        let whole = format!("{operation} {number}");
        Written {
            number: Some((whole.clone(), number.into())),
            ..same(place, &whole)
        }
    };
    let service = |place, operation: &str, entity: &str, reference: &str| Written {
        description: format!("{operation} {entity}{reference}"),
        ..paid_to(place, operation, entity)
    };
    vec![
        card("pingo", "1234", "PINGO DOCE GAIA"),
        card("pingo", "9876", "PINGO DOCE GAIA"),
        same("pingo", "Compra Pingo Doce Gaia"),
        card("pingo of another city", "1234", "PINGO DOCE PORTO"),
        card("blue", "77", "LOJA AZUL"),
        card("blue", "78", "LOJA AZUL"),
        way("bar", "COMPRA 4821 BAR 12", "COMPRA BAR"),
        way("bar", "COMPRA 4822 BAR 13", "COMPRA BAR"),
        card("barber", "4822", "BARBEARIA"),
        way("oil", "COMPRA 4821 BP 1", "COMPRA BP"),
        way("oil", "COMPRA 4822 BP 2", "COMPRA BP"),
        // Shops with their number and the city, or how they were paid.
        way(
            "bazarzito",
            "COMPRA 1234 BAZARZITO 3 COIMBRA",
            "COMPRA BAZARZITO COIMBRA",
        ),
        way(
            "bazarzito",
            "COMPRA 5521 BAZARZITO 4 COIMBRA",
            "COMPRA BAZARZITO COIMBRA",
        ),
        way("coffee", "PETISQUEIRA 12 LISBOA", "PETISQUEIRA LISBOA"),
        way("coffee", "PETISQUEIRA 13 LISBOA", "PETISQUEIRA LISBOA"),
        way(
            "corner",
            "MERCADINHO 77 CONTACTLESS",
            "MERCADINHO CONTACTLESS",
        ),
        way("tailor", "ALFAIATE 5 LISBOA", "ALFAIATE LISBOA"),
        // Names of three letters, which longer ones have inside.
        way("gap", "COMPRA 1234 GAP 3 COIMBRA", "COMPRA GAP COIMBRA"),
        way("gap", "COMPRA 5521 GAP 3 COIMBRA", "COMPRA GAP COIMBRA"),
        way("sol", "COMPRA 12 SOL", "COMPRA SOL"),
        way("sol", "COMPRA 13 SOL", "COMPRA SOL"),
        paid_to("ana", "MBWAY", &ana),
        paid_to("ana", "mbway", &ana),
        Written {
            description: format!("MBWAY 05/03 {ana}"),
            number: Some((ana.clone(), ana.clone())),
            ..way("ana", "", &format!("MBWAY / {ana}"))
        },
        paid_to("rui", "MBWAY", &rui),
        paid_to("ana, from abroad", "MBWAY", &format!("+351{ana}")),
        paid_to("rui, from abroad", "MBWAY", &format!("00351{rui}")),
        paid_to("ana, another operation", "LEVANTOU", &ana),
        way(
            "joana",
            &format!("TRF MBWAY {ana} JOANA"),
            "TRF MBWAY JOANA",
        ),
        way(
            "joana",
            &format!("TRF MBWAY {rui} JOANA"),
            "TRF MBWAY JOANA",
        ),
        service("water", "PAG SERV", "12345", &format!("/{one}")),
        service("water", "PAG SERV", "12345", &format!(" {another}")),
        service("water", "Pag Serv", "12345", &format!(" / {one}")),
        service("gas", "PAG SERV", "12346", &format!(" {one}")),
        service("gas", "PAG SERV", "12346", &format!("/{another}")),
        way("zara", "COMPRA 05/03 ZARA", "COMPRA / ZARA"),
        way("zara", "COMPRA 17/11 ZARA", "COMPRA / ZARA"),
        same("zara", "COMPRA ZARA"),
        unknown("12345678"),
        unknown(&nine("94", "1")),
        unknown(&format!("{ana}1")),
        same("chemist", "FARMACINHA SÃO JOÃO"),
        way("chemist", "farmacinha 12 sao joao", "farmacinha sao joao"),
        same("only a number", "123456"),
        same("another number", "654321"),
        // A starting rule takes it to a category of internal transfers.
        same("bill", "VIS PAGAMENTO CARTAO DE CREDITO"),
        // And this one to a category of spending.
        same("supermarket", "COMPRA CONTINENTE MATOSINHOS"),
    ]
}

/// As two texts are compared: only what the ways above need.
fn folded(text: &str) -> String {
    let words: Vec<_> = text.split_whitespace().collect();
    words.join(" ").to_lowercase().replace(['ã', 'á'], "a")
}

async fn everything(running: &Running, query: &str) -> Vec<Value> {
    let mut found: Vec<Value> = Vec::new();
    loop {
        let address = format!("{TRANSACTIONS}?limit=200&offset={}&{query}", found.len());
        let page = get(running, &address).await;
        let items = page["items"].as_array().unwrap();
        if items.is_empty() {
            assert_eq!(page["total_count"], found.len());
            return found;
        }
        found.extend(items.iter().cloned());
    }
}

fn text<'a>(item: &'a Value, name: &str) -> &'a str {
    item[name].as_str().unwrap()
}

fn cents(item: &Value) -> i64 {
    item["amount_cents"].as_i64().unwrap()
}

#[derive(Debug, Clone, Default)]
struct Scope {
    is_in: bool,
    account: Option<String>,
    from: Option<String>,
    to: Option<String>,
}

impl Scope {
    fn holds(&self, item: &Value) -> bool {
        let month = &text(item, "movement_date")[..7];
        (cents(item) >= 0) == self.is_in
            && self
                .account
                .as_ref()
                .is_none_or(|it| it == text(item, "account_id"))
            && self.from.as_ref().is_none_or(|from| month >= from.as_str())
            && self.to.as_ref().is_none_or(|to| month <= to.as_str())
            && item["category_kind"] != "internal_transfer"
    }

    /// Without the direction.
    fn query(&self) -> String {
        [
            ("account_id", &self.account),
            ("from", &self.from),
            ("to", &self.to),
        ]
        .into_iter()
        .filter_map(|(name, value)| Some(format!("&{name}={}", value.as_ref()?)))
        .collect()
    }

    fn direction(&self) -> &'static str {
        if self.is_in {
            "in"
        } else {
            "out"
        }
    }
}

/// What the groups of a scope must be, from the movements one by one.
fn expected(items: &[Value], scope: &Scope, ways: &[Written]) -> Vec<Value> {
    let way = |item: &Value| {
        let mut ways = ways.iter();
        ways.find(|way| way.description == text(item, "description"))
            .unwrap()
    };
    // What a rule for this direction looks at: every account, month and
    // category.
    let all = items.iter().filter(|one| (cents(one) >= 0) == scope.is_in);
    let all: Vec<_> = all
        .map(|one| (text(one, "description"), way(one).place))
        .collect();
    let rule_text = |newest: &Written| match &newest.number {
        None => proposed(&newest.description, newest.place, &all),
        Some((written, number)) => {
            let mut of_place = all.iter().filter(|one| one.1 == newest.place);
            // The number is in all of them, and alone in no fewer others.
            match of_place.all(|one| folded(one.0).contains(&folded(written))) {
                true => written.clone(),
                false => number.clone(),
            }
        }
    };
    let mut places: BTreeMap<&str, Vec<&Value>> = BTreeMap::new();
    for item in items.iter().filter(|item| scope.holds(item)) {
        places.entry(way(item).place).or_default().push(item);
    }
    let mut groups: Vec<_> = places
        .into_values()
        .map(|of_place| {
            let newest = of_place.iter().map(|one| text(one, "movement_date")).max();
            let of_that_day = of_place
                .iter()
                .filter(|one| Some(text(one, "movement_date")) == newest);
            let first = of_that_day.min_by_key(|one| text(one, "id")).unwrap();
            let written = way(first);
            let total: i64 = of_place.iter().map(|one| cents(one).abs()).sum();
            let count = of_place.len() as i64;
            let mut group = json!({
                "group_id": first["id"], "name": written.name, "rule_text": rule_text(written),
                "transaction_count": count, "total_cents": total,
                "average_cents": (2 * total + count) / (2 * count)
            });
            if of_place
                .iter()
                .all(|one| one["category_id"] == first["category_id"])
            {
                group["category_id"] = first["category_id"].clone();
                group["category_name"] = first["category_name"].clone();
            }
            // By name without the marks that no place is told by.
            let name = folded(&written.name).replace("/ ", "");
            ((-total, name), group)
        })
        .collect();
    groups.sort_by(|one, other| one.0.cmp(&other.0));
    groups.into_iter().map(|(_, group)| group).collect()
}

/// Reads the groups of a scope in small pages, checks them and the list behind
/// each, and gives them.
async fn check(running: &Running, items: &[Value], scope: &Scope, ways: &[Written]) -> Vec<Value> {
    let expected = expected(items, scope, ways);
    let (direction, query) = (scope.direction(), scope.query());
    let mut told: Vec<Value> = Vec::new();
    while told.len() < expected.len() {
        let offset = told.len();
        let address = format!("{GROUPS}?direction={direction}&limit=7&offset={offset}{query}");
        let page = get(running, &address).await;
        assert_eq!(page["total_count"], expected.len(), "{scope:?}");
        told.extend(page["items"].as_array().unwrap().iter().cloned());
        assert_eq!(told, expected[..told.len()], "{scope:?}");
        assert!(told.len() > offset);
    }
    for group in &told {
        let id = text(group, "group_id");
        let behind = format!("group_id={id}&direction={direction}&counted_as=counted{query}");
        let list = everything(running, &behind).await;
        assert_eq!(group["transaction_count"], list.len(), "{scope:?}");
        let sum: i64 = list.iter().map(cents).sum();
        assert_eq!(group["total_cents"], sum.abs(), "{scope:?}");
    }
    if !scope.is_in {
        // "Onde gastou mais" is the beginning of the same list.
        let summary = get(
            running,
            &format!("{SUMMARY}?{}", query.trim_start_matches('&')),
        )
        .await;
        let top = summary["top_spending_groups"].as_array().unwrap();
        assert_eq!(*top, expected[..expected.len().min(10)], "{scope:?}");
    }
    told
}

/// Files of two accounts with movements of any of the places.
async fn random_app(random: &mut Pseudorandom, ways: &[Written]) -> Importing {
    let mut app = Importing::start().await;
    let first = app.account.clone();
    for account in [first, new_account(&app.running, "Outra").await] {
        app.account = account;
        let mut file = Statement::checking();
        for _ in 0..20 + random.below(40) {
            let way = &ways[random.below(ways.len())];
            let day = format!(
                "{:02}-{:02}-2026",
                random.below(28) + 1,
                random.below(4) + 1
            );
            // Few amounts, so that some totals are the same. Some are zero.
            let amount = random.below(6) as i64 * 50 + random.below(2) as i64;
            let sign = if random.below(4) == 0 { 1 } else { -1 };
            file = file.movement(&day, &way.description, sign * amount);
        }
        app.import_as_proposed(file.exported()).await;
    }
    app
}

const OPERATION: &str = "compra";

fn created_rule(created: &TestResponse) -> String {
    let rule = body(created)["rule"].clone();
    folded(text(&rule, "text"))
}

/// What comes in later months: other shops of the same cities, paid in the same
/// ways and by the same operations. No rule made from a group takes them,
/// whatever was in the store when it was made; and more of the same shop does
/// go where its rule says. How many rules were put to the test.
///
/// The known limit (T-024): "COMPRA 77 LOJA AZUL" where so few others begin
/// with "COMPRA" that it is taken for a shop. That rule takes every purchase,
/// and it is counted apart.
async fn later_months(app: &Importing, rules: &BTreeSet<String>) -> usize {
    let shops = [
        "COMPRA 1234 OURIVES 8 COIMBRA",
        "COMPRA 41 OURIVES 2 COIMBRA",
        "RELOJOEIRO 31 LISBOA",
        "ENGRAXADOR 9 CONTACTLESS",
        "COMPRA 1234 OURIVES GAIA",
        // With "BAR", "GAP" and "SOL" inside.
        "COMPRA 1234 BARBEIRO NOVO",
        "COMPRA 5521 SINGAPURENSE 3 COIMBRA",
        "COMPRA 1234 GIRASSOL VERDE",
    ];
    let known = ["COMPRA 7777 BAZARZITO 9 COIMBRA", "PETISQUEIRA 15 LISBOA"];
    let mut file = Statement::checking();
    for shop in shops.iter().chain(&known) {
        file = file.movement("03-09-2026", shop, -777);
    }
    app.import_as_proposed(file.exported()).await;
    let new = everything(&app.running, "from=2026-09").await;
    let source = |description: &str| {
        let mut new = new.iter();
        let found = new.find(|one| one["description"] == description).unwrap();
        text(found, "source").to_string()
    };
    let is_limit = rules.contains(OPERATION);
    for shop in shops {
        let is_taken = is_limit && folded(shop).starts_with(OPERATION);
        let expected = if is_taken { "rule" } else { "default" };
        assert_eq!(source(shop), expected, "{shop} {rules:?}");
    }
    let mut tried = 0;
    for (shop, name) in known.iter().zip(["bazarzito", "petisqueira"]) {
        let is_operation = is_limit && folded(shop).starts_with(OPERATION);
        let is_taught = rules.contains(name) || is_operation;
        tried += usize::from(is_taught && !is_operation);
        let expected = if is_taught { "rule" } else { "default" };
        assert_eq!(source(shop), expected, "{shop} {rules:?}");
    }
    tried
}

#[tokio::test]
async fn sp009_the_groups_are_the_places_and_a_rule_from_one_takes_what_it_says() {
    let ways = ways_of_writing();
    let mut random = Pseudorandom::new(9);
    let (mut taught, mut whole, mut kept_by_hand, mut kept_by_older) = (0, 0, 0, 0);
    let (mut several, mut mixed, mut partial, mut later, mut limit) = (0, 0, 0, 0, 0);
    for _ in 0..80 {
        let app = random_app(&mut random, &ways).await;
        let running = &app.running;
        let categories = body(&running.get(CATEGORIES).await);
        let of_spending = |one: &&Value| one["kind"] == "spending";
        let categories: Vec<_> = categories
            .as_array()
            .unwrap()
            .iter()
            .filter(of_spending)
            .collect();
        let mut items = everything(running, "").await;
        for _ in 0..random.below(20) {
            let item = &items[random.below(items.len())];
            let category = categories[random.below(categories.len())];
            let chosen = json!({ "category_id": category["id"] });
            let address = category_of(text(item, "id"));
            running.put(&address, &chosen).await.assert_status_ok();
        }
        items = everything(running, "").await;
        let mut rules_of_groups = BTreeSet::new();

        for _ in 0..3 {
            let month = |random: &mut Pseudorandom| {
                let number = random.below(6);
                (number > 0).then(|| format!("2026-{number:02}"))
            };
            let some = Scope {
                is_in: random.below(2) == 0,
                account: (random.below(2) == 0).then(|| app.account.clone()),
                from: month(&mut random),
                to: month(&mut random),
            };
            check(running, &items, &some, &ways).await;
            let all = Scope {
                is_in: random.below(4) == 0,
                ..Scope::default()
            };
            let groups = check(running, &items, &all, &ways).await;
            several += groups
                .iter()
                .filter(|one| one["transaction_count"].as_i64() > Some(1))
                .count();
            mixed += groups
                .iter()
                .filter(|one| one.get("category_id").is_none())
                .count();

            // As the screen does, from a group that nothing categorized; and
            // from any, as in "Regras".
            let is_offered = |one: &&Value| one["category_name"] == "Por categorizar";
            let from_any = random.below(3) == 0;
            let groups = groups.iter().filter(|one| from_any || is_offered(one));
            let groups: Vec<_> = groups.collect();
            if groups.is_empty() {
                continue;
            }
            let group = groups[random.below(groups.len())];
            let category = categories[random.below(categories.len())];
            let rule = json!({
                "text": group["rule_text"], "direction": all.direction(), "category_id": category["id"],
                "group": { "group_id": group["group_id"], "direction": all.direction() }
            });
            let preview = running.post(RULE_PREVIEW, &rule).await;
            preview.assert_status_ok();
            let created = running.post(RULES, &rule).await;
            created.assert_status(StatusCode::CREATED);
            taught += 1;
            if !all.is_in {
                rules_of_groups.insert(created_rule(&created));
            }
            let looked_for = folded(text(group, "rule_text"));
            let place = |description: &str| {
                let mut ways = ways.iter();
                ways.find(|way| way.description == description)
                    .unwrap()
                    .place
            };
            let id_of = |one: &&Value| one["id"] == group["group_id"];
            let newest = items.iter().find(id_of).unwrap();
            let of_the_group = place(text(newest, "description"));
            let mut left = 0;
            let mut is_in_all = true;
            for item in &mut items {
                let is_of_group =
                    all.holds(item) && place(text(item, "description")) == of_the_group;
                let has_text = folded(text(item, "description")).contains(&looked_for);
                let is_found = has_text && (cents(item) >= 0) == all.is_in;
                kept_by_hand += usize::from(is_found && item["source"] == "manual");
                kept_by_older += usize::from(is_found && item["source"] == "rule");
                // By hand stays, and so does what an older rule decided.
                let is_taken = is_found && item["source"] == "default";
                if is_taken {
                    item["category_id"] = category["id"].clone();
                    item["category_name"] = category["name"].clone();
                    item["category_kind"] = category["kind"].clone();
                    item["source"] = json!("rule");
                }
                left += usize::from(is_of_group && !is_taken);
                is_in_all &= has_text || !is_of_group;
            }
            whole += usize::from(!from_any && left == 0);
            partial += usize::from(!is_in_all);
            for answer in [&preview, &created] {
                assert_eq!(body(answer)["group_left_out_count"], left, "{rule}");
            }
            assert_eq!(everything(running, "").await, items, "{rule}");
        }
        limit += usize::from(rules_of_groups.contains(OPERATION));
        later += later_months(&app, &rules_of_groups).await;
    }
    let seen = [taught, whole, kept_by_hand, kept_by_older, several, mixed];
    // Only a place that has nothing but the operation leaves some out.
    println!("{seen:?} {later} {partial} {limit}");
    assert!(partial * 10 < taught, "{partial} of {taught}");
    assert!(seen.iter().all(|times| *times >= 15), "{seen:?}");
    assert!(limit <= 2, "{limit} of {taught}");
    // Two places of many, and only when their rule was made.
    assert!(later >= 5, "{later}");
}
