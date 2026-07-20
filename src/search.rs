// SPDX-License-Identifier: GPL-3.0-only

//! Ricerca delle varietà per combinazione di marcatori.

use crate::markers::N;
use crate::model::{AllelePair, Variety};

/// Criteri di ricerca: per ogni marcatore un valore opzionale.
/// `None` = casella lasciata vuota, ignorata nel confronto.
pub type Query = [Option<AllelePair>; N];

/// `true` se almeno una casella della query è compilata.
pub fn has_criteria(query: &Query) -> bool {
    query.iter().any(Option::is_some)
}

/// Cerca le varietà che soddisfano la query.
///
/// Regole:
/// - le caselle vuote sono ignorate (ricerca **parziale**);
/// - una varietà è match se, per **ogni** casella compilata, ha quel marcatore
///   presente e **uguale** (coppia normalizzata);
/// - vengono restituite **tutte** le corrispondenze (le omonimie non vengono
///   deduplicate).
///
/// Con query interamente vuota ritorna un vettore vuoto: spetta all'UI
/// pretendere almeno un criterio.
pub fn search<'a>(varieties: &'a [Variety], query: &Query) -> Vec<&'a Variety> {
    if !has_criteria(query) {
        return Vec::new();
    }
    varieties.iter().filter(|v| matches(v, query)).collect()
}

fn matches(v: &Variety, query: &Query) -> bool {
    query.iter().enumerate().all(|(i, wanted)| match wanted {
        None => true,
        Some(pair) => v.markers[i] == Some(*pair),
    })
}
