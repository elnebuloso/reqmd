# Übergabe

## Wo wir stehen

- Das Dateiformat ist entschieden (`docs/file-format.md`), alle Tasks des MVP sind einzeln durchgesprochen.
- `reqmd list`, `show`, `check` und `related` laufen und sind installiert (TASK-1 bis TASK-5 fertig).
- `related` findet 33 von 41 bekannten Widersprüchen, Ziel waren 32.

## Als Nächstes

1. **TASK-6, `create` und `replace`**, zuerst als Plan vorlegen. Die Suche steht in `src/related.rs`, das Lesen eines Entwurfs ist
   `read_draft` in `src/requirement.rs`.
2. Danach TASK-7, 11, 12. TASK-13 misst nach dem MVP, ob das Tool etwas bringt.

## Offen beim Nutzer

- Für die Messungen in TASK-6 und TASK-13 den Nutzer nach dem Ort der Sammlung fragen. Sie liegt im alten Format vor und muss
  umgewandelt werden, das Skript dafür ist nicht aufgehoben.

## Stolperfallen

- Die Sammlung gehört nie ins Repository, auch nicht als Testdaten. Hinein kommt nur das Messergebnis.
- `unrelated` (TASK-6) ist beschlossen, aber nur auf Probe: Dass Pflichtbegründungen zu Floskeln werden, ist eine Vermutung.
  Die Messung in TASK-6 entscheidet, ob es bleibt.
- `reqmd --version` zeigt schon 0.1.0, obwohl die Version erst mit TASK-12 fertig ist. Die Nummer sagt also nicht, welcher
  Stand installiert ist. Im Zweifel `make install`.
- `make install` ersetzt das `reqmd`, das auch andere Projekte auf diesem Rechner benutzen.
