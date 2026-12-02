use rusqlite::{Connection, OptionalExtension, params};

use crate::catalog::{
    CategoryId, CatalogEntry, EntryOrigin,
    validation::validate_entry,
};

use super::{Database, DatabaseError, DatabaseResult};

type StoredProgram = (String, String, String, Option<String>, Option<String>);

pub struct CatalogRepository<'connection> {
    connection: &'connection Connection,
}

impl Database {
    pub fn catalog(&self) -> CatalogRepository<'_> {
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

    pub fn remove_user_program(&self, id: &str) -> DatabaseResult<bool> {
        let removed = self
            .connection
            .execute("DELETE FROM user_programs WHERE id = ?1", [id])?;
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
            CategoryId::from_key(key)
                .ok_or_else(|| DatabaseError::UnknownCategory(key.to_owned()))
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
