# Übergabe

## Wo wir stehen

- Das MVP ist fertig, Version 0.1.0 ist markiert und installiert. TASK-13 ist gemessen: Mit `reqmd` bemerkten Agenten den Widerspruch in
  38 von 80 Läufen, ohne in 17 von 80. Der Nutzer führt `reqmd` deshalb weiter. Zahlen und Grenzen stehen in
  TASK-13 und `decision-1`.

## Als Nächstes

1. Mit dem Nutzer klären, was als Nächstes kommt, es gibt keine offene Aufgabe. Vorschlag: das Beurteilen verbessern, denn auch mit
   `reqmd` übersieht etwa jeder zweite Lauf den Widerspruch.

## Offen beim Nutzer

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
