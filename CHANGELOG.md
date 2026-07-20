# Changelog

Tutte le modifiche rilevanti a OliDex sono annotate qui. Il formato segue
[Keep a Changelog](https://keepachangelog.com/it/1.1.0/) e il progetto adotta il
[Versionamento Semantico](https://semver.org/lang/it/).

## [Non rilasciato]

### Da fare
- Modifica/eliminazione delle voci manuali dalla UI.
- Pulsante "Esporta CSV" nell'interfaccia.

## [0.1.0] - 2026-07-20

### Aggiunto
- Ricerca per gli 11 marcatori SSR con match parziale ed esatto sulle sole
  caselle compilate; restituisce tutte le omonimie.
- Badge di origine **IMP** (importata) / **MAN** (manuale) nei risultati.
- "Crea Nuovo": inserimento di varietà manuali, immuni ai re-import.
- Import di fogli Excel con merge che **salvaguarda le voci manuali**; spunta
  opzionale "Sostituisci importate".
- Export CSV (libreria).
- Schermata "Informazioni" con logo, autore, versione + commit, licenza e stato
  dell'archivio.
- Distribuzione: binari per Linux e Windows pubblicati nelle GitHub Release.

[Non rilasciato]: https://github.com/Mauro-Michelotti/oli-dex/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/Mauro-Michelotti/oli-dex/releases/tag/v0.1.0
