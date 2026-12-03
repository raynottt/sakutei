use std::{
    env, fmt, fs, io,
    path::{Path, PathBuf},
    time::Duration,
};

use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Serialize, de::DeserializeOwned};

use crate::{
    catalog::{
        CatalogEntry, CategoryId,
        validation::{ValidationError, validate_entry},
    },
    library::LibraryEntry,
};

pub(crate) mod catalog;
pub(crate) mod operations;

#[derive(Debug)]
pub enum DatabaseError {
    Io(io::Error),
    Sql(rusqlite::Error),
    Json(serde_json::Error),
    MissingUserDataDirectory,
    UnsupportedSchemaVersion { found: i64, supported: i64 },
    MissingMigration { expected: i64 },
    IntegrityCheckFailed(String),
    LegacyMigration(String),
    CatalogValidation(ValidationError),
    UnknownCategory(String),
    WrongEntryOrigin,
}

impl fmt::Display for DatabaseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "database filesystem error: {error}"),
            Self::Sql(error) => write!(formatter, "SQLite error: {error}"),
            Self::Json(error) => write!(formatter, "preference serialization error: {error}"),
            Self::MissingUserDataDirectory => {
                write!(
                    formatter,
                    "the current user's data directory is unavailable"
                )
            }
            Self::UnsupportedSchemaVersion { found, supported } => write!(
                formatter,
                "database schema version {found} is newer than supported version {supported}"
            ),
            Self::MissingMigration { expected } => {
                write!(formatter, "database migration {expected:04} is missing")
            }
            Self::IntegrityCheckFailed(details) => {
                write!(formatter, "SQLite integrity check failed: {details}")
            }
            Self::LegacyMigration(details) => {
                write!(formatter, "legacy user-program migration failed: {details}")
            }
            Self::CatalogValidation(error) => write!(formatter, "invalid user program: {error}"),
            Self::UnknownCategory(category) => {
                write!(
                    formatter,
                    "database contains unknown catalog category '{category}'"
                )
            }
            Self::WrongEntryOrigin => {
                write!(
                    formatter,
                    "only user-owned entries can be stored as User Programs"
                )
            }
        }
    }
}

impl std::error::Error for DatabaseError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Sql(error) => Some(error),
            Self::Json(error) => Some(error),
            Self::CatalogValidation(error) => Some(error),
            Self::MissingUserDataDirectory
            | Self::UnsupportedSchemaVersion { .. }
            | Self::MissingMigration { .. }
            | Self::IntegrityCheckFailed(_)
            | Self::LegacyMigration(_)
            | Self::UnknownCategory(_)
            | Self::WrongEntryOrigin => None,
        }
    }
}

impl From<io::Error> for DatabaseError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<rusqlite::Error> for DatabaseError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sql(error)
    }
}

impl From<serde_json::Error> for DatabaseError {
    fn from(error: serde_json::Error) -> Self {
        Self::Json(error)
    }
}

pub type DatabaseResult<T> = Result<T, DatabaseError>;

struct Migration {
    version: i64,
    sql: &'static str,
}

const MIGRATIONS: &[Migration] = &[
    Migration {
        version: 1,
        sql: include_str!("migrations/0001_initial.sql"),
    },
    Migration {
        version: 2,
        sql: include_str!("migrations/0002_catalog.sql"),
    },
    Migration {
        version: 3,
        sql: include_str!("migrations/0003_operations.sql"),
    },
];

pub struct Database {
    connection: Connection,
    #[cfg(test)]
    schema_version: i64,
}

impl Database {
    pub fn open_default() -> DatabaseResult<Self> {
        let application_directory = user_data_directory()?;
        fs::create_dir_all(&application_directory)?;
        Self::open(application_directory.join("sakutei.db"))
    }

    pub fn open(path: impl AsRef<Path>) -> DatabaseResult<Self> {
        let path = path.as_ref();

        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }

        let mut connection = Connection::open(path)?;
        connection.busy_timeout(Duration::from_secs(2))?;
        connection.pragma_update(None, "foreign_keys", true)?;

        apply_migrations(&mut connection)?;
        operations::recover_incomplete(&mut connection)?;
        check_integrity(&connection)?;

        Ok(Self {
            connection,
            #[cfg(test)]
            schema_version: latest_schema_version(),
        })
    }

    #[cfg(test)]
    pub fn schema_version(&self) -> i64 {
        self.schema_version
    }

    pub fn get_preference<T>(&self, key: &str) -> DatabaseResult<Option<T>>
    where
        T: DeserializeOwned,
    {
        let stored_value = self
            .connection
            .query_row(
                "SELECT value_json FROM user_preferences WHERE key = ?1",
                [key],
                |row| row.get::<_, String>(0),
            )
            .optional()?;

        stored_value
            .map(|json| serde_json::from_str(&json).map_err(DatabaseError::from))
            .transpose()
    }

    pub fn set_preference<T>(&self, key: &str, value: &T) -> DatabaseResult<()>
    where
        T: Serialize,
    {
        let json = serde_json::to_string(value)?;

        self.connection.execute(
            "
            INSERT INTO user_preferences (key, value_json)
            VALUES (?1, ?2)
            ON CONFLICT(key) DO UPDATE SET
                value_json = excluded.value_json,
                updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
            ",
            params![key, json],
        )?;

        Ok(())
    }
}

fn user_data_directory() -> DatabaseResult<PathBuf> {
    #[cfg(target_os = "windows")]
    {
        let local_app_data = env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .ok_or(DatabaseError::MissingUserDataDirectory)?;
        Ok(local_app_data.join("SAKUTEI"))
    }

    #[cfg(not(target_os = "windows"))]
    {
        let base_directory = env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".local/share")))
            .ok_or(DatabaseError::MissingUserDataDirectory)?;
        Ok(base_directory.join("sakutei"))
    }
}

fn latest_schema_version() -> i64 {
    MIGRATIONS.last().map_or(0, |migration| migration.version)
}

fn apply_migrations(connection: &mut Connection) -> DatabaseResult<()> {
    let current_version =
        connection.pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))?;
    let latest_version = latest_schema_version();

    if current_version > latest_version {
        return Err(DatabaseError::UnsupportedSchemaVersion {
            found: current_version,
            supported: latest_version,
        });
    }

    for (expected_version, migration) in (current_version + 1..).zip(
        MIGRATIONS
            .iter()
            .filter(|migration| migration.version > current_version),
    ) {
        if migration.version != expected_version {
            return Err(DatabaseError::MissingMigration {
                expected: expected_version,
            });
        }
        apply_migration(connection, migration)?;
    }

    let migrated_version =
        connection.pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))?;
    if migrated_version != latest_version {
        return Err(DatabaseError::MissingMigration {
            expected: migrated_version + 1,
        });
    }

    Ok(())
}

fn apply_migration(connection: &mut Connection, migration: &Migration) -> DatabaseResult<()> {
    let transaction = connection.transaction()?;
    transaction.execute_batch(migration.sql)?;

    if migration.version == 2 {
        migrate_catalog_v2(&transaction)?;
    }

    transaction.pragma_update(None, "user_version", migration.version)?;
    transaction.execute(
        "
        UPDATE app_metadata
        SET value = ?1
        WHERE key = 'schema_version'
        ",
        [migration.version.to_string()],
    )?;
    transaction.commit()?;

    Ok(())
}

fn migrate_catalog_v2(transaction: &Transaction<'_>) -> DatabaseResult<()> {
    for category in CategoryId::ALL {
        transaction.execute(
            "
            INSERT INTO catalog_categories (id, display_name, sort_order)
            VALUES (?1, ?2, ?3)
            ",
            params![
                category.as_key(),
                category.display_name(),
                category.sort_order()
            ],
        )?;
    }

    let legacy_json = transaction
        .query_row(
            "SELECT value_json FROM user_preferences WHERE key = 'library_user_entries'",
            [],
            |row| row.get::<_, String>(0),
        )
        .optional()?;

    if let Some(raw_json) = legacy_json {
        let backup_exists = transaction.query_row(
            "
            SELECT EXISTS(
                SELECT 1 FROM user_preferences
                WHERE key = 'library_user_entries_legacy_v1'
            )
            ",
            [],
            |row| row.get::<_, bool>(0),
        )?;
        if backup_exists {
            return Err(DatabaseError::LegacyMigration(
                "the legacy backup key already exists; refusing to overwrite it".to_owned(),
            ));
        }

        let legacy_entries: Vec<LibraryEntry> =
            serde_json::from_str(&raw_json).map_err(|error| {
                DatabaseError::LegacyMigration(format!(
                    "the stored JSON cannot be decoded: {error}"
                ))
            })?;

        let mut seen_ids = std::collections::HashSet::with_capacity(legacy_entries.len());
        for (index, legacy) in legacy_entries.iter().enumerate() {
            let entry = CatalogEntry::user_owned(
                legacy.id.clone(),
                legacy.name.clone(),
                legacy.description.clone(),
                legacy.website.clone(),
                None,
            );
            validate_entry(&entry).map_err(|error| {
                DatabaseError::LegacyMigration(format!("record {}: {error}", index + 1))
            })?;

            if !seen_ids.insert(legacy.id.as_str()) {
                return Err(DatabaseError::LegacyMigration(format!(
                    "record {} duplicates ID '{}'",
                    index + 1,
                    legacy.id
                )));
            }

            let sort_order = i64::try_from(index).map_err(|_| {
                DatabaseError::LegacyMigration("too many legacy program records".to_owned())
            })?;
            transaction.execute(
                "
                INSERT INTO user_programs (
                    id, name, description, website, category_id, sort_order
                )
                VALUES (?1, ?2, ?3, ?4, NULL, ?5)
                ",
                params![
                    legacy.id,
                    legacy.name,
                    legacy.description,
                    legacy.website.as_deref(),
                    sort_order
                ],
            )?;
        }

        // Preserve the exact serialized JSON before removing its active key.
        transaction.execute(
            "
            INSERT INTO user_preferences (key, value_json)
            VALUES ('library_user_entries_legacy_v1', ?1)
            ",
            [&raw_json],
        )?;
        transaction.execute(
            "DELETE FROM user_preferences WHERE key = 'library_user_entries'",
            [],
        )?;
    }

    Ok(())
}

fn check_integrity(connection: &Connection) -> DatabaseResult<()> {
    let mut statement = connection.prepare("PRAGMA quick_check")?;
    let results = statement
        .query_map([], |row| row.get::<_, String>(0))?
        .collect::<Result<Vec<_>, _>>()?;

    if results.len() != 1 || results[0] != "ok" {
        return Err(DatabaseError::IntegrityCheckFailed(results.join("; ")));
    }

    let mut foreign_key_check = connection.prepare("PRAGMA foreign_key_check")?;
    let mut violations = foreign_key_check.query([])?;
    if violations.next()?.is_some() {
        return Err(DatabaseError::IntegrityCheckFailed(
            "foreign-key violations were found".to_owned(),
        ));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    use serde::{Deserialize, Serialize};

    use crate::{
        catalog::{CatalogEntry, CategoryId, EntryOrigin},
        theme::{ThemeId, resolve_theme_preference},
    };

    static NEXT_TEST_DATABASE: AtomicU64 = AtomicU64::new(0);

    struct TestDatabasePath(PathBuf);

    impl TestDatabasePath {
        fn new() -> Self {
            let sequence = NEXT_TEST_DATABASE.fetch_add(1, Ordering::Relaxed);
            let path =
                env::temp_dir().join(format!("sakutei-test-{}-{sequence}.db", std::process::id()));
            Self(path)
        }

        fn as_path(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for TestDatabasePath {
        fn drop(&mut self) {
            for suffix in ["", "-shm", "-wal"] {
                let path = PathBuf::from(format!("{}{}", self.0.display(), suffix));
                let _ = fs::remove_file(path);
            }
        }
    }

    fn create_version_one_database(path: &Path, legacy_json: Option<&str>) -> Connection {
        let connection = Connection::open(path).expect("version-one database should open");
        connection
            .execute_batch(include_str!("migrations/0001_initial.sql"))
            .expect("version-one schema should be created");
        connection
            .pragma_update(None, "user_version", 1_i64)
            .expect("version-one schema should be recorded");
        if let Some(raw_json) = legacy_json {
            connection
                .execute(
                    "INSERT INTO user_preferences (key, value_json) VALUES ('library_user_entries', ?1)",
                    [raw_json],
                )
                .expect("legacy preference should be stored");
        }
        connection
    }

    fn test_entry(id: &str, name: &str) -> CatalogEntry {
        CatalogEntry::user_owned(
            id.to_owned(),
            name.to_owned(),
            "A user-maintained application reference.".to_owned(),
            Some("https://example.com/tool".to_owned()),
            Some(CategoryId::Widgets),
        )
    }

    #[derive(Debug, Deserialize, PartialEq, Serialize)]
    struct ExamplePreference {
        compact_mode: bool,
        selected_count: u32,
    }

    #[test]
    fn fresh_database_applies_both_migrations_and_seeds_categories() {
        let path = TestDatabasePath::new();
        let database = Database::open(path.as_path()).expect("database should initialize");

        assert_eq!(database.schema_version(), 3);
        let table_count = database
            .connection
            .query_row(
                "
                SELECT COUNT(*) FROM sqlite_master
                WHERE type = 'table'
                  AND name IN ('app_metadata', 'user_preferences', 'catalog_categories', 'user_programs')
                ",
                [],
                |row| row.get::<_, i64>(0),
            )
            .expect("schema tables should be queryable");
        assert_eq!(table_count, 4);

        let category_count = database
            .connection
            .query_row("SELECT COUNT(*) FROM catalog_categories", [], |row| {
                row.get::<_, i64>(0)
            })
            .expect("category table should be queryable");
        assert_eq!(category_count, CategoryId::ALL.len() as i64);
        assert!(database.catalog().list_user_programs().unwrap().is_empty());
    }

    #[test]
    fn repeated_initialization_does_not_reapply_migrations_or_duplicate_categories() {
        let path = TestDatabasePath::new();
        {
            let database = Database::open(path.as_path()).expect("first open should succeed");
            assert_eq!(database.schema_version(), 3);
        }

        let database = Database::open(path.as_path()).expect("second open should succeed");
        let version = database
            .connection
            .pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))
            .expect("schema version should be readable");
        let category_count = database
            .connection
            .query_row("SELECT COUNT(*) FROM catalog_categories", [], |row| {
                row.get::<_, i64>(0)
            })
            .expect("category count should be readable");

        assert_eq!(version, 3);
        assert_eq!(category_count, 7);
    }

    #[test]
    fn application_preferences_survive_the_catalog_migration_and_reopening() {
        let path = TestDatabasePath::new();
        let expected = ExamplePreference {
            compact_mode: true,
            selected_count: 3,
        };
        {
            let connection = create_version_one_database(path.as_path(), None);
            connection
                .execute(
                    "INSERT INTO user_preferences (key, value_json) VALUES ('example', ?1)",
                    [r#"{"compact_mode":true,"selected_count":3}"#],
                )
                .expect("unrelated preference should be stored");
        }

        let database = Database::open(path.as_path()).expect("version-one database should migrate");
        let actual = database
            .get_preference::<ExamplePreference>("example")
            .expect("preference should be read");
        assert_eq!(actual, Some(expected));
        assert_eq!(database.schema_version(), 3);
    }

    #[test]
    fn theme_preferences_restore_stable_theme_ids_after_reopening() {
        let path = TestDatabasePath::new();
        {
            let database = Database::open(path.as_path()).expect("database should initialize");
            let selected_theme = ThemeId::Kohaku.storage_key();
            database
                .set_preference("theme", &selected_theme)
                .expect("theme preference should be saved");
        }

        let database = Database::open(path.as_path()).expect("database should reopen");
        let stored_theme = database
            .get_preference::<String>("theme")
            .expect("theme preference should be readable");

        assert_eq!(stored_theme.as_deref(), Some("kohaku"));
        assert_eq!(
            resolve_theme_preference(stored_theme.as_deref()).id,
            ThemeId::Kohaku
        );
    }

    #[test]
    fn version_one_database_without_legacy_key_migrates_with_empty_program_table() {
        let path = TestDatabasePath::new();
        drop(create_version_one_database(path.as_path(), None));

        let database = Database::open(path.as_path()).expect("database should migrate");
        assert!(database.catalog().list_user_programs().unwrap().is_empty());
        assert_eq!(database.schema_version(), 3);
        let legacy_key_count = database
            .connection
            .query_row(
                "SELECT COUNT(*) FROM user_preferences WHERE key = 'library_user_entries'",
                [],
                |row| row.get::<_, i64>(0),
            )
            .unwrap();
        assert_eq!(legacy_key_count, 0);
    }

    #[test]
    fn empty_legacy_array_is_preserved_as_an_exact_backup() {
        let path = TestDatabasePath::new();
        let raw = "[]";
        drop(create_version_one_database(path.as_path(), Some(raw)));

        let database = Database::open(path.as_path()).expect("empty library should migrate");
        assert!(database.catalog().list_user_programs().unwrap().is_empty());
        let backup = database
            .connection
            .query_row(
                "SELECT value_json FROM user_preferences WHERE key = 'library_user_entries_legacy_v1'",
                [],
                |row| row.get::<_, String>(0),
            )
            .unwrap();
        assert_eq!(backup, raw);
        let old_key_exists = database
            .connection
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM user_preferences WHERE key = 'library_user_entries')",
                [],
                |row| row.get::<_, bool>(0),
            )
            .unwrap();
        assert!(!old_key_exists);
    }

    #[test]
    fn multiple_legacy_records_keep_ids_descriptions_websites_and_order() {
        let path = TestDatabasePath::new();
        let raw = r#"[{"id":"user-first","name":"First Tool","description":"The first description.","website":"https://first.example"},{"id":"user-second","name":"Second Tool","description":"The second description."}]"#;
        drop(create_version_one_database(path.as_path(), Some(raw)));

        let database = Database::open(path.as_path()).expect("legacy records should migrate");
        let entries = database.catalog().list_user_programs().unwrap();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].id, "user-first");
        assert_eq!(entries[0].description, "The first description.");
        assert_eq!(entries[0].website.as_deref(), Some("https://first.example"));
        assert_eq!(entries[1].id, "user-second");
        assert_eq!(entries[1].description, "The second description.");
        assert_eq!(entries[1].website, None);

        let backup = database
            .connection
            .query_row(
                "SELECT value_json FROM user_preferences WHERE key = 'library_user_entries_legacy_v1'",
                [],
                |row| row.get::<_, String>(0),
            )
            .unwrap();
        assert_eq!(backup, raw);
        assert_eq!(
            database
                .get_preference::<Vec<LibraryEntry>>("library_user_entries")
                .unwrap(),
            None
        );
    }

    #[test]
    fn malformed_legacy_json_rolls_back_schema_version_and_preserves_original_value() {
        let path = TestDatabasePath::new();
        let connection = create_version_one_database(path.as_path(), None);
        connection
            .pragma_update(None, "ignore_check_constraints", true)
            .unwrap();
        connection
            .execute(
                "INSERT INTO user_preferences (key, value_json) VALUES ('library_user_entries', 'not-json')",
                [],
            )
            .unwrap();
        drop(connection);

        assert!(matches!(
            Database::open(path.as_path()),
            Err(DatabaseError::LegacyMigration(_))
        ));
        let connection = Connection::open(path.as_path()).unwrap();
        let version = connection
            .pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))
            .unwrap();
        let raw = connection
            .query_row(
                "SELECT value_json FROM user_preferences WHERE key = 'library_user_entries'",
                [],
                |row| row.get::<_, String>(0),
            )
            .unwrap();
        let table_exists = connection
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'user_programs')",
                [],
                |row| row.get::<_, bool>(0),
            )
            .unwrap();

        assert_eq!(version, 1);
        assert_eq!(raw, "not-json");
        assert!(!table_exists);
    }

    #[test]
    fn duplicate_legacy_ids_abort_the_entire_migration() {
        let path = TestDatabasePath::new();
        let raw = r#"[{"id":"user-duplicate","name":"One","description":"A"},{"id":"user-duplicate","name":"Two","description":"B"}]"#;
        drop(create_version_one_database(path.as_path(), Some(raw)));

        assert!(matches!(
            Database::open(path.as_path()),
            Err(DatabaseError::LegacyMigration(_))
        ));
        let connection = Connection::open(path.as_path()).unwrap();
        let version = connection
            .pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))
            .unwrap();
        let preserved = connection
            .query_row(
                "SELECT value_json FROM user_preferences WHERE key = 'library_user_entries'",
                [],
                |row| row.get::<_, String>(0),
            )
            .unwrap();
        assert_eq!(version, 1);
        assert_eq!(preserved, raw);
    }

    #[test]
    fn invalid_legacy_fields_abort_without_discarding_source_data() {
        let path = TestDatabasePath::new();
        let raw = r#"[{"id":"user-invalid","name":"   ","description":"Invalid"}]"#;
        drop(create_version_one_database(path.as_path(), Some(raw)));

        assert!(matches!(
            Database::open(path.as_path()),
            Err(DatabaseError::LegacyMigration(_))
        ));
        let connection = Connection::open(path.as_path()).unwrap();
        let version = connection
            .pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))
            .unwrap();
        assert_eq!(version, 1);
        assert_eq!(
            connection
                .query_row(
                    "SELECT value_json FROM user_preferences WHERE key = 'library_user_entries'",
                    [],
                    |row| row.get::<_, String>(0),
                )
                .unwrap(),
            raw
        );
    }

    #[test]
    fn version_two_database_migrates_journal_without_changing_user_preferences_or_programs() {
        let path = TestDatabasePath::new();
        let original_program = CatalogEntry::user_owned(
            "user-kept".to_owned(),
            "Preserved Program".to_owned(),
            "A user-maintained application reference.".to_owned(),
            Some("https://example.com/tool".to_owned()),
            None,
        );
        let preference = ExamplePreference {
            compact_mode: true,
            selected_count: 7,
        };
        {
            let connection = create_version_one_database(path.as_path(), None);
            connection
                .execute_batch(include_str!("migrations/0002_catalog.sql"))
                .expect("version-two catalog schema should be created");
            connection
                .execute(
                    "INSERT INTO user_programs (id, name, description, website, category_id, sort_order)
                     VALUES (?1, ?2, ?3, ?4, NULL, 0)",
                    rusqlite::params![
                        original_program.id,
                        original_program.name,
                        original_program.description,
                        original_program.website
                    ],
                )
                .expect("existing User Program should be stored");
            connection
                .execute(
                    "INSERT INTO user_preferences (key, value_json) VALUES ('stage08-preservation', ?1)",
                    [r#"{"compact_mode":true,"selected_count":7}"#],
                )
                .expect("existing preference should be stored");
            connection
                .pragma_update(None, "user_version", 2_i64)
                .expect("version-two schema should be recorded");
            connection
                .execute(
                    "UPDATE app_metadata SET value = '2' WHERE key = 'schema_version'",
                    [],
                )
                .expect("version metadata should be updated");
        }

        let database = Database::open(path.as_path())
            .expect("version-two database should migrate to the operation journal");
        assert_eq!(database.schema_version(), 3);
        assert_eq!(
            database
                .get_preference::<ExamplePreference>("stage08-preservation")
                .expect("preference should remain readable"),
            Some(preference)
        );
        let programs = database
            .catalog()
            .list_user_programs()
            .expect("User Programs should remain readable");
        assert_eq!(programs, vec![original_program]);
    }

    #[test]
    fn repository_supports_insert_list_get_delete_and_restart() {
        let path = TestDatabasePath::new();
        let first = test_entry("user-first", "First Tool");
        let second = test_entry("user-second", "Second Tool");

        {
            let database = Database::open(path.as_path()).unwrap();
            database.catalog().add_user_program(&first).unwrap();
            database.catalog().add_user_program(&second).unwrap();
            assert_eq!(
                database.catalog().get_user_program("user-first").unwrap(),
                Some(first.clone())
            );
            assert!(database.catalog().add_user_program(&first).is_err());
        }

        {
            let database = Database::open(path.as_path()).unwrap();
            let listed = database.catalog().list_user_programs().unwrap();
            assert_eq!(listed, vec![first.clone(), second.clone()]);
            assert_eq!(
                database.catalog().get_user_program("user-first").unwrap(),
                Some(first.clone())
            );
            assert!(
                database
                    .catalog()
                    .remove_user_program("user-first")
                    .unwrap()
            );
            assert!(
                !database
                    .catalog()
                    .remove_user_program("user-first")
                    .unwrap()
            );
        }

        let database = Database::open(path.as_path()).unwrap();
        assert_eq!(
            database.catalog().list_user_programs().unwrap(),
            vec![second]
        );
    }

    #[test]
    fn catalog_selection_preference_survives_database_reopening() {
        use crate::catalog::selection::CatalogSelectionKey;

        let path = TestDatabasePath::new();
        let entry = test_entry("user-selected", "Selected Tool");
        let expected = vec![CatalogSelectionKey::new(
            entry.id.clone(),
            EntryOrigin::UserOwned,
        )];
        {
            let database = Database::open(path.as_path()).unwrap();
            database.catalog().add_user_program(&entry).unwrap();
            database
                .set_preference("catalog_selection_v1", &expected)
                .unwrap();
        }

        let database = Database::open(path.as_path()).unwrap();
        assert_eq!(
            database
                .get_preference::<Vec<CatalogSelectionKey>>("catalog_selection_v1")
                .unwrap(),
            Some(expected)
        );
    }

    #[test]
    fn deleting_a_user_program_and_selection_is_atomic_on_preference_write_failure() {
        use crate::catalog::selection::CatalogSelectionKey;

        let path = TestDatabasePath::new();
        let database = Database::open(path.as_path()).unwrap();
        let entry = test_entry("user-atomic", "Atomic Tool");
        database.catalog().add_user_program(&entry).unwrap();
        let stored = vec![CatalogSelectionKey::new(
            entry.id.clone(),
            EntryOrigin::UserOwned,
        )];
        database
            .set_preference("catalog_selection_v1", &stored)
            .unwrap();
        database
            .connection
            .execute_batch(
                "
                CREATE TRIGGER reject_catalog_selection
                BEFORE UPDATE ON user_preferences
                WHEN OLD.key = 'catalog_selection_v1'
                BEGIN
                    SELECT RAISE(ABORT, 'simulated selection preference failure');
                END;
                ",
            )
            .unwrap();

        let result = database
            .catalog()
            .remove_user_program_and_update_preference(
                &entry.id,
                "catalog_selection_v1",
                &Vec::<CatalogSelectionKey>::new(),
            );
        assert!(result.is_err());

        assert_eq!(
            database.catalog().get_user_program(&entry.id).unwrap(),
            Some(entry)
        );
        assert_eq!(
            database
                .get_preference::<Vec<CatalogSelectionKey>>("catalog_selection_v1")
                .unwrap(),
            Some(stored)
        );
    }

    #[test]
    fn deleting_a_user_program_and_selection_commits_together() {
        use crate::catalog::selection::CatalogSelectionKey;

        let path = TestDatabasePath::new();
        let database = Database::open(path.as_path()).unwrap();
        let entry = test_entry("user-atomic-ok", "Atomic Tool");
        database.catalog().add_user_program(&entry).unwrap();
        let selection = vec![CatalogSelectionKey::new(
            entry.id.clone(),
            EntryOrigin::UserOwned,
        )];
        database
            .set_preference("catalog_selection_v1", &selection)
            .unwrap();

        assert!(
            database
                .catalog()
                .remove_user_program_and_update_preference(
                    &entry.id,
                    "catalog_selection_v1",
                    &Vec::<CatalogSelectionKey>::new(),
                )
                .unwrap()
        );
        assert_eq!(
            database.catalog().get_user_program(&entry.id).unwrap(),
            None
        );
        assert_eq!(
            database
                .get_preference::<Vec<CatalogSelectionKey>>("catalog_selection_v1")
                .unwrap(),
            Some(Vec::new())
        );
    }

    #[test]
    fn repository_rejects_bundled_origin_and_invalid_fields() {
        let path = TestDatabasePath::new();
        let database = Database::open(path.as_path()).unwrap();
        let mut bundled = test_entry("shared-id", "Curated Tool");
        bundled.origin = EntryOrigin::BundledSuggested;
        assert!(matches!(
            database.catalog().add_user_program(&bundled),
            Err(DatabaseError::WrongEntryOrigin)
        ));

        let invalid = CatalogEntry::user_owned(
            "user-invalid".to_owned(),
            "Invalid Website".to_owned(),
            String::new(),
            Some("http://example.com".to_owned()),
            None,
        );
        assert!(matches!(
            database.catalog().add_user_program(&invalid),
            Err(DatabaseError::CatalogValidation(
                ValidationError::InvalidWebsite
            ))
        ));
    }

    #[test]
    fn category_foreign_key_is_enforced_for_every_open_connection() {
        let path = TestDatabasePath::new();
        let database = Database::open(path.as_path()).unwrap();
        let foreign_keys = database
            .connection
            .pragma_query_value(None, "foreign_keys", |row| row.get::<_, i64>(0))
            .unwrap();
        assert_eq!(foreign_keys, 1);

        let result = database.connection.execute(
            "
            INSERT INTO user_programs (id, name, description, category_id, sort_order)
            VALUES ('user-bad-category', 'Invalid Category', '', 'not-approved', 0)
            ",
            [],
        );
        assert!(result.is_err());
    }

    #[test]
    fn newer_schema_versions_are_rejected() {
        let path = TestDatabasePath::new();
        let connection = Connection::open(path.as_path()).expect("file should open");
        connection
            .pragma_update(None, "user_version", 99_i64)
            .expect("test schema version should be set");
        drop(connection);

        assert!(matches!(
            Database::open(path.as_path()),
            Err(DatabaseError::UnsupportedSchemaVersion {
                found: 99,
                supported: 3
            })
        ));
    }

    #[test]
    fn invalid_database_files_are_rejected() {
        let path = TestDatabasePath::new();
        fs::write(path.as_path(), b"not a SQLite database")
            .expect("invalid fixture should be written");
        assert!(Database::open(path.as_path()).is_err());
    }

    #[test]
    fn failed_migrations_roll_back_schema_and_version() {
        let mut connection = Connection::open_in_memory().expect("memory database should open");
        let invalid_migration = Migration {
            version: 1,
            sql: "
                CREATE TABLE should_be_rolled_back (value TEXT NOT NULL);
                THIS IS NOT VALID SQL;
            ",
        };

        assert!(apply_migration(&mut connection, &invalid_migration).is_err());

        let version = connection
            .pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))
            .expect("schema version should remain readable");
        let table_count = connection
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'should_be_rolled_back'",
                [],
                |row| row.get::<_, i64>(0),
            )
            .expect("schema should remain queryable");

        assert_eq!(version, 0);
        assert_eq!(table_count, 0);
    }
}
