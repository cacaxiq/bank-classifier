use std::collections::HashMap;
use std::ops::RangeInclusive;

use bank_classifier_core::categorization::{TransactionLookup, TransactionText};
use bank_classifier_core::importing::{
    Account, AccountName, AccountRepository, AccountSummary, AccountType, Import, ImportPage,
    ImportRepository, MovementKey, StoredImport, Transaction,
};
use bank_classifier_core::ports::StoreFailure;
use bank_classifier_core::shared::{Money, OwnerId, Page};
use rusqlite::{params, OptionalExtension};
use time::Date;

use crate::platform::application::{date_text, instant_text};
use crate::platform::store::{failure, stored_date, stored_instant, UnitOfWork};

const CHECKING: &str = "checking";
const CREDIT_CARD: &str = "credit_card";

impl AccountRepository for UnitOfWork<'_> {
    fn is_name_taken(&self, owner: &OwnerId, name: &AccountName) -> Result<bool, StoreFailure> {
        self.connection()
            .query_row(
                "SELECT EXISTS (
                     SELECT 1 FROM accounts WHERE owner_id = ?1 AND normalized_name = ?2
                 )",
                params![owner.as_str(), name.normalized()],
                |row| row.get(0),
            )
            .map_err(failure)
    }

    fn insert(&self, account: &Account) -> Result<(), StoreFailure> {
        self.connection()
            .execute(
                "INSERT INTO accounts (id, owner_id, name, normalized_name, type, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                params![
                    account.id,
                    account.owner.as_str(),
                    account.name.as_str(),
                    account.name.normalized(),
                    match account.account_type {
                        AccountType::Checking => CHECKING,
                        AccountType::CreditCard => CREDIT_CARD,
                    },
                    instant_text(account.created_at),
                ],
            )
            .map(|_| ())
            .map_err(failure)
    }

    fn find_name(&self, owner: &OwnerId, id: &str) -> Result<Option<String>, StoreFailure> {
        self.connection()
            .query_row(
                "SELECT name FROM accounts WHERE owner_id = ?1 AND id = ?2",
                params![owner.as_str(), id],
                |row| row.get(0),
            )
            .optional()
            .map_err(failure)
    }

    fn list(&self, owner: &OwnerId) -> Result<Vec<AccountSummary>, StoreFailure> {
        self.connection()
            .prepare(
                "SELECT id, name, type,
                     EXISTS (SELECT 1 FROM column_mappings WHERE account_id = accounts.id),
                     (SELECT count(*) FROM transactions
                      WHERE owner_id = ?1 AND account_id = accounts.id)
                 FROM accounts
                 WHERE owner_id = ?1
                 ORDER BY normalized_name",
            )
            .and_then(|mut statement| {
                statement
                    .query_map([owner.as_str()], |row| {
                        Ok(AccountSummary {
                            id: row.get(0)?,
                            name: row.get(1)?,
                            // The schema allows only the two types.
                            account_type: match row.get_ref(2)?.as_str()? {
                                CREDIT_CARD => AccountType::CreditCard,
                                _ => AccountType::Checking,
                            },
                            has_mapping: row.get(3)?,
                            transaction_count: row.get(4)?,
                        })
                    })?
                    .collect()
            })
            .map_err(failure)
    }
}

impl ImportRepository for UnitOfWork<'_> {
    fn insert(&self, import: &Import, transactions: &[Transaction]) -> Result<(), StoreFailure> {
        let store = || -> rusqlite::Result<()> {
            self.connection().execute(
                "INSERT INTO imports
                     (id, owner_id, account_id, file_name, imported_at, added_count,
                      skipped_count, rejected_count)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                params![
                    import.id,
                    import.owner.as_str(),
                    import.account_id,
                    import.file_name,
                    instant_text(import.imported_at),
                    import.added_count,
                    import.skipped_count,
                    import.rejected_count,
                ],
            )?;
            let mut statement = self.connection().prepare_cached(
                "INSERT INTO transactions
                     (id, owner_id, account_id, import_id, row_number, movement_date,
                      description, normalized_description, amount_cents)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            )?;
            for transaction in transactions {
                statement.execute(params![
                    transaction.id,
                    transaction.owner.as_str(),
                    transaction.account_id,
                    transaction.import_id,
                    transaction.row_number,
                    date_text(transaction.movement_date),
                    transaction.description,
                    transaction.normalized_description,
                    transaction.amount.cents(),
                ])?;
            }
            Ok(())
        };
        store().map_err(failure)
    }

    fn held(
        &self,
        owner: &OwnerId,
        account_id: &str,
        dates: RangeInclusive<Date>,
    ) -> Result<HashMap<MovementKey, u32>, StoreFailure> {
        self.connection()
            .prepare(
                "SELECT movement_date, amount_cents, description, count(*)
                 FROM transactions
                 WHERE owner_id = ?1 AND account_id = ?2 AND movement_date BETWEEN ?3 AND ?4
                 GROUP BY movement_date, amount_cents, description",
            )
            .and_then(|mut statement| {
                let (first, last) = (date_text(*dates.start()), date_text(*dates.end()));
                statement
                    .query_map([owner.as_str(), account_id, &first, &last], |row| {
                        let key = MovementKey {
                            movement_date: stored_date(row, 0)?,
                            amount: Money::from_cents(row.get(1)?),
                            description: row.get(2)?,
                        };
                        Ok((key, row.get(3)?))
                    })?
                    .collect()
            })
            .map_err(failure)
    }

    fn page(&self, owner: &OwnerId, page: Page) -> Result<ImportPage, StoreFailure> {
        let read = || -> rusqlite::Result<ImportPage> {
            let total_count = self.connection().query_row(
                "SELECT count(*) FROM imports WHERE owner_id = ?1",
                [owner.as_str()],
                |row| row.get(0),
            )?;
            // Instants are whole seconds. The number SQLite gives each row is
            // higher than those there are, so it tells the later one.
            let mut statement = self.connection().prepare(
                "SELECT id, account_id, file_name, imported_at, added_count, skipped_count,
                     rejected_count,
                     (SELECT name FROM accounts WHERE id = account_id),
                     (SELECT count(*) FROM transactions WHERE import_id = imports.id)
                 FROM imports WHERE owner_id = ?1
                 ORDER BY imported_at DESC, rowid DESC LIMIT ?2 OFFSET ?3",
            )?;
            let items = statement
                .query_map(params![owner.as_str(), page.limit, page.offset], |row| {
                    Ok(StoredImport {
                        import: Import {
                            id: row.get(0)?,
                            owner: owner.clone(),
                            account_id: row.get(1)?,
                            file_name: row.get(2)?,
                            imported_at: stored_instant(row, 3)?,
                            added_count: row.get(4)?,
                            skipped_count: row.get(5)?,
                            rejected_count: row.get(6)?,
                        },
                        account_name: row.get(7)?,
                        transaction_count: row.get(8)?,
                    })
                })?
                .collect::<Result<_, _>>()?;
            Ok(ImportPage { items, total_count })
        };
        read().map_err(failure)
    }

    fn delete(&self, owner: &OwnerId, id: &str) -> Result<Option<u32>, StoreFailure> {
        let delete = || -> rusqlite::Result<Option<u32>> {
            let count = self.connection().query_row(
                "SELECT count(*) FROM transactions WHERE import_id = ?1",
                [id],
                |row| row.get(0),
            )?;
            // The transactions and their assignments follow by their foreign
            // keys, and what is freed is overwritten (`secure_delete`).
            let deleted = self.connection().execute(
                "DELETE FROM imports WHERE id = ?1 AND owner_id = ?2",
                [id, owner.as_str()],
            )?;
            Ok((deleted > 0).then_some(count))
        };
        delete().map_err(failure)
    }
}

impl TransactionLookup for UnitOfWork<'_> {
    fn find(
        &self,
        owner: &OwnerId,
        transaction_ids: &[String],
    ) -> Result<Vec<TransactionText>, StoreFailure> {
        let find = || -> rusqlite::Result<Vec<TransactionText>> {
            let mut statement = self.connection().prepare_cached(
                "SELECT description, normalized_description, amount_cents FROM transactions
                 WHERE id = ?1 AND owner_id = ?2",
            )?;
            let mut found = Vec::with_capacity(transaction_ids.len());
            for id in transaction_ids {
                let text = statement
                    .query_row([id, owner.as_str()], |row| {
                        Ok(TransactionText {
                            transaction_id: id.clone(),
                            description: row.get(0)?,
                            normalized_description: row.get(1)?,
                            direction: Money::from_cents(row.get(2)?).direction(),
                        })
                    })
                    .optional()?;
                found.extend(text);
            }
            Ok(found)
        };
        find().map_err(failure)
    }

    fn containing(
        &self,
        owner: &OwnerId,
        normalized_text: &str,
    ) -> Result<Vec<TransactionText>, StoreFailure> {
        self.connection()
            .prepare_cached(
                "SELECT id, description, normalized_description, amount_cents FROM transactions
                 WHERE owner_id = ?1 AND instr(normalized_description, ?2) > 0",
            )
            .and_then(|mut statement| {
                statement
                    .query_map([owner.as_str(), normalized_text], |row| {
                        Ok(TransactionText {
                            transaction_id: row.get(0)?,
                            description: row.get(1)?,
                            normalized_description: row.get(2)?,
                            direction: Money::from_cents(row.get(3)?).direction(),
                        })
                    })?
                    .collect()
            })
            .map_err(failure)
    }
}
