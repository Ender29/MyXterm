# German (de): open questions for a native reviewer

Everything in `l10n/app/de.toml` is still `draft = "machine"`.

## Terminology the reviewer should decide

1. **Sitzung vs Session.** The app now says "Sitzung" (Konsole, Remmina, Windows Terminal, VS Code and FileZilla all do). The website glossary says "Session". Which one should both use?
2. **Tab vs Registerkarte vs Reiter.** "Tab" was kept (website glossary, FileZilla, Remmina, short in the tab strip). Windows and VS Code say "Registerkarte", GNOME says "Reiter".
3. **Zugangsdaten vs Anmeldedaten.** Remmina and FileZilla use "Anmeldedaten". "Zugangsdaten" was kept for consistency with the website.
4. **Passwort vs Kennwort.** "Passwort" kept (Remmina, FileZilla); Microsoft says "Kennwort".
5. **Stopp vs Anhalten vs Beenden.** The Stop button in tunnels, network tools and multi-input is "Stopp", the transfer text says "Angehalten", and the status says "Gestoppt". Unify?
6. **Key names.** Keys now stay English (Ctrl, Delete, Enter, PgUp, Caps Lock) as the website glossary says. Is that right for German users who know "Strg" and "Entf"? The search words for copy and paste contain both.
7. **Karte** for the UI "card", **kalter Tab** for cold tabs, **Mehrfacheingabe** for multi-input, **gesammelt verbinden** for connecting in bulk: natural or too literal?
8. **Eigentümer des Hosts** (kept in the safety texts about who owns a host) vs **Besitzer** for the file owner. Is the split fine?
9. **Broadcast, Workspace, Canary, Snippet, Prompt, Legacy** stay English. Any of them better translated?
10. **Login vs Anmeldung** is mixed in a few labels ("Login-Name", "Logins"); decide one.
11. **Remote-** compounds: "Remotecomputer", "Remote-Ordner", "Remotesitzung". Hyphenation of Remote- before a German noun is inconsistent in German usage.
12. **Imperative style.** Short labels use the infinitive ("Host wählen"), sentences use the Sie-imperative. Microsoft prefers the imperative. Is the infinitive acceptable in labels and hints?
13. One entry reads as a dangling fragment: a label "Anmeldung ohne." (source msgid with a trailing dot); check against the English in context.
14. The PROD copy and paste off-labels (several entries: "Kopieren/Einfügen aus") read stiffly. Check wording but keep the meaning.

## Where the website glossary (`website/i18n/glossary.de.md`) disagrees with the app now

- Session (website) vs Sitzung (app).
- It says app UI labels stay English. The app UI is now translated, so that rule is outdated.
- Fingerabdruck (app) vs "Fingerprint" (website, "Host-Key / Fingerprint").
- Hostschlüssel (app) vs "Host-Key" (website).
- Remotedesktop (app) vs "Remote-Desktop" if the website uses it.

The website glossary was not edited, as instructed.
