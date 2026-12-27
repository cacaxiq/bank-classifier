//! SP-004, Behavior 7: the times of architecture 5, measured and printed, not
//! a gate. `cargo test --release --test business sp004_times -- --nocapture`

use std::time::Instant;

use crate::sp003_import::{mapping, Importing};
use crate::sp004_contract::{SUMMARY, TRANSACTIONS};
use crate::sp004_figures::{write, Movement};

const HELD: usize = 20_000;
const IMPORTED: usize = 5_000;

#[tokio::test]
async fn sp004_times() {
    let app = Importing::start().await;
    let dates: Vec<String> = (0..HELD)
        .map(|index| {
            let month = index % 24;
            let day = index % 28 + 1;
            format!("{}-{:02}-{day:02}", 2024 + month / 12, month % 12 + 1)
        })
        .collect();
    let categories = ["Supermercado", "Seguros", "Salário", "Por categorizar"];
    let movements: Vec<_> = dates
        .iter()
        .enumerate()
        .map(|(index, date)| Movement {
            date,
            cents: index as i64 % 9_000 - 6_000,
            category: categories[index % categories.len()],
        })
        .collect();
    write(&mut app.store(), &app.account, &movements);

    for (name, address) in [
        ("first page of the list", TRANSACTIONS),
        ("summary", SUMMARY),
    ] {
        let started = Instant::now();
        app.running.get(address).await.assert_status_ok();
        let taken = started.elapsed();
        println!("{name} with {HELD} transactions: {taken:?} (target 2 s)");
    }

    let mut file = "Data;Descrição;Montante\n".to_string();
    for index in 0..IMPORTED {
        let (day, month) = (index % 28 + 1, index % 12 + 1);
        file += &format!("{day:02}-{month:02}-2025;COMPRA {index} LOJA INVENTADA;-1,00\n");
    }
    let columns = mapping(1, "Data", "Descrição", "Montante");
    let started = Instant::now();
    let result = app.import(file.into(), &columns).await;
    let taken = started.elapsed();
    assert_eq!(result["import"]["added_count"], IMPORTED);
    println!("{IMPORTED} rows imported beside {HELD} transactions: {taken:?} (target 10 s)");
}
