# Übergabe

## Wo wir stehen

- Version 0.2.0 ist markiert und auf diesem Rechner installiert, im Backlog ist keine Aufgabe offen.
- Die Messungen zu TASK-13 und TASK-14 sind abgeschlossen, `reqmd` wird weitergeführt (`decision-1`).

## Als Nächstes

**Semantic Release planen**, noch nicht bauen. Ziel des Nutzers:

- Releases entstehen automatisch, so wie in seinen anderen Projekten.
- Heraus kommt ein Artefakt, das sich auf einem System mit einem Installationsskript per Pipe installieren lässt (Muster
  `curl … | sh`), wahlweise in einer bestimmten Version oder `latest`.

Reihenfolge:

1. Beim Nutzer erfragen, welches seiner Projekte das Vorbild ist, und dort ansehen, wie Release, Artefakte und Installationsskript
   gebaut sind.
2. Offene Entscheidungen einzeln mit ihm klären (siehe unten).
3. Den Plan als Aufgabe im Backlog anlegen.

## Offen beim Nutzer

- Vorbildprojekt für das Release.
- Für welche Systeme es fertige Programme geben soll. Bisher wurde nur unter Linux (WSL) gebaut und installiert.
- Ob das Installationsskript `make install` auf diesem Rechner ablöst. Bis dahin gilt `make install`.

## Stolperfallen

- **Bisher ist alles Handarbeit:** Version in `Cargo.toml` und `Cargo.lock` erhöhen, pushen, CI abwarten, Tag `v…` setzen, aus einem
  frischen Klon des Tags `make install`. Ein GitHub-Release oder fertige Programme gibt es für keine Version.
- **Der Ausgangspunkt ist `v0.2.0`.** Die Automatik muss dort ansetzen und auch `Cargo.toml` und `Cargo.lock` mitführen, sonst zeigt
  `reqmd --version` eine falsche Nummer.
- **Vor 1.0 klären, was ein Breaking Change auslöst:** Je nach Werkzeug springt die Version dann von 0.x auf 1.0.0.
- **Nur installieren, was grün ist** (`AGENTS.md`): Ein Release darf erst nach Lint und Tests entstehen, denn `latest` landet sofort in
  den anderen Projekten.
- **Weitere Messungen:** Daten, Skripte und Anleitung liegen in `/home/dev/reqmd-messung`. Der Ordner enthält Regeln aus einem fremden
  Projekt und gehört nie ins Repository. Eine Sicherung gibt es nicht.
- Die Claude-Anmeldung auf diesem Rechner läuft zwischen dem 2. und 5. Januar 2027 ab, danach `claude auth login`.
