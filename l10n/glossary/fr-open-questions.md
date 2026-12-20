# French (fr) open questions for a native reviewer

All entries stay `draft = "machine"`. Nothing here was reviewed by a native speaker. For each question the option kept in `l10n/app/fr.toml` comes first, with the reason. Term evidence is in `fr.md`.

## Terminology to decide

1. **"Paramètres" vs "Réglages" for the settings page.** Kept "Paramètres" (Windows Terminal, VS Code, FileZilla, Microsoft style guide examples "paramètres du PC"). The draft had "Réglages" (macOS vocabulary) in about 50 entries; they were changed, including "Réglage de l’app" to "Paramètre de l’app". macOS itself says "Réglages Système", which the app never quotes. If the owner prefers the macOS word, one search-and-replace reverts it.
2. **Connect, Disconnect, Sign in.** Kept "Connecter" for the Connect button and menu item, "Déconnecter" and "Reconnecter" for the other two (one series, transitive: it acts on a tab or pane, as in the confirmation questions "Déconnecter « {name} » ?"), and "Se connecter" for the sign-in button. They cannot all read "Se connecter": `cargo xtask l10n check` refuses two buttons of one file that say the same, and the draft had resolved it with the noun "Connexion", which reads as a label, not an action. Alternative: "Se connecter" / "Se déconnecter" for Connect/Disconnect (Remmina) and "S’authentifier" for Sign in.
3. **"Faire confiance" (verb) and "approuvé" (adjective).** Kept for Trust once / Trust and save / Always trust, and for trusted certificates (FileZilla, VS Code). The draft said "Approuver une fois", which reads as an approval workflow, not a trust decision. Alternative: "Se fier à" (rarer in UIs).
4. **"Fractionner" for split (verb), "volet" for pane.** Kept (Windows Terminal, VS Code). "Diviser" (draft and website glossary) reads as arithmetic division. Alternative: "Scinder".
5. **"Écraser" for Overwrite and "Remplacer" for Replace.** Kept distinct so that a destructive choice stays visibly stronger (Remmina "Écraser", FileZilla "Remplacer"). Alternative: use "Remplacer" for both.
6. **"Relancer" (Retry) and "Réessayer" (Try again)** are two buttons of the same file and the check demands different text. "Relancer" fits a command that was run; confirm it also reads right on a failed connection or upload.
7. **"Modèle de couleurs"** for colour scheme (Windows Terminal, Konsole). Alternatives: "Jeu de couleurs" (draft), "Schéma de couleurs", "Thème de couleurs". Search keywords still list "schéma".
8. **"Téléverser" for upload, "envoyer" for send.** Kept (FileZilla uses both: Téléverser / Envoyer). Check that "téléversé / non téléversé" (edit state) is not too heavy next to "envoyé" used for ZMODEM and clipboard transfers.
9. **"Écouteur réseau"** for a listener (a forward that accepts connections from the network). No existing UI translates it; alternatives: "port à l’écoute", "point d’écoute", "écoute réseau". Safety-relevant text (PROD session forwards): confirm the meaning is unmistakable.
10. **"Onglet à froid"** for a cold tab (restored but not connected). No existing UI uses it. Alternatives: "onglet non connecté" (used elsewhere in the catalog), "onglet en attente".
11. **"Sosie"** for a look-alike (homoglyph) character in "{n} caractères non ASCII (sosies affichés sous la forme ⟨U+…⟩)". Alternatives: "caractère homoglyphe", "caractère trompeur". Do network engineers know "homoglyphe"?
12. **"Carte"** for the in-pane card (host-key, sign-in, error). The website says "fiche d’hôte". Kept "carte" in all 11 uses; "fiche" is a record, a card here is a panel. Alternative: "encart", "volet d’invite".
13. **"Identifiant" for credential** (named login plus secret) vs Microsoft's "informations d’identification". Kept the short form for the UI (47 uses); "Gestionnaire d’identification" stays for the Windows tool.
14. **The `{store}` placeholder.** Many texts say "dans {store}" and "{store} n’a pas répondu". This works only if the app substitutes a name that already carries its article (for example "le trousseau du système") or a proper name. If the runtime inserts a bare noun ("trousseau système"), the sentences need "le" or "dans le". Needs a look at the Rust code that builds the value.
15. **Plural `many`.** French needs `many` for counts of one million and more ("{n} de fichiers"); the draft stores the same text as `other`. Counts below one million are not affected.
16. **Hint wording of key names.** Keys stay English ("Enter", "Esc", "Delete", "Ctrl", "Shift") as printed in the app. Microsoft's French guide would say "Entrée", "Échap", "Suppr", "Maj". In running text this gives phrases like "appuyez sur Enter" and "la touche Enter seule". Confirm that readers accept it; only "Espace" is spelled out.
17. **Semicolons.** The Microsoft guide says not to use them; the draft has 188, mostly in long safety and error texts. Kept: restructuring a safety sentence risks changing its meaning. Replace with periods case by case during native review.
18. **"Clé" vs "clef".** Kept "clé" (Microsoft, Konsole, VS Code). FileZilla and Remmina write "clef".
19. **"Hôte" vs "machine" vs "serveur".** "Hôte" for the saved remote system (184 uses, FileZilla, Konsole), "serveur" for the program answering, "ordinateur distant" for the remote computer in sentences about files and the clipboard. Confirm "hôte" is natural for French sysadmins; "hôte de rebond" for jump host (alternative "bastion" in descriptions only).
20. **"Magasin du système" vs "trousseau".** "Trousseau" is used where the source says keychain or keyring; "magasin du système" and "magasin d’identifiants" where it is generic (system store, credential store). Check that the two words do not look like two features.
21. **"Cloche"** for the terminal bell (Windows Terminal, Konsole, VS Code). GNOME Terminal and Remmina say "bip". "Sonnerie" (draft) was rejected: it means a phone ringtone.
22. **"Hérité" for legacy** (legacy algorithms, legacy graphics). Alternatives: "ancien", "obsolète". "Algorithmes hérités" is in Microsoft SSH docs; "graphiques hérités" is awkward. Option: "ancien mode graphique".
23. **Droits and permissions.** "Droits d’administrateur" for admin rights; "permissions" for Unix file permissions (FileZilla "Droits d’accès"). Confirm.
24. **"Phrase secrète"** for passphrase (Microsoft Learn OpenSSH, VS Code, FileZilla). Alternative: "phrase de passe".
25. **"Mise à niveau" vs "mise à jour".** Search keywords list both; the UI uses only "mise à jour".
26. **"Délai d’expiration" (timeout), "délai de connexion" (connect timeout)** and "délai dépassé" (timed out) appear together. Check they read as one family.
27. **"Cible" for target, "Racine/niveau supérieur" for top level.** Top level now reads "Premier niveau" everywhere; "cible" for tunnel target unchanged. Check "Premier niveau" in the sidebar.
28. **Plural markers "(s)"** remain in a few labels ("Connecter {eligible} éligible(s)", "exclue(s)", "envoyé(s)"). A native speaker may prefer plural entries with `tgt_one` and `tgt_other` instead.
29. **Length.** 51 button or menu labels exceed 160 % of the English and 12 characters (warning only). "Fractionner à droite" (20) and "Faire confiance et enregistrer" (30) are the longest in the identity-critical dialogs. Candidates to shorten: "Enregistrer le nouveau mot de passe", "Mettre en sourdine pendant 7 jours".
30. **Gender of "app" and "Fichiers".** "L’app" is treated as feminine, "le panneau Fichiers" as masculine. Confirm.

## Entries the draft kept because the meaning could not be checked from the text alone

Safety (`kind = "safety"`) and confirmation texts were read in full. Only the terminology around them changed (button names, key names, "Réglages" to "Paramètres", "Connexion" to "Connecter" in "press Connect again" texts). No safety sentence was rephrased. A native reviewer should still read the long ones (host-key changes, NLA refusals, paste guards, PROD reconnect) for tone.

## Website must follow

`website/i18n/glossary.fr.md` was not edited. Where it disagrees with the app:

| Website glossary says | The app says | Why |
|---|---|---|
| Never translated: "The app’s own UI labels, because the app interface is in English" (Hosts page, Sessions sidebar, Files dock, Connect to PROD, menu commands, Run on N hosts) | The app interface is translated: « Hôtes », « Sessions », « Fichiers », « Se connecter à PROD », « Exécuter sur N hôtes » | The French UI exists (language offered in Paramètres › Apparence › Langue). Name the French label, with the English one in parentheses at first mention if useful. |
| "settings" → write « réglages »; franglais note forbids « settings » | « Paramètres » (« Paramètres › Apparence › Langue ») | Windows Terminal, VS Code, FileZilla and the Microsoft guide use « paramètres ». « Réglages Système » stays only as the macOS name of the macOS app. |
| pane / split panes → « volet / volets divisés » | « volet / volets fractionnés », verb « fractionner » | Windows Terminal and VS Code; « diviser » reads as arithmetic. |
| host card → « fiche d’hôte » | « carte d’hôte » (« la carte ») | The in-pane card is called « carte » in all 11 app texts. |
| (no entry) colour scheme | « modèle de couleurs » | Windows Terminal, Konsole. |
| (no entry) trust / trusted certificate | « faire confiance », « approuvé » | FileZilla, VS Code. |
| (no entry) upload | « téléverser » | FileZilla. The site already writes « télécharger » for download. |
| (no entry) Connect / Disconnect / Reconnect | « Connecter », « Déconnecter », « Reconnecter » (sign in: « Se connecter ») | Button series in the app. |
| (no entry) bell | « cloche » | Windows Terminal, Konsole, VS Code. |
| (no entry) top level | « premier niveau » | One term in the sidebar. |
| "build (le)" in CI and release contexts | the app never says "build": « version » | The app text is about what the user runs, not about CI. |

The website glossary already agrees with the app on: « clé d’hôte », « hôte de rebond », « empreinte », « tunnel », « bandeau d’identité », « historique de défilement », « boucle locale », « identifiants », key names printed in English, « Mo » and the typography rules (no-break space before `: ; ! ? »` and after `«`, ’ apostrophe, vouvoiement).
