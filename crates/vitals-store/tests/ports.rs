//! The storage ports through `&impl Port`, as the code of `vitals-core` and `vitals-win` takes them: a `Storage` on a
//! temp file gives back what its own methods wrote, and a broken database arrives with the text of its `StorageError`.

#[cfg(test)]
mod ports {
    use rusqlite::Connection;
    use tempfile::TempDir;
    use vitals_core::optimize::{Change, Journal};
    use vitals_core::services::ServiceChanges;
    use vitals_core::store::Settings;
    use vitals_ipc::{StartType, TweakId};
    use vitals_store::{DB_FILE, Storage};

    fn storage() -> (TempDir, Storage) {
        let dir = tempfile::tempdir().unwrap();
        let storage = Storage::open(&dir.path().join(DB_FILE)).unwrap();
        (dir, storage)
    }

    /// Removes a table behind the back of the open `Storage`, so its next statement on it fails.
    fn drop_table(dir: &TempDir, table: &str) {
        Connection::open(dir.path().join(DB_FILE))
            .unwrap()
            .execute_batch(&format!("DROP TABLE {table}"))
            .unwrap();
    }

    fn read_setting(port: &impl Settings, key: &str) -> Option<String> {
        port.setting(key).unwrap()
    }

    fn scheme(old: &str, new: &str) -> Change {
        Change::Scheme {
            old: old.to_owned(),
            new: new.to_owned(),
        }
    }

    #[test]
    fn a_setting_written_by_the_storage_is_read_through_the_port() {
        let (_dir, storage) = storage();
        assert_eq!(read_setting(&storage, "alerts.sending"), None);
        storage.set_setting("alerts.sending", "true").unwrap();
        storage.set_setting("alerts.state", "{}").unwrap();
        assert_eq!(
            read_setting(&storage, "alerts.sending").as_deref(),
            Some("true")
        );
        assert_eq!(
            read_setting(&storage, "alerts.state").as_deref(),
            Some("{}")
        );
    }

    #[test]
    fn a_broken_settings_table_fails_with_the_text_of_the_storage_error() {
        let (dir, storage) = storage();
        drop_table(&dir, "settings");
        let own = storage.setting("alerts.sending").unwrap_err().to_string();
        let through_port = Settings::setting(&storage, "alerts.sending").unwrap_err();
        assert!(own.starts_with("database: "), "{own}");
        assert_eq!(through_port.0, own, "the text is kept byte for byte");
        assert_eq!(through_port.to_string(), own);
    }

    #[test]
    fn service_changes_go_in_and_out_through_the_port() {
        let (_dir, storage) = storage();
        let port: &dyn ServiceChanges = &storage;
        assert!(port.service_changes().unwrap().is_empty());
        port.put_service_change("svc", StartType::AutomaticDelayed, 1)
            .unwrap();
        port.put_service_change("svc", StartType::Manual, 2)
            .unwrap();
        port.put_service_change("other", StartType::Automatic, 3)
            .unwrap();
        // The inherent method sees what the port wrote, and the first original is kept
        let written = storage.service_changes().unwrap();
        assert_eq!(written.get("svc"), Some(&StartType::AutomaticDelayed));
        assert_eq!(written.get("other"), Some(&StartType::Automatic));
        port.remove_service_change("svc").unwrap();
        let left = port.service_changes().unwrap();
        assert_eq!(left.len(), 1);
        assert_eq!(left.get("other"), Some(&StartType::Automatic));
    }

    #[test]
    fn a_broken_service_table_fails_with_the_text_of_the_storage_error() {
        let (dir, storage) = storage();
        drop_table(&dir, "service_changes");
        let own = storage.service_changes().unwrap_err().to_string();
        let through_port = ServiceChanges::service_changes(&storage).unwrap_err();
        assert!(own.starts_with("database: "), "{own}");
        assert_eq!(through_port.0, own);
        let own = storage
            .put_service_change("svc", StartType::Manual, 1)
            .unwrap_err()
            .to_string();
        let through_port =
            ServiceChanges::put_service_change(&storage, "svc", StartType::Manual, 1).unwrap_err();
        assert_eq!(through_port.0, own);
        let own = storage
            .remove_service_change("svc")
            .unwrap_err()
            .to_string();
        let through_port = ServiceChanges::remove_service_change(&storage, "svc").unwrap_err();
        assert_eq!(through_port.0, own);
    }

    #[test]
    fn a_run_of_the_journal_round_trips_through_the_port() {
        let (_dir, storage) = storage();
        let port: &dyn Journal = &storage;
        assert_eq!(port.optimize_run(1).unwrap(), None);
        let run = port.begin_optimize_run(100).unwrap();
        let first = port
            .put_optimize_change(run, TweakId::GameMode, &scheme("a", "b"))
            .unwrap();
        let second = port
            .put_optimize_change(run, TweakId::GameMode, &scheme("c", "d"))
            .unwrap();
        assert_ne!(first, second);

        // The inherent method reads what the port wrote: the arguments reach the right columns
        let stored = storage.optimize_run(run).unwrap().unwrap();
        assert_eq!(stored.time, 100);
        let rows: Vec<_> = stored.changes.iter().map(|one| one.row).collect();
        assert_eq!(rows, [first, second]);
        assert_eq!(stored.changes[0].change, scheme("a", "b"));
        assert_eq!(stored.changes[1].change, scheme("c", "d"));
        assert_eq!(stored.changes[1].id, TweakId::GameMode);

        // The row and the time go to their places; a second mark keeps the first time
        port.mark_reverted(&[first], 7).unwrap();
        port.mark_reverted(&[first], 9).unwrap();
        let marked = port.optimize_run(run).unwrap().unwrap();
        assert_eq!(marked.changes[0].reverted_at, Some(7));
        assert_eq!(marked.changes[1].reverted_at, None);

        port.drop_optimize_changes(&[second]).unwrap();
        assert_eq!(port.optimize_run(run).unwrap().unwrap().changes.len(), 1);
        port.drop_optimize_changes(&[first]).unwrap();
        assert_eq!(port.optimize_run(run).unwrap(), None);
    }

    #[test]
    fn a_broken_journal_fails_with_the_text_of_the_storage_error() {
        let (dir, storage) = storage();
        let run = storage.begin_optimize_run(1).unwrap();
        drop_table(&dir, "optimize_changes");

        let own = storage
            .put_optimize_change(run, TweakId::GameMode, &scheme("a", "b"))
            .unwrap_err()
            .to_string();
        let through_port =
            Journal::put_optimize_change(&storage, run, TweakId::GameMode, &scheme("a", "b"))
                .unwrap_err();
        assert!(own.starts_with("database: "), "{own}");
        assert_eq!(through_port.0, own);

        let own = storage.optimize_run(run).unwrap_err().to_string();
        let through_port = Journal::optimize_run(&storage, run).unwrap_err();
        assert_eq!(through_port.0, own);

        let own = storage.mark_reverted(&[1], 5).unwrap_err().to_string();
        let through_port = Journal::mark_reverted(&storage, &[1], 5).unwrap_err();
        assert_eq!(through_port.0, own);

        let own = storage.drop_optimize_changes(&[1]).unwrap_err().to_string();
        let through_port = Journal::drop_optimize_changes(&storage, &[1]).unwrap_err();
        assert_eq!(through_port.0, own);
    }

    #[test]
    fn a_run_cannot_begin_in_a_broken_journal() {
        let (dir, storage) = storage();
        drop_table(&dir, "optimize_changes");
        drop_table(&dir, "optimize_runs");
        let own = storage.begin_optimize_run(1).unwrap_err().to_string();
        let through_port = Journal::begin_optimize_run(&storage, 1).unwrap_err();
        assert_eq!(through_port.0, own);
    }
}
