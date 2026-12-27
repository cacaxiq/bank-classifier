use std::collections::HashMap;

use bank_classifier_core::categorization::{
    AssignedTransaction, AssignmentRepository, AssignmentSource, Category, CategoryAssignment,
    CategoryKind, CategoryRepository, CategorySummary, KeptSources, Rule, RuleDirection,
    RuleOrigin, RulePage, RuleRepository, RuleSummary, TransactionText,
};
use bank_classifier_core::ports::StoreFailure;
use bank_classifier_core::shared::{normalize, OwnerId, Page};
use rusqlite::{params, OptionalExtension, Row};

use crate::platform::application::instant_text;
use crate::platform::store::{failure, stored_instant, UnitOfWork};

const INCOME: &str = "income";
const SPENDING: &str = "spending";
const INTERNAL_TRANSFER: &str = "internal_transfer";
const UNCATEGORIZED: &str = "uncategorized";

const IN: &str = "in";
const OUT: &str = "out";
const BOTH: &str = "both";

const STARTING: &str = "starting";
const OWN: &str = "own";

/// What `rule` reads, in its order.
const RULE_COLUMNS: &str = "id, text, direction, category_id, origin, sequence, created_at";

const MANUAL: &str = "manual";
const RULE: &str = "rule";
const DEFAULT: &str = "default";

/// A kind as it is stored, here and in the read model.
pub fn kind_text(kind: CategoryKind) -> &'static str {
    match kind {
        CategoryKind::Income => INCOME,
        CategoryKind::Spending => SPENDING,
        CategoryKind::InternalTransfer => INTERNAL_TRANSFER,
        CategoryKind::Uncategorized => UNCATEGORIZED,
    }
}

/// The schema allows only the four kinds.
pub fn kind_of(text: &str) -> CategoryKind {
    match text {
        INCOME => CategoryKind::Income,
        SPENDING => CategoryKind::Spending,
        INTERNAL_TRANSFER => CategoryKind::InternalTransfer,
        _ => CategoryKind::Uncategorized,
    }
}

impl CategoryRepository for UnitOfWork<'_> {
    fn has_any(&self, owner: &OwnerId) -> Result<bool, StoreFailure> {
        self.connection()
            .query_row(
                "SELECT EXISTS (SELECT 1 FROM categories WHERE owner_id = ?1)",
                [owner.as_str()],
                |row| row.get(0),
            )
            .map_err(failure)
    }

    fn insert(&self, category: &Category) -> Result<(), StoreFailure> {
        self.connection()
            .prepare_cached(
                "INSERT INTO categories
                     (id, owner_id, name, normalized_name, kind, fixed_commitment, is_system)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            )
            .and_then(|mut statement| {
                statement.execute(params![
                    category.id,
                    category.owner.as_str(),
                    category.name,
                    normalize(&category.name),
                    kind_text(category.kind),
                    category.fixed_commitment,
                    category.kind.is_system(),
                ])
            })
            .map(|_| ())
            .map_err(failure)
    }

    fn update(&self, category: &Category) -> Result<(), StoreFailure> {
        self.connection()
            .execute(
                "UPDATE categories
                 SET name = ?1, normalized_name = ?2, kind = ?3, fixed_commitment = ?4
                 WHERE id = ?5 AND owner_id = ?6",
                params![
                    category.name,
                    normalize(&category.name),
                    kind_text(category.kind),
                    category.fixed_commitment,
                    category.id,
                    category.owner.as_str(),
                ],
            )
            .map(|_| ())
            .map_err(failure)
    }

    fn delete(&self, owner: &OwnerId, id: &str) -> Result<(), StoreFailure> {
        self.connection()
            .execute(
                "DELETE FROM categories WHERE id = ?1 AND owner_id = ?2",
                [id, owner.as_str()],
            )
            .map(|_| ())
            .map_err(failure)
    }

    fn find(&self, owner: &OwnerId, id: &str) -> Result<Option<CategorySummary>, StoreFailure> {
        self.connection()
            .query_row(
                &format!("{SELECT_CATEGORIES} AND id = ?2"),
                [owner.as_str(), id],
                category_summary,
            )
            .optional()
            .map_err(failure)
    }

    fn id_of_name(&self, owner: &OwnerId, name: &str) -> Result<Option<String>, StoreFailure> {
        self.connection()
            .query_row(
                "SELECT id FROM categories WHERE owner_id = ?1 AND normalized_name = ?2",
                [owner.as_str(), &normalize(name)],
                |row| row.get(0),
            )
            .optional()
            .map_err(failure)
    }

    fn uncategorized_id(&self, owner: &OwnerId) -> Result<String, StoreFailure> {
        self.connection()
            .query_row(
                "SELECT id FROM categories WHERE owner_id = ?1 AND kind = ?2",
                [owner.as_str(), UNCATEGORIZED],
                |row| row.get(0),
            )
            .map_err(failure)
    }

    fn list(&self, owner: &OwnerId) -> Result<Vec<CategorySummary>, StoreFailure> {
        self.connection()
            .prepare(&format!("{SELECT_CATEGORIES} ORDER BY normalized_name"))
            .and_then(|mut statement| {
                statement
                    .query_map([owner.as_str()], category_summary)?
                    .collect()
            })
            .map_err(failure)
    }

    fn names(&self, owner: &OwnerId) -> Result<HashMap<String, String>, StoreFailure> {
        self.connection()
            .prepare_cached("SELECT id, name FROM categories WHERE owner_id = ?1")
            .and_then(|mut statement| {
                statement
                    .query_map([owner.as_str()], |row| Ok((row.get(0)?, row.get(1)?)))?
                    .collect()
            })
            .map_err(failure)
    }
}

/// What `category_summary` reads, of one owner.
const SELECT_CATEGORIES: &str = "SELECT id, name, kind, fixed_commitment,
         (SELECT count(*) FROM category_assignments WHERE category_id = categories.id),
         (SELECT count(*) FROM rules WHERE owner_id = ?1 AND category_id = categories.id)
     FROM categories
     WHERE owner_id = ?1";

fn category_summary(row: &Row<'_>) -> rusqlite::Result<CategorySummary> {
    Ok(CategorySummary {
        id: row.get(0)?,
        name: row.get(1)?,
        kind: kind_of(row.get_ref(2)?.as_str()?),
        fixed_commitment: row.get(3)?,
        transaction_count: row.get(4)?,
        rule_count: row.get(5)?,
    })
}

impl RuleRepository for UnitOfWork<'_> {
    fn insert(&self, rule: &Rule) -> Result<(), StoreFailure> {
        self.connection()
            .prepare_cached(
                "INSERT INTO rules
                     (id, owner_id, text, normalized_text, direction, category_id, origin,
                      sequence, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            )
            .and_then(|mut statement| {
                statement.execute(params![
                    rule.id,
                    rule.owner.as_str(),
                    rule.text,
                    normalize(&rule.text),
                    direction_text(rule.direction),
                    rule.category_id,
                    match rule.origin {
                        RuleOrigin::Starting => STARTING,
                        RuleOrigin::Own => OWN,
                    },
                    rule.sequence,
                    instant_text(rule.created_at),
                ])
            })
            .map(|_| ())
            .map_err(failure)
    }

    fn update(&self, rule: &Rule) -> Result<(), StoreFailure> {
        self.connection()
            .execute(
                "UPDATE rules SET text = ?1, normalized_text = ?2, direction = ?3, category_id = ?4
                 WHERE id = ?5 AND owner_id = ?6",
                params![
                    rule.text,
                    normalize(&rule.text),
                    direction_text(rule.direction),
                    rule.category_id,
                    rule.id,
                    rule.owner.as_str(),
                ],
            )
            .map(|_| ())
            .map_err(failure)
    }

    fn delete(&self, owner: &OwnerId, id: &str) -> Result<(), StoreFailure> {
        self.connection()
            .execute(
                "DELETE FROM rules WHERE id = ?1 AND owner_id = ?2",
                [id, owner.as_str()],
            )
            .map(|_| ())
            .map_err(failure)
    }

    fn list(&self, owner: &OwnerId) -> Result<Vec<Rule>, StoreFailure> {
        self.connection()
            .prepare(&format!(
                "SELECT {RULE_COLUMNS} FROM rules WHERE owner_id = ?1 ORDER BY sequence"
            ))
            .and_then(|mut statement| {
                statement
                    .query_map([owner.as_str()], |row| rule(owner, row))?
                    .collect()
            })
            .map_err(failure)
    }

    fn move_all(
        &self,
        owner: &OwnerId,
        from_category: &str,
        to_category: &str,
    ) -> Result<u32, StoreFailure> {
        self.connection()
            .execute(
                "UPDATE rules SET category_id = ?3 WHERE category_id = ?2 AND owner_id = ?1",
                [owner.as_str(), from_category, to_category],
            )
            .map_err(failure)
            .and_then(|count| u32::try_from(count).map_err(|_| StoreFailure::Failed))
    }

    fn page(
        &self,
        owner: &OwnerId,
        category_id: Option<&str>,
        page: Page,
    ) -> Result<RulePage, StoreFailure> {
        const MATCHING: &str = "owner_id = ?1 AND (?2 IS NULL OR category_id = ?2)";
        let read = || -> rusqlite::Result<RulePage> {
            let total_count = self.connection().query_row(
                &format!("SELECT count(*) FROM rules WHERE {MATCHING}"),
                params![owner.as_str(), category_id],
                |row| row.get(0),
            )?;
            // Only an assignment with source `rule` names a rule.
            let mut statement = self.connection().prepare(&format!(
                "SELECT {RULE_COLUMNS},
                     (SELECT name FROM categories WHERE id = category_id),
                     (SELECT count(*) FROM category_assignments WHERE rule_id = rules.id)
                 FROM rules WHERE {MATCHING}
                 ORDER BY sequence LIMIT ?3 OFFSET ?4"
            ))?;
            let items = statement
                .query_map(
                    params![owner.as_str(), category_id, page.limit, page.offset],
                    |row| {
                        Ok(RuleSummary {
                            rule: rule(owner, row)?,
                            category_name: row.get(7)?,
                            decided_count: row.get(8)?,
                        })
                    },
                )?
                .collect::<Result<_, _>>()?;
            Ok(RulePage { items, total_count })
        };
        read().map_err(failure)
    }
}

fn direction_text(direction: RuleDirection) -> &'static str {
    match direction {
        RuleDirection::In => IN,
        RuleDirection::Out => OUT,
        RuleDirection::Both => BOTH,
    }
}

/// Reads `RULE_COLUMNS`.
fn rule(owner: &OwnerId, row: &Row<'_>) -> rusqlite::Result<Rule> {
    Ok(Rule {
        id: row.get(0)?,
        owner: owner.clone(),
        text: row.get(1)?,
        // The schema allows only the three directions and the two origins.
        direction: match row.get_ref(2)?.as_str()? {
            IN => RuleDirection::In,
            OUT => RuleDirection::Out,
            _ => RuleDirection::Both,
        },
        category_id: row.get(3)?,
        origin: match row.get_ref(4)?.as_str()? {
            STARTING => RuleOrigin::Starting,
            _ => RuleOrigin::Own,
        },
        sequence: row.get(5)?,
        created_at: stored_instant(row, 6)?,
    })
}

impl AssignmentRepository for UnitOfWork<'_> {
    fn assign_missing(&self, assignments: &[CategoryAssignment]) -> Result<(), StoreFailure> {
        write_assignments(
            self,
            "INSERT INTO category_assignments (transaction_id, category_id, source, rule_id)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (transaction_id) DO NOTHING",
            assignments,
        )
    }

    fn replace(&self, assignments: &[CategoryAssignment]) -> Result<(), StoreFailure> {
        write_assignments(
            self,
            "INSERT INTO category_assignments (transaction_id, category_id, source, rule_id)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (transaction_id) DO UPDATE
             SET category_id = excluded.category_id, source = excluded.source,
                 rule_id = excluded.rule_id",
            assignments,
        )
    }

    fn current(
        &self,
        transactions: Vec<TransactionText>,
    ) -> Result<Vec<AssignedTransaction>, StoreFailure> {
        let read = || -> rusqlite::Result<Vec<AssignedTransaction>> {
            let mut statement = self.connection().prepare_cached(
                "SELECT category_id, source, rule_id FROM category_assignments
                 WHERE transaction_id = ?1",
            )?;
            transactions
                .into_iter()
                .map(|text| {
                    let (category_id, source) =
                        statement.query_row([&text.transaction_id], |row| {
                            // The schema allows only the three sources, and a
                            // rule only with `rule`.
                            let source = match row.get_ref(1)?.as_str()? {
                                MANUAL => AssignmentSource::Manual,
                                RULE => AssignmentSource::Rule {
                                    rule_id: row.get(2)?,
                                },
                                _ => AssignmentSource::Default,
                            };
                            Ok((row.get(0)?, source))
                        })?;
                    Ok(AssignedTransaction {
                        text,
                        category_id,
                        source,
                    })
                })
                .collect()
        };
        read().map_err(failure)
    }

    fn decided_by(&self, rule_id: &str) -> Result<Vec<String>, StoreFailure> {
        self.connection()
            .prepare("SELECT transaction_id FROM category_assignments WHERE rule_id = ?1")
            .and_then(|mut statement| statement.query_map([rule_id], |row| row.get(0))?.collect())
            .map_err(failure)
    }

    fn move_all(
        &self,
        from_category: &str,
        to_category: &str,
        kept: KeptSources,
    ) -> Result<u32, StoreFailure> {
        self.connection()
            .execute(
                "UPDATE category_assignments
                 SET category_id = ?2,
                     source = CASE WHEN ?3 OR (?4 AND source = ?5) THEN source ELSE ?6 END,
                     rule_id = CASE WHEN ?3 THEN rule_id END
                 WHERE category_id = ?1",
                params![
                    from_category,
                    to_category,
                    kept == KeptSources::All,
                    kept == KeptSources::ByHand,
                    MANUAL,
                    DEFAULT
                ],
            )
            .map_err(failure)
            .and_then(|count| u32::try_from(count).map_err(|_| StoreFailure::Failed))
    }
}

fn write_assignments(
    unit: &UnitOfWork<'_>,
    sql: &'static str,
    assignments: &[CategoryAssignment],
) -> Result<(), StoreFailure> {
    let write = || -> rusqlite::Result<()> {
        let mut statement = unit.connection().prepare_cached(sql)?;
        for assignment in assignments {
            let (source, rule_id) = match &assignment.source {
                AssignmentSource::Manual => (MANUAL, None),
                AssignmentSource::Rule { rule_id } => (RULE, Some(rule_id)),
                AssignmentSource::Default => (DEFAULT, None),
            };
            statement.execute(params![
                assignment.transaction_id,
                assignment.category_id,
                source,
                rule_id,
            ])?;
        }
        Ok(())
    };
    write().map_err(failure)
}
