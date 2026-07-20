# Formato del foglio Excel per l'import

OliDex importa le varietà dal **primo foglio** di un file `.xlsx` (o `.xls`).

## Struttura

- **Prima riga = intestazioni.** Le colonne sono riconosciute per nome, in modo
  tollerante a maiuscole/minuscole e spazi. L'ordine delle colonne è libero.
- **Una riga per varietà.**

### Colonne

| Colonna         | Obbligatoria | Note                                                        |
| --------------- | ------------ | ----------------------------------------------------------- |
| `Nome`          | sì           | Accettati anche `Varietà`, `Variety`, `Name`.               |
| 11 marcatori    | no           | `GAPU59`, `GAPU71A`, `GAPU71B`, `GAPU103A`, `UDO001`, `UDO003`, `UDO012`, `UDO028`, `UDO039`, `DCA09`, `DCA18`. Le colonne assenti diventano marcatori vuoti. |

Colonne extra non riconosciute vengono ignorate.

### Valori dei marcatori

- Coppia di alleli: `210-214` (separatori ammessi: `-`, `/`, spazio).
- Valore singolo (omozigote): `212` → interpretato come `212-212`.
- Cella vuota: marcatore assente per quella varietà.
- **L'ordine non conta**: `210-214` e `214-210` sono equivalenti (normalizzati a `min-max`).
- Valori non numerici fanno **saltare la riga**, riportata nel resoconto di import.

## Esempio

| Nome        | GAPU59  | GAPU71A | GAPU71B | … | DCA18   |
| ----------- | ------- | ------- | ------- | - | ------- |
| Biancolilla | 212-212 | 210-214 | 168-172 | … | 180-186 |
| Frantoio    | 208-214 | 210-210 |         | … | 178-186 |

## Comportamento dell'import (salvaguardia dati)

- Le varietà inserite a mano ("Crea Nuovo") **non vengono mai** modificate o
  cancellate da un import.
- **Senza** flag: le righe importate con lo stesso `Nome` di una precedente
  importazione vengono **aggiornate**; le altre vengono **aggiunte**. Le
  importate non presenti nel nuovo file **restano**.
- **Con** il flag *"Sostituisci tutte le importate"*: tutte le righe importate
  vengono prima azzerate e poi ricaricate dal file. Le manuali restano intatte.
