// SPDX-License-Identifier: GPL-3.0-only

//! Tipi di dominio: coppia di alleli, origine, varietà.

use std::fmt;

/// Coppia di alleli di un marcatore, **sempre normalizzata** con `a <= b`.
///
/// La normalizzazione rende il confronto indipendente dall'ordine di
/// inserimento: `210-214` e `214-210` producono la stessa coppia. Un valore
/// singolo (omozigote) è rappresentato come `a == b`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AllelePair {
    pub a: u32,
    pub b: u32,
}

impl AllelePair {
    /// Costruisce la coppia normalizzando l'ordine dei due alleli.
    pub fn new(x: u32, y: u32) -> Self {
        if x <= y {
            Self { a: x, b: y }
        } else {
            Self { a: y, b: x }
        }
    }
}

impl fmt::Display for AllelePair {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}-{}", self.a, self.b)
    }
}

/// Origine di una varietà nel database.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Source {
    /// Inserita a mano dall'utente ("Crea Nuovo"). **Mai** toccata dall'import.
    Manual,
    /// Proveniente da un import Excel.
    Imported,
}

impl Source {
    /// Forma testuale usata nella colonna `source` del database.
    pub fn as_str(self) -> &'static str {
        match self {
            Source::Manual => "manual",
            Source::Imported => "imported",
        }
    }

    /// Inverso di [`Source::as_str`].
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "manual" => Some(Source::Manual),
            "imported" => Some(Source::Imported),
            _ => None,
        }
    }
}

/// Una varietà: nome, origine e gli 11 marcatori (ciascuno opzionale).
#[derive(Debug, Clone)]
pub struct Variety {
    /// Id nel database; `None` finché non è stata persistita.
    pub id: Option<i64>,
    pub name: String,
    pub source: Source,
    /// Valore per ogni marcatore, in parallelo a [`crate::markers::MARKERS`];
    /// `None` = marcatore assente per questa varietà.
    pub markers: [Option<AllelePair>; crate::markers::N],
}

impl Variety {
    /// Nuova varietà senza id e con tutti i marcatori vuoti.
    pub fn new(name: impl Into<String>, source: Source) -> Self {
        Self {
            id: None,
            name: name.into(),
            source,
            markers: [None; crate::markers::N],
        }
    }
}
