# German (de) app glossary

Status: machine draft, researched against public German UIs. Not reviewed by a native speaker (see `de-open-questions.md`).

## Conventions

- **Register:** formal "Sie" (Microsoft German style guide, Windows Terminal, VS Code, Remmina and FileZilla all use it). Never "du". Instructions use the Sie-imperative or a short infinitive for labels ("Host wählen"); no subjunctive.
- **Quotes:** „…“ for quoted names and UI labels, ‚…‘ for a quote inside a quote. No ASCII `"` and no English “…” in the German text.
- **Ellipsis:** one character "…", no space before it ("Verbinden…").
- **Dash:** " – " (en dash with spaces) instead of an em dash.
- **Numbers:** decimal comma, thousands period (9,9 / 10.000); a no-break space before % and units is not required, but "{pct} %" keeps its space.
- **Capitalization:** German noun capitalization. Button labels use sentence case ("Neu verbinden"), not Title Case. No period after a single word or a button.
- **Compounds:** one word where the second part is German ("Sitzungsbaum", "Hostschlüssel"); a hyphen only with a foreign or acronym part ("SSH-Sitzung", "Log-Datei", "Remote-Ordner").
- **Key names stay English** as printed on the key in the app (`Ctrl`, `Shift`, `Alt`, `Delete`, `Enter`, `Esc`, `Tab`, `Insert`, `PgUp`/`PgDn`), the same as in the website glossary. "Leertaste" is spelled out for Space.
- **Never translated:** MyXterm, SSH, SFTP, SCP, RDP, VNC, Telnet, Mosh, SOCKS, ProxyJump, PuTTY, MobaXterm, SecureCRT, known_hosts, PROD / STG / LAB plates, keyboard-interactive, Canary, Workspace, Broadcast, Snippet, Prompt, Shell, Proxy, Port, Host, Jump-Host, Log, Tab, PEM, Passphrase.

## Terms

Sources (only pages that were opened): MS-StyleGuide = Microsoft German style guide (download.microsoft.com/download/330db0a1-dc5e-41a6-81d4-c6c97c280db4/deu-deu-StyleGuide.pdf, pp. 1-6, 39-46); WT = Windows Terminal de-DE resw files (raw.githubusercontent.com/microsoft/terminal/main/src/cascadia/…/Resources/de-DE/Resources.resw); VSC = VS Code German language pack (raw.githubusercontent.com/microsoft/vscode-loc/main/i18n/vscode-language-pack-de/translations/main.i18n.json, German side only); Konsole = invent.kde.org/utilities/konsole/-/raw/master/po/de/konsole.po; GNOME-T = gitlab.gnome.org/GNOME/gnome-terminal/-/raw/master/po/de.po; Remmina = gitlab.com/Remmina/Remmina/-/raw/master/po/de.po; FileZilla = sources.debian.org/data/main/f/filezilla/3.72.1-1/locales/de.po; MS-Learn = learn.microsoft.com/de-de OpenSSH and Remote Desktop client pages. Not read: WinSCP (the German file is only a zip download), Apple pages.

| English | Chosen | Rejected | Sources | Note |
|---|---|---|---|---|
| session | Sitzung | Session | Konsole, Remmina, WT, VSC, FileZilla all "Sitzung" | Website glossary says "Session" (open question). Compounds: Sitzungsbaum, Sitzungseditor, SSH-Sitzung, PROD-Sitzung, Remotesitzung, Sitzungsprotokollierung. |
| tab | Tab | Registerkarte, Reiter, Unterfenster | WT/VSC "Registerkarte", GNOME-T "Reiter", Konsole "Unterfenster", FileZilla and Remmina "Tab" | Kept for length in the dense tab strip, and it matches the website glossary. Open question. |
| pane | Bereich | Fenster, Teilfenster | WT "Bereich" | |
| split right / down | Rechts teilen / Unten teilen | Nach rechts teilen | WT | Short form kept so menu items do not grow. |
| host key | Hostschlüssel | Host-Key, Server-Schlüssel | VSC SSH strings "Hostschlüssel", FileZilla "Server-Schlüssel", Remmina "Host-Key" | |
| fingerprint | Fingerabdruck | Fingerprint | Remmina, VSC "Schlüsselfingerabdruck"; FileZilla keeps "Fingerprint" | |
| known hosts | Bekannte Hosts | | VSC "known_hosts Datei" | File name known_hosts stays. |
| private key | privater Schlüssel | | Konsole, Remmina | |
| public key | öffentlicher Schlüssel | | Remmina | |
| credentials | Zugangsdaten | Anmeldedaten, Anmeldeinformationen | Remmina and FileZilla "Anmeldedaten", VSC "Anmeldeinformationen" | Kept: consistent with the website glossary and used 45 times. Open question. |
| password | Passwort | Kennwort | Remmina, FileZilla "Passwort"; VSC "Kennwort" | |
| secret | Geheimnis | | VSC (15), Remmina | Website glossary: "Geheimnisse". |
| vault | Tresor | | (none found in the opened sources) | Vault file: Tresordatei. |
| jump host | Jump-Host | Sprungserver | website glossary | |
| host | Host | Rechner, Server | Remmina, FileZilla "Server" | The remote machine is "Host" or "Remotecomputer". |
| computer / machine | Computer | Rechner | MS-StyleGuide uses Computer | Changed from "Rechner". |
| remote desktop | Remotedesktop | Remote-Desktop | MS-Learn "Remotedesktop", WT | Compounds: Remotedesktopverbindung, Remotedesktopsitzung. |
| network level authentication | Authentifizierung auf Netzwerkebene (NLA) | | MS-Learn | |
| port forwarding | Portweiterleitung | Port-Weiterleitung | Remmina | |
| forward | Weiterleitung | | Remmina, FileZilla | |
| tunnel | Tunnel | | Remmina | |
| bind / listener | Bindung / Listener | | Remmina "Listening-Socket" | |
| owner (file) | Besitzer | Eigentümer | FileZilla, VSC, Windows "Besitzer" | "Eigentümer des Hosts" kept for the host owner in safety texts. |
| permissions | Berechtigungen | Rechte | FileZilla | |
| symbolic link | Symbolische Verknüpfung | Symlink | WT | |
| scrollback | Verlaufsspeicher | Scrollback | Konsole "Verlaufsspeicher", WT "Verlauf" | |
| history | Verlauf | | WT, VSC, Konsole | |
| bell | Signalton | Glocke, Hörbar | Konsole "Signalton", GNOME-T "Terminalglocke", WT "Hörbar" | |
| font | Schriftart | Schrift | WT, VSC "Schriftart"; Konsole "Schrift" | Compounds use "Schrift" (Festbreitenschrift). |
| color scheme | Farbschema | | WT, Konsole, Remmina | |
| theme | Design | Thema | WT, VSC | |
| cursor | Cursor | Mauszeiger | WT | |
| clipboard | Zwischenablage | | all | |
| copy | Kopieren | | WT, VSC, Konsole | Button glossary. |
| paste | Einfügen | | WT, VSC, Konsole | Button glossary. |
| save | Speichern | | all | Button glossary. |
| cancel | Abbrechen | | all | Button glossary. |
| delete | Löschen | Entfernen | WT, VSC | "Entfernen" is used for removing from a list (not the data). |
| close | Schließen | | all | Button glossary. |
| connect | Verbinden | | Remmina | Button glossary. |
| disconnect | Trennen | | Remmina | Button glossary. |
| reconnect | Neu verbinden | Wiederverbinden | Remmina | |
| retry | Wiederholen | Erneut versuchen | | "Erneut versuchen" is longer (length warning). |
| resume | Fortsetzen | Wiederaufnehmen | FileZilla, VSC | Button glossary. |
| overwrite | Überschreiben | | FileZilla | Button glossary. |
| skip | Überspringen | | FileZilla | Button glossary. |
| rename | Umbenennen | | WT, VSC | Button glossary. |
| open | Öffnen | | all | Button glossary. |
| stop | Stopp | Anhalten | VSC "Anhalten/Stopp", FileZilla "Anhalten" | Kept for the short button; open question. |
| quit | Beenden | | | Button glossary. |
| download / upload | Herunterladen / Hochladen | Download / Upload | FileZilla (both) | |
| settings | Einstellungen | | all | |
| timeout | Zeitüberschreitung | Timeout | VSC, FileZilla | Where a setting is called "Timeout" it is kept. |
| log / logging | Log, Protokollierung | Protokoll | VSC, Remmina | File name use: Log-Datei. |
| clear / reset | Leeren / Zurücksetzen | | WT | |
| serial port | serielle Schnittstelle | Anschluss | Remmina uses both | |
| baud / parity / stop bits / data bits / flow control | Baudrate / Parität / Stoppbits / Datenbits / Flusskontrolle | | Konsole "Flusskontrolle" | |
| prompt | Prompt | Eingabeaufforderung | WT uses Eingabeaufforderung only for cmd.exe | |
| shell | Shell | | all | |
| key names | Ctrl, Shift, Alt, Delete, Enter, Esc | Strg, Entf, Eingabetaste | website glossary | Keys are shown as on the app's English key caps. |
| Caps Lock | Caps Lock | Feststelltaste | | |
| right click / middle click | Rechtsklick / Mittelklick | | | |
| button | Schaltfläche | Button | MS-StyleGuide, WT | |
| tooltip | Quickinfo | | MS-StyleGuide | |
| toolbar / sidebar / status bar | Symbolleiste / Seitenleiste / Statusleiste | | VSC | |
| legacy (algorithms) | Legacy | veraltet | VSC | Kept as in the SSH vocabulary. |
| import / export | Importieren / Exportieren | | FileZilla, VSC | |
| duplicate | Duplizieren | | WT, VSC | |
| select / selection | Auswählen / Auswahl | | WT, VSC | |
| discard | Verwerfen | | VSC | |
| drag | Ziehen | | WT | |
| apply | Anwenden | | VSC | |
| broadcast | Broadcast | | (kept English) | Open question. |
| snippet | Snippet | | | |
| quick connect | Schnellverbindung | | Remmina | |
| high contrast | Hoher Kontrast | | | |
| preview / pre-release | Vorabversion | | VSC | |
| update | Update | Aktualisierung | | |
| refresh | Aktualisieren | | VSC | |
| card (UI) | Karte | | | Open question. |
| cold tab | Kalter Tab | | | Open question. |
