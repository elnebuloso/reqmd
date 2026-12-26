# Übergabe

## Wo wir stehen

- Das Dateiformat ist entschieden (`docs/file-format.md`), alle Tasks des MVP sind einzeln durchgesprochen.
- `reqmd list`, `show`, `check`, `related`, `create` und `replace` laufen und sind installiert (TASK-1 bis TASK-6 fertig).
- `related` findet 33 von 41 bekannten Widersprüchen. `unrelated` bleibt, Agenten übersehen damit nicht mehr.

## Als Nächstes

1. **TASK-7, Zustand ändern**, zuerst als Plan vorlegen. `with_state` in `src/requirement.rs` und `due_successor` in `src/check.rs`
   sind dafür schon da.
2. Danach TASK-11 und 12. TASK-13 misst nach dem MVP, ob das Tool etwas bringt.

## Offen beim Nutzer

- **Strengere Anleitung in der Liste von `create` übernehmen?** Der Agent nennt dabei zuerst einen Fall, in dem beide Regeln gelten.
  Ohne Hinweis erkannten Agenten damit 36 statt 22 von 66 Widersprüchen, meldeten aber auch 43 statt 6 andere Regeln. Gemessen, noch
  nicht gebaut. Zahlen in TASK-6.
- Für die Messung in TASK-13 den Nutzer nach dem Ort der Sammlung fragen. Sie liegt im alten Format vor und muss umgewandelt
  werden, das Skript dafür ist nicht aufgehoben.

## Stolperfallen

- Die Sammlung gehört nie ins Repository, auch nicht als Testdaten. Hinein kommt nur das Messergebnis.
- Unteragenten bekommen Teile der laufenden Sitzung mit, auch Antworten des Nutzers. Für Messungen, bei denen Agenten nichts wissen
  dürfen, eigene `claude -p`-Prozesse in einem leeren Ordner nehmen.
- `reqmd --version` zeigt schon 0.1.0, obwohl die Version erst mit TASK-12 fertig ist. Die Nummer sagt also nicht, welcher
  Stand installiert ist. Im Zweifel `make install`.
- `make install` ersetzt das `reqmd`, das auch andere Projekte auf diesem Rechner benutzen.
