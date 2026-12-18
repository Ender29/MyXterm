# Ukrainian (uk) app glossary

Status: machine draft, researched against public Ukrainian UIs and the Microsoft Ukrainian style guide. Not reviewed by a native speaker (see `uk-open-questions.md`). Target: modern literary Ukrainian under the 2019 orthography, as in current Microsoft, KDE and GNOME products; no Russianisms or word-for-word calques. Every entry in `l10n/app/uk.toml` stays `draft = "machine"`.

## Conventions

- **Register:** formal «ви» (lowercase), never «ти». The word «ваш» is avoided where an impersonal construction or the imperative works ("Введіть…", "Виберіть…", "Натисніть…"). Labels, buttons and menu items use the infinitive or a noun ("Зберегти", "Нова вкладка"); sentences that address the reader use the polite imperative. Questions are sentence fragments ("Закрити «{name}»?"). Prefer a verb to a verbal noun. Source: MS-Style (pronouns, verbs, questions).
- **Quotes:** «…» for quoted names and UI labels, “…” only for a quote inside «…». No ASCII `"`, no English “…” at the outer level. (MS-Style asks for straight quotes in software; the owner's draft and the website glossary use «…», which is kept.)
- **Apostrophe:** ’ (U+2019) in "з’єднання", "в’язка", "пам’ять", "ім’я", "комп’ютер", "обов’язковий". Never ' or ʼ.
- **Ellipsis:** one character "…", no space before it.
- **Dash:** a spaced « — » only where the English has an em dash or a colon-like break; ranges use "від … до …" or "–".
- **Euphony у/в:** «у» after a consonant and at the start of a clause, «в» after a vowel before a consonant ("файли в буфері", "поза межами у Windows"); «у» is kept before "в" and "ф" ("відкривається у вкладці"). Source: MS-Style (у/в rules). A native reviewer should check the remaining cases.
- **Capitalization:** sentence case for buttons, menu items, titles and settings ("Нова вкладка", not "Нова Вкладка"); only the first word and proper nouns are capitalized. Months and weekdays are abbreviated in lower case ("січ.", "лют."). Source: MS-Style.
- **Spelling:** "уже" (not "вже"), "увімкнути" after a consonant and "ввімкнути" after a vowel, "вебсайт", "вебадреса" (web- written together), "типовий" (not "стандартний" or "за замовчуванням"). "наприклад" is written out in full, never "напр."; no comma after "за замовчуванням" is moot because the phrase is not used (MS-Style).
- **Latin acronym compounds:** noun + acronym, no hyphen: "сеанс SSH", "тунель SSH", "клієнт VNC", "клієнт RDP", "рушій SSH", "вкладка PROD", "панель PROD", "хост PROD". Hyphens stay only where the first part is Latin and the second Ukrainian and the word is established: "jump-хост", "IP-адреса", "MAC-адреса", "URL-адреса", "magic-пакет", "rc-файли". The previous draft used "SSH-тунель", "VNC-клієнт", "PROD-вкладка" (calque of English noun adjuncts); replaced.
- **Verbs vs. nouns:** infinitive for buttons ("Підключитися", "Скасувати"); a single verb form per concept (Delete = "Видалити", Remove = "Вилучити").
- **Plurals:** `one` (1, 21, 31…), `few` (2–4, 22–24…, not 12–14), `many` (0, 5–20, 25–30…, 11–14). Placeholders and `{n}` untouched. Genitive plural with "many".
- **Numbers and units:** decimal comma, thousands with a no-break space; "{pct} %" keeps a space before %; units "с", "хв", "год", "дн", "МБ", "КіБ/МіБ" as in MS-Style; "байт" for bytes.
- **Key names stay English** exactly as printed in the app (`Ctrl`, `Shift`, `Alt`, `Enter`, `Delete`, `Esc`, `Tab`, `Insert`, `PgUp`/`PgDn`, `Caps Lock`), the same as the website glossary. MS-Style prints the keys of a Ukrainian keyboard in Ukrainian and lists "Пробіл" for Space; the app legend is English, so "Пробіл" is used only inside prose ("Пробіл ставить позначку"). Open question.
- **Never translated:** MyXterm, SSH, SFTP, SCP, FTP, FTPS, RDP, VNC, Telnet, Mosh, SOCKS, ProxyJump, OpenSSH, PuTTY, MobaXterm, SecureCRT, TigerVNC, RealVNC, TightVNC, UltraVNC, FreeRDP, Remmina, XQuartz, Windows App, Commander, 1Password, Bitwarden, KeePassXC, Homebrew, MacPorts, Flatpak, AppImage, GitHub, known_hosts, authorized_keys, PEM, TLS, NLA, DES, SHA-1/SHA-256, ANSI, ZMODEM, BREAK, UDP, DNS, PTR, X11, Wayland, keyboard-interactive, `canary`, `jump-хост` (as a compound), the plates PROD / STG / LAB / ADMIN / LOCAL / LEGACY / LAN / TELNET, file names (`.log`, `.txt`, `.rdp`, `.ppk`), commands, and every `{placeholder}`. Consistent with `website/i18n/glossary.uk.md`.

## Sources

Only pages that were actually opened (plain text, .po, .resw, HTML or PDF read as text). Sources that could not be used are listed under "Not read".

- **MS-Style** = Microsoft Ukrainian Style Guide, https://download.microsoft.com/download/bdeb8a55-e64c-4844-ab0c-b5a26e0ac772/ukr-ukr-StyleGuide.pdf (front matter, capitalization, pronouns, punctuation, verbs, keyboard keys, numbers, у/в rules, descriptors).
- **WT** = Windows Terminal uk-UA `Resources.resw` and the en-US counterparts, `https://raw.githubusercontent.com/microsoft/terminal/main/src/cascadia/{TerminalApp,TerminalConnection,TerminalControl,TerminalSettingsEditor,TerminalSettingsModel,UIHelpers,CascadiaPackage}/Resources/uk-UA/Resources.resw`.
- **Konsole** = https://invent.kde.org/utilities/konsole/-/raw/master/po/uk/konsole.po
- **GNOME-T** = GNOME Terminal, https://gitlab.gnome.org/GNOME/gnome-terminal/-/raw/master/po/uk.po
- **Remmina** = https://gitlab.com/Remmina/Remmina/-/raw/master/po/uk.po
- **FileZilla** = https://sources.debian.org/data/main/f/filezilla/3.72.1-1/locales/uk_UA.po
- **Nautilus** = https://gitlab.gnome.org/GNOME/nautilus/-/raw/main/po/uk.po
- **Dolphin** = https://invent.kde.org/system/dolphin/-/raw/master/po/uk/dolphin.po
- **KIO** = https://invent.kde.org/frameworks/kio/-/raw/master/po/uk/kio6.po
- **Kate** = https://invent.kde.org/utilities/kate/-/raw/master/po/uk/kate.po
- **ksshaskpass** = https://invent.kde.org/plasma/ksshaskpass/-/raw/master/po/uk/ksshaskpass.po
- **Apple** = https://support.apple.com/uk-ua/guide/keychain-access/kyca1083/mac ("в’язка ключів"), https://support.apple.com/uk-ua/guide/terminal/apd5265185d-f365-44cb-8b09-71a064a42125/mac ("Термінал"), https://support.apple.com/uk-ua/guide/mac-help/mchlp1066/mac and .../mchlp1041/mac ("Віддалений вхід", "Системні параметри").
- **K8s** = https://kubernetes.io/uk/docs/concepts/workloads/controllers/deployment/ ("Канаркові розгортання").
- **Website** = `website/i18n/glossary.uk.md` in this repository.
- **Not read / not usable:** the VS Code Ukrainian language pack (does not exist in vscode-loc); Microsoft Learn OpenSSH and Remote Desktop pages (the uk-ua URLs served English text, so nothing was learned from them); a Microsoft support uk-ua page (404); two further Apple pages (HTTP 429); Wikipedia language links (not used); WinSCP (only distributed as a zip/DLL, skipped); GNOME Keyring uk.po (404); Bitwarden and 1Password Ukrainian help (not opened).

"none" in the Sources column means no Ukrainian UI source was found: the term is a MyXterm term or follows MS-Style general rules.

## Terms

| English | Chosen | Rejected | Sources | Note |
|---|---|---|---|---|
| session | сеанс | сесія | Konsole, Remmina, Kate, KIO, MS-Style | The draft used «сесія» 346 times. «Сесія» means an exam session or a session of a body; for a login or terminal run Ukrainian UIs say «сеанс». Compounds: сеанс SSH, сеанс PROD, збережені сеанси, віддалений сеанс. |
| saved session | збережений сеанс | | Konsole, Remmina | |
| tab | вкладка | таб, закладка | WT, Konsole, Dolphin | «Закладка» is kept for "bookmark". |
| cold tab | непідключена вкладка | холодна вкладка | none (MyXterm term) | A restored tab that has not connected yet. Open question. |
| pane | панель | область, вікно | WT, Konsole "Поділені панелі" | Website agrees. |
| split right / down | розділити праворуч / вниз | | Konsole "Розділений перегляд" | |
| sidebar | бічна панель | | Nautilus, Kate | |
| status bar | рядок стану | смужка стану | MS-Style; Dolphin "Смужка стану" | KDE says «смужка», Microsoft «рядок». |
| tab bar / tab strip | смуга вкладок | панель вкладок | Konsole | |
| identity strip | смуга ідентифікації | панель ідентичності | Website | Non-hideable strip with host and identity. |
| host | хост | вузол, комп’ютер, машина | FileZilla "Хост", Remmina | «Вузол» is the KDE form for network nodes; rejected because the website and Linux admins say «хост». The local machine is «цей комп’ютер». |
| jump host | jump-хост | проміжний вузол | Website | |
| remote computer | віддалений комп’ютер | віддалена машина | Remmina | |
| server | сервер | | | |
| client | клієнт | | | |
| connection | підключення | з’єднання | WT, MS-Style | Remmina and KDE use «з’єднання»; Windows and the new MS terminology use «підключення». 9 old uses converted; one legitimate phrase "перехоплює з’єднання" was converted too. |
| connect | підключитися | з’єднатися, під’єднатися | WT | Button. Transitive: «Підключити». |
| disconnect | відключити / відключитися | від’єднати | MS-Style | The draft already used «Відключено»; kept for consistency. |
| reconnect | перепідключити / перепідключитися | з’єднатися повторно | WT | |
| connecting… | Підключення… | | WT | |
| authentication | автентифікація | аутентифікація, розпізнавання | MS-Style; FileZilla "автентифікація" | KDE «розпізнавання» rejected. |
| sign in | вхід, увійти | логін | Remmina, MS-Style | Verb "sign in" = «увійти»; "log in" is not used. |
| sign-in broker | посередник входу | брокер | none | Open question. |
| credentials | облікові дані | реєстраційні дані, облікові записи | MS-Style; Website | «Облікові записи» means accounts. |
| credential (one) | облікові дані | | | The plural-only noun is used for one set too ("Облікові дані «{label}»"). |
| account | обліковий запис | акаунт | Website | |
| username | ім’я користувача | логін, юзер | MS-Style; Remmina | |
| login name | ім’я для входу | логін | | |
| password | пароль | | Remmina, FileZilla | |
| passphrase | парольна фраза | кодова фраза | FileZilla "Парольна фраза" | |
| master password | головний пароль | майстер-пароль | none | |
| secret | секрет | | Website | |
| private key | закритий ключ | приватний ключ | Remmina "закритий ключ"; FileZilla "приватні ключі" | Remmina and the Ukrainian KDE tools use «закритий», FileZilla «приватні»; the first is the standard crypto term. |
| public key | відкритий ключ | публічний ключ | Remmina | |
| key file | файл ключа | | | |
| SSH key | ключ SSH | SSH-ключ | | |
| host key | ключ хоста | | FileZilla | Never silently accepted. |
| fingerprint | відбиток | відбиток пальця | Remmina, Website | |
| certificate | сертифікат | | FileZilla, Remmina | |
| trusted certificate | довірений сертифікат | | | |
| trust once | довірити один раз | | | Button. |
| trust and save | довіряти й зберегти | | | Button. |
| agent | агент | | Remmina | SSH agent: «агент SSH». |
| agent forwarding | переспрямування агента | пересилання агента | Remmina «переспрямування» | |
| port forwarding | переспрямування портів | пересилання портів | Remmina, MS-Style | The draft had «пересилання» and garbled forms («Пересиланії»). |
| forward (noun, one rule) | переспрямування | | | |
| local / remote / dynamic forward | локальне / віддалене / динамічне переспрямування | | | |
| tunnel | тунель | | Remmina, Website | «Тунель SSH». |
| listener / listen | прослуховування / прослуховувати | слухач | none | «Слухач» was the draft's calque. Open question. |
| listen port | порт прослуховування | | | |
| loopback | loopback | зворотна петля | none | Kept English in the sentence with 127.0.0.1. |
| proxy | проксі | проксі-сервер | Remmina, FileZilla | Indeclinable. |
| proxy command | команда проксі | | | |
| SOCKS proxy | проксі SOCKS | | | |
| port | порт | | Remmina | |
| serial port | послідовний порт | | Remmina "Послідовний" | |
| console | консоль | | | |
| baud rate | швидкість передавання даних (baud) | | none | |
| parity / stop bits | парність / стоп-біти | | none | |
| flow control | керування потоком | | Konsole | |
| network | мережа | | | |
| network tools | мережеві інструменти | | | |
| terminal | термінал | | WT, GNOME-T, Apple | Masculine. |
| local terminal | локальний термінал | | WT | |
| shell | оболонка | шелл | Konsole, WT | Compound: оболонка входу (login shell). |
| prompt (shell) | запрошення оболонки | промпт | none | Question prompts are «запит». |
| command | команда | | Konsole | |
| command history | історія команд | | | |
| command palette | палітра команд | | WT, Website | |
| command bar | панель команд | | | |
| output | виведення | вивід | MS-Style | «Вивід» is an informal truncation. |
| scrollback | буфер прокручування | гортання | MS-Style «прокручування»; Website | Konsole «гортання» rejected. |
| scroll bar | смуга прокручування | смужка гортання | WT | |
| clipboard | буфер обміну | | WT, Remmina | |
| copy | копіювати | | Konsole | |
| paste | вставити | | GNOME-T | Noun «вставлення» (not «вставляння»). |
| paste guard | захист вставлення | | Website | |
| selection | виділення | вибір | | |
| select | вибрати | обрати | Remmina | «Виберіть». |
| copy on select | копіювати під час виділення | | | |
| find | знайти | | GNOME-T | |
| search | пошук | | GNOME-T | Noun; the verb is «шукати». |
| filter | фільтр | | | |
| font | шрифт | | Konsole, Remmina, WT | |
| fixed-width font | моноширинний шрифт | | | |
| ligature | лігатура | | | |
| colour scheme | кольорова схема | колірна схема | WT has both | One form for the whole catalog. |
| theme | тема | | Remmina, WT | |
| dark / light | темна / світла | | GNOME-T "Темний стиль" | Agrees with «тема». |
| high contrast | високий контраст | | none | |
| appearance | вигляд | | Konsole, WT | |
| zoom | масштаб | | | |
| interface size | розмір інтерфейсу | | | |
| full screen | на весь екран | повний екран | GNOME-T; WT «Повний екран» | |
| bell | дзвінок | дзвоник | Konsole "Дзвінок", WT "дзвоник" | |
| cursor | курсор | | | |
| keyboard | клавіатура | | | |
| shortcut | скорочення | гаряча клавіша | Konsole "Скорочення" | GNOME uses "комбінація клавіш"; hint strings use the key names. |
| key (on keyboard) | клавіша | кнопка | MS-Style | |
| settings | налаштування | параметри | FileZilla, Remmina | Konsole and GNOME-T «Параметри». «Параметри» is used for command-line options and server parameters. |
| preferences | налаштування | | Remmina | Same word; the preferences file is «файл налаштувань». |
| default | типовий | стандартний, за замовчуванням | Konsole, GNOME-T | |
| custom | власний | користувацький | | |
| advanced | розширений | додатково | | Menu: «Розширений SSH». |
| language | мова | | WT | |
| update | оновлення | апдейт | FileZilla | |
| release | випуск | реліз | MS-Style | The website says «реліз». Open question. |
| release notes | примітки до випуску | | MS-Style | Website «примітки до релізу». |
| release candidate | кандидат на випуск | реліз-кандидат | MS-Style | Website «реліз-кандидат». |
| preview (build) | попередня збірка | прев’ю | | |
| revert (update) | відкат / відкотити | | | |
| rollback | відкат | | | |
| security | безпека | | Remmina | |
| security update | оновлення безпеки | | | |
| encryption | шифрування | кодування | Remmina | |
| unencrypted | без шифрування | незашифрований | | |
| legacy algorithms | застарілі алгоритми | успадковані | | |
| delete | видалити | | Remmina | Permanent. |
| remove | вилучити | видалити | Konsole, Dolphin | From a list or a store, without destroying the thing itself. |
| cancel | скасувати | відмінити | Konsole | |
| discard | відкинути | відхилити | none | Kept apart from «Скасувати». «Відхилити» means "decline" and is used for Decline. |
| decline | відхилити | | | ZMODEM prompt. |
| close | закрити | | Remmina | |
| dismiss | закрити | | | A dismiss button uses «Закрити». |
| save | зберегти | | Konsole | |
| overwrite | перезаписати | переписати | Remmina | |
| skip | пропустити | оминути | Nautilus | |
| rename | перейменувати | | Konsole | |
| duplicate | дублювати | | FileZilla | |
| move | перемістити | пересунути | | «Пересунути» only for the pane divider. |
| copy (files) | копіювати | | Konsole | |
| open | відкрити | | FileZilla | |
| reopen | знову відкрити | | | |
| apply | застосувати | | FileZilla | |
| reset | скинути | | GNOME-T | |
| refresh | оновити | | Remmina | |
| import / export | імпортувати / експортувати | | GNOME-T | Noun: імпорт / експорт. |
| upload | вивантажити | відвантажити | Remmina | FileZilla «відвантажити» rejected. |
| download | завантажити | отримати | FileZilla | Remmina «отримати» rejected (ambiguous). |
| transfer | передавання | передача | | |
| file | файл | | | |
| folder | папка | тека, каталог | MS-Style | KDE/GNOME use «тека»; Microsoft and Windows use «папка». The draft mixed «тека» ×5 and «каталог» ×11. |
| home folder | домашня папка | домівка, домашній каталог | KIO "Домашня тека" | |
| path | шлях | | FileZilla | |
| symbolic link | символьне посилання | | none | |
| link (URL) | посилання | лінк | | |
| log (noun) | журнал | лог | Kate | |
| logging | журналювання | ведення журналу | | Settings section and verb «журналювати». |
| log file | файл журналу | | | |
| log rotation | ротація журналу | | | |
| timestamp | позначка часу | | | |
| timeout | час очікування | тайм-аут | Remmina, FileZilla | |
| keepalive | keepalive | | none | Technical term, kept English. |
| compression | стискання | стиснення | Nautilus | |
| remote desktop | віддалений робочий стіл | віддалена стільниця | MS-Style, Apple | Remmina «віддалена стільниця» is KDE-style; rejected. |
| screen sharing | спільний доступ до екрана | | none | macOS app name as shown on a Ukrainian system (not verified here). |
| viewer (VNC) | засіб перегляду | переглядач | MS-Style | «Засіб» is the MS descriptor. |
| view only | лише перегляд | | | |
| engine | рушій | двигун, движок | none | «Рушій SSH». |
| built-in | вбудований | | | |
| system (app/client) | системний | | | |
| administrator | адміністратор | | | «Від імені адміністратора». |
| elevated | з підвищеними правами | | MS-Style | |
| keychain (macOS) | в’язка ключів | ключар | Apple | |
| keyring | в’язка ключів | | | Generic; Website «сховище ключів ОС». |
| Credential Manager | Диспетчер облікових даних | | Website | Windows. |
| vault | сховище | сейф | none | Encrypted vault file. |
| password manager | менеджер паролів | | | |
| environment (PROD/STG/LAB) | середовище | оточення | Website | |
| label | мітка | ярлик | Website | |
| plate | позначка | табличка | none | The coloured PROD/STG badges: «позначка PROD». |
| production | продакшн | виробничий, продакшен | Website | The PROD plate stays. «Схоже на продакшн». |
| production-like | схоже на продакшн | подібне до production | | |
| canary | canary | канарковий | K8s «Канаркові розгортання» | Kept English (also the plate "PROD canary"); K8s Ukrainian page translates. Open question. |
| bulk run / run on hosts | виконати на хостах | | | |
| multi-input | групове введення | багатоканальне введення | none | Types into several panes. |
| broadcast | розсилання | | none | |
| workspace | робоча область | робочий простір | none | «Простір» sounds like space; MS says «область» for workspace. |
| template | шаблон | | Remmina | |
| preset | набір параметрів | пресет | none | |
| favorites | вибране | обрані | Apple, MS-Style | «Додати до вибраного». |
| bookmark | закладка | | Konsole, FileZilla | |
| recent | нещодавні | недавні | | |
| hosts (page) | Хости | | Website | Section name. |
| sessions (sidebar) | Сеанси | | | |
| files (panel) | Файли | | | The Files panel. |
| credentials (page) | Облікові дані | | | |
| tunnels (page) | Тунелі | | | |
| known hosts | відомі хости | | FileZilla | |
| commander | Commander | | | Product feature, kept. |
| card | картка | | | UI card. |
| dialog | діалог | діалогове вікно | | |
| menu | меню | | | |
| button | кнопка | | | |
| checkbox | прапорець | | | |
| tooltip | підказка | | | |
| notification | сповіщення | повідомлення | WT | |
| toast | сповіщення | | | |
| error | помилка | | | |
| warning | попередження | | Dolphin | |
| attention | Увага | | MS-Style | Followed by «!» not a colon. |
| permission(s) | дозволи | права | | File permissions bits: читання / запис / виконання. |
| owner / group | власник / група | | | |
| read / write / execute | читання / запис / виконання | | | |
| item | елемент | | | |
| size | розмір | | | |
| name | назва | ім’я | Konsole | «Назва» for objects, «ім’я» for user and host names. |
| address | адреса | | | |
| description | опис | | Remmina | |
| status | стан | статус | | |
| enabled / disabled | увімкнено / вимкнено | | Konsole | |
| on / off | увімкнено / вимкнено | | Remmina | |
| never | ніколи | | Konsole | |
| always | завжди | | | |
| retry | повторити | | Nautilus | |
| try again | спробувати знову | | | Two retry buttons in one panel cannot share a label. |
| continue | продовжити | | | |
| back | назад | | | |
| next | далі | наступний | | Button; «Наступна вкладка» for the noun. |
| OK | OK | Гаразд | WT | Remmina «Гаразд»; Windows Terminal keeps «OK». |
| yes / no | так / ні | | | |
| ask again | запитати знову | | | |
| later / not now | не зараз | | | |
| quit | вийти | завершити | Remmina | |
| restart | перезапустити | | | |
| install | встановити | інсталювати | none | «Встановити» (the form "установити" appears twice after a consonant, per the у/в rule). |
| uninstall / remove app | вилучити | | | |
| portable (install) | портативний | | none | |
| data folder | папка даних | | | |
| temporary file | тимчасовий файл | | | |
| copy (noun, edited copy) | копія | | | |
| conflict | конфлікт | | | |
| newer | новіший | | | |
| verified | перевірено | | | |
| checksum / SHA-256 | SHA-256 | | | |
| sudo / root | sudo / root | | | Kept. |
| network device / switch / router / firewall | мережевий пристрій / комутатор / маршрутизатор / міжмережевий екран | | | The draft mixed English and Ukrainian. |
| demo mode | демо-режим | | Website | |
| telemetry | телеметрія | | Website | |
| Open in | Відкрити в | | | Menu. |
| Edit session | Редагування сеансу | | | Window title; menu verb «Редагувати сеанс…». |
| Save as template | Зберегти як шаблон | | | |
| Save open tabs | Зберегти відкриті вкладки | | | |
| Reopen closed tab | Знову відкрити закриту вкладку | | | |
| Press again to confirm | Натисніть ще раз, щоб підтвердити | | | PROD guard pattern. |
| Connect to PROD | Підключитися до PROD | | | |
| Run | запустити / виконати | | | «Запустити» for a program, «Виконати» for a command or run on hosts. |
| Stop | зупинити | | | |
| Start | запустити | почати | | «Почати» only for logging ("Почати або зупинити журналювання"). |
| Pause / Resume | призупинити / відновити | | | |
| Retry (button in network tools) | Повторити | | | |
