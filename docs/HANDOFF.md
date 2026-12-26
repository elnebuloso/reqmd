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

- Das MVP ist fertig, Version 0.1.0 ist markiert und installiert (TASK-12 fertig). Wie `reqmd` installiert wird, will der Nutzer
  später ändern.

## Als Nächstes

1. **TASK-13**, zuerst als Plan vorlegen: messen, ob Agenten mit `reqmd` mehr Widersprüche bemerken als ohne. Danach entscheidet der
   Nutzer, ob `reqmd` weitergeführt wird.

## Offen beim Nutzer

- Für die Messung in TASK-13 den Nutzer nach dem Ort der Sammlung fragen. Sie liegt im alten Format vor und muss umgewandelt
  werden, das Skript dafür ist nicht aufgehoben.

## Stolperfallen

- Wer einen Befehl ergänzt oder ändert, passt auch `src/agent-instructions.md` an. Ein Test merkt nur, wenn ein Befehl dort ganz
  fehlt.
- Die Sammlung gehört nie ins Repository, auch nicht als Testdaten. Hinein kommt nur das Messergebnis.
- Unteragenten bekommen Teile der laufenden Sitzung mit, auch Antworten des Nutzers. Für Messungen, bei denen Agenten nichts wissen
  dürfen, eigene `claude -p`-Prozesse in einem leeren Ordner nehmen.
- `reqmd --version` sagt zwischen zwei Versionen nicht, welcher Stand installiert ist. Im Zweifel `make install`.
- `make install` ersetzt das `reqmd`, das auch andere Projekte auf diesem Rechner benutzen.
