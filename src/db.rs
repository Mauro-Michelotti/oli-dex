// SPDX-License-Identifier: GPL-3.0-only

//! Persistenza SQLite. Il database è la fonte di verità; la UI ne tiene una
//! copia in memoria per la ricerca.

use crate::markers::{COLUMNS, N};
use crate::model::{AllelePair, Source, Variety};
use anyhow::{Context, Result};
use rusqlite::types::Value;
use rusqlite::{params_from_iter, Connection, OptionalExtension};
use std::path::Path;

/// Apre (creando file e cartelle se necessario) il database e ne garantisce lo schema.
pub fn open(path: &Path) -> Result<Connection> {
    if let Some(dir) = path.parent() {
        if !dir.as_os_str().is_empty() {
            std::fs::create_dir_all(dir)
                .with_context(|| format!("creazione cartella {}", dir.display()))?;
        }
    }
    let conn =
        Connection::open(path).with_context(|| format!("apertura database {}", path.display()))?;
    init_schema(&conn)?;
    Ok(conn)
}

/// Database in memoria, usato nei test.
pub fn open_in_memory() -> Result<Connection> {
    let conn = Connection::open_in_memory()?;
    init_schema(&conn)?;
    Ok(conn)
}

fn init_schema(conn: &Connection) -> Result<()> {
    let cols = COLUMNS
        .iter()
        .map(|c| format!("{c} TEXT"))
        .collect::<Vec<_>>()
        .join(",\n            ");
    conn.execute_batch(&format!(
        "CREATE TABLE IF NOT EXISTS variety (
            id INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            source TEXT NOT NULL CHECK(source IN ('manual','imported')),
            {cols}
        );
        CREATE INDEX IF NOT EXISTS idx_variety_name ON variety(name);"
    ))?;
    Ok(())
}

/// Carica tutte le varietà, ordinate per nome (case-insensitive).
pub fn load_all(conn: &Connection) -> Result<Vec<Variety>> {
    let cols = COLUMNS.join(", ");
    let sql = format!("SELECT id, name, source, {cols} FROM variety ORDER BY name COLLATE NOCASE");
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map([], |row| {
        let mut markers: [Option<AllelePair>; N] = [None; N];
        for (i, slot) in markers.iter_mut().enumerate() {
            let cell: Option<String> = row.get(3 + i)?;
            *slot = cell.as_deref().and_then(parse_stored);
        }
        let source_s: String = row.get(2)?;
        Ok(Variety {
            id: Some(row.get(0)?),
            name: row.get(1)?,
            source: Source::from_str(&source_s).unwrap_or(Source::Imported),
            markers,
        })
    })?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .context("lettura righe variety")
}

/// Inserisce una nuova varietà, restituendone l'id.
pub fn insert(conn: &Connection, v: &Variety) -> Result<i64> {
    let cols = COLUMNS.join(", ");
    let placeholders = (1..=(2 + N))
        .map(|i| format!("?{i}"))
        .collect::<Vec<_>>()
        .join(", ");
    let sql = format!("INSERT INTO variety (name, source, {cols}) VALUES ({placeholders})");
    conn.execute(&sql, params_from_iter(row_values(v)))?;
    Ok(conn.last_insert_rowid())
}

/// Aggiorna una varietà esistente (richiede `id`).
pub fn update(conn: &Connection, v: &Variety) -> Result<()> {
    let id = v.id.context("update: la varietà non ha id")?;
    let set = COLUMNS
        .iter()
        .enumerate()
        .map(|(i, c)| format!("{c} = ?{}", i + 3))
        .collect::<Vec<_>>()
        .join(", ");
    let sql = format!(
        "UPDATE variety SET name = ?1, source = ?2, {set} WHERE id = ?{}",
        3 + N
    );
    let mut vals = row_values(v);
    vals.push(Value::Integer(id));
    conn.execute(&sql, params_from_iter(vals))?;
    Ok(())
}

/// Elimina una varietà per id.
pub fn delete(conn: &Connection, id: i64) -> Result<()> {
    conn.execute("DELETE FROM variety WHERE id = ?1", [id])?;
    Ok(())
}

/// Elimina **tutte** le righe importate (le manuali restano intatte).
/// Restituisce il numero di righe rimosse.
pub fn delete_imported(conn: &Connection) -> Result<usize> {
    Ok(conn.execute("DELETE FROM variety WHERE source = 'imported'", [])?)
}

/// Id della prima riga *importata* con quel nome, se esiste. Usato dall'upsert
/// dell'import (le righe manuali non vengono mai considerate qui).
pub fn imported_id_by_name(conn: &Connection, name: &str) -> Result<Option<i64>> {
    Ok(conn
        .query_row(
            "SELECT id FROM variety WHERE source = 'imported' AND name = ?1 LIMIT 1",
            [name],
            |r| r.get::<_, i64>(0),
        )
        .optional()?)
}

/// Conta le righe di una data origine (comodo nei test anti-perdita-dati).
pub fn count_by_source(conn: &Connection, source: Source) -> Result<i64> {
    Ok(conn.query_row(
        "SELECT COUNT(*) FROM variety WHERE source = ?1",
        [source.as_str()],
        |r| r.get(0),
    )?)
}

// --- helper interni ---

/// Valori `name, source, m0..m10` come `Value` per i placeholder `?1..?(2+N)`.
fn row_values(v: &Variety) -> Vec<Value> {
    let mut vals: Vec<Value> = Vec::with_capacity(3 + N);
    vals.push(Value::Text(v.name.clone()));
    vals.push(Value::Text(v.source.as_str().to_string()));
    for m in &v.markers {
        vals.push(match m {
            Some(p) => Value::Text(p.to_string()),
            None => Value::Null,
        });
    }
    vals
}

/// La forma memorizzata è sempre `"min-max"` normalizzata.
fn parse_stored(s: &str) -> Option<AllelePair> {
    let (a, b) = s.split_once('-')?;
    Some(AllelePair::new(
        a.trim().parse().ok()?,
        b.trim().parse().ok()?,
    ))
}
