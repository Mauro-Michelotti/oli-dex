use olidex::markers::N;
use olidex::model::{Source, Variety};
use olidex::parse::parse_pair;
use olidex::search::{search, Query};

fn var(name: &str, src: Source, vals: &[(usize, &str)]) -> Variety {
    let mut v = Variety::new(name, src);
    for (i, s) in vals {
        v.markers[*i] = parse_pair(s).unwrap();
    }
    v
}

fn query(vals: &[(usize, &str)]) -> Query {
    let mut q: Query = [None; N];
    for (i, s) in vals {
        q[*i] = parse_pair(s).unwrap();
    }
    q
}

#[test]
fn match_parziale_solo_campi_compilati() {
    let db = vec![
        var(
            "Biancolilla",
            Source::Imported,
            &[(0, "212-212"), (1, "210-214")],
        ),
        var("Altra", Source::Imported, &[(0, "200-200"), (1, "210-214")]),
    ];
    let res = search(&db, &query(&[(0, "212-212")]));
    assert_eq!(res.len(), 1);
    assert_eq!(res[0].name, "Biancolilla");
}

#[test]
fn omonimie_tutte_restituite() {
    let db = vec![
        var("Biancolilla", Source::Imported, &[(0, "212-212")]),
        var("Biancolilla (RG)", Source::Manual, &[(0, "212-212")]),
    ];
    let res = search(&db, &query(&[(0, "212-212")]));
    assert_eq!(res.len(), 2);
}

#[test]
fn ordine_irrilevante_nel_match() {
    let db = vec![var("X", Source::Imported, &[(1, "210-214")])];
    assert_eq!(search(&db, &query(&[(1, "214-210")])).len(), 1);
}

#[test]
fn marcatore_assente_non_matcha() {
    // La varietà non ha il marcatore 0 valorizzato: non deve matchare una
    // query che lo richiede.
    let db = vec![var("X", Source::Imported, &[(1, "210-214")])];
    assert!(search(&db, &query(&[(0, "212-212")])).is_empty());
}

#[test]
fn query_vuota_nessun_risultato() {
    let db = vec![var("X", Source::Imported, &[(0, "1-1")])];
    let vuota: Query = [None; N];
    assert!(search(&db, &vuota).is_empty());
}
