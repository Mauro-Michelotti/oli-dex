// SPDX-License-Identifier: GPL-3.0-only

//! Import da fogli Excel con salvaguardia delle voci manuali.
//!
//! Regola cardine (rischio di perdita dati): le righe `manual` non vengono
//! **mai** toccate. Senza flag l'import fa *upsert per nome* sulle sole righe
//! `imported`; con il flag `replace_all` azzera tutte le importate e ricarica.

use crate::db;
use crate::markers;
use crate::model::{Source, Variety};
use crate::parse::parse_pair;
use anyhow::{anyhow, Context, Result};
use calamine::{open_workbook_auto, Data, Reader};
use rusqlite::Connection;
use std::path::Path;

/// Riga saltata durante l'import, con motivo (per il report all'utente).
#[derive(Debug, Clone)]
pub struct SkippedRow {
    /// Numero di riga nel foglio (1-based, intestazione compresa).
    pub row_number: usize,
    pub reason: String,
}

/// Esito complessivo di un import.
#[derive(Debug, Default)]
pub struct ImportReport {
    pub inserted: usize,
    pub updated: usize,
    pub skipped: Vec<SkippedRow>,
    pub replaced_all: bool,
}

/// Legge, interpreta e fonde nel database un file Excel.
pub fn import_file(conn: &Connection, path: &Path, replace_all: bool) -> Result<ImportReport> {
    let (incoming, skipped) = read_varieties(path)?;
    let (inserted, updated) = merge(conn, &incoming, replace_all)?;
    Ok(ImportReport {
        inserted,
        updated,
        skipped,
        replaced_all: replace_all,
    })
}

/// Legge le varietà dal primo foglio del workbook, mappando le colonne per
/// intestazione. Ritorna anche l'elenco delle righe scartate.
pub fn read_varieties(path: &Path) -> Result<(Vec<Variety>, Vec<SkippedRow>)> {
    let mut wb =
        open_workbook_auto(path).with_context(|| format!("apertura file {}", path.display()))?;
    let names = wb.sheet_names();
    let sheet = names
        .first()
        .cloned()
        .ok_or_else(|| anyhow!("il file non contiene fogli"))?;
    let range = wb
        .worksheet_range(&sheet)
        .with_context(|| format!("lettura foglio \"{sheet}\""))?;

    let mut iter = range.rows();
    let header = iter.next().ok_or_else(|| anyhow!("foglio vuoto"))?;

    // Mappatura colonne: nome varietà + i marcatori riconosciuti.
    let mut name_col: Option<usize> = None;
    let mut marker_col: [Option<usize>; markers::N] = [None; markers::N];
    for (ci, cell) in header.iter().enumerate() {
        let h = cell_to_string(cell);
        let hl = h.trim().to_lowercase();
        if name_col.is_none()
            && matches!(
                hl.as_str(),
                "nome" | "varietà" | "varieta" | "variety" | "name"
            )
        {
            name_col = Some(ci);
        } else if let Some(mi) = markers::index_of(&h) {
            marker_col[mi] = Some(ci);
        }
    }
    let name_col = name_col.ok_or_else(|| {
        anyhow!("colonna nome non trovata (attesa una fra: Nome, Varietà, Variety)")
    })?;

    let mut out = Vec::new();
    let mut skipped = Vec::new();
    for (ri, row) in iter.enumerate() {
        let sheet_row = ri + 2; // +1 header, +1 per passare a 1-based
        let name = row
            .get(name_col)
            .map(cell_to_string)
            .unwrap_or_default()
            .trim()
            .to_string();
        if name.is_empty() {
            continue; // riga senza nome: la salto silenziosamente
        }

        let mut v = Variety::new(name, Source::Imported);
        let mut ok = true;
        for mi in 0..markers::N {
            let Some(ci) = marker_col[mi] else { continue };
            let raw = row.get(ci).map(cell_to_string).unwrap_or_default();
            match parse_pair(&raw) {
                Ok(pair) => v.markers[mi] = pair,
                Err(e) => {
                    skipped.push(SkippedRow {
                        row_number: sheet_row,
                        reason: format!("{} ({})", e, markers::MARKERS[mi]),
                    });
                    ok = false;
                    break;
                }
            }
        }
        if ok {
            out.push(v);
        }
    }
    Ok((out, skipped))
}

/// Fonde le varietà importate nel database secondo la regola descritta nel
/// modulo. Ritorna `(inserite, aggiornate)`. Atomico: tutto o niente.
pub fn merge(conn: &Connection, incoming: &[Variety], replace_all: bool) -> Result<(usize, usize)> {
    let tx = conn.unchecked_transaction()?;
    if replace_all {
        db::delete_imported(&tx)?;
    }
    let mut inserted = 0;
    let mut updated = 0;
    for v in incoming {
        if !replace_all {
            if let Some(id) = db::imported_id_by_name(&tx, &v.name)? {
                let mut existing = v.clone();
                existing.id = Some(id);
                db::update(&tx, &existing)?;
                updated += 1;
                continue;
            }
        }
        db::insert(&tx, v)?;
        inserted += 1;
    }
    tx.commit()?;
    Ok((inserted, updated))
}

/// Converte una cella Excel in stringa. I numeri interi vengono resi senza
/// `.0` (Excel memorizza spesso `212` come `212.0`).
fn cell_to_string(c: &Data) -> String {
    match c {
        Data::Empty => String::new(),
        Data::String(s) => s.clone(),
        Data::Int(i) => i.to_string(),
        Data::Float(f) => {
            if f.fract() == 0.0 && f.abs() < 1e15 {
                format!("{}", *f as i64)
            } else {
                f.to_string()
            }
        }
        Data::Bool(b) => b.to_string(),
        Data::DateTimeIso(s) | Data::DurationIso(s) => s.clone(),
        _ => String::new(),
    }
}
