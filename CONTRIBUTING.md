# Contribuire a OliDex

Grazie per l'interesse. OliDex è un'applicazione desktop in **Rust + Slint +
SQLite** per identificare varietà di olivo dai marcatori molecolari SSR.

## Preparare l'ambiente

Serve una toolchain Rust stable (vedi [`rust-toolchain.toml`](rust-toolchain.toml)).

La logica di dominio si compila e si testa **senza dipendenze di sistema**:

```sh
cargo test  --no-default-features    # tutti i test di dominio
cargo build --no-default-features    # lib + binario senza GUI
```

Per l'interfaccia grafica serve la feature `gui`. Su **Linux** occorrono alcuni
pacchetti per il supporto font di Slint:

```sh
sudo apt install pkg-config libfontconfig-dev libxkbcommon-dev libwayland-dev
cargo run --features gui
```

Su **Windows** non serve fontconfig (Slint usa DirectWrite).

## Prima di aprire una Pull Request

1. `cargo fmt --all` — formattazione.
2. `cargo clippy --no-default-features` — lint.
3. `cargo test --no-default-features` — test verdi.

La CI esegue gli stessi controlli su Linux e verifica che la GUI compili su
Linux e Windows.

## Regole di dominio da rispettare

Sono i vincoli non ovvi che qualsiasi modifica deve preservare:

- **11 marcatori, insieme fisso** (vedi `src/markers.rs`).
- **I valori sono coppie di alleli** (`212-212`, `210-214`), non scalari:
  l'ordine nella coppia è irrilevante e l'omozigote si scrive anche come valore
  singolo.
- **Le omonimie sono attese**: una ricerca restituisce *tutte* le righe che
  combaciano, mai solo la prima.
- **Le voci manuali non si perdono in un re-import** salvo esplicito opt-in
  ("Sostituisci importate"). È una trappola di perdita dati: va rispettata.

## Licenza

Contribuendo accetti che il tuo codice sia distribuito sotto **GNU GPL v3.0**,
la stessa licenza del progetto.
