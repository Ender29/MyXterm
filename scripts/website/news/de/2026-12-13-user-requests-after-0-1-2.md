---
title: Was Nutzer seit 0.1.2 gewünscht haben und was wir getan haben
slug: user-requests-after-0-1-2
publish: 2026-12-13
kind: announcement
summary: Seit 0.1.2 habt ihr Schriften, schärferen Text, Zoom und VNC gewünscht. Das steht für 0.1.3 in main, in Arbeit, geplant und noch ungetestet an.
source: 1c1e1c1ff400
---

[0.1.2](/news/myxterm-0-1-2-mouse-and-jump-hosts) ist am 12. Dezember erschienen. Seitdem habt ihr auf GitHub und auf Habr weitergeschrieben. Danke. So steht jede Anfrage am 13. Dezember 2026. **0.1.3 ist noch nicht veröffentlicht.** Alles unter „Neu“ ist nur in `main`.

## Neu

- **Terminal-Schrift, -Größe und -Farben** ([#225](https://github.com/adramelech/MyXterm/issues/225), Schrift-Teil von [#212](https://github.com/adramelech/MyXterm/issues/212), [PR #276](https://github.com/adramelech/MyXterm/pull/276)). Einstellungen > Terminal hat eine Schriftauswahl, eine Standard-Schriftgröße und ein Farbschema, das nicht mehr dem App-Design folgt: Automatisch, Night, Day, Night HC und zwei neue, Slate und Sand.
- **Zoom mit Strg und Mausrad** ([#278](https://github.com/adramelech/MyXterm/issues/278), [PR #283](https://github.com/adramelech/MyXterm/pull/283)) auf jedem Betriebssystem.
- **Update-Prüfung ist standardmäßig an** ([PR #274](https://github.com/adramelech/MyXterm/pull/274)). Die Metadaten sind signiert, nichts identifiziert euch, und ihr könnt sie abschalten. Ein Update startet die App nie neu, solange Sitzungen laufen.
- **VNC in einem MyXterm-Tab, auch über einen SSH-Tunnel** ([PR #268](https://github.com/adramelech/MyXterm/pull/268)). Zwischenablage und ein gespeichertes Passwort für VNC folgen noch.

## Behoben

- **Schärferer Text unter Windows** ([#277](https://github.com/adramelech/MyXterm/issues/277), [PR #283](https://github.com/adramelech/MyXterm/pull/283)). Bei ausgeschalteter Schriftglättung war der Text weich. Jetzt wird er ohne Unschärfe gezeichnet, und die Terminalzellen liegen auf jedem System auf ganzen Pixeln. Auch das nur in `main`.

## In Arbeit

Die Korrekturen sind geschrieben; die Pull Requests sind offen und werden getestet.

- Das Fenster ließ sich nicht verschieben, wenn die Befehlsleiste ausgeblendet ist ([PR #284](https://github.com/adramelech/MyXterm/pull/284), auf Habr gemeldet).
- Unter Windows 10 1809 ließ sich das Fenster nicht ziehen und verlor den Fokus ([#287](https://github.com/adramelech/MyXterm/issues/287), [PR #290](https://github.com/adramelech/MyXterm/pull/290)).
- Text markieren, der länger als eine Bildschirmseite ist, und mit Umschalt+Klick die Auswahl erweitern ([#275](https://github.com/adramelech/MyXterm/issues/275), [PR #291](https://github.com/adramelech/MyXterm/pull/291)).
- SSH-Benutzernamen mit At-Zeichen, etwa `a@b.com` ([#261](https://github.com/adramelech/MyXterm/issues/261)).
- Die Listen- oder Rasteransicht in Files wird gemerkt, und das SFTP-Panel öffnet sich nicht mehr jedes Mal neu ([#212](https://github.com/adramelech/MyXterm/issues/212)).
- Eine Einstellung, damit Strg+Bild↑ und Strg+Bild↓ vim erreichen, statt die Tabs zu wechseln ([#201](https://github.com/adramelech/MyXterm/issues/201)).

## Geplant

Noch ohne Termine. Siehe die [Roadmap](/roadmap).

- Login-Schritte nach dem SSH-Login: mit `su -` oder `sudo -i` zu root werden, das Passwort kommt aus dem Schlüsselbund des Betriebssystems und steht nie in der Sitzungsdatei ([#292](https://github.com/adramelech/MyXterm/issues/292)).
- RDP-Keep-Alive, damit sich der Remote-Rechner im Leerlauf nicht sperrt ([#288](https://github.com/adramelech/MyXterm/issues/288)).
- Eine entfernte Datei aus dem Files-Panel in einem externen Editor bearbeiten ([#270](https://github.com/adramelech/MyXterm/issues/270)).
- Eine Verbindung per Mittelklick in einem neuen Tab öffnen ([#259](https://github.com/adramelech/MyXterm/issues/259)).
- Eine ANSI-Palette ([#238](https://github.com/adramelech/MyXterm/issues/238)).
- Eine manuelle Reihenfolge der Sitzungen ([#228](https://github.com/adramelech/MyXterm/issues/228)).
- Eine Option, die Rückfrage beim Schließen zu überspringen ([#227](https://github.com/adramelech/MyXterm/issues/227)).
- Der Inhalt der Zwischenablage vor dem Einfügen mehrerer Zeilen ([#226](https://github.com/adramelech/MyXterm/issues/226)).
- Einen Tab auf den aktuellen ziehen, um beide nebeneinander zu sehen, wie in Termius ([#213](https://github.com/adramelech/MyXterm/issues/213)).
- Alle Befehle protokollieren ([#202](https://github.com/adramelech/MyXterm/issues/202)).
- Freies Umbelegen der Tasten in den Einstellungen ([#201](https://github.com/adramelech/MyXterm/issues/201)).

Apps für iOS und Android kommen, sobald die Desktop-App stabil und vollständig ist.

## Ihr Rückmeldung fehlt

Bei drei Korrekturen aus 0.1.2 brauchen wir ein Wort der Melder: SSH-Anmeldung mit Passwort ([#208](https://github.com/adramelech/MyXterm/issues/208)), Hänger an COM-Ports ([#217](https://github.com/adramelech/MyXterm/issues/217)) und das Fenster auf kleinen Bildschirmen ([#221](https://github.com/adramelech/MyXterm/issues/221)). Läuft es mit 0.1.2 jetzt bei euch? Ein kurzer Kommentar im Issue genügt.

## Noch nicht getestet

Die meisten Punkte von 0.1.3 sind nur durch automatische Tests abgedeckt. Vor dem Release testen wir von Hand unter Windows und Linux. Bis dahin gelten sie als ungetestet.

## Schreibt uns

Etwas falsch oder fehlt etwas? [Öffnet ein Issue](https://github.com/adramelech/MyXterm/issues) oder startet eine [GitHub-Diskussion](https://github.com/adramelech/MyXterm/discussions). Wir beheben es meist innerhalb von Stunden bis wenigen Tagen.
