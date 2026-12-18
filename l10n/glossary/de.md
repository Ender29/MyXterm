# German (de) app glossary

Status: machine draft, researched against public German UIs. Not reviewed by a native speaker (see `de-open-questions.md`).

## Conventions

- **Register:** formal "Sie" (Microsoft German style guide, Windows Terminal, VS Code, Remmina and FileZilla all use it). Never "du". Instructions use the Sie-imperative or a short infinitive for labels ("Host wählen"); no subjunctive.
- **Quotes:** „…“ for quoted names and UI labels, ‚…‘ for a quote inside a quote. No ASCII `"` and no English “…” in the German text.
- **Ellipsis:** one character "…", no space before it ("Verbinden…").
- **Dash:** " – " (en dash with spaces) instead of an em dash.
- **Numbers:** decimal comma, thousands period (9,9 / 10.000); a no-break space before % and units is not required, but "{pct} %" keeps its space.
- **Capitalization:** German noun capitalization. Button labels use sentence case ("Neu verbinden"), not Title Case. No period after a single word or a button.
- **Verb forms:** labels, buttons, menu items and hints without a subject use the infinitive ("Host wählen", "Tab schließen"); full sentences address the reader with the Sie-imperative ("Geben Sie … ein", "Wählen Sie …"), as the Microsoft style guide asks. Safety texts are not changed for this rule (see `de-open-questions.md`).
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
| name | Name | Bezeichnung | Konsole, Remmina, FileZilla | Sitzungsname, Dateiname. |
| file | Datei | | Konsole, GNOME-T, Remmina, FileZilla | |
| folder | Ordner | | Konsole | |
| directory | Verzeichnis | | FileZilla | Used for remote paths and "Terminalordner" is the app's own word. |
| path | Pfad | | FileZilla | |
| address | Adresse | | | |
| port | Port | Anschluss | Konsole, FileZilla "Port"; Remmina uses "Anschluss" only for serial | Serial port in the sidebar is "Serieller Port". |
| server | Server | | Remmina, FileZilla | |
| user / username | Benutzer / Benutzername | Nutzer | Konsole, Remmina, FileZilla | |
| login (name) | Login | Anmeldename | | Mixed with "Anmeldung" for the act (open question). |
| sign-in (noun) | Anmeldung | | | Verb: anmelden. |
| key | Schlüssel | | Konsole, Remmina | Keyboard key: Taste. |
| key pair | Schlüsselpaar | | | |
| command | Befehl | Kommando | Konsole, GNOME-T, Remmina, FileZilla | |
| program | Programm | | | |
| label | Label | Bezeichnung | | Kept for the PROD/STG label chip. |
| certificate | Zertifikat | | FileZilla | |
| proxy | Proxy | | Remmina | |
| agent | Agent | | | SSH-Agent. |
| client | Client | | | VNC-Client. |
| viewer | Viewer | Betrachter | | VNC-Viewer. |
| size | Größe | | Konsole, Remmina, FileZilla | |
| line | Zeile | | | |
| default | Standard | Vorgabe | Konsole, Remmina, FileZilla; GNOME-T "Vorgabe" | |
| version | Version | | Remmina | |
| edit | Bearbeiten | | Konsole, GNOME-T, Remmina, FileZilla | |
| add | Hinzufügen | | Konsole, FileZilla | |
| remove | Entfernen | | Konsole, Remmina, FileZilla | |
| confirm | Bestätigen | | | |
| filter | Filter | | Konsole | Verb: filtern. |
| search | Suchen | | Konsole, GNOME-T, FileZilla | |
| template | Vorlage | | | |
| hidden | Versteckt | Ausgeblendet | Remmina, FileZilla "Versteckt"; Konsole "Ausgeblendet" | "Versteckte Dateien". |
| preview | Vorschau | | FileZilla | |
| select | Auswählen | | Remmina | |
| show / hide | Anzeigen / Ausblenden | Zeigen | Konsole, VSC | |
| output | Ausgabe | | Konsole | |
| input | Eingabe | | Konsole | |
| environment | Umgebung | | Konsole "Umgebungsvariablen" | The PROD/STG/LAB setting. |
| identity | Identität | | | Identitätsstreifen (identity strip), as in the website glossary. |
| workspace | Workspace | Arbeitsbereich | | Kept English; open question. |
| passphrase | Passphrase | | | |
| advanced | Erweitert | | Konsole, Remmina, FileZilla | |
| language | Sprache | | FileZilla | |
| encrypted | Verschlüsselt | | FileZilla | |
| unlock | Entsperren | | Remmina | |
| install | Installieren | | Remmina | |
| restart | Neu starten | | | |
| security | Sicherheit | | Remmina | |
| window | Fenster | | Konsole, GNOME-T | |
| menu | Menü | | Remmina | |
| title | Titel | | Konsole, FileZilla | |
| mouse | Maus | | Konsole | |
| keyboard | Tastatur | | Konsole, Remmina | |
| desktop | Desktop | | FileZilla | |
| protocol | Protokoll | | Remmina, FileZilla | |
| error | Fehler | | FileZilla | |
| warning | Warnung | Achtung | Konsole "Achtung:" is a label only | |
| unknown | Unbekannt | | FileZilla | |
| connection | Verbindung | | FileZilla | |
| details | Details | | FileZilla | |
| help | Hilfe | | Konsole, GNOME-T, FileZilla | |
| about | Info | Über | GNOME-T "Info", Remmina/FileZilla "Über" | |
| next / previous | Weiter / Zurück, Nächster / Vorheriger | | Konsole, GNOME-T | "Nächster Tab", "Vorheriger Prompt". |
| trust | Vertrauen | | Remmina "Vertrauen Sie dem neuen öffentlichen Schlüssel?" | Buttons: "Vertrauen und speichern", "Einmal vertrauen". |
| forget | Vergessen | | | |
| record (TLS record) | Eintrag | Datensatz | | |
| card (UI) | Karte | | | See open questions. |
| strip (tab / identity) | Leiste / Streifen | | VSC "Leiste" | Tab-Leiste; Identitätsstreifen. |
| commander | Commander | | | Product feature name; kept. |
| engine (built-in) | Engine | | | "Eingebaute SSH-Engine". |
| keychain | Schlüsselbund | | macOS name | |
| viewer / manager / editor | Viewer / Manager / Editor | | | Dateimanager, Passwortmanager, Texteditor. |
| link | Link | Verknüpfung | | Symbolic link: Symbolische Verknüpfung. |
| canary | Canary | | | |
| production | Produktion | | | PROD plate stays; "Produktions-Host" in sentences. |
| quit (app) | Beenden | | | |
| undo | Rückgängig | | VSC | |
| continue | Fortsetzen | Weiter | VSC | |
| revert | Zurücksetzen | | GNOME-T "Zurücksetzen" (Reset) | |
| lock | Sperren | | | |
| display / screen | Bildschirm | Display | | RDP display. |
| console | Konsole | | | Linux console. |
| device | Gerät | | | |
| source | Quelle | | | |
| mode | Modus | | | |
| level | Ebene / Stufe | | | NLA: "Netzwerkebene". |
| transfer | Übertragung | | | |
| tracking | Verfolgen | | | "Nicht mehr verfolgen" for edited remote copies. |
| trash | Papierkorb | | | |
| root | root | | | Not translated. |
| colour / color | Farbe | | Konsole, WT | |
| encrypted vs plain | Verschlüsselt / Unverschlüsselt | Klartext | | |
| sudo, ZMODEM, XQuartz, FreeRDP, TigerVNC, WSL, OpenSSH, TLS | unchanged | | | Product and protocol names. |
