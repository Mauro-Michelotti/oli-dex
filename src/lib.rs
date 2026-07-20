// SPDX-License-Identifier: GPL-3.0-only

//! OliDex — logica di dominio per l'identificazione di varietà di olivo
//! tramite marcatori molecolari SSR.
//!
//! Questa libreria è indipendente dall'interfaccia grafica: contiene il
//! modello dati, il parsing dei valori, la ricerca, la persistenza SQLite,
//! l'import da Excel e l'export CSV. Il binario (`src/main.rs`) vi costruisce
//! sopra la UI Slint.

pub mod db;
pub mod export;
pub mod import;
pub mod markers;
pub mod model;
pub mod parse;
pub mod search;
