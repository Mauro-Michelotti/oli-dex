// SPDX-License-Identifier: GPL-3.0-only

//! Export CSV (separatore `;`, compatibile con Excel in locale italiano).
//! Nessuna dipendenza esterna: scrittura manuale.

use crate::markers::{MARKERS, N};
use crate::model::Variety;
use anyhow::{Context, Result};
use std::io::Write;
use std::path::Path;

/// Scrive tutte le varietà in un CSV con intestazioni `Nome;Origine;<marcatori>`.
pub fn export_csv(path: &Path, varieties: &[Variety]) -> Result<()> {
    let mut f = std::fs::File::create(path)
        .with_context(|| format!("creazione file {}", path.display()))?;

    let mut header = String::from("Nome;Origine");
    for m in MARKERS {
        header.push(';');
        header.push_str(m);
    }
    writeln!(f, "{header}")?;

    for v in varieties {
        let mut line = format!("{};{}", escape(&v.name), v.source.as_str());
        for i in 0..N {
            line.push(';');
            if let Some(p) = v.markers[i] {
                line.push_str(&p.to_string());
            }
        }
        writeln!(f, "{line}")?;
    }
    Ok(())
}

fn escape(s: &str) -> String {
    if s.contains(';') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}
