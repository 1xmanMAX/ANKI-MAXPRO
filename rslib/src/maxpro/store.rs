// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

//! The fork's side database.
//!
//! Data that Anki's collection format has no place for (confidence ratings,
//! "why?" explanations) is kept in a separate SQLite file next to the
//! collection (`collection.maxpro.sqlite`), attached to the collection's
//! connection under the schema name `maxpro`. The collection file itself is
//! never altered, so AnkiWeb, AnkiDroid and AnkiMobile keep working with it.
//! Because the file is attached to the same connection, fork writes made
//! inside a collection transaction commit or roll back together with it.

use std::path::Path;

use rusqlite::Connection;
use rusqlite::OptionalExtension;

use crate::prelude::*;

const SCHEMA: &str = "
create table if not exists maxpro.meta (
  key text primary key not null,
  value text not null
) without rowid;
create table if not exists maxpro.confidence (
  revlog_id integer primary key not null,
  card_id integer not null,
  confidence integer not null,
  correct integer not null
);
create index if not exists maxpro.ix_confidence_card on confidence (card_id);
create table if not exists maxpro.explanations (
  note_id integer primary key not null,
  text text not null,
  mtime integer not null
);
insert or ignore into maxpro.meta (key, value) values ('schema', '1');

";

/// Path of the side database for the given collection path. In-memory
/// collections (used by tests and some tools) get an in-memory side database.
pub(crate) fn side_db_path(col_path: &Path) -> String {
    let as_str = col_path.to_string_lossy();
    if as_str.is_empty() || as_str == ":memory:" {
        ":memory:".into()
    } else {
        col_path
            .with_extension("maxpro.sqlite")
            .to_string_lossy()
            .into_owned()
    }
}

impl Collection {
    /// The collection connection with the side database attached as
    /// `maxpro`. Attaching is lazy, and must happen outside a transaction, so
    /// callers should obtain this before calling `transact()`.
    pub(crate) fn maxpro_db(&self) -> Result<&Connection> {
        let db = &self.storage.db;
        let attached: i64 = db.query_row(
            "select count(*) from pragma_database_list where name = 'maxpro'",
            [],
            |row| row.get(0),
        )?;
        if attached == 0 {
            require!(
                db.is_autocommit(),
                "maxpro side database must be opened outside a transaction"
            );
            db.execute(
                "attach database ?1 as maxpro",
                [side_db_path(&self.col_path)],
            )?;
            db.execute_batch(SCHEMA)?;
            migrate(db)?;
        }
        Ok(db)
    }

    /// A random id for this installation, used to name the files it shares
    /// through the media folder (see sync.rs). Kept in the side database,
    /// and dropped when a backup is restored, so that two devices never
    /// share one.
    pub(crate) fn maxpro_device_id(&self) -> Result<String> {
        let db = self.maxpro_db()?;
        let existing: Option<String> = db
            .query_row(
                "select value from maxpro.meta where key = 'device'",
                [],
                |row| row.get(0),
            )
            .optional()?;
        if let Some(id) = existing {
            return Ok(id);
        }
        let id = format!("{:012x}", rand::random::<u64>() & 0xffff_ffff_ffff);
        db.execute(
            "insert or replace into maxpro.meta (key, value) values ('device', ?)",
            [&id],
        )?;
        Ok(id)
    }
}

/// Bring a side database created by an older fork version up to date.
/// Version 2 records which device each row came from ('' = this one), so
/// that each device only shares its own rows.
fn migrate(db: &Connection) -> Result<()> {
    let version: String = db.query_row(
        "select value from maxpro.meta where key = 'schema'",
        [],
        |row| row.get(0),
    )?;
    if version == "1" {
        db.execute_batch(
            "alter table maxpro.confidence add column device text not null default '';
             alter table maxpro.explanations add column device text not null default '';
             update maxpro.meta set value = '2' where key = 'schema';",
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::collection::CollectionBuilder;
    use crate::tests::open_fs_test_collection;

    #[test]
    fn side_db_path_sits_next_to_collection() {
        assert_eq!(
            side_db_path(Path::new("/p/User 1/collection.anki2")),
            "/p/User 1/collection.maxpro.sqlite"
        );
        assert_eq!(side_db_path(Path::new(":memory:")), ":memory:");
    }

    #[test]
    fn side_db_persists_in_separate_file_and_leaves_collection_schema_alone() {
        let (col, dir) = open_fs_test_collection("side");
        col.maxpro_db()
            .unwrap()
            .execute(
                "insert into maxpro.explanations (note_id, text, mtime) values (1, 'because', 0)",
                [],
            )
            .unwrap();
        let col_tables: i64 = col
            .storage
            .db
            .query_row(
                "select count(*) from main.sqlite_master
                 where name in ('confidence', 'explanations', 'meta')",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(col_tables, 0);
        col.close(None).unwrap();

        let side = Connection::open(dir.path().join("side.maxpro.sqlite")).unwrap();
        let text: String = side
            .query_row("select text from explanations where note_id = 1", [], |r| {
                r.get(0)
            })
            .unwrap();
        assert_eq!(text, "because");
    }

    #[test]
    fn version_1_side_db_is_migrated_and_keeps_rows() {
        let (col, dir) = open_fs_test_collection("old");
        col.close(None).unwrap();
        let side_path = dir.path().join("old.maxpro.sqlite");
        let side = Connection::open(&side_path).unwrap();
        side.execute_batch(
            "create table meta (key text primary key not null, value text not null);
             create table confidence (revlog_id integer primary key not null,
               card_id integer not null, confidence integer not null,
               correct integer not null);
             create table explanations (note_id integer primary key not null,
               text text not null, mtime integer not null);
             insert into meta values ('schema', '1');
             insert into explanations values (7, 'old', 1);",
        )
        .unwrap();
        drop(side);

        let col = CollectionBuilder::new(dir.path().join("old.anki2"))
            .build()
            .unwrap();
        let db = col.maxpro_db().unwrap();
        let (text, device): (String, String) = db
            .query_row(
                "select text, device from maxpro.explanations where note_id = 7",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!((text.as_str(), device.as_str()), ("old", ""));
    }

    #[test]
    fn device_id_is_stable() {
        let col = Collection::new();
        let id = col.maxpro_device_id().unwrap();
        assert_eq!(id.len(), 12);
        assert_eq!(col.maxpro_device_id().unwrap(), id);
    }

    #[test]
    fn maxpro_db_can_be_requested_repeatedly() {
        let col = Collection::new();
        col.maxpro_db().unwrap();
        col.maxpro_db().unwrap();
    }
}
