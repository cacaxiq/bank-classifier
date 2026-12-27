-- The whole approved schema (architecture 4.1) and the read model (4.3).
--
-- Conventions: plural table names; ids are UUID text; money is whole cents;
-- dates are YYYY-MM-DD; instants are UTC ISO 8601; booleans are 0 or 1.
-- STRICT makes the declared types binding, so no fraction of a cent fits.

-- Importing ------------------------------------------------------------------

CREATE TABLE accounts (
    id              TEXT NOT NULL PRIMARY KEY,
    owner_id        TEXT NOT NULL,
    name            TEXT NOT NULL CHECK (name <> ''),
    normalized_name TEXT NOT NULL CHECK (normalized_name <> ''),
    type            TEXT NOT NULL CHECK (type IN ('checking', 'credit_card')),
    created_at      TEXT NOT NULL,
    UNIQUE (owner_id, normalized_name)
) STRICT;

CREATE TABLE column_mappings (
    account_id           TEXT    NOT NULL PRIMARY KEY REFERENCES accounts (id) ON DELETE CASCADE,
    header_row           INTEGER NOT NULL CHECK (header_row >= 1),
    date_column          TEXT    NOT NULL,
    description_column   TEXT    NOT NULL,
    amount_mode          TEXT    NOT NULL CHECK (amount_mode IN ('signed', 'debit_credit')),
    amount_column        TEXT,
    debit_column         TEXT,
    credit_column        TEXT,
    positive_is_spending INTEGER NOT NULL CHECK (positive_is_spending IN (0, 1)),
    updated_at           TEXT    NOT NULL,
    -- One signed column, or a debit and a credit column; never both forms.
    CHECK (CASE amount_mode
        WHEN 'signed' THEN
            amount_column IS NOT NULL AND debit_column IS NULL AND credit_column IS NULL
        ELSE
            amount_column IS NULL AND debit_column IS NOT NULL AND credit_column IS NOT NULL
            AND positive_is_spending = 0
    END)
) STRICT;

CREATE TABLE imports (
    id             TEXT    NOT NULL PRIMARY KEY,
    owner_id       TEXT    NOT NULL,
    account_id     TEXT    NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    file_name      TEXT    NOT NULL,
    imported_at    TEXT    NOT NULL,
    added_count    INTEGER NOT NULL CHECK (added_count >= 0),
    skipped_count  INTEGER NOT NULL CHECK (skipped_count >= 0),
    rejected_count INTEGER NOT NULL CHECK (rejected_count >= 0)
) STRICT;

CREATE INDEX imports_by_account ON imports (account_id);

CREATE TABLE transactions (
    id                     TEXT    NOT NULL PRIMARY KEY,
    owner_id               TEXT    NOT NULL,
    account_id             TEXT    NOT NULL REFERENCES accounts (id) ON DELETE CASCADE,
    import_id              TEXT    NOT NULL REFERENCES imports (id) ON DELETE CASCADE,
    row_number             INTEGER NOT NULL CHECK (row_number >= 1),
    -- IS, not =: a text that is no date gives NULL, which = would let through.
    movement_date          TEXT    NOT NULL CHECK (movement_date IS date(movement_date)),
    description            TEXT    NOT NULL CHECK (description <> ''),
    normalized_description TEXT    NOT NULL,
    amount_cents           INTEGER NOT NULL
) STRICT;

CREATE INDEX transactions_by_owner_account_date
    ON transactions (owner_id, account_id, movement_date);
-- For the two cascades: the index above starts with the owner.
CREATE INDEX transactions_by_account ON transactions (account_id);
CREATE INDEX transactions_by_import ON transactions (import_id);

-- Categorization -------------------------------------------------------------

CREATE TABLE categories (
    id               TEXT    NOT NULL PRIMARY KEY,
    owner_id         TEXT    NOT NULL,
    name             TEXT    NOT NULL CHECK (name <> ''),
    normalized_name  TEXT    NOT NULL CHECK (normalized_name <> ''),
    kind             TEXT    NOT NULL
        CHECK (kind IN ('income', 'spending', 'internal_transfer', 'uncategorized')),
    fixed_commitment INTEGER NOT NULL CHECK (fixed_commitment IN (0, 1)),
    is_system        INTEGER NOT NULL,
    UNIQUE (owner_id, normalized_name),
    CHECK (fixed_commitment = 0 OR kind = 'spending'),
    -- The uncategorized category is the only system category.
    CHECK (is_system = (kind = 'uncategorized'))
) STRICT;

CREATE UNIQUE INDEX categories_one_uncategorized_per_owner
    ON categories (owner_id) WHERE kind = 'uncategorized';

CREATE TABLE rules (
    id              TEXT    NOT NULL PRIMARY KEY,
    owner_id        TEXT    NOT NULL,
    text            TEXT    NOT NULL,
    normalized_text TEXT    NOT NULL CHECK (length(normalized_text) >= 3),
    direction       TEXT    NOT NULL CHECK (direction IN ('in', 'out', 'both')),
    category_id     TEXT    NOT NULL REFERENCES categories (id),
    origin          TEXT    NOT NULL CHECK (origin IN ('starting', 'own')),
    -- The age of the rule: the lowest is the oldest, and the oldest wins.
    sequence        INTEGER NOT NULL CHECK (sequence >= 1),
    created_at      TEXT    NOT NULL,
    UNIQUE (owner_id, sequence)
) STRICT;

CREATE INDEX rules_by_category ON rules (category_id);

CREATE TABLE category_assignments (
    transaction_id TEXT NOT NULL PRIMARY KEY REFERENCES transactions (id) ON DELETE CASCADE,
    category_id    TEXT NOT NULL REFERENCES categories (id),
    source         TEXT NOT NULL CHECK (source IN ('manual', 'rule', 'default')),
    rule_id        TEXT REFERENCES rules (id),
    CHECK ((source = 'rule') = (rule_id IS NOT NULL))
) STRICT;

CREATE INDEX category_assignments_by_category ON category_assignments (category_id);
CREATE INDEX category_assignments_by_rule
    ON category_assignments (rule_id) WHERE rule_id IS NOT NULL;

-- Read model published to Reporting -------------------------------------------

CREATE VIEW categorized_transactions AS
SELECT
    transactions.id                     AS transaction_id,
    transactions.owner_id               AS owner_id,
    transactions.account_id             AS account_id,
    accounts.name                       AS account_name,
    accounts.type                       AS account_type,
    transactions.import_id              AS import_id,
    transactions.movement_date          AS movement_date,
    substr(transactions.movement_date, 1, 7) AS month,
    transactions.description            AS description,
    transactions.normalized_description AS normalized_description,
    transactions.amount_cents           AS amount_cents,
    CASE WHEN transactions.amount_cents < 0 THEN 'out' ELSE 'in' END AS direction,
    categories.id                       AS category_id,
    categories.name                     AS category_name,
    categories.kind                     AS category_kind,
    categories.fixed_commitment         AS fixed_commitment,
    category_assignments.source         AS source
FROM transactions
JOIN accounts ON accounts.id = transactions.account_id
JOIN category_assignments ON category_assignments.transaction_id = transactions.id
JOIN categories ON categories.id = category_assignments.category_id;
