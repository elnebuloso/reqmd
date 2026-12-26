# Übergabe

## Wo wir stehen

- Das Dateiformat ist entschieden (`docs/file-format.md`), alle Tasks des MVP sind einzeln durchgesprochen.
- `reqmd list`, `show`, `check`, `related`, `create`, `replace`, `activate`, `retire` und `discard` laufen und sind installiert
  (TASK-1 bis TASK-7 fertig).
- `reqmd init` richtet ein Projekt ein, `reqmd agent-instructions` erklärt Agenten die Arbeit damit (TASK-11 fertig). Frische
  Agenten kamen damit in acht von acht Läufen zurecht.
- `related` findet 33 von 41 bekannten Widersprüchen. `unrelated` bleibt, Agenten übersehen damit nicht mehr.
- Die Anleitung in der Liste verlangt einen konkreten Fall je Urteil. Ohne Hinweis erkannten Agenten damit 36 statt 22 von 66
  Widersprüchen, meldeten aber mehr andere Regeln. Zahlen in TASK-6.

## Als Nächstes

1. **TASK-12, README und Version 0.1.0**, zuerst als Plan vorlegen. Damit ist das MVP fertig.
2. Danach misst TASK-13, ob das Tool etwas bringt.

## Offen beim Nutzer

- Für die Messung in TASK-13 den Nutzer nach dem Ort der Sammlung fragen. Sie liegt im alten Format vor und muss umgewandelt
  werden, das Skript dafür ist nicht aufgehoben.

## Stolperfallen

- Wer einen Befehl ergänzt oder ändert, passt auch `src/agent-instructions.md` an. Ein Test merkt nur, wenn ein Befehl dort ganz
  fehlt.
- Die Sammlung gehört nie ins Repository, auch nicht als Testdaten. Hinein kommt nur das Messergebnis.
- Unteragenten bekommen Teile der laufenden Sitzung mit, auch Antworten des Nutzers. Für Messungen, bei denen Agenten nichts wissen
  dürfen, eigene `claude -p`-Prozesse in einem leeren Ordner nehmen.
- `reqmd --version` zeigt schon 0.1.0, obwohl die Version erst mit TASK-12 fertig ist. Die Nummer sagt also nicht, welcher
  Stand installiert ist. Im Zweifel `make install`.
- `make install` ersetzt das `reqmd`, das auch andere Projekte auf diesem Rechner benutzen.
