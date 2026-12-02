use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;

use crate::catalog::{CatalogEntry, CategoryId, EntryOrigin, validation::validate_entry};

use super::{Database, DatabaseError, DatabaseResult};

type StoredProgram = (String, String, String, Option<String>, Option<String>);

pub(crate) struct CatalogRepository<'connection> {
    connection: &'connection Connection,
}

impl Database {
    pub(crate) fn catalog(&self) -> CatalogRepository<'_> {
        CatalogRepository {
            connection: &self.connection,
        }
    }
}

impl CatalogRepository<'_> {
    pub fn list_user_programs(&self) -> DatabaseResult<Vec<CatalogEntry>> {
        let mut statement = self.connection.prepare(
            "
            SELECT id, name, description, website, category_id
            FROM user_programs
            ORDER BY sort_order ASC
            ",
        )?;
        let stored = statement
            .query_map([], read_stored_program)?
            .collect::<Result<Vec<_>, _>>()?;

        stored.into_iter().map(decode_program).collect()
    }

    pub fn get_user_program(&self, id: &str) -> DatabaseResult<Option<CatalogEntry>> {
        let stored = self
            .connection
            .query_row(
                "
                SELECT id, name, description, website, category_id
                FROM user_programs
                WHERE id = ?1
                ",
                [id],
                read_stored_program,
            )
            .optional()?;

        stored.map(decode_program).transpose()
    }

    pub fn add_user_program(&self, entry: &CatalogEntry) -> DatabaseResult<()> {
        if entry.origin != EntryOrigin::UserOwned {
            return Err(DatabaseError::WrongEntryOrigin);
        }
        validate_entry(entry).map_err(DatabaseError::CatalogValidation)?;

        let sort_order = self.connection.query_row(
            "SELECT COALESCE(MAX(sort_order) + 1, 0) FROM user_programs",
            [],
            |row| row.get::<_, i64>(0),
        )?;

        self.connection.execute(
            "
            INSERT INTO user_programs (
                id, name, description, website, category_id, sort_order
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6)
            ",
            params![
                entry.id,
                entry.name,
                entry.description,
                entry.website.as_deref(),
                entry.category_id.map(CategoryId::as_key),
                sort_order
            ],
        )?;

        Ok(())
    }

    #[cfg(test)]
    pub fn remove_user_program(&self, id: &str) -> DatabaseResult<bool> {
        let removed = self
            .connection
            .execute("DELETE FROM user_programs WHERE id = ?1", [id])?;
        Ok(removed > 0)
    }

    /// Deletes a user-owned record and writes the reconciled selection preference
    /// in one SQLite transaction. If either statement fails, both changes roll back.
    pub fn remove_user_program_and_update_preference<T>(
        &self,
        id: &str,
        preference_key: &str,
        value: &T,
    ) -> DatabaseResult<bool>
    where
        T: Serialize,
    {
        let serialized = serde_json::to_string(value)?;
        let transaction = self.connection.unchecked_transaction()?;
        let removed = transaction.execute(
            "DELETE FROM user_programs WHERE id = ?1",
            [id],
        )?;

        if removed > 0 {
            transaction.execute(
                "
                INSERT INTO user_preferences (key, value_json)
                VALUES (?1, ?2)
                ON CONFLICT(key) DO UPDATE SET
                    value_json = excluded.value_json,
                    updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
                ",
                params![preference_key, serialized],
            )?;
        }

        transaction.commit()?;
        Ok(removed > 0)
    }
}

fn read_stored_program(row: &rusqlite::Row<'_>) -> rusqlite::Result<StoredProgram> {
    Ok((
        row.get(0)?,
        row.get(1)?,
        row.get(2)?,
        row.get(3)?,
        row.get(4)?,
    ))
}

fn decode_program(stored: StoredProgram) -> DatabaseResult<CatalogEntry> {
    let (id, name, description, website, category_key) = stored;
    let category_id = category_key
        .as_deref()
        .map(|key| {
            CategoryId::from_key(key).ok_or_else(|| DatabaseError::UnknownCategory(key.to_owned()))
        })
        .transpose()?;

    Ok(CatalogEntry {
        id,
        name,
        description,
        website,
        category_id,
        origin: EntryOrigin::UserOwned,
    })
}
