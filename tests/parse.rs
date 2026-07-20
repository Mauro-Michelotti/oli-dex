use olidex::model::AllelePair;
use olidex::parse::parse_pair;

#[test]
fn ordine_irrilevante() {
    assert_eq!(
        parse_pair("210-214").unwrap(),
        parse_pair("214-210").unwrap()
    );
    assert_eq!(
        parse_pair("210-214").unwrap(),
        Some(AllelePair::new(210, 214))
    );
}

#[test]
fn valore_singolo_diventa_omozigote() {
    assert_eq!(parse_pair("212").unwrap(), Some(AllelePair::new(212, 212)));
}

#[test]
fn separatori_ammessi() {
    let atteso = Some(AllelePair::new(210, 214));
    assert_eq!(parse_pair("210-214").unwrap(), atteso);
    assert_eq!(parse_pair("210/214").unwrap(), atteso);
    assert_eq!(parse_pair("214 210").unwrap(), atteso);
    assert_eq!(parse_pair("  210 - 214 ").unwrap(), atteso);
}

#[test]
fn vuoto_e_spazi_sono_none() {
    assert_eq!(parse_pair("").unwrap(), None);
    assert_eq!(parse_pair("   ").unwrap(), None);
}

#[test]
fn input_non_valido_e_errore() {
    assert!(parse_pair("abc").is_err());
    assert!(parse_pair("210-abc").is_err());
    assert!(parse_pair("1-2-3").is_err());
}
