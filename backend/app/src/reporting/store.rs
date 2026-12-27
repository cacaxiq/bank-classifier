use bank_classifier_core::categorization::CategoryKind;
use bank_classifier_core::ports::StoreFailure;
use bank_classifier_core::reporting::{
    AssignmentSource, Card, CardPayment, CategorizedTransaction, CategorizedTransactionReader,
    CategoryAmount, CountedAs, ListedTransaction, SummaryFilter, TransactionFilter,
    TransactionPage,
};
use bank_classifier_core::shared::{normalize, Direction, Money, Month, OwnerId, Page};
use rusqlite::types::Value;
use rusqlite::{params_from_iter, OptionalExtension, Row};

use crate::categorization::store::{kind_of, kind_text};
use crate::platform::store::{failure, stored_date, UnitOfWork};

/// What `transaction` reads, in its order.
const TRANSACTION_COLUMNS: &str = "transaction_id, account_id, account_name, import_id,
    movement_date, description, amount_cents, category_id, category_name, category_kind, source";

/// Newest movement first, then in the order of the file. The read model has no
/// row number and changing it is a migration, so this one column comes from
/// the table (SP-004, Behavior 3).
const NEWEST_FIRST: &str = "movement_date DESC,
    (SELECT row_number FROM transactions WHERE id = transaction_id), transaction_id";

const IN: &str = "in";
const OUT: &str = "out";

impl CategorizedTransactionReader for UnitOfWork<'_> {
    fn page(
        &self,
        owner: &OwnerId,
        filter: &TransactionFilter,
        page: Page,
    ) -> Result<TransactionPage, StoreFailure> {
        let conditions = Conditions::of_list(owner, filter);
        let read = || -> rusqlite::Result<TransactionPage> {
            let (total_count, sum) = self.connection().query_row(
                &format!(
                    "SELECT count(*), coalesce(sum(amount_cents), 0)
                     FROM categorized_transactions WHERE {}",
                    conditions.sql
                ),
                params_from_iter(&conditions.values),
                |row| Ok((row.get(0)?, row.get(1)?)),
            )?;
            let mut statement = self.connection().prepare(&format!(
                "SELECT {TRANSACTION_COLUMNS}
                 FROM categorized_transactions WHERE {}
                 ORDER BY {NEWEST_FIRST}
                 LIMIT ? OFFSET ?",
                conditions.sql
            ))?;
            let piece = [page.limit, page.offset].map(|number| Value::from(i64::from(number)));
            let items = statement
                .query_map(
                    params_from_iter(conditions.values.iter().chain(&piece)),
                    transaction,
                )?
                .collect::<Result<_, _>>()?;
            Ok(TransactionPage {
                items,
                total_count,
                sum: Money::from_cents(sum),
            })
        };
        read().map_err(failure)
    }

    fn listed(
        &self,
        owner: &OwnerId,
        filter: &TransactionFilter,
    ) -> Result<Vec<ListedTransaction>, StoreFailure> {
        let conditions = Conditions::of_list(owner, filter);
        self.connection()
            .prepare(&format!(
                "SELECT transaction_id, description, amount_cents
                 FROM categorized_transactions WHERE {} ORDER BY {NEWEST_FIRST}",
                conditions.sql
            ))
            .and_then(|mut statement| {
                statement
                    .query_map(params_from_iter(&conditions.values), |row| {
                        Ok(ListedTransaction {
                            id: row.get(0)?,
                            description: row.get(1)?,
                            amount: Money::from_cents(row.get(2)?),
                        })
                    })?
                    .collect()
            })
            .map_err(failure)
    }

    fn find(
        &self,
        owner: &OwnerId,
        transaction_ids: &[String],
    ) -> Result<Vec<CategorizedTransaction>, StoreFailure> {
        let find = || -> rusqlite::Result<Vec<CategorizedTransaction>> {
            let mut statement = self.connection().prepare(&format!(
                "SELECT {TRANSACTION_COLUMNS} FROM categorized_transactions
                 WHERE owner_id = ?1 AND transaction_id = ?2"
            ))?;
            let mut found = Vec::with_capacity(transaction_ids.len());
            for id in transaction_ids {
                let one = statement
                    .query_row([owner.as_str(), id], transaction)
                    .optional()?;
                found.extend(one);
            }
            Ok(found)
        };
        find().map_err(failure)
    }

    fn amounts(
        &self,
        owner: &OwnerId,
        filter: &SummaryFilter,
    ) -> Result<Vec<CategoryAmount>, StoreFailure> {
        let mut conditions = Conditions::of_owner(owner);
        conditions.add_scope(filter.account_id.as_deref(), filter.from, filter.to);
        self.connection()
            .prepare(&format!(
                "SELECT category_id, category_name, category_kind, fixed_commitment, direction,
                     count(*), sum(amount_cents), min(movement_date), max(movement_date)
                 FROM categorized_transactions WHERE {}
                 GROUP BY category_id, direction
                 ORDER BY category_id, direction",
                conditions.sql
            ))
            .and_then(|mut statement| {
                statement
                    .query_map(params_from_iter(&conditions.values), |row| {
                        Ok(CategoryAmount {
                            category_id: row.get(0)?,
                            category_name: row.get(1)?,
                            kind: kind_of(row.get_ref(2)?.as_str()?),
                            fixed_commitment: row.get(3)?,
                            // The read model gives only the two.
                            direction: match row.get_ref(4)?.as_str()? {
                                OUT => Direction::Out,
                                _ => Direction::In,
                            },
                            transaction_count: row.get(5)?,
                            sum: Money::from_cents(row.get(6)?),
                            first_date: stored_date(row, 7)?,
                            last_date: stored_date(row, 8)?,
                        })
                    })?
                    .collect()
            })
            .map_err(failure)
    }

    fn cards(&self, owner: &OwnerId) -> Result<Vec<Card>, StoreFailure> {
        // The read model has no account without movements, so the accounts come
        // from their table.
        self.connection()
            .prepare(
                "SELECT id, name,
                     (SELECT min(movement_date) FROM transactions
                      WHERE owner_id = ?1 AND account_id = accounts.id)
                 FROM accounts WHERE owner_id = ?1 AND type = 'credit_card'",
            )
            .and_then(|mut statement| {
                statement
                    .query_map([owner.as_str()], |row| {
                        let first: Option<String> = row.get(2)?;
                        Ok(Card {
                            account_id: row.get(0)?,
                            account_name: row.get(1)?,
                            first_movement_date: first.map(|_| stored_date(row, 2)).transpose()?,
                        })
                    })?
                    .collect()
            })
            .map_err(failure)
    }

    fn card_payments(
        &self,
        owner: &OwnerId,
        category_name: &str,
    ) -> Result<Vec<CardPayment>, StoreFailure> {
        self.connection()
            .prepare(
                "SELECT account_id, account_type = 'credit_card', movement_date, amount_cents
                 FROM categorized_transactions
                 WHERE owner_id = ?1 AND category_kind = 'internal_transfer'
                     AND category_id = (SELECT id FROM categories
                                        WHERE owner_id = ?1 AND normalized_name = ?2)",
            )
            .and_then(|mut statement| {
                statement
                    .query_map([owner.as_str(), &normalize(category_name)], |row| {
                        Ok(CardPayment {
                            account_id: row.get(0)?,
                            is_on_card: row.get(1)?,
                            movement_date: stored_date(row, 2)?,
                            amount: Money::from_cents(row.get(3)?),
                        })
                    })?
                    .collect()
            })
            .map_err(failure)
    }
}

fn transaction(row: &Row<'_>) -> rusqlite::Result<CategorizedTransaction> {
    Ok(CategorizedTransaction {
        id: row.get(0)?,
        account_id: row.get(1)?,
        account_name: row.get(2)?,
        import_id: row.get(3)?,
        movement_date: stored_date(row, 4)?,
        description: row.get(5)?,
        amount: Money::from_cents(row.get(6)?),
        category_id: row.get(7)?,
        category_name: row.get(8)?,
        category_kind: kind_of(row.get_ref(9)?.as_str()?),
        // The schema allows only the three sources.
        source: match row.get_ref(10)?.as_str()? {
            "manual" => AssignmentSource::Manual,
            "rule" => AssignmentSource::Rule,
            _ => AssignmentSource::Default,
        },
    })
}

/// What limits a reading: text of this file, with every value apart.
struct Conditions {
    sql: String,
    values: Vec<Value>,
}

impl Conditions {
    fn of_owner(owner: &OwnerId) -> Self {
        Conditions {
            sql: "owner_id = ?".into(),
            values: vec![Value::from(owner.as_str().to_string())],
        }
    }

    fn of_list(owner: &OwnerId, filter: &TransactionFilter) -> Self {
        let mut conditions = Self::of_owner(owner);
        conditions.add_scope(filter.account_id.as_deref(), filter.from, filter.to);
        if let Some(category) = &filter.category_id {
            conditions.add("category_id = ?", category.clone());
        }
        if let Some(direction) = filter.direction {
            conditions.add("direction = ?", direction_text(direction).to_string());
        }
        if let Some(fixed_commitment) = filter.fixed_commitment {
            conditions.add("fixed_commitment = ?", fixed_commitment);
        }
        if let Some(counted_as) = filter.counted_as {
            conditions.add_counted_as(counted_as);
        }
        conditions
    }

    /// The limits that the list and the summary have in common.
    fn add_scope(&mut self, account_id: Option<&str>, from: Option<Month>, to: Option<Month>) {
        if let Some(account) = account_id {
            self.add("account_id = ?", account.to_string());
        }
        if let Some(from) = from {
            self.add("month >= ?", from.to_string());
        }
        if let Some(to) = to {
            self.add("month <= ?", to.to_string());
        }
    }

    /// The domain says what is behind a total; here it is only written out.
    fn add_counted_as(&mut self, counted_as: CountedAs) {
        let kinds = [
            CategoryKind::Income,
            CategoryKind::Spending,
            CategoryKind::InternalTransfer,
            CategoryKind::Uncategorized,
        ];
        let included: Vec<_> = kinds
            .into_iter()
            .flat_map(|kind| [(kind, Direction::In), (kind, Direction::Out)])
            .filter(|(kind, direction)| counted_as.includes(*kind, *direction))
            .map(|(kind, direction)| {
                format!("('{}', '{}')", kind_text(kind), direction_text(direction))
            })
            .collect();
        self.sql += &format!(
            " AND (category_kind, direction) IN (VALUES {})",
            included.join(", ")
        );
    }

    fn add(&mut self, condition: &'static str, value: impl Into<Value>) {
        self.sql += " AND ";
        self.sql += condition;
        self.values.push(value.into());
    }
}

fn direction_text(direction: Direction) -> &'static str {
    match direction {
        Direction::In => IN,
        Direction::Out => OUT,
    }
}
