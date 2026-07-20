// SPDX-License-Identifier: GPL-3.0-only

//! Parsing e normalizzazione del testo di una casella marcatore.

use crate::model::AllelePair;
use std::fmt;

/// Errore di parsing di una coppia di alleli.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    pub input: String,
    pub reason: &'static str,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "valore \"{}\" non valido: {}", self.input, self.reason)
    }
}

impl std::error::Error for ParseError {}

/// Interpreta il testo di una casella marcatore.
///
/// - vuoto / solo spazi     → `Ok(None)` (campo non compilato)
/// - un solo numero `212`   → omozigote `212-212`
/// - due numeri `210-214`   → coppia (separatori ammessi: `-`, `/`, spazio)
///
/// La coppia risultante è normalizzata (`a <= b`), quindi l'ordine di
/// inserimento è irrilevante.
pub fn parse_pair(input: &str) -> Result<Option<AllelePair>, ParseError> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }

    let parts: Vec<&str> = trimmed
        .split(|c: char| c == '-' || c == '/' || c.is_whitespace())
        .filter(|s| !s.is_empty())
        .collect();

    let nums: Vec<u32> = parts
        .iter()
        .map(|p| p.parse::<u32>())
        .collect::<Result<_, _>>()
        .map_err(|_| ParseError {
            input: trimmed.to_string(),
            reason: "gli alleli devono essere numeri interi",
        })?;

    match nums.as_slice() {
        [x] => Ok(Some(AllelePair::new(*x, *x))),
        [x, y] => Ok(Some(AllelePair::new(*x, *y))),
        _ => Err(ParseError {
            input: trimmed.to_string(),
            reason: "attesi uno o due alleli",
        }),
    }
}
