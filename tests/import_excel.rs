//! Lettura Excel end-to-end su una fixture reale (`tests/fixtures/esempio.xlsx`),
//! generata con openpyxl. Copre: alias colonna nome, normalizzazione della
//! coppia, omozigote da valore singolo, cella vuota, riga con valore non valido
//! (saltata) e riga senza nome (ignorata), più una colonna extra ignorata.

use olidex::db;
use olidex::import::{import_file, read_varieties};
use olidex::markers;
use olidex::model::Source;
use olidex::parse::parse_pair;
use std::path::PathBuf;

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/esempio.xlsx")
}

#[test]
fn legge_e_normalizza_dallexcel() {
    let (vs, skipped) = read_varieties(&fixture()).unwrap();

    // Biancolilla + Frantoio validi; Cattiva saltata; riga senza nome ignorata.
    assert_eq!(vs.len(), 2);
    assert_eq!(skipped.len(), 1);

    let i59 = markers::index_of("GAPU59").unwrap();
    let i71a = markers::index_of("GAPU71A").unwrap();
    let i18 = markers::index_of("DCA18").unwrap();

    let bianco = vs.iter().find(|v| v.name == "Biancolilla").unwrap();
    assert_eq!(bianco.source, Source::Imported);
    assert_eq!(bianco.markers[i59], parse_pair("212").unwrap()); // 212 -> 212-212
    assert_eq!(bianco.markers[i71a], parse_pair("210-214").unwrap()); // 214-210 normalizzato
    assert_eq!(bianco.markers[i18], parse_pair("180-186").unwrap());

    let frantoio = vs.iter().find(|v| v.name == "Frantoio").unwrap();
    assert_eq!(frantoio.markers[i71a], None); // cella vuota
}

#[test]
fn import_file_popola_il_db() {
    let conn = db::open_in_memory().unwrap();
    let report = import_file(&conn, &fixture(), false).unwrap();

    assert_eq!(report.inserted, 2);
    assert_eq!(report.updated, 0);
    assert_eq!(report.skipped.len(), 1);
    assert_eq!(db::count_by_source(&conn, Source::Imported).unwrap(), 2);
}
