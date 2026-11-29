// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

//! Including the side database in backups and .colpkg files.
//!
//! The side database is added to the package as one extra zip entry. Anki's
//! importers (desktop, AnkiDroid, AnkiMobile, all of which use this library,
//! and the legacy Python importer) only read the entries they know about
//! (`meta`, the collection, `media` and the numbered media files), so a
//! package with the extra entry still imports everywhere; it is only
//! restored by this fork.

use std::fs::File;
use std::fs::OpenOptions;
use std::io::Read;
use std::io::Write;
use std::path::Path;

use anki_io::atomic_rename;
use anki_io::new_tempfile_in_parent_of;
use anki_io::open_file_ext;
use rusqlite::Connection;
use zip::write::FileOptions;
use zip::CompressionMethod;
use zip::ZipArchive;
use zip::ZipWriter;

use super::store::side_db_path;
use crate::prelude::*;

/// Name of the zip entry holding the zstd-compressed side database.
pub(crate) const SIDE_DB_ENTRY: &str = "maxpro.sqlite.zst";

/// The side database's current contents, if it exists. Call it outside a
/// transaction, when the file is consistent on disk.
pub(crate) fn side_db_data(col_path: &Path) -> Result<Option<Vec<u8>>> {
    let path = side_db_path(col_path);
    if path == ":memory:" {
        return Ok(None);
    }
    match std::fs::read(&path) {
        Ok(data) if !data.is_empty() => Ok(Some(data)),
        Ok(_) => Ok(None),
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err.into()),
    }
}

/// Add the side database to an already written package.
pub(crate) fn append_side_db(package: &Path, side_data: Option<&[u8]>) -> Result<()> {
    let Some(data) = side_data else {
        return Ok(());
    };
    let file = open_file_ext(package, {
        let mut opts = OpenOptions::new();
        opts.read(true).write(true);
        opts
    })?;
    let mut zip = ZipWriter::new_append(file)?;
    zip.start_file(
        SIDE_DB_ENTRY,
        FileOptions::<'static, 'static, ()>::default()
            .compression_method(CompressionMethod::Stored),
    )?;
    zip.write_all(&zstd::encode_all(data, 0)?)?;
    zip.finish()?;
    Ok(())
}

/// Restore the side database from a package being imported, if it has one.
/// Without one, the existing side database is left alone. The device id is
/// dropped, so the restored copy does not impersonate the device that made
/// the backup when sharing data (see sync.rs).
pub(crate) fn restore_side_db(archive: &mut ZipArchive<File>, col_path: &Path) -> Result<()> {
    let Ok(mut entry) = archive.by_name(SIDE_DB_ENTRY) else {
        return Ok(());
    };
    let mut compressed = vec![];
    entry.read_to_end(&mut compressed)?;
    let data = zstd::decode_all(compressed.as_slice())?;
    let target = Path::new(&side_db_path(col_path)).to_path_buf();
    let mut temp = new_tempfile_in_parent_of(&target)?;
    temp.write_all(&data)?;
    temp.flush()?;
    {
        let db = Connection::open(temp.path())?;
        db.execute("delete from meta where key = 'device'", [])?;
    }
    atomic_rename(temp, &target, true)?;
    Ok(())
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::collection::CollectionBuilder;
    use crate::import_export::package::import_colpkg;
    use crate::tests::open_fs_test_collection;

    fn side_rows(col: &Collection) -> Vec<(i64, String)> {
        col.maxpro_db()
            .unwrap()
            .prepare("select note_id, text from maxpro.explanations order by note_id")
            .unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap()
    }

    fn add_explanation(col: &Collection, nid: i64, text: &str) {
        col.maxpro_db()
            .unwrap()
            .execute(
                "insert or replace into maxpro.explanations (note_id, text, mtime)
                 values (?, ?, 1)",
                rusqlite::params![nid, text],
            )
            .unwrap();
    }

    #[test]
    fn colpkg_round_trip_restores_side_db_with_new_device_id() {
        let (col, dir) = open_fs_test_collection("src");
        add_explanation(&col, 1, "because");
        let old_device = col.maxpro_device_id().unwrap();
        let colpkg = dir.path().join("out.colpkg");
        col.export_colpkg(&colpkg, false, false).unwrap();

        let target = dir.path().join("dst.anki2");
        import_colpkg(
            colpkg.to_str().unwrap(),
            target.to_str().unwrap(),
            &dir.path().join("dst.media"),
            &dir.path().join("dst.mdb"),
            crate::progress::ThrottlingProgressHandler::new(Default::default()),
        )
        .unwrap();

        let col = CollectionBuilder::new(&target).build().unwrap();
        assert_eq!(side_rows(&col), vec![(1, "because".to_string())]);
        assert_ne!(col.maxpro_device_id().unwrap(), old_device);
    }

    #[test]
    fn importing_package_without_side_db_keeps_existing_one() {
        let (col, dir) = open_fs_test_collection("plain");
        let colpkg = dir.path().join("plain.colpkg");
        // no side database was ever created
        col.export_colpkg(&colpkg, false, false).unwrap();
        let target = dir.path().join("dst.anki2");
        {
            let existing = CollectionBuilder::new(&target).build().unwrap();
            add_explanation(&existing, 5, "mine");
            existing.close(None).unwrap();
        }

        import_colpkg(
            colpkg.to_str().unwrap(),
            target.to_str().unwrap(),
            &dir.path().join("dst.media"),
            &dir.path().join("dst.mdb"),
            crate::progress::ThrottlingProgressHandler::new(Default::default()),
        )
        .unwrap();

        let col = CollectionBuilder::new(&target).build().unwrap();
        assert_eq!(side_rows(&col), vec![(5, "mine".to_string())]);
    }

    #[test]
    fn backup_includes_side_db() {
        let (mut col, dir) = open_fs_test_collection("bk");
        add_explanation(&col, 3, "kept");
        let backups = dir.path().join("backups");
        std::fs::create_dir(&backups).unwrap();
        NoteAdder::basic(&mut col).add(&mut col);

        col.maybe_backup(backups.clone(), true)
            .unwrap()
            .unwrap()
            .join()
            .unwrap()
            .unwrap();

        let backup = std::fs::read_dir(&backups)
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        let mut archive = ZipArchive::new(File::open(backup).unwrap()).unwrap();
        assert!(archive.by_name(SIDE_DB_ENTRY).is_ok());
        // and the collection itself is still where Anki expects it
        assert!(archive.by_name("collection.anki21b").is_ok());
    }
}
