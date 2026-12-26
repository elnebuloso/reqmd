# Übergabe

## Wo wir stehen

- Das MVP ist fertig, Version 0.1.0 ist markiert und installiert. Offen ist nur noch TASK-13.
- Teilergebnisse bisher: Die Suche findet 33 von 41 bekannten Widersprüchen. Steht die Gegenregel in der Liste, erkennen Agenten
  ohne Hinweis 36 von 66. Der Vergleich mit Agenten **ohne** `reqmd` fehlt.

## Als Nächstes

1. **TASK-13** als Plan vorlegen, mit Zahl der Läufe und Kosten: Bemerken Agenten mit `reqmd` mehr Widersprüche als ohne? Zum
   Vergleich: Ein Lauf mit 11 Listen kostete rund 1,50 bis 1,80 US-Dollar, einer mit einer einzelnen neuen Regel in einem winzigen
   Projekt rund 0,20.
2. Ergebnis in `decision-1` eintragen. Danach entscheidet der Nutzer, ob `reqmd` weitergeführt wird.

## Offen beim Nutzer

- **Ort der Sammlung** für TASK-13, falls er nicht im Start-Prompt steht. Benutzt wird der alte Stand mit 476 geltenden Regeln, nicht
  der heutige.
- Wie `reqmd` installiert wird, will der Nutzer später ändern. Bis dahin gilt `make install`.

## Stolperfallen

- **Agenten dürfen vom Zweck nichts wissen.** Unteragenten bekommen Teile der Sitzung mit, auch Antworten des Nutzers; das hat in
  TASK-6 zwei Runden verfälscht. Deshalb eigene `claude -p`-Prozesse in einem leeren Ordner, mit `--setting-sources project`,
  `--strict-mcp-config` und `--no-session-persistence`.
- **`AGENTS.md` allein ist ungeprüft:** In den Tests zu TASK-11 lag eine `CLAUDE.md` mit `@AGENTS.md` daneben.
- **Sammlung umwandeln:** Sie liegt im alten Format vor. Entfallene und abgelöste Regeln sind am Ende des Titels markiert,
  nicht-funktionale stehen in Tabellen, die Szenarien sind deutsch und verstoßen gegen `check`. Gegenprobe: genau 476 Regeln, 41
  Widersprüche mit mindestens zwei geltenden Regeln.
- **11 der 33 findbaren Widersprüche** erkannte kein Lauf mit irgendeiner Anleitung. Ob sie aus den Texten allein erkennbar sind, ist
  ungeprüft.
- Die Sammlung gehört nie ins Repository, auch nicht als Testdaten. Hinein kommt nur das Messergebnis, ohne Namen des Projekts.

## Regelvorschläge

1. Zieldatei `AGENTS.md`, in die Liste oben:
   > **A changed command changes its descriptions too.** Whoever adds or changes a command adapts `src/agent-instructions.md` and
   > `README.md` in the same commit. A test only notices a command that is missing in the instructions.
