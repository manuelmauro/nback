use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use bevy::prelude::*;
use rusqlite::{Connection, ErrorCode, OptionalExtension, params};

use super::{MAX_SCORES, Storage, StorageError};
use crate::{
    history::ScoreRecord,
    nback::{Channel, ChannelSet},
    settings::GameSettings,
};

/// How long to wait for another process holding a lock on the database.
const BUSY_TIMEOUT: Duration = Duration::from_secs(2);

/// Schema migrations; migration `i` brings the schema to version `i + 1`,
/// which is stored in `PRAGMA user_version`. Only ever append to this list.
const MIGRATIONS: &[&str] = &[
    // 1: the original schema. `IF NOT EXISTS` adopts databases created
    // before versioning, which have the same tables at version 0.
    "
    CREATE TABLE IF NOT EXISTS settings (
        id          INTEGER PRIMARY KEY CHECK (id = 1),
        n           INTEGER NOT NULL DEFAULT 2,
        rounds      INTEGER NOT NULL DEFAULT 24,
        round_time  REAL    NOT NULL DEFAULT 3.0,
        position    INTEGER NOT NULL DEFAULT 1,
        color       INTEGER NOT NULL DEFAULT 1,
        shape       INTEGER NOT NULL DEFAULT 1,
        sound       INTEGER NOT NULL DEFAULT 1
    );

    INSERT OR IGNORE INTO settings (id) VALUES (1);

    CREATE TABLE IF NOT EXISTS scores (
        id               INTEGER PRIMARY KEY AUTOINCREMENT,
        played_at        TEXT    NOT NULL DEFAULT (datetime('now')),
        n                INTEGER NOT NULL,
        total_rounds     INTEGER NOT NULL,
        round_duration   REAL    NOT NULL,
        correct          INTEGER NOT NULL,
        wrong            INTEGER NOT NULL,
        f1_score_percent INTEGER NOT NULL
    );
    ",
    // 2: whether "How to play" was opened (see `GameSettings::seen_tutorial`).
    "ALTER TABLE settings ADD COLUMN seen_tutorial INTEGER NOT NULL DEFAULT 0;",
    // 3: whether the music is off (see `GameSettings::muted`).
    "ALTER TABLE settings ADD COLUMN muted INTEGER NOT NULL DEFAULT 0;",
    // 4: the cues of each game and their scores (see `ScoreRecord`); NULL
    // for the games saved before.
    "
    ALTER TABLE scores ADD COLUMN channels INTEGER;
    ALTER TABLE scores ADD COLUMN f1_position INTEGER;
    ALTER TABLE scores ADD COLUMN f1_color INTEGER;
    ALTER TABLE scores ADD COLUMN f1_shape INTEGER;
    ALTER TABLE scores ADD COLUMN f1_sound INTEGER;
    ",
];

/// SQLite storage. `Connection` is not `Sync`, hence the `Mutex`.
pub struct SqliteStorage {
    conn: Mutex<Connection>,
}

impl SqliteStorage {
    /// Opens the database in the platform data directory. A corrupt file is
    /// moved aside and replaced; if the database still can't be opened, an
    /// in-memory database is used for this session.
    pub fn open_default() -> Self {
        Self::open_or_recover(&default_path())
    }

    /// Opens `path`, moving a corrupt file aside, or falls back to memory.
    fn open_or_recover(path: &Path) -> Self {
        if let Some(parent) = path.parent()
            && let Err(error) = fs::create_dir_all(parent)
        {
            error!("could not create {}: {error}", parent.display());
        }
        info!("database: {}", path.display());

        let result = match Self::open(path) {
            Err(error) if is_corrupt(&error) => {
                let aside = corrupt_path(path);
                warn!(
                    "{} is not a valid database ({error}); moving it to {}",
                    path.display(),
                    aside.display()
                );
                fs::rename(path, &aside)
                    .map_err(|e| StorageError(e.to_string()))
                    .and_then(|()| Self::open(path).map_err(StorageError::from))
            }
            result => result.map_err(StorageError::from),
        };
        result.unwrap_or_else(|error| {
            error!("could not open the database, progress won't be saved: {error}");
            Self::in_memory().expect("in-memory SQLite is always available")
        })
    }

    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        Self::with_connection(Connection::open(path)?)
    }

    pub fn in_memory() -> rusqlite::Result<Self> {
        Self::with_connection(Connection::open_in_memory()?)
    }

    fn with_connection(mut conn: Connection) -> rusqlite::Result<Self> {
        conn.busy_timeout(BUSY_TIMEOUT)?;
        migrate(&mut conn)?;
        Ok(SqliteStorage {
            conn: Mutex::new(conn),
        })
    }

    fn conn(&self) -> MutexGuard<'_, Connection> {
        // A panic while holding the lock can't leave the connection in a
        // state worse than SQLite's own transaction handling allows.
        self.conn
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

fn migrate(conn: &mut Connection) -> rusqlite::Result<()> {
    let version: usize = conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if version > MIGRATIONS.len() {
        warn!("database schema version {version} is newer than this build supports");
    }
    for (i, sql) in MIGRATIONS.iter().enumerate().skip(version) {
        let tx = conn.transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", i + 1)?;
        tx.commit()?;
        debug!("migrated the database to schema version {}", i + 1);
    }
    Ok(())
}

fn is_corrupt(error: &rusqlite::Error) -> bool {
    matches!(
        error.sqlite_error_code(),
        Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt)
    )
}

fn default_path() -> PathBuf {
    data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("nback")
        .join("nback.db")
}

/// The platform data directory. Android has no XDG-style directory, so the
/// app's private internal storage is used instead.
fn data_dir() -> Option<PathBuf> {
    #[cfg(target_os = "android")]
    return bevy::android::ANDROID_APP
        .get()
        .and_then(|app| app.internal_data_path());
    #[cfg(not(target_os = "android"))]
    return dirs::data_dir();
}

/// `nback.db` → `nback.db.corrupt-<unix seconds>`
fn corrupt_path(path: &Path) -> PathBuf {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default();
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(format!(".corrupt-{secs}"));
    path.with_file_name(name)
}

/// The settings table has one boolean column per channel.
fn column(channel: Channel) -> &'static str {
    match channel {
        Channel::Position => "position",
        Channel::Color => "color",
        Channel::Shape => "shape",
        Channel::Sound => "sound",
    }
}

impl Storage for SqliteStorage {
    fn load_settings(&self) -> Result<Option<GameSettings>, StorageError> {
        let settings = self
            .conn()
            .query_row("SELECT * FROM settings WHERE id = 1", [], |row| {
                let mut settings = GameSettings {
                    n: row.get("n")?,
                    round_time: row.get("round_time")?,
                    seen_tutorial: row.get("seen_tutorial")?,
                    muted: row.get("muted")?,
                    ..default()
                };
                for channel in Channel::ALL {
                    settings.channels.set(channel, row.get(column(channel))?);
                }
                Ok(settings)
            })
            .optional()?;
        Ok(settings)
    }

    fn save_settings(&self, s: &GameSettings) -> Result<(), StorageError> {
        let enabled = |channel| s.channels.contains(channel);
        self.conn().execute(
            "UPDATE settings SET n = ?1, rounds = ?2, round_time = ?3,
                 position = ?4, color = ?5, shape = ?6, sound = ?7,
                 seen_tutorial = ?8, muted = ?9
             WHERE id = 1",
            params![
                s.n,
                s.rounds(),
                s.round_time,
                enabled(Channel::Position),
                enabled(Channel::Color),
                enabled(Channel::Shape),
                enabled(Channel::Sound),
                s.seen_tutorial,
                s.muted,
            ],
        )?;
        Ok(())
    }

    fn load_scores(&self) -> Result<Vec<ScoreRecord>, StorageError> {
        let conn = self.conn();
        let mut stmt = conn.prepare(
            "SELECT n, total_rounds, round_duration, correct, wrong, f1_score_percent, played_at,
                    channels, f1_position, f1_color, f1_shape, f1_sound
             FROM scores ORDER BY id DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map([MAX_SCORES], |row| {
            Ok(ScoreRecord {
                n: row.get("n")?,
                total_rounds: row.get("total_rounds")?,
                round_duration: row.get("round_duration")?,
                correct: row.get("correct")?,
                wrong: row.get("wrong")?,
                f1_score_percent: row.get("f1_score_percent")?,
                played_at: row.get("played_at")?,
                channels: row
                    .get::<_, Option<u8>>("channels")?
                    .map(ChannelSet::from_bits),
                channel_f1: [
                    row.get("f1_position")?,
                    row.get("f1_color")?,
                    row.get("f1_shape")?,
                    row.get("f1_sound")?,
                ],
            })
        })?;
        let mut records = Vec::new();
        for row in rows {
            match row {
                Ok(record) => records.push(record),
                Err(error) => warn!("skipping unreadable score: {error}"),
            }
        }
        Ok(records)
    }

    fn insert_score(&self, record: &ScoreRecord) -> Result<(), StorageError> {
        self.conn().execute(
            "INSERT INTO scores (n, total_rounds, round_duration, correct, wrong, f1_score_percent,
                                 channels, f1_position, f1_color, f1_shape, f1_sound)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                record.n,
                record.total_rounds,
                record.round_duration,
                record.correct,
                record.wrong,
                record.f1_score_percent,
                record.channels.map(ChannelSet::bits),
                record.channel_f1[0],
                record.channel_f1[1],
                record.channel_f1[2],
                record.channel_f1[3],
            ],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(n: usize) -> ScoreRecord {
        ScoreRecord {
            n,
            total_rounds: 24,
            round_duration: 3.0,
            correct: 80,
            wrong: 8,
            f1_score_percent: 75,
            played_at: String::new(),
            channels: Some([Channel::Position, Channel::Sound].into_iter().collect()),
            channel_f1: [Some(80), None, None, Some(70)],
        }
    }

    /// A unique path in the system temp directory, removed on drop.
    struct TempPath(PathBuf);

    impl TempPath {
        fn new(name: &str) -> Self {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let dir = std::env::temp_dir().join(format!("nback-test-{name}-{nanos}"));
            fs::create_dir_all(&dir).unwrap();
            TempPath(dir)
        }
    }

    impl Drop for TempPath {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn fresh_database_has_default_settings_and_no_scores() {
        let db = SqliteStorage::in_memory().unwrap();
        assert_eq!(db.load_settings().unwrap(), Some(GameSettings::default()));
        assert!(db.load_scores().unwrap().is_empty());
    }

    #[test]
    fn settings_round_trip() {
        let db = SqliteStorage::in_memory().unwrap();
        let settings = GameSettings {
            n: 4,
            round_time: 2.5,
            channels: [Channel::Color, Channel::Sound].into_iter().collect(),
            seen_tutorial: true,
            muted: true,
        };
        db.save_settings(&settings).unwrap();
        assert_eq!(db.load_settings().unwrap(), Some(settings));
    }

    #[test]
    fn scores_are_newest_first_and_capped() {
        let db = SqliteStorage::in_memory().unwrap();
        for n in 0..MAX_SCORES + 5 {
            db.insert_score(&record(n)).unwrap();
        }
        let scores = db.load_scores().unwrap();
        assert_eq!(scores.len(), MAX_SCORES);
        assert_eq!(scores[0].n, MAX_SCORES + 4);
        assert_eq!(scores[MAX_SCORES - 1].n, 5);
        assert_eq!(scores[0].played_at.len(), "YYYY-MM-DD HH:MM:SS".len());
        assert_eq!(
            ScoreRecord {
                played_at: String::new(),
                ..scores[0].clone()
            },
            record(MAX_SCORES + 4)
        );
    }

    #[test]
    fn migrations_set_the_schema_version_and_are_idempotent() {
        let mut conn = Connection::open_in_memory().unwrap();
        migrate(&mut conn).unwrap();
        migrate(&mut conn).unwrap();
        let version: usize = conn
            .pragma_query_value(None, "user_version", |r| r.get(0))
            .unwrap();
        assert_eq!(version, MIGRATIONS.len());
    }

    #[test]
    fn databases_from_before_versioning_keep_their_data() {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch(MIGRATIONS[0]).unwrap();
        conn.execute_batch(
            "UPDATE settings SET n = 5, rounds = 45, sound = 0 WHERE id = 1;
             INSERT INTO scores (played_at, n, total_rounds, round_duration, correct, wrong, f1_score_percent)
             VALUES ('2025-01-02 03:04:05', 3, 29, 3.0, 100, 10, 66);",
        )
        .unwrap();
        let db = SqliteStorage::with_connection(conn).unwrap();

        let settings = db.load_settings().unwrap().unwrap();
        assert_eq!(settings.n, 5);
        assert!(!settings.seen_tutorial);
        assert!(!settings.muted);
        assert_eq!(settings.channels, {
            let mut c = ChannelSet::ALL;
            c.set(Channel::Sound, false);
            c
        });
        let scores = db.load_scores().unwrap();
        assert_eq!(scores.len(), 1);
        assert_eq!(scores[0].played_at, "2025-01-02 03:04:05");
        assert_eq!(scores[0].f1_score_percent, 66);
        assert_eq!(scores[0].channels, None);
        assert_eq!(scores[0].channel_f1, [None; 4]);
    }

    #[test]
    fn corrupt_files_are_detected() {
        let dir = TempPath::new("corrupt");
        let path = dir.0.join("nback.db");
        fs::write(&path, b"this is not a database, just some bytes........").unwrap();
        let error = SqliteStorage::open(&path)
            .err()
            .expect("garbage must not open");
        assert!(is_corrupt(&error), "{error}");
    }

    #[test]
    fn corrupt_files_are_moved_aside_and_replaced() {
        let dir = TempPath::new("recover");
        let path = dir.0.join("nback.db");
        fs::write(&path, b"this is not a database, just some bytes........").unwrap();

        let db = SqliteStorage::open_or_recover(&path);
        db.insert_score(&record(1)).unwrap();
        drop(db);

        let names: Vec<String> = fs::read_dir(&dir.0)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        assert!(
            names.iter().any(|n| n.starts_with("nback.db.corrupt-")),
            "{names:?}"
        );
        let reopened = SqliteStorage::open(&path).unwrap();
        assert_eq!(reopened.load_scores().unwrap().len(), 1);
    }

    #[test]
    fn corrupt_path_keeps_the_file_name() {
        let path = corrupt_path(Path::new("/data/nback/nback.db"));
        let name = path.file_name().unwrap().to_str().unwrap();
        assert!(name.starts_with("nback.db.corrupt-"), "{name}");
        assert_eq!(path.parent(), Some(Path::new("/data/nback")));
    }
}
