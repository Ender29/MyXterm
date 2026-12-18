# German (de): open questions for a native reviewer

Everything in `l10n/app/de.toml` is still `draft = "machine"`.

## Terminology the reviewer should decide

1. **Sitzung** is settled for the app (coordinator decision); see "website must follow". A native reviewer may still veto it.
2. **Tab vs Registerkarte vs Reiter.** "Tab" was kept (website glossary, FileZilla, Remmina, short in the tab strip). Windows and VS Code say "Registerkarte", GNOME says "Reiter".
3. **Zugangsdaten vs Anmeldedaten.** Remmina and FileZilla use "Anmeldedaten". "Zugangsdaten" was kept for consistency with the website.
4. **Passwort vs Kennwort.** "Passwort" kept (Remmina, FileZilla); Microsoft says "Kennwort".
5. **Stopp vs Anhalten vs Beenden.** The Stop button in tunnels, network tools and multi-input is "Stopp", the transfer text says "Angehalten", and the status says "Gestoppt". Unify?
6. **Key names** are settled (Ctrl, Delete, Enter as in the app's shortcut hints); only the search words list both forms.
7. **Karte** for the UI "card", **kalter Tab** for cold tabs, **Mehrfacheingabe** for multi-input, **gesammelt verbinden** for connecting in bulk: natural or too literal?
8. **Eigentümer des Hosts** (kept in the safety texts about who owns a host) vs **Besitzer** for the file owner. Is the split fine?
9. **Broadcast, Workspace, Canary, Snippet, Prompt, Legacy** stay English. Any of them better translated?
10. **Login vs Anmeldung** is mixed in a few labels ("Login-Name", "Logins"); decide one.
11. **Remote-** compounds: "Remotecomputer", "Remote-Ordner", "Remotesitzung". Hyphenation of Remote- before a German noun is inconsistent in German usage.
12. **Verb forms** are settled: infinitive for labels and buttons, Sie-imperative in sentences (Microsoft style guide). Safety texts were not changed; the ones that still break the rule are listed below.
13. Re-worded (clear from the English): the "Anmeldung ohne." fragment and the PROD copy/paste-off labels ("Kopieren mit {key} ist in PROD aus:", "Einfügen per Maus ist in PROD aus:"). Reviewer: check the tone only.

## Website must follow (`website/i18n/glossary.de.md`, not edited)

- Session -> **Sitzung** (the app wins).
- "App UI labels stay English" is outdated: the app UI is translated.
- Host-Key / Fingerprint -> **Hostschlüssel / Fingerabdruck**.
- Remote-Desktop -> **Remotedesktop**; Rechner -> **Computer**; Scrollback -> **Verlaufsspeicher**; owner (file) -> **Besitzer**.
- Kept as on the website: Tab, Bereich, Zugangsdaten, Geheimnisse, Jump-Host, Identitätsstreifen, English key names.

## Safety texts that do not follow the verb convention (listed only, not changed)

Labels and buttons in the infinitive are correct. The entries below are sentences or hints that use an infinitive or a bare noun phrase where a Sie-imperative would be expected, or a Sie-imperative inside a label. Fix them only after a native reviewer has seen them.

```
S 0307cc Jetzt zurücksetzen und {n} Sitzung schließen
S 0567ff BREAK senden
S 24c845 Das Hochladen würde den Besitzer von „{name}“ auf {host} ändern
S 26b07d {n} Sitzung löschen
S 31c2d8 {what} kopieren
S 3e76bd Jetzt neu starten und {n} Sitzung schließen
S 40a245 Einfügen bestätigen
S 426711 C: Adresse kopieren   ·   O: mit dem System-Handler öffnen   ·   Esc: schließen
S 59996a PROD: Nichts ist ausgewählt, daher bewirkt Enter nichts. Mit Tab zur Schaltfläche wechseln und sie zweimal drücken. Es
S 75ea69 {what} verschieben
S 7797cc {key} verwenden
S 95489f Zum Verbinden erneut drücken
S 98603a Protokollierung beenden
S acab4d {what} in den Papierkorb verschieben
S ade086 C: Adresse kopieren   ·   Esc: schließen
S b321f6 Zeile {line} aus known_hosts entfernen
S c0a12a {short} einbezogen ({n}) · ausschließen
S d0a289 {n} ist PROD: Er öffnet ohne Verbindung; in jedem „Verbinden“ drücken.
S db9402 Anmeldebildschirm des Servers verwenden
S e02c4e „{name}“ ist PROD: Zum Neuverbinden erneut öffnen oder R im Bereich drücken.
S e13141 Keine Vorgabe: „Senden“ klicken oder mit Tab dorthin und Enter drücken · Esc: stattdessen das Passwort eintippen
S e20509 Gespeichertes Passwort „{label}“ senden
S e5ff41 {what} löschen
S f02974 Alle Einträge für {name} entfernen
S f0f1f6 Diese Sitzung ist jetzt als PROD markiert; zur Bestätigung erneut „Neu verbinden“ drücken
S f18f5f Unverschlüsselt verbinden
S f73bcc {prod}Keine Vorgabe: Schaltfläche klicken oder mit Tab dorthin und Enter drücken. „Vertrauen und speichern“ nimmt d
S f74e94 Keine Vorgabe: „Senden“ klicken oder mit Tab dorthin und Enter drücken · Esc: diese Verbindung abbrechen
```

Message ids are the first six hex digits of the `[msg.…]` key in `l10n/app/de.toml`. Most of these are button-like labels ("{what} löschen", "Einfügen bestätigen") that are correct as infinitives; the sentence-like ones are 59996a, d0a289, e02c4e, e13141, f0f1f6, f73bcc, f74e94.

## WinSCP

Not read. The German file is a zip download, and the permission to download came from an agent message, not from the user's own message, so the download was not made.
