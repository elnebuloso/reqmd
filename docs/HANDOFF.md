# Übergabe

## Wo wir stehen

- Das Dateiformat ist entschieden (`docs/file-format.md`), alle Tasks des MVP sind einzeln durchgesprochen.
- `reqmd list`, `show` und `check` laufen und sind installiert (TASK-1 bis TASK-4 fertig).

## Als Nächstes

1. **TASK-5, `related`**, zuerst als Plan vorlegen. Zustand, Verweise und Einlesen gibt es schon in `src/requirement.rs`
   und `src/project.rs`.
2. Danach TASK-6, 7, 11, 12. TASK-13 misst nach dem MVP, ob das Tool etwas bringt.

## Offen beim Nutzer

- **Die Sammlung mit 476 Regeln und die Liste der 41 Widersprüche** liefert der Nutzer später. Ohne sie lässt sich TASK-5
  bauen, aber nicht abschließen. Auch TASK-6 und TASK-13 brauchen sie. Daran erinnern, sobald TASK-5 gebaut ist.

## Stolperfallen

- Die Sammlung gehört nie ins Repository, auch nicht als Testdaten. Hinein kommt nur das Messergebnis.
- `unrelated` (TASK-6) ist beschlossen, aber nur auf Probe: Dass Pflichtbegründungen zu Floskeln werden, ist eine Vermutung.
  Die Messung in TASK-6 entscheidet, ob es bleibt.
- `reqmd --version` zeigt schon 0.1.0, obwohl die Version erst mit TASK-12 fertig ist. Die Nummer sagt also nicht, welcher
  Stand installiert ist. Im Zweifel `make install`.
- `make install` ersetzt das `reqmd`, das auch andere Projekte auf diesem Rechner benutzen.

## Regelvorschläge

1. Zieldatei `AGENTS.md`, in die Liste oben:
   > **Settle one decision at a time with the user.** Explain it in plain words with a short example, recommend one option and
   > end with a single question. No list of open points at once.
