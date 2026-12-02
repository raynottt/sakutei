use std::{
    env, fmt, fs, io,
    path::{Path, PathBuf},
    time::Duration,
};

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Serialize, de::DeserializeOwned};

#[derive(Debug)]
pub enum DatabaseError {
    Io(io::Error),
    Sql(rusqlite::Error),
    Json(serde_json::Error),
    MissingUserDataDirectory,
    UnsupportedSchemaVersion { found: i64, supported: i64 },
    MissingMigration { expected: i64 },
    IntegrityCheckFailed(String),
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
        }
    }
}

impl std::error::Error for DatabaseError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Sql(error) => Some(error),
            Self::Json(error) => Some(error),
            Self::MissingUserDataDirectory
            | Self::UnsupportedSchemaVersion { .. }
            | Self::MissingMigration { .. }
            | Self::IntegrityCheckFailed(_) => None,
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

const MIGRATIONS: &[Migration] = &[Migration {
    version: 1,
    sql: include_str!("migrations/0001_initial.sql"),
}];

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

pub fn user_config_directory() -> DatabaseResult<PathBuf> {
    user_data_directory()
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
    transaction.pragma_update(None, "user_version", migration.version)?;
    transaction.commit()?;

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

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};

    use serde::{Deserialize, Serialize};

    use crate::theme::{ThemeId, resolve_theme_preference};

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

    #[derive(Debug, Deserialize, PartialEq, Serialize)]
    struct ExamplePreference {
        compact_mode: bool,
        selected_count: u32,
    }

    #[test]
    fn fresh_database_applies_initial_migration() {
        let path = TestDatabasePath::new();
        let database = Database::open(path.as_path()).expect("database should initialize");

        assert_eq!(database.schema_version(), 1);

        let table_count = database
            .connection
            .query_row(
                "
                SELECT COUNT(*)
                FROM sqlite_master
                WHERE type = 'table'
                  AND name IN ('app_metadata', 'user_preferences')
                ",
                [],
                |row| row.get::<_, i64>(0),
            )
            .expect("schema tables should be queryable");

        assert_eq!(table_count, 2);
    }

    #[test]
    fn repeated_initialization_does_not_reapply_migrations() {
        let path = TestDatabasePath::new();

        {
            let database = Database::open(path.as_path()).expect("first open should succeed");
            assert_eq!(database.schema_version(), 1);
        }

        let database = Database::open(path.as_path()).expect("second open should succeed");
        let version = database
            .connection
            .pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))
            .expect("schema version should be readable");

        assert_eq!(version, 1);
    }

    #[test]
    fn preferences_survive_database_reopening() {
        let path = TestDatabasePath::new();
        let expected = ExamplePreference {
            compact_mode: true,
            selected_count: 3,
        };

        {
            let database = Database::open(path.as_path()).expect("database should initialize");
            database
                .set_preference("example", &expected)
                .expect("preference should be saved");
        }

        let database = Database::open(path.as_path()).expect("database should reopen");
        let actual = database
            .get_preference::<ExamplePreference>("example")
            .expect("preference should be read");

        assert_eq!(actual, Some(expected));
    }

    #[test]
    fn theme_preferences_restore_stable_theme_ids_after_database_reopening() {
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
    fn newer_schema_versions_are_rejected() {
        let path = TestDatabasePath::new();
        let connection = Connection::open(path.as_path()).expect("file should open");
        connection
            .pragma_update(None, "user_version", 99_i64)
            .expect("test schema version should be set");
        drop(connection);

        let result = Database::open(path.as_path());

        assert!(matches!(
            result,
            Err(DatabaseError::UnsupportedSchemaVersion {
                found: 99,
                supported: 1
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
                "
                SELECT COUNT(*)
                FROM sqlite_master
                WHERE type = 'table' AND name = 'should_be_rolled_back'
                ",
                [],
                |row| row.get::<_, i64>(0),
            )
            .expect("schema should remain queryable");

        assert_eq!(version, 0);
        assert_eq!(table_count, 0);
    }

    #[test]
    fn user_program_preference_survives_reopen_and_removal() {
        use crate::library::LibraryEntry;

        let path = TestDatabasePath::new();
        let entry = LibraryEntry {
            id: "user-prompt-035-test".to_owned(),
            name: "Temporary test program".to_owned(),
            description: "Persistence compatibility fixture.".to_owned(),
            website: Some("https://example.com".to_owned()),
        };

        {
            let database = Database::open(path.as_path()).expect("database should initialize");
            database
                .set_preference("library_user_entries", &vec![entry.clone()])
                .expect("user program should be saved");
        }

        {
            let database = Database::open(path.as_path()).expect("database should reopen");
            let restored = database
                .get_preference::<Vec<LibraryEntry>>("library_user_entries")
                .expect("user program preference should be readable")
                .expect("saved user program list should exist");
            assert_eq!(restored, vec![entry]);

            database
                .set_preference("library_user_entries", &Vec::<LibraryEntry>::new())
                .expect("user program removal should be saved");
        }

        let database =
            Database::open(path.as_path()).expect("database should reopen after removal");
        let restored = database
            .get_preference::<Vec<LibraryEntry>>("library_user_entries")
            .expect("empty user program list should be readable");
        assert_eq!(restored, Some(Vec::new()));
    }
}
