use std::{fmt::format, fs};
use std::path::Path;
use rusqlite::{Connection, Result};

use sea_orm::DatabaseBackend::Sqlite;
use yrs::Doc;

use crate::error::CommandError;
use crate::sync;

use sea_orm::{ConnectionTrait, Database, DatabaseConnection, DbBackend, DbErr, Schema};

use crate::entity::task;

pub fn save_doc(doc: &Doc, path: &Path) -> Result<(), CommandError> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|err| CommandError::Io(err.to_string()))?;
    }

    let tmp_path = path.with_extension("tmp");
    let update = sync::encode_update(doc);
    fs::write(&tmp_path, update).map_err(|err| CommandError::Io(err.to_string()))?;
    fs::rename(&tmp_path, path).map_err(|err| CommandError::Io(err.to_string()))
}

pub fn load_doc(path: &Path) -> Result<Doc, CommandError> {
    let doc = Doc::new();
    if !path.exists() {
        return Ok(doc);
    }

    let bytes = fs::read(path).map_err(|err| CommandError::Io(err.to_string()))?;
    if bytes.is_empty() {
        return Ok(doc);
    }

    sync::merge_update(&doc, &bytes).map_err(|err| CommandError::Io(err.to_string()))?;
    Ok(doc)
}

pub fn init_db(db_path:&Path) -> Result<Connection> {
    let conn = Connection::open(db_path)?;
    conn.execute_batch("
        CREATE TABLE IF NOT EXISTS tasks (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            description TEXT NOT NULL DEFAULT '',
            completed INTEGER NOT NULL DEFAULT 0,
            weight TEXT NOT NULL DEFAULT 'medium',
            due_date TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT
        );
    ")?;

    ensure_column(&conn, "tasks","weight","TEXT NOT NULL DEFAULT 'medium'")?;
    ensure_column(&conn,"tasks","due_date","TEXT")?;

    Ok(conn)
}

fn ensure_column(conn: &Connection,table:&str,column:&str,definition: &str) -> Result<()> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({table})"))?;
    let columns = stmt.query_map([],|row| row.get::<_,String>(1))?;
    let exists= columns.filter_map(Result::ok).any(|name| name == column);
    if !exists{
        conn.execute(
            &format!("ALTER TABLE {table} ADD COLUMN {column} {definition}"),[]
        )?;
    }Ok(())
}

pub async fn connect_and_init(db_path:&Path) -> Result<DatabaseConnection, DbErr> {
    if let Some(parent) = db_path.parent() && !parent.as_os_str().is_empty() {
        fs::create_dir_all(parent).map_err(|err| DbErr::Custom(format!("Không thể tạo thư mục dữ liệu: {err}")))?;
    }

    let normalized = db_path.to_string_lossy().replace('\\', "/");
    let url = format!("sqlite://{normalized}?mode=rwc");
    let db = Database::connect(&url).await?;

    let schema = Schema::new(DbBackend::Sqlite);
    let stmt = schema.create_table_from_entity(task::Entity).if_not_exists().to_owned();
    db.execute(DbBackend::Sqlite.build(&stmt)).await?;

    Ok(db)
}