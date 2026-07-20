// SPDX-License-Identifier: GPL-3.0-only

//! Interfaccia grafica Slint. La logica di dominio vive nella libreria
//! `olidex`; qui si fa solo wiring fra widget e libreria.

use anyhow::Result;
use olidex::model::{Source, Variety};
use olidex::search::Query;
use olidex::{db, import, markers, parse, search};
use slint::{ComponentHandle, ModelRc, SharedString, VecModel, Weak};
use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;

slint::include_modules!();

/// Stato condiviso fra i callback della UI.
struct State {
    conn: rusqlite::Connection,
    /// Copia in memoria del database, usata per la ricerca.
    varieties: Vec<Variety>,
    /// Valori correnti delle 11 caselle di ricerca.
    query: Query,
}

pub fn run() -> Result<()> {
    let db_path = default_db_path();
    let conn = db::open(&db_path)?;
    let varieties = db::load_all(&conn)?;
    let state = Rc::new(RefCell::new(State {
        conn,
        varieties,
        query: [None; markers::N],
    }));

    let ui = AppWindow::new()?;
    ui.set_markers(empty_marker_model());

    // Callback: casella marcatore modificata.
    {
        let state = state.clone();
        ui.on_marker_edited(move |idx, value| {
            let idx = idx as usize;
            if idx >= markers::N {
                return;
            }
            let mut st = state.borrow_mut();
            // Valore incompleto o non valido: lo trattiamo come "vuoto" ai fini
            // della ricerca, senza bloccare la digitazione.
            st.query[idx] = parse::parse_pair(value.as_str()).unwrap_or(None);
        });
    }

    // Callback: Cerca.
    {
        let state = state.clone();
        let ui_weak = ui.as_weak();
        ui.on_search(move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            let st = state.borrow();
            if !search::has_criteria(&st.query) {
                show_results(&ui, &[]);
                ui.set_status_text("Inserisci almeno un marcatore".into());
                return;
            }
            let matches = search::search(&st.varieties, &st.query);
            show_results(&ui, &matches);
            ui.set_status_text(format!("{} risultati", matches.len()).into());
        });
    }

    // Callback: Pulisci.
    {
        let state = state.clone();
        let ui_weak = ui.as_weak();
        ui.on_clear_fields(move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            state.borrow_mut().query = [None; markers::N];
            ui.set_markers(empty_marker_model()); // ricrea le caselle vuote
            let st = state.borrow();
            refresh_view(&ui, &st);
            ui.set_status_text("".into());
        });
    }

    // Callback: Importa Excel.
    {
        let state = state.clone();
        let ui_weak = ui.as_weak();
        ui.on_import_excel(move || {
            let Some(ui) = ui_weak.upgrade() else { return };
            let Some(path) = rfd::FileDialog::new()
                .add_filter("Fogli Excel", &["xlsx", "xls"])
                .pick_file()
            else {
                return;
            };
            let replace = ui.get_replace_imported();

            let outcome = {
                let st = state.borrow();
                import::import_file(&st.conn, &path, replace)
            };
            match outcome {
                Ok(report) => {
                    {
                        let mut st = state.borrow_mut();
                        match db::load_all(&st.conn) {
                            Ok(all) => st.varieties = all,
                            Err(e) => {
                                ui.set_status_text(format!("Errore ricarica: {e}").into());
                                return;
                            }
                        }
                    }
                    let st = state.borrow();
                    refresh_view(&ui, &st);
                    ui.set_status_text(
                        format!(
                            "Import: {} inserite, {} aggiornate, {} righe saltate{}",
                            report.inserted,
                            report.updated,
                            report.skipped.len(),
                            if report.replaced_all {
                                " · importate azzerate"
                            } else {
                                ""
                            }
                        )
                        .into(),
                    );
                }
                Err(e) => ui.set_status_text(format!("Errore import: {e}").into()),
            }
        });
    }

    // Callback: Crea Nuovo.
    {
        let state = state.clone();
        let ui_weak = ui.as_weak();
        ui.on_create_new(move || open_new_dialog(ui_weak.clone(), state.clone()));
    }

    // Callback: Info (schermata About).
    {
        let state = state.clone();
        ui.on_about(move || open_about_dialog(state.clone()));
    }

    // Vista iniziale: elenco completo.
    {
        let st = state.borrow();
        refresh_view(&ui, &st);
        ui.set_status_text(format!("{} varietà in archivio", st.varieties.len()).into());
    }

    ui.run()?;
    Ok(())
}

/// Apre la finestra "Crea Nuovo" e ne gestisce salvataggio/annullamento.
fn open_new_dialog(main: Weak<AppWindow>, state: Rc<RefCell<State>>) {
    let dialog = match NewVarietyDialog::new() {
        Ok(d) => d,
        Err(_) => return,
    };
    dialog.set_markers(empty_marker_model());

    // Buffer dei valori digitati nelle 11 caselle del dialog.
    let buffer = Rc::new(RefCell::new(vec![String::new(); markers::N]));

    {
        let buffer = buffer.clone();
        dialog.on_marker_edited(move |idx, val| {
            let idx = idx as usize;
            if idx < markers::N {
                buffer.borrow_mut()[idx] = val.to_string();
            }
        });
    }
    {
        let dw = dialog.as_weak();
        dialog.on_cancel(move || {
            if let Some(d) = dw.upgrade() {
                let _ = d.hide();
            }
        });
    }
    {
        let dw = dialog.as_weak();
        let buffer = buffer.clone();
        let state = state.clone();
        let main = main.clone();
        dialog.on_save(move || {
            let Some(d) = dw.upgrade() else { return };
            let name = d.get_variety_name().trim().to_string();
            if name.is_empty() {
                d.set_error_text("Il nome è obbligatorio.".into());
                return;
            }
            let mut v = Variety::new(name, Source::Manual);
            {
                let buf = buffer.borrow();
                for i in 0..markers::N {
                    match parse::parse_pair(&buf[i]) {
                        Ok(pair) => v.markers[i] = pair,
                        Err(e) => {
                            d.set_error_text(format!("{}: {e}", markers::MARKERS[i]).into());
                            return;
                        }
                    }
                }
            }
            {
                let mut st = state.borrow_mut();
                if let Err(e) = db::insert(&st.conn, &v) {
                    d.set_error_text(format!("Errore DB: {e}").into());
                    return;
                }
                if let Ok(all) = db::load_all(&st.conn) {
                    st.varieties = all;
                }
            }
            if let Some(m) = main.upgrade() {
                let st = state.borrow();
                refresh_view(&m, &st);
                m.set_status_text(format!("Aggiunta varietà manuale \"{}\"", v.name).into());
            }
            let _ = d.hide();
        });
    }

    let _ = dialog.show();
}

/// Apre la schermata "Informazioni" con autore, versione+commit, licenza e logo.
fn open_about_dialog(state: Rc<RefCell<State>>) {
    let dialog = match AboutDialog::new() {
        Ok(d) => d,
        Err(_) => return,
    };
    dialog.set_version(SharedString::from(env!("CARGO_PKG_VERSION")));
    dialog.set_commit(SharedString::from(env!("OLIDEX_COMMIT"))); // "--" fuori da un repo git
    dialog.set_license(SharedString::from("GPL-3.0-only"));
    dialog.set_repo_url(SharedString::from(env!("CARGO_PKG_REPOSITORY")));
    dialog.set_variety_count(state.borrow().varieties.len() as i32);
    dialog.set_db_path(SharedString::from(default_db_path().display().to_string()));

    {
        let dw = dialog.as_weak();
        dialog.on_dismiss(move || {
            if let Some(d) = dw.upgrade() {
                let _ = d.hide();
            }
        });
    }
    let _ = dialog.show();
}

/// Aggiorna la tabella dei risultati con la vista corrente: se ci sono criteri
/// mostra i match, altrimenti l'intero archivio.
fn refresh_view(ui: &AppWindow, st: &State) {
    let view: Vec<&Variety> = if search::has_criteria(&st.query) {
        search::search(&st.varieties, &st.query)
    } else {
        st.varieties.iter().collect()
    };
    show_results(ui, &view);
}

/// Applica una vista alla tabella: righe + contatore risultati.
fn show_results(ui: &AppWindow, items: &[&Variety]) {
    ui.set_results(build_results(items));
    ui.set_result_count(items.len() as i32);
}

/// Costruisce il modello righe: nome, badge origine e gli 11 valori marcatore.
fn build_results(items: &[&Variety]) -> ModelRc<ResultRow> {
    let rows: Vec<ResultRow> = items
        .iter()
        .map(|v| {
            let cells: Vec<SharedString> = v
                .markers
                .iter()
                .map(|m| SharedString::from(m.map(|p| p.to_string()).unwrap_or_default()))
                .collect();
            ResultRow {
                name: SharedString::from(v.name.as_str()),
                badge: SharedString::from(match v.source {
                    Source::Manual => "MAN",
                    Source::Imported => "IMP",
                }),
                manual: v.source == Source::Manual,
                cells: ModelRc::new(VecModel::from(cells)),
            }
        })
        .collect();
    ModelRc::new(VecModel::from(rows))
}

/// Modello con le 11 etichette marcatore e valori vuoti.
fn empty_marker_model() -> ModelRc<MarkerField> {
    let fields: Vec<MarkerField> = markers::MARKERS
        .iter()
        .map(|m| MarkerField {
            name: SharedString::from(*m),
            value: SharedString::new(),
        })
        .collect();
    ModelRc::new(VecModel::from(fields))
}

/// Percorso del database nella cartella dati utente.
fn default_db_path() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("OliDex")
        .join("olidex.db")
}
