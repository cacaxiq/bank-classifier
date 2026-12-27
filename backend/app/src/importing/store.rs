use bank_classifier_core::importing::{
    Account, AccountName, AccountRepository, AccountSummary, AccountType, Import, ImportRepository,
    Transaction,
};
use bank_classifier_core::ports::StoreFailure;
use bank_classifier_core::shared::OwnerId;
use rusqlite::{params, OptionalExtension};

use crate::platform::application::{date_text, instant_text};
use crate::platform::store::{failure, UnitOfWork};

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
}
