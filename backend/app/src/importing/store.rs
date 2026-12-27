use std::collections::HashMap;
use std::ops::RangeInclusive;

use bank_classifier_core::categorization::{TransactionLookup, TransactionText};
use bank_classifier_core::datacontrol::PurgeAccounts;
use bank_classifier_core::importing::{
    Account, AccountName, AccountReading, AccountRepository, AccountSummary, AccountType,
    AmountColumns, ColumnMapping, ColumnNameSource, HeldByImport, Import, ImportPage,
    ImportRepository, MovementKey, StoredImport, Transaction,
};
use bank_classifier_core::ports::StoreFailure;
use bank_classifier_core::shared::{Money, OwnerId, Page};
use rusqlite::{params, OptionalExtension, Row};
use time::{Date, OffsetDateTime};

use super::column_names::EmbeddedColumnNames;
use crate::platform::application::{date_text, instant_text};
use crate::platform::store::{failure, stored_date, stored_instant, UnitOfWork};

const CHECKING: &str = "checking";
const CREDIT_CARD: &str = "credit_card";

/// The schema allows only the two types.
fn account_type(row: &Row<'_>, index: usize) -> rusqlite::Result<AccountType> {
    Ok(match row.get_ref(index)?.as_str()? {
        CREDIT_CARD => AccountType::CreditCard,
        _ => AccountType::Checking,
    })
}

/// The columns from `index` on: header row, date, description, amount, debit,
/// credit and sign; nothing when the account has no mapping. The schema has
/// either the amount or the other two.
fn column_mapping(row: &Row<'_>, index: usize) -> rusqlite::Result<Option<ColumnMapping>> {
    let Some(header_row) = row.get(index)? else {
        return Ok(None);
    };
    Ok(Some(ColumnMapping {
        header_row,
        date_column: row.get(index + 1)?,
        description_column: row.get(index + 2)?,
        amount: match row.get(index + 3)? {
            Some(amount) => AmountColumns::Signed(amount),
            None => AmountColumns::DebitCredit {
                debit: row.get(index + 4)?,
                credit: row.get(index + 5)?,
            },
        },
        positive_is_spending: Some(row.get(index + 6)?),
    }))
}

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

    fn find_reading(
        &self,
        owner: &OwnerId,
        id: &str,
    ) -> Result<Option<AccountReading>, StoreFailure> {
        self.connection()
            .query_row(
                "SELECT header_row, date_column, description_column, amount_column,
                     debit_column, credit_column, positive_is_spending, type
                 FROM accounts LEFT JOIN column_mappings ON account_id = id
                 WHERE owner_id = ?1 AND id = ?2",
                params![owner.as_str(), id],
                |row| {
                    Ok(AccountReading {
                        account_type: account_type(row, 7)?,
                        mapping: column_mapping(row, 0)?,
                    })
                },
            )
            .optional()
            .map_err(failure)
    }

    fn remember_mapping(
        &self,
        owner: &OwnerId,
        account_id: &str,
        mapping: &ColumnMapping,
        now: OffsetDateTime,
    ) -> Result<(), StoreFailure> {
        let (amount, debit, credit) = match &mapping.amount {
            AmountColumns::Signed(amount) => (Some(amount), None, None),
            AmountColumns::DebitCredit { debit, credit } => (None, Some(debit), Some(credit)),
        };
        self.connection()
            .execute(
                "INSERT INTO column_mappings
                     (account_id, header_row, date_column, description_column, amount_mode,
                      amount_column, debit_column, credit_column, positive_is_spending,
                      updated_at)
                 SELECT id, ?3, ?4, ?5,
                     CASE WHEN ?6 IS NULL THEN 'debit_credit' ELSE 'signed' END,
                     ?6, ?7, ?8, ?9, ?10
                 FROM accounts WHERE owner_id = ?1 AND id = ?2
                 ON CONFLICT (account_id) DO UPDATE SET
                     updated_at = CASE
                         WHEN date_column = excluded.date_column
                             AND description_column = excluded.description_column
                             AND amount_column IS excluded.amount_column
                             AND debit_column IS excluded.debit_column
                             AND credit_column IS excluded.credit_column
                             AND positive_is_spending = excluded.positive_is_spending
                         THEN updated_at ELSE excluded.updated_at END,
                     header_row = excluded.header_row,
                     date_column = excluded.date_column,
                     description_column = excluded.description_column,
                     amount_mode = excluded.amount_mode,
                     amount_column = excluded.amount_column,
                     debit_column = excluded.debit_column,
                     credit_column = excluded.credit_column,
                     positive_is_spending = excluded.positive_is_spending",
                params![
                    owner.as_str(),
                    account_id,
                    mapping.header_row,
                    mapping.date_column,
                    mapping.description_column,
                    amount,
                    debit,
                    credit,
                    mapping.positive_is_spending,
                    instant_text(now),
                ],
            )
            .map(|_| ())
            .map_err(failure)
    }

    fn forget_mapping(&self, owner: &OwnerId, account_id: &str) -> Result<(), StoreFailure> {
        self.connection()
            .execute(
                "DELETE FROM column_mappings WHERE account_id =
                     (SELECT id FROM accounts WHERE owner_id = ?1 AND id = ?2)",
                [owner.as_str(), account_id],
            )
            .map(|_| ())
            .map_err(failure)
    }

    fn delete(&self, owner: &OwnerId, id: &str) -> Result<Option<u32>, StoreFailure> {
        if AccountRepository::find_name(self, owner, id)?.is_none() {
            return Ok(None);
        }
        self.remove_copy_before_migration()?;
        let delete = || -> rusqlite::Result<u32> {
            let count = self.connection().query_row(
                "SELECT count(*) FROM transactions WHERE account_id = ?1",
                [id],
                |row| row.get(0),
            )?;
            // The rest follows by its foreign keys, and what is freed is
            // overwritten (`secure_delete`).
            self.connection().execute(
                "DELETE FROM accounts WHERE id = ?1 AND owner_id = ?2",
                [id, owner.as_str()],
            )?;
            Ok(count)
        };
        delete().map(Some).map_err(failure)
    }

    fn forget_unused_mappings(&self, owner: &OwnerId) -> Result<(), StoreFailure> {
        // `updated_at` is the instant of the import that brought the mapping,
        // and every later one was read with it.
        self.connection()
            .execute(
                "DELETE FROM column_mappings
                 WHERE account_id IN (SELECT id FROM accounts WHERE owner_id = ?1)
                     AND NOT EXISTS (
                         SELECT 1 FROM imports
                         WHERE imports.account_id = column_mappings.account_id
                             AND imported_at >= updated_at
                     )",
                [owner.as_str()],
            )
            .map(|_| ())
            .map_err(failure)
    }

    fn list(&self, owner: &OwnerId) -> Result<Vec<AccountSummary>, StoreFailure> {
        let names = EmbeddedColumnNames.column_names();
        self.connection()
            .prepare(
                "SELECT id, name, type,
                     (SELECT count(*) FROM transactions
                      WHERE owner_id = ?1 AND account_id = accounts.id),
                     header_row, date_column, description_column, amount_column,
                     debit_column, credit_column, positive_is_spending,
                     (SELECT min(movement_date) FROM transactions
                      WHERE owner_id = ?1 AND account_id = accounts.id),
                     (SELECT max(movement_date) FROM transactions
                      WHERE owner_id = ?1 AND account_id = accounts.id)
                 FROM accounts LEFT JOIN column_mappings ON account_id = id
                 WHERE owner_id = ?1
                 ORDER BY normalized_name",
            )
            .and_then(|mut statement| {
                statement
                    .query_map([owner.as_str()], |row| {
                        let first: Option<String> = row.get(11)?;
                        let movement_dates = match first {
                            Some(_) => Some((stored_date(row, 11)?, stored_date(row, 12)?)),
                            None => None,
                        };
                        Ok(AccountSummary {
                            movement_dates,
                            id: row.get(0)?,
                            name: row.get(1)?,
                            account_type: account_type(row, 2)?,
                            transaction_count: row.get(3)?,
                            has_mapping: column_mapping(row, 4)?
                                .is_some_and(|mapping| mapping.has_only_real_names(&names)),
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

    fn held_by_import(
        &self,
        owner: &OwnerId,
        account_id: &str,
        dates: RangeInclusive<Date>,
    ) -> Result<Vec<HeldByImport>, StoreFailure> {
        let read = || -> rusqlite::Result<Vec<HeldByImport>> {
            let (first, last) = (date_text(*dates.start()), date_text(*dates.end()));
            let mut statement = self.connection().prepare(
                "SELECT import_id, file_name, imported_at, movement_date, amount_cents,
                     description, count(*)
                 FROM transactions JOIN imports ON imports.id = import_id
                 WHERE transactions.owner_id = ?1 AND transactions.account_id = ?2
                     AND movement_date BETWEEN ?3 AND ?4
                 GROUP BY import_id, movement_date, amount_cents, description
                 ORDER BY imported_at DESC, imports.rowid DESC",
            )?;
            let mut rows = statement.query([owner.as_str(), account_id, &first, &last])?;
            let mut found: Vec<HeldByImport> = Vec::new();
            while let Some(row) = rows.next()? {
                let import_id: String = row.get(0)?;
                if found.last().is_none_or(|last| last.import_id != import_id) {
                    found.push(HeldByImport {
                        import_id,
                        file_name: row.get(1)?,
                        imported_at: stored_instant(row, 2)?,
                        held: HashMap::new(),
                    });
                }
                let key = MovementKey {
                    movement_date: stored_date(row, 3)?,
                    amount: Money::from_cents(row.get(4)?),
                    description: row.get(5)?,
                };
                if let Some(import) = found.last_mut() {
                    import.held.insert(key, row.get(6)?);
                }
            }
            Ok(found)
        };
        read().map_err(failure)
    }

    fn last_instant(
        &self,
        owner: &OwnerId,
        account_id: &str,
    ) -> Result<Option<OffsetDateTime>, StoreFailure> {
        self.connection()
            .query_row(
                "SELECT imported_at FROM imports WHERE owner_id = ?1 AND account_id = ?2
                 ORDER BY imported_at DESC LIMIT 1",
                [owner.as_str(), account_id],
                |row| stored_instant(row, 0),
            )
            .optional()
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
        let exists: bool = self
            .connection()
            .query_row(
                "SELECT EXISTS (SELECT 1 FROM imports WHERE id = ?1 AND owner_id = ?2)",
                [id, owner.as_str()],
                |row| row.get(0),
            )
            .map_err(failure)?;
        if !exists {
            return Ok(None);
        }
        self.remove_copy_before_migration()?;
        let delete = || -> rusqlite::Result<u32> {
            let count = self.connection().query_row(
                "SELECT count(*) FROM transactions WHERE import_id = ?1",
                [id],
                |row| row.get(0),
            )?;
            // The transactions and their assignments follow by their foreign
            // keys, and what is freed is overwritten (`secure_delete`).
            self.connection().execute(
                "DELETE FROM imports WHERE id = ?1 AND owner_id = ?2",
                [id, owner.as_str()],
            )?;
            Ok(count)
        };
        delete().map(Some).map_err(failure)
    }
}

impl PurgeAccounts for UnitOfWork<'_> {
    fn purge(&self, owner: &OwnerId) -> Result<u32, StoreFailure> {
        self.remove_copy_before_migration()?;
        let purge = || -> rusqlite::Result<u32> {
            let count = self.connection().query_row(
                "SELECT count(*) FROM transactions WHERE owner_id = ?1",
                [owner.as_str()],
                |row| row.get(0),
            )?;
            // The rest follows by its foreign keys.
            self.connection()
                .execute("DELETE FROM accounts WHERE owner_id = ?1", [owner.as_str()])?;
            Ok(count)
        };
        purge().map_err(failure)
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
