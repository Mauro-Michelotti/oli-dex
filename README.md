# OliDex

[![CI](https://github.com/Mauro-Michelotti/oli-dex/actions/workflows/ci.yml/badge.svg)](https://github.com/Mauro-Michelotti/oli-dex/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/Mauro-Michelotti/oli-dex?sort=semver)](https://github.com/Mauro-Michelotti/oli-dex/releases/latest)
[![Licenza: GPL-3.0](https://img.shields.io/badge/licenza-GPL--3.0-blue.svg)](LICENSE)

Applicazione desktop per identificare varietà di olivo (~450) a partire da 11
marcatori molecolari SSR. L'utente inserisce i valori dei marcatori, l'app cerca
nel database locale e restituisce la/le varietà corrispondenti. Il database si
alimenta importando fogli Excel e si arricchisce a mano; **le voci manuali non
vengono mai perse in un re-import**.

Stack: **Rust** + **Slint** (GUI) + **SQLite** (rusqlite, compilato nel binario)
+ **calamine** (lettura Excel).

## Download

Gli eseguibili pronti all'uso per **Linux** e **Windows** si scaricano dalla
pagina delle release:

> **➜ [Scarica l'ultima versione](https://github.com/Mauro-Michelotti/oli-dex/releases/latest)**

| Sistema | File | Note |
|---------|------|------|
| Windows | `olidex-x86_64-windows.zip` | estrarre ed eseguire `olidex.exe`, nessuna dipendenza |
| Linux   | `olidex-x86_64-linux.tar.gz` | richiede le librerie grafiche del desktop (X11/Wayland, fontconfig), di norma già presenti |

Ogni release è costruita automaticamente dalla
[workflow di rilascio](.github/workflows/release.yml) alla pubblicazione di un
tag `vX.Y.Z`. Per compilare da sorgente vedi [Build & test](#build--test).

## Architettura

- **`src/lib.rs` (libreria `olidex`)** — logica di dominio, **senza** dipendenze
  GUI, quindi testabile in isolamento:
  - `markers` — i 11 marcatori in ordine fisso e la mappatura verso colonne DB / intestazioni Excel.
  - `model` — `AllelePair` (coppia normalizzata `a<=b`), `Source` (manual/imported), `Variety`.
  - `parse` — testo casella → coppia normalizzata (ordine irrilevante, omozigote da valore singolo).
  - `search` — match parziale ed esatto sulle sole caselle compilate; restituisce tutte le omonimie.
  - `db` — schema e CRUD SQLite; la copia in memoria è la fonte per la ricerca.
  - `import` — lettura Excel + **merge con salvaguardia delle voci manuali**.
  - `export` — export CSV.
- **`src/main.rs` + `src/gui.rs` (feature `gui`)** — interfaccia Slint; fa solo
  wiring fra i widget e la libreria.
- **`ui/app.slint`** — finestra principale (ricerca + tabella) e dialog "Crea Nuovo".

## Build & test

### Logica di dominio (nessuna dipendenza di sistema)

```sh
cargo test  --no-default-features      # esegue tutti i test della libreria
cargo build --no-default-features      # compila lib + binario (senza GUI)
```

Richiede solo un compilatore C (per SQLite `bundled`).

### Applicazione con interfaccia grafica

```sh
cargo run --features gui               # oppure semplicemente `cargo run` (gui è di default)
cargo build --release --features gui
```

Su **Linux** la build della GUI richiede alcuni pacchetti di sistema (per il
supporto font di Slint):

```sh
sudo apt install pkg-config libfontconfig-dev
```

A runtime servono le usuali librerie grafiche del desktop (X11/Wayland,
fontconfig), normalmente già presenti. Su **Windows** non serve fontconfig
(Slint usa DirectWrite): il vincolo "nessuna dipendenza esterna" è pienamente
soddisfatto lì.

> Nota "zero dipendenze runtime su Linux": è l'unico punto ancora aperto. Vedi
> la sezione Rischi nel piano di progetto per le opzioni (font incorporato +
> renderer software di Slint, oppure ripiego su fltk).

## Uso

- **Ricerca**: compila una o più caselle marcatore (`212-212`, `210/214`, `212`…)
  e premi **Cerca**. Le omonimie compaiono tutte.
- **Importa Excel…**: carica un `.xlsx`/`.xls` (vedi
  [`docs/formato-database.md`](docs/formato-database.md)). La spunta
  *"Sostituisci importate"* azzera e ricarica solo le righe importate.
- **Crea Nuovo**: aggiunge una varietà manuale, immune agli import.

Il database vive in `~/.local/share/OliDex/olidex.db` (Linux) e nel percorso dati
utente equivalente su Windows.

- **Info**: la schermata "Informazioni" mostra logo, autore, versione + numero
  commit (`--` fuori da un repo git), licenza e stato dell'archivio.

## Licenza

OliDex è distribuito sotto **GNU GPL v3.0** (vedi [`LICENSE`](LICENSE)), coerente
con l'opzione GPL del toolkit Slint. Le altre dipendenze (rusqlite, calamine,
rfd) sono sotto licenze permissive (MIT/Apache-2.0), compatibili con la GPLv3.

© 2026 Mauro Michelotti.
