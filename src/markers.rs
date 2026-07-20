// SPDX-License-Identifier: GPL-3.0-only

//! I marcatori molecolari SSR gestiti dall'applicazione, in ordine fisso.
//!
//! Lo stesso ordine è usato ovunque: query di ricerca, colonne del database,
//! colonne della tabella dei risultati, intestazioni Excel.

/// Numero di marcatori.
pub const N: usize = 11;

/// Nomi canonici dei marcatori (come compaiono nella UI e nelle intestazioni).
pub const MARKERS: [&str; N] = [
    "GAPU59", "GAPU71A", "GAPU71B", "GAPU103A", "UDO001", "UDO003", "UDO012", "UDO028", "UDO039",
    "DCA09", "DCA18",
];

/// Nomi delle colonne SQLite corrispondenti, in parallelo a [`MARKERS`].
pub const COLUMNS: [&str; N] = [
    "gapu59", "gapu71a", "gapu71b", "gapu103a", "udo001", "udo003", "udo012", "udo028", "udo039",
    "dca09", "dca18",
];

/// Indice del marcatore a partire dal nome di un'intestazione, tollerante a
/// maiuscole/minuscole e spazi. `None` se l'intestazione non è un marcatore noto.
pub fn index_of(header: &str) -> Option<usize> {
    let target = normalize(header);
    MARKERS.iter().position(|m| normalize(m) == target)
}

fn normalize(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_whitespace())
        .flat_map(|c| c.to_uppercase())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_case_insensitive_e_spazi() {
        assert_eq!(index_of("GAPU59"), Some(0));
        assert_eq!(index_of(" gapu59 "), Some(0));
        assert_eq!(index_of("dca18"), Some(N - 1));
        assert_eq!(index_of("sconosciuto"), None);
    }
}
