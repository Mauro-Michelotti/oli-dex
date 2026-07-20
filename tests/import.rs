//! Test della regola di merge dell'import — il punto critico anti-perdita-dati.
//! Operano sul livello `merge` (liste di `Variety` + DB in memoria), senza
//! dipendere da un file Excel reale.

use olidex::db;
use olidex::import::merge;
use olidex::model::{Source, Variety};
use olidex::parse::parse_pair;

fn v(name: &str, src: Source) -> Variety {
    Variety::new(name, src)
}

#[test]
fn manuali_preservate_senza_flag() {
    let conn = db::open_in_memory().unwrap();
    db::insert(&conn, &v("Biancolilla", Source::Manual)).unwrap();

    let incoming = vec![
        v("Frantoio", Source::Imported),
        v("Leccino", Source::Imported),
    ];
    let (ins, upd) = merge(&conn, &incoming, false).unwrap();

    assert_eq!((ins, upd), (2, 0));
    assert_eq!(db::count_by_source(&conn, Source::Manual).unwrap(), 1);
    assert_eq!(db::count_by_source(&conn, Source::Imported).unwrap(), 2);
}

#[test]
fn flag_azzera_solo_le_importate() {
    let conn = db::open_in_memory().unwrap();
    db::insert(&conn, &v("Biancolilla", Source::Manual)).unwrap();
    merge(&conn, &[v("Frantoio", Source::Imported)], false).unwrap();

    // Re-import con flag "sostituisci tutte le importate".
    merge(&conn, &[v("Leccino", Source::Imported)], true).unwrap();

    assert_eq!(db::count_by_source(&conn, Source::Manual).unwrap(), 1); // intatta
    assert_eq!(db::count_by_source(&conn, Source::Imported).unwrap(), 1); // solo Leccino
}

#[test]
fn upsert_importate_per_nome_senza_duplicare() {
    let conn = db::open_in_memory().unwrap();

    let mut a = v("Frantoio", Source::Imported);
    a.markers[0] = parse_pair("100-100").unwrap();
    merge(&conn, &[a], false).unwrap();

    let mut b = v("Frantoio", Source::Imported);
    b.markers[0] = parse_pair("200-200").unwrap();
    let (ins, upd) = merge(&conn, &[b], false).unwrap();

    assert_eq!((ins, upd), (0, 1));
    assert_eq!(db::count_by_source(&conn, Source::Imported).unwrap(), 1);
    let all = db::load_all(&conn).unwrap();
    assert_eq!(all[0].markers[0], parse_pair("200-200").unwrap());
}

#[test]
fn manuale_e_importata_stesso_nome_coesistono() {
    let conn = db::open_in_memory().unwrap();
    db::insert(&conn, &v("Biancolilla", Source::Manual)).unwrap();

    // Un'import con lo stesso nome non deve toccare la manuale: crea una riga
    // importata separata (le omonimie sono ammesse).
    let (ins, upd) = merge(&conn, &[v("Biancolilla", Source::Imported)], false).unwrap();

    assert_eq!((ins, upd), (1, 0));
    assert_eq!(db::count_by_source(&conn, Source::Manual).unwrap(), 1);
    assert_eq!(db::count_by_source(&conn, Source::Imported).unwrap(), 1);
    assert_eq!(db::load_all(&conn).unwrap().len(), 2);
}
