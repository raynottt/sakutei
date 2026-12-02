CREATE TABLE catalog_categories (
    id TEXT PRIMARY KEY NOT NULL CHECK (length(trim(id)) > 0),
    display_name TEXT NOT NULL CHECK (length(trim(display_name)) > 0),
    sort_order INTEGER NOT NULL UNIQUE CHECK (sort_order >= 0)
) STRICT;

CREATE TABLE user_programs (
    id TEXT PRIMARY KEY NOT NULL CHECK (length(trim(id)) > 0),
    name TEXT NOT NULL CHECK (length(trim(name)) BETWEEN 1 AND 64),
    description TEXT NOT NULL CHECK (length(description) <= 180),
    website TEXT NULL CHECK (
        website IS NULL OR (
            length(website) <= 512
            AND website LIKE 'https://%'
        )
    ),
    category_id TEXT NULL REFERENCES catalog_categories(id)
        ON UPDATE RESTRICT ON DELETE RESTRICT,
    sort_order INTEGER NOT NULL UNIQUE CHECK (sort_order >= 0)
) STRICT;

CREATE INDEX user_programs_order_idx ON user_programs(sort_order);
