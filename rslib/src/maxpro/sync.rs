// Copyright: Anki Software, LLC and contributors
// License: GNU AGPL, version 3 or later; http://www.gnu.org/licenses/agpl.html

//! Sharing the side database between devices.
//!
//! AnkiWeb syncs the collection and the media folder, but not the side
//! database. So each device writes the rows it created to JSON files in the
//! media folder, named `_maxpro_<device>_<YYYY-MM>.json`, which media sync
//! carries to the other devices, and reads the files of the other devices
//! into its own side database.
//!
//! - Every file has a single writer (its device), so media sync can never have
//!   to choose between two versions of the same file.
//! - Files are split by month, so a device only rewrites (and uploads) the
//!   files whose contents changed, usually just the current month's.
//! - Merging is idempotent: confidence ratings are keyed by their review log id
//!   (the same on every device once the collection has synced), and
//!   explanations by note id, where the newest edit wins (ties broken by device
//!   id). Deleted explanations are kept as empty, dated rows so that the
//!   deletion wins too.
//! - Names start with an underscore, which "Check Media" treats as in use (like
//!   `_font.ttf` files used by templates), so they are never reported as unused
//!   or deleted.
//! - Other Anki clients just sync the files like any other media.

use std::collections::BTreeMap;
use std::collections::HashMap;
use std::path::Path;

use anki_io::read_file;
use anki_io::write_file;
use chrono::DateTime;
use rusqlite::params;
use serde::Deserialize;
use serde::Serialize;
use tracing::warn;

use crate::media::files::sha1_of_data;
use crate::media::MediaManager;
use crate::prelude::*;

pub(crate) const SYNC_FILE_PREFIX: &str = "_maxpro_";
const SYNC_FILE_SUFFIX: &str = ".json";
const FORMAT_VERSION: u32 = 1;

#[derive(Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
struct SyncFile {
    v: u32,
    device: String,
    /// (revlog id, card id, confidence percent, correct)
    confidence: Vec<(i64, i64, u32, bool)>,
    /// (note id, mtime in seconds, text); an empty text is a deletion
    explanations: Vec<(i64, i64, String)>,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ExchangeOutcome {
    pub files_read: u32,
    pub files_written: u32,
    pub files_removed: u32,
    pub confidence_added: u32,
    pub explanations_updated: u32,
}

/// "YYYY-MM" (UTC) of a timestamp in milliseconds.
fn month_of_millis(millis: i64) -> String {
    DateTime::from_timestamp_millis(millis)
        .unwrap_or_default()
        .format("%Y-%m")
        .to_string()
}

pub(crate) fn sync_file_name(device: &str, month: &str) -> String {
    format!("{SYNC_FILE_PREFIX}{device}_{month}{SYNC_FILE_SUFFIX}")
}

/// (device, month) of a sync file name, or None for any other file.
pub(crate) fn parse_sync_file_name(name: &str) -> Option<(&str, &str)> {
    let stem = name
        .strip_prefix(SYNC_FILE_PREFIX)?
        .strip_suffix(SYNC_FILE_SUFFIX)?;
    let (device, month) = stem.rsplit_once('_')?;
    let valid_device =
        !device.is_empty() && device.len() <= 32 && device.bytes().all(|b| b.is_ascii_hexdigit());
    let valid_month = month.len() == 7
        && month.as_bytes()[4] == b'-'
        && month
            .bytes()
            .enumerate()
            .all(|(i, b)| i == 4 || b.is_ascii_digit());
    (valid_device && valid_month).then_some((device, month))
}

impl Collection {
    /// Read other devices' files into the side database and, if
    /// `write_own`, update this device's files from it. Does nothing for
    /// collections without a media folder.
    pub fn maxpro_exchange_sync_data(&mut self, write_own: bool) -> Result<ExchangeOutcome> {
        let mut outcome = ExchangeOutcome::default();
        if self.media_folder.as_os_str().is_empty() || !self.media_folder.exists() {
            return Ok(outcome);
        }
        let device = self.maxpro_device_id()?;
        let mut own_files: HashMap<String, Vec<u8>> = HashMap::new();
        let mut others = vec![];
        for entry in std::fs::read_dir(&self.media_folder)? {
            let entry = entry?;
            let Some(name) = entry.file_name().to_str().map(ToString::to_string) else {
                continue;
            };
            let Some((file_device, _)) = parse_sync_file_name(&name) else {
                continue;
            };
            let data = read_file(entry.path())?;
            if file_device == device {
                own_files.insert(name, data);
            } else {
                others.push((name, data));
            }
        }
        for (name, data) in others {
            match serde_json::from_slice::<SyncFile>(&data) {
                Ok(file) if file.v <= FORMAT_VERSION => {
                    self.merge_sync_file(&file, &device, &mut outcome)?;
                    outcome.files_read += 1;
                }
                Ok(_) => warn!(name, "maxpro sync file from a newer version, skipped"),
                Err(err) => warn!(name, ?err, "unreadable maxpro sync file, skipped"),
            }
        }
        if write_own {
            self.write_own_sync_files(&device, own_files, &mut outcome)?;
        }
        Ok(outcome)
    }

    fn merge_sync_file(
        &mut self,
        file: &SyncFile,
        own_device: &str,
        outcome: &mut ExchangeOutcome,
    ) -> Result<()> {
        if file.device.is_empty() || file.device == own_device {
            return Ok(());
        }
        let (added, updated) = self.transact_no_undo_maxpro(|db| {
            let mut added = 0;
            let mut stmt = db.prepare_cached(
                "insert or ignore into maxpro.confidence
                 (revlog_id, card_id, confidence, correct, device) values (?, ?, ?, ?, ?)",
            )?;
            for (revlog_id, card_id, percent, correct) in &file.confidence {
                if (1..=99).contains(percent) {
                    added +=
                        stmt.execute(params![revlog_id, card_id, percent, correct, file.device])?;
                }
            }
            let mut updated = 0;
            let mut stmt = db.prepare_cached(
                "insert into maxpro.explanations (note_id, text, mtime, device)
                 values (?1, ?2, ?3, ?4)
                 on conflict (note_id) do update set
                   text = excluded.text, mtime = excluded.mtime, device = excluded.device
                 where excluded.mtime > mtime
                   or (excluded.mtime = mtime and excluded.device >
                       (case when device = '' then ?5 else device end)
                       and excluded.text != text)",
            )?;
            for (note_id, mtime, text) in &file.explanations {
                updated += stmt.execute(params![note_id, text, mtime, file.device, own_device])?;
            }
            Ok((added as u32, updated as u32))
        })?;
        outcome.confidence_added += added;
        outcome.explanations_updated += updated;
        Ok(())
    }

    /// Run `func` in a transaction on the connection with the side database
    /// attached, without touching the collection's undo queue or mtime.
    fn transact_no_undo_maxpro<T>(
        &mut self,
        func: impl FnOnce(&rusqlite::Connection) -> Result<T>,
    ) -> Result<T> {
        self.maxpro_db()?;
        self.transact(Op::SkipUndo, |col| func(&col.storage.db))
            .map(|out| out.output)
    }

    fn own_sync_files(&self, device: &str) -> Result<BTreeMap<String, SyncFile>> {
        let db = self.maxpro_db()?;
        let mut files: BTreeMap<String, SyncFile> = BTreeMap::new();
        fn file_for<'a>(
            files: &'a mut BTreeMap<String, SyncFile>,
            device: &str,
            millis: i64,
        ) -> &'a mut SyncFile {
            let name = sync_file_name(device, &month_of_millis(millis));
            files.entry(name).or_insert_with(|| SyncFile {
                v: FORMAT_VERSION,
                device: device.to_string(),
                ..Default::default()
            })
        }
        let mut stmt = db.prepare(
            "select revlog_id, card_id, confidence, correct from maxpro.confidence
             where device in ('', ?) order by revlog_id",
        )?;
        let mut rows = stmt.query([device])?;
        while let Some(row) = rows.next()? {
            let revlog_id: i64 = row.get(0)?;
            file_for(&mut files, device, revlog_id).confidence.push((
                revlog_id,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
            ));
        }
        let mut stmt = db.prepare(
            "select note_id, mtime, text from maxpro.explanations
             where device in ('', ?) order by note_id",
        )?;
        let mut rows = stmt.query([device])?;
        while let Some(row) = rows.next()? {
            let mtime: i64 = row.get(1)?;
            file_for(&mut files, device, mtime * 1000)
                .explanations
                .push((row.get(0)?, mtime, row.get(2)?));
        }
        Ok(files)
    }

    fn write_own_sync_files(
        &mut self,
        device: &str,
        mut existing: HashMap<String, Vec<u8>>,
        outcome: &mut ExchangeOutcome,
    ) -> Result<()> {
        let wanted = self.own_sync_files(device)?;
        let mgr = MediaManager::new(&self.media_folder, &self.media_db)?;
        for (name, file) in wanted {
            let data = serde_json::to_vec(&file)?;
            if existing.remove(&name).as_deref() == Some(data.as_slice()) {
                continue;
            }
            write_media_file(&mgr, &self.media_folder, &name, &data)?;
            outcome.files_written += 1;
        }
        // months that no longer have any of this device's rows
        let obsolete: Vec<String> = existing.into_keys().collect();
        if !obsolete.is_empty() {
            mgr.remove_files(&obsolete)?;
            outcome.files_removed += obsolete.len() as u32;
        }
        Ok(())
    }
}

/// Write (or overwrite) a file in the media folder and mark it for upload.
fn write_media_file(mgr: &MediaManager, folder: &Path, name: &str, data: &[u8]) -> Result<()> {
    mgr.transact(|_db| {
        write_file(folder.join(name), data)?;
        mgr.add_entry(name, sha1_of_data(data))
    })
}

#[cfg(test)]
mod test {
    use super::*;
    use crate::tests::open_fs_test_collection;

    #[test]
    fn sync_file_names_round_trip_and_reject_other_files() {
        let name = sync_file_name("0a1b2c3d4e5f", "2026-11");
        assert_eq!(name, "_maxpro_0a1b2c3d4e5f_2026-11.json");
        assert_eq!(
            parse_sync_file_name(&name),
            Some(("0a1b2c3d4e5f", "2026-11"))
        );
        for other in [
            "_maxpro_.json",
            "_maxpro_xyz_2026-11.json",
            "_maxpro_abc_2026-1.json",
            "_maxpro_abc_2026-11.txt",
            "maxpro_abc_2026-11.json",
            "_font.ttf",
        ] {
            assert_eq!(parse_sync_file_name(other), None, "{other}");
        }
    }

    #[test]
    fn month_uses_utc() {
        // 2026-11-30T23:59:59Z
        assert_eq!(month_of_millis(1_796_083_199_000), "2026-11");
        assert_eq!(month_of_millis(1_796_083_200_000), "2026-12");
    }

    fn device_col(name: &str) -> (Collection, tempfile::TempDir) {
        open_fs_test_collection(name)
    }

    fn set_expl(col: &Collection, nid: i64, text: &str, mtime: i64) {
        col.maxpro_db()
            .unwrap()
            .execute(
                "insert or replace into maxpro.explanations (note_id, text, mtime, device)
                 values (?, ?, ?, '')",
                params![nid, text, mtime],
            )
            .unwrap();
    }

    fn expl(col: &Collection, nid: i64) -> Option<String> {
        use rusqlite::OptionalExtension;
        col.maxpro_db()
            .unwrap()
            .query_row(
                "select text from maxpro.explanations where note_id = ?",
                [nid],
                |r| r.get(0),
            )
            .optional()
            .unwrap()
    }

    /// Simulate media sync by copying a device's files into another's folder.
    fn copy_sync_files(from: &Collection, to: &Collection) {
        for entry in std::fs::read_dir(&from.media_folder).unwrap() {
            let entry = entry.unwrap();
            let name = entry.file_name().into_string().unwrap();
            if parse_sync_file_name(&name).is_some() {
                std::fs::copy(entry.path(), to.media_folder.join(name)).unwrap();
            }
        }
    }

    #[test]
    fn exchange_shares_rows_between_devices_and_is_idempotent() {
        let (mut a, _da) = device_col("a");
        let (mut b, _db) = device_col("b");
        a.maxpro_db()
            .unwrap()
            .execute(
                "insert into maxpro.confidence values (1796000000000, 5, 75, 1, '')",
                [],
            )
            .unwrap();
        set_expl(&a, 10, "from a", 1_796_000_000);

        let wrote = a.maxpro_exchange_sync_data(true).unwrap();
        assert_eq!(wrote.files_written, 1);
        // unchanged data is not rewritten
        assert_eq!(a.maxpro_exchange_sync_data(true).unwrap().files_written, 0);

        copy_sync_files(&a, &b);
        let first = b.maxpro_exchange_sync_data(true).unwrap();
        assert_eq!(first.files_read, 1);
        assert_eq!(first.confidence_added, 1);
        assert_eq!(first.explanations_updated, 1);
        // b has nothing of its own to share
        assert_eq!(first.files_written, 0);
        assert_eq!(expl(&b, 10).as_deref(), Some("from a"));

        let again = b.maxpro_exchange_sync_data(true).unwrap();
        assert_eq!((again.confidence_added, again.explanations_updated), (0, 0));
        assert_eq!(b.maxpro_calibration_rows_for_test(), 1);
    }

    #[test]
    fn newest_explanation_wins_including_deletions() {
        let (mut a, _da) = device_col("a");
        let (mut b, _db) = device_col("b");
        set_expl(&a, 10, "old", 100);
        a.maxpro_exchange_sync_data(true).unwrap();
        copy_sync_files(&a, &b);
        b.maxpro_exchange_sync_data(true).unwrap();

        // b deletes it later; a's stale copy must not bring it back
        set_expl(&b, 10, "", 200);
        b.maxpro_exchange_sync_data(true).unwrap();
        assert_eq!(expl(&b, 10).as_deref(), Some(""));
        copy_sync_files(&b, &a);
        a.maxpro_exchange_sync_data(true).unwrap();
        assert_eq!(expl(&a, 10).as_deref(), Some(""));

        // an older edit from elsewhere does not overwrite a newer local one
        set_expl(&a, 11, "new local", 500);
        b.maxpro_db()
            .unwrap()
            .execute(
                "insert into maxpro.explanations values (11, 'older', 400, '')",
                [],
            )
            .unwrap();
        b.maxpro_exchange_sync_data(true).unwrap();
        copy_sync_files(&b, &a);
        a.maxpro_exchange_sync_data(true).unwrap();
        assert_eq!(expl(&a, 11).as_deref(), Some("new local"));
    }

    #[test]
    fn sync_files_are_kept_by_check_media_and_queued_for_upload() {
        let (mut col, _dir) = device_col("m");
        set_expl(&col, 1, "x", 100);
        col.maxpro_exchange_sync_data(true).unwrap();

        let output = col.media_checker().unwrap().check().unwrap();

        assert!(output.unused.is_empty(), "{:?}", output.unused);
        let mgr = col.media().unwrap();
        let name = sync_file_name(&col.maxpro_device_id().unwrap(), "1970-01");
        let entry = mgr.db.get_entry(&name).unwrap().unwrap();
        assert!(entry.sync_required);
    }

    #[test]
    fn corrupt_or_foreign_files_are_skipped() {
        let (mut col, _dir) = device_col("c");
        std::fs::write(
            col.media_folder.join("_maxpro_abcdef_2026-01.json"),
            b"not json",
        )
        .unwrap();
        std::fs::write(
            col.media_folder.join("_maxpro_abcdee_2026-01.json"),
            br#"{"v":99,"device":"abcdee"}"#,
        )
        .unwrap();

        let outcome = col.maxpro_exchange_sync_data(false).unwrap();

        assert_eq!(outcome.files_read, 0);
    }

    #[test]
    fn collections_without_media_folder_are_ignored() {
        let mut col = Collection::new();
        assert_eq!(
            col.maxpro_exchange_sync_data(true).unwrap(),
            ExchangeOutcome::default()
        );
    }

    impl Collection {
        fn maxpro_calibration_rows_for_test(&self) -> i64 {
            self.maxpro_db()
                .unwrap()
                .query_row("select count(*) from maxpro.confidence", [], |r| r.get(0))
                .unwrap()
        }
    }
}
