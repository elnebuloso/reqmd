# Übergabe

## Wo wir stehen

- Das Dateiformat ist entschieden (`docs/file-format.md`), alle Tasks des MVP sind einzeln durchgesprochen.
- `reqmd list`, `show` und `check` laufen und sind installiert (TASK-1 bis TASK-4 fertig).
- `reqmd related` läuft und ist installiert. An TASK-5 fehlt nur noch die Messung (Kriterium 5).

## Als Nächstes

1. **TASK-5 messen**, sobald die Sammlung da ist: Mindestens 32 der 41 Widersprüche müssen unter den 20 besten Treffern sein.
   Reicht es nicht, zuerst zusammengesetzte Wörter ansehen (`Ausleihfrist` findet `Ausleihe` nicht).
2. Danach TASK-6, 7, 11, 12. TASK-13 misst nach dem MVP, ob das Tool etwas bringt.

## Offen beim Nutzer

- **Die Sammlung mit 476 Regeln und die Liste der 41 Widersprüche.** TASK-5 lässt sich ohne sie nicht abschließen, auch TASK-6
  und TASK-13 brauchen sie. `related` ist gebaut, sie wird also jetzt gebraucht.

## Stolperfallen

- Die Sammlung gehört nie ins Repository, auch nicht als Testdaten. Hinein kommt nur das Messergebnis.
- `unrelated` (TASK-6) ist beschlossen, aber nur auf Probe: Dass Pflichtbegründungen zu Floskeln werden, ist eine Vermutung.
  Die Messung in TASK-6 entscheidet, ob es bleibt.
- `reqmd --version` zeigt schon 0.1.0, obwohl die Version erst mit TASK-12 fertig ist. Die Nummer sagt also nicht, welcher
  Stand installiert ist. Im Zweifel `make install`.
- `make install` ersetzt das `reqmd`, das auch andere Projekte auf diesem Rechner benutzen.
