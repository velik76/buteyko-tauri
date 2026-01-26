use crate::custom_types::TrainingInfo;

use chrono::Local;
use log::{debug, info};
// use rusqlite::{params, Connection, Result};
use chrono::{DateTime, NaiveDateTime, Utc};
use rusqlite::{params, Connection, Result as SqlResult};
use std::path::Path;
// use std::result as std_result;
use std::time::{Duration, UNIX_EPOCH};

const DB_VERSION: u32 = 1;

const DB_FILENAME: &str = "buteyko.db";

const DOCUMENT_TABLE_CREATE_STATEMENT: &str = r#"
            CREATE TABLE IF NOT EXISTS training (
                  id         INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL,
                  dt         INTEGER NOT NULL,
                  dt_str     TEXT NOT NULL,
                  cp_start   INTEGER NOT NULL,
                  cp_5min    INTEGER NOT NULL,
                  cp_10min   INTEGER NOT NULL,
                  cp_15min   INTEGER NOT NULL,
                  cp_20min   INTEGER NOT NULL,
                  cp_25min   INTEGER NOT NULL,
                  cp_30min   INTEGER NOT NULL,
                  cp_35min   INTEGER NOT NULL,
                  cp_40min   INTEGER NOT NULL,
                  cp_45min   INTEGER NOT NULL,
                  max_pause  INTEGER NOT NULL
                  );
"#;

#[derive(Debug)]
struct TrainingEntryInDb {
    id: i32,
    ti: TrainingInfo,
}
#[derive(Debug)]
pub struct Database {
    conn: Connection,
}
impl Database {
    pub fn new() -> Self {
        let create_db = !Path::new(DB_FILENAME).exists();
        let conn = Connection::open(DB_FILENAME).unwrap();

        // Check if database file exists
        if create_db {
            info!("Creating new database");

            conn.execute(
                DOCUMENT_TABLE_CREATE_STATEMENT,
                (), // empty list of parameters.
            )
            .unwrap();

            conn.execute("CREATE INDEX idx_training on training (dt, cp_start)", ())
                .unwrap();

            conn.execute(
                "CREATE TABLE IF NOT EXISTS version (
                    version         INTEGER,
                    creation_dt     datetime default current_timestamp )",
                (),
            )
            .unwrap();

            let dt: chrono::prelude::NaiveDateTime = Local::now().naive_local();
            conn.execute(
                "INSERT INTO version (version, creation_dt) VALUES (?1, ?2)",
                params![&DB_VERSION, &dt],
            )
            .unwrap();
        } else {
            debug!("Database file exists");
        }
        Database { conn }
    }

    pub fn store(&self, ti: &TrainingInfo) -> SqlResult<()> {
        println!("Storing in db");

        let d = UNIX_EPOCH + Duration::from_secs((ti.timestamp_start as u64) / 1000);
        let datetime = DateTime::<Utc>::from(d);
        let timestamp_str = datetime.format("%Y-%m-%d %H:%M:%S").to_string();

        self.conn.execute(
            "INSERT INTO training (dt,
                                       dt_str,
                                       cp_start,
                                       cp_5min,
                                       cp_10min,
                                       cp_15min,
                                       cp_20min,
                                       cp_25min,
                                       cp_30min,
                                       cp_35min,
                                       cp_40min,
                                       cp_45min,
                                       max_pause)
                                       VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                &ti.timestamp_start,
                &timestamp_str,
                &ti.cp_start,
                ti.cps.get(0).copied().unwrap_or(-1),
                ti.cps.get(1).copied().unwrap_or(-1),
                ti.cps.get(2).copied().unwrap_or(-1),
                ti.cps.get(3).copied().unwrap_or(-1),
                ti.cps.get(4).copied().unwrap_or(-1),
                ti.cps.get(5).copied().unwrap_or(-1),
                ti.cps.get(6).copied().unwrap_or(-1),
                ti.cps.get(7).copied().unwrap_or(-1),
                ti.cps.get(8).copied().unwrap_or(-1),
                &ti.max_pause,
            ],
        )?;
        Ok(())
    }
}
