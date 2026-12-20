# Ukrainian (uk) open questions for a native reviewer

All entries stay `draft = "machine"`. Nothing here was reviewed by a native speaker. Glossary: `uk.md`.

## Terminology to decide

1. **«сеанс» vs «сесія»** for a session. The draft used «сесія» (346 times); KDE (Konsole, Kate, KIO), Remmina and the Microsoft style guide use «сеанс». Switched to «сеанс». The website glossary still has «сесії» for saved sessions.
2. **«підключення» vs «з’єднання»** for a connection. Microsoft/Windows Terminal say «підключення»; Remmina and KDE say «з’єднання». Kept «підключення».
3. **«хост»** for the remote machine vs «вузол» (KDE) vs «комп’ютер». Kept «хост» (FileZilla, Remmina, the website); the local machine is «цей комп’ютер».
4. **«переспрямування»** vs «переадресація» vs «пересилання» for port forwarding. Kept «переспрямування» (Remmina «переспрямування порту», Microsoft for redirection). The draft's «пересилання» and garbled «пересиланії» were removed.
5. **«прослуховування»** for a listening forward: is "прослуховувати порт" natural, or should it be «очікувати підключень»?
6. **«закритий ключ» / «відкритий ключ»** vs «приватний / публічний». Kept «закритий / відкритий» (Remmina, standard cryptography text); FileZilla uses «приватні».
7. **«папка»** vs «тека» (KDE, GNOME, Remmina). Kept «папка» (Microsoft, Windows). The draft mixed «тека» ×5 and «каталог» ×11; both removed.
8. **«облікові дані»** for credentials (plural noun used for one saved item, "Облікові дані «{label}»"). Natural, or should a single item be «запис облікових даних»?
9. **«автентифікація»** (Microsoft, FileZilla) vs «розпізнавання» (KDE). Kept «автентифікація».
10. **«Видалити» vs «Вилучити»:** Delete = «Видалити» (destroys), Remove = «Вилучити» (from a list or store). Is the distinction visible and useful to readers, or should both be «Видалити»?
11. **«Відкинути»** for Discard (kept apart from «Скасувати» and «Відхилити»). Confirm that "Відкинути зміни" reads naturally.
12. **«OK»** instead of «Гаразд» (Remmina). Windows Terminal keeps «OK». Confirm.
13. **«Спробувати знову»** next to «Повторити»: two retry buttons in one panel cannot share a label by the l10n check; is the pair natural?
14. **«в’язка ключів»** for the macOS Keychain and generic keyring (Apple Ukrainian, Website).
15. **«робоча область»** for a workspace (saved tab layout), replacing «робочий простір». Check against how Ukrainian users call VS Code workspaces («робоча область»).
16. **«групове введення»** (multi-input) and **«розсилання»** (broadcast): do network engineers say «розсилання» in this sense, or keep «broadcast»?
17. **«canary»** kept English (also the plate "PROD canary"). The Kubernetes Ukrainian docs use «канаркові розгортання»; confirm that engineers keep the English word.
18. **«продакшн»** (Website) vs «виробничий» vs «продакшен». Kept «продакшн»; the PROD plate stays.
19. **«випуск»** (Microsoft) vs «реліз» (website) for release, and «кандидат на випуск» vs «реліз-кандидат». The app uses «випуск».
20. **«непідключена вкладка»** for a cold (restored but not connected) tab. No Ukrainian UI uses it; alternatives: «вкладка без підключення», «неактивна вкладка».
21. **«рушій SSH»** (SSH engine: the built-in implementation vs the system ssh). Alternatives: «модуль SSH», «реалізація SSH».
22. **«смуга ідентифікації»** (identity strip, from the website glossary) and **«позначка PROD»** (plate). Is «смуга» natural for a non-hideable bar, and «позначка» for the coloured badge?
23. **«засіб перегляду»** (VNC viewer) is the Microsoft descriptor; some readers may prefer «переглядач» or the English «viewer».
24. **«пробіл»** for the Space key. Microsoft prints «ПРОБІЛ» on Ukrainian keyboards, but the app keeps Ctrl/Shift/Enter/Esc/Tab in English; «Пробіл» appears only in prose (one place: "Пробіл ставить позначку").
25. **«вибране»** for Favorites (Apple, Microsoft) vs «обране». Kept «вибране».
26. **«журналювання»** for the logging feature (noun) and **«журнал»** for the log. Confirm that «журналювати сеанси» reads naturally.
27. **«за замовчуванням» vs «типовий»:** the draft used both plus «стандартний»; unified to «типовий» (KDE, GNOME). The Microsoft guide only says there is no comma after «за замовчуванням»; both are accepted, confirm the choice.
28. **«час очікування»** for timeout (Remmina, FileZilla) replacing «тайм-аут». Confirm in short labels ("Час очікування підключення (с)").
29. **«шрифт, гарнітура»** search words: both kept in the font search word list.
30. **«панель PROD», «сеанс PROD»:** noun + Latin tag without a hyphen (draft used «PROD-вкладка», «SSH-тунель»). Confirm the style against what the reviewer's team writes.
31. **«ціль»** for the tunnel "Target" field and "{n} targets" in run summaries: acceptable, or «цільовий хост»?
32. **«Набори параметрів»** for "Presets" in the session editor (no source found); alternative «Пресети».
33. **«посередник входу»** for the sign-in broker (a product term, no existing source); alternative «брокер входу».
34. **«відкат»** for revert/rollback of an update: natural for admins, or «повернення до попередньої версії»?
35. **Button length:** 37 button/menu strings exceed 160 % of the English and over 12 characters (warnings only). Ukrainian is longer than English; check the layout in the running app (examples: «Відкрити батьківську папку», «Перемістити вкладку праворуч»).
36. **Plural «many» forms:** all plural strings were reviewed for one/few/many (1, 2–4, 5+); numbers 11–14 should use «many». A native reader should spot-check "{n} сеансів", "{n} панелей", "{n} файлів".
37. **У/В euphony:** the draft was edited by pattern; remaining cases ("в оболонці", "у вкладці", "у Windows") should be spot-checked.
38. **Tone of safety texts:** «Нічого не надіслано.», «зупинився до надсилання пароля» translate the English literally; check that they sound like a warning to an engineer and not too curt.

## Website must follow (disagreements, the app wins)

The website glossary (`website/i18n/glossary.uk.md`) is not edited by this review. Where it differs from the app:

- **Session:** the website says «сесії» for saved sessions (desktop session on Linux: «сеанс»). The app uses «сеанс» everywhere.
- **Release:** the website says «реліз», «примітки до релізу», «реліз-кандидат», «стабільний реліз». The app says «випуск», «примітки до випуску», «кандидат на випуск».
- **Compounds:** the website writes «SSH-клієнт», «SFTP-клієнт», «SSH-тунель», «SSH-менеджер». The app writes «клієнт SSH», «тунель SSH», «менеджер SSH» (no hyphen; noun plus acronym).
- **UI labels stay English:** the website says the app's own UI labels (Hosts page, Sessions sidebar, Files dock) stay English. The app UI is now translated: «Хости», «Сеанси», «Файли».
- **Terminology present only in the app glossary:** «папка» (home folder «домашня папка»), «переспрямування портів», «закритий / відкритий ключ», «типовий», «час очікування», «групове введення», «робоча область», «засіб перегляду VNC», «вибране».
- **Production:** the website keeps «продакшн, продакшн-хости (PROD)»; the app keeps «продакшн» as a word and writes «хост PROD».
- **Register:** the website prefers formal «ви»; the app uses the polite imperative in instructions ("Введіть…", "Виберіть…", "Натисніть…") and avoids «ваш» where possible.
- **Quotes and dash:** same «…» quotes; the app avoids a spaced dash where a colon or comma works.

## Not done

- No native-speaker review and no layout check in the running app.
- WinSCP, VS Code (no Ukrainian pack), Microsoft Learn Ukrainian pages (served in English), Bitwarden and 1Password Ukrainian help were not usable; see "Not read" in `uk.md`.
- Terms marked "none" in `uk.md` come from general MS-Style rules or are MyXterm terms.
