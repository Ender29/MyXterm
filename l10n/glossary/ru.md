# Glossary: ru (Russian)

## Status
Machine draft reviewed against Russian software translations. All catalog entries stay `draft = "machine"`; nothing is marked reviewed. Owner decisions are listed in `ru-open-questions.md`.

## Conventions
- **Register:** formal «вы», lowercase. Source: Microsoft Russian style guide (MS-Style), Windows Terminal, VS Code.
- **Quotes:** «ёлочки» for UI names and quoted values; „лапки“ only inside «ёлочек». The MS style guide shows straight quotes for UI, but all Russian UIs in the sources use «ёлочки»; the app uses them everywhere.
- **Ellipsis:** one character `…`, no space before it. **Dash:** spaced em dash « — ». **Percent:** with a space, `5 %`.
- **Capitalization:** sentence case in titles, menus and buttons (MS-Style 4.1.3).
- **Letter ё:** used (учётные данные, всё, её).
- **Key names:** kept in English exactly as the app shows them: Ctrl, Shift, Alt, Enter, Esc, Tab, Space, Delete, PgUp/PgDn, Caps Lock. (MS style localizes ВВОД and ПРОБЕЛ; we keep English because the hints show real key caps on every OS.)
- **Instructions:** «нажмите», «выберите»; «щёлкните» for mouse clicks. Never «кликнуть», «фича», «юзер».
- **Never translated:** product names (MyXterm, OpenSSH, Mosh, Telnet, SFTP, RDP, VNC, SSH, WSL, 1Password, Bitwarden, KeePass), protocols, PROD / STG / LAB plates, file names and config keys (known_hosts, ~/.ssh/config, environments.toml), placeholders `{...}`, commands (ping, traceroute, sudo), and `<code>`.

## Sources (opened)
- **WT** — Windows Terminal ru-RU Resources.resw (TerminalApp, TerminalConnection, TerminalControl, TerminalSettingsEditor, TerminalSettingsModel, UIHelpers, CascadiaPackage): https://raw.githubusercontent.com/microsoft/terminal/main/src/cascadia/TerminalApp/Resources/ru-RU/Resources.resw (same path for the other six components)
- **VSC** — VS Code Russian language pack: https://raw.githubusercontent.com/microsoft/vscode-loc/main/i18n/vscode-language-pack-ru/translations/main.i18n.json
- **Konsole** — https://invent.kde.org/utilities/konsole/-/raw/master/po/ru/konsole.po
- **GNOME-T** — https://gitlab.gnome.org/GNOME/gnome-terminal/-/raw/master/po/ru.po
- **Remmina** — https://gitlab.com/Remmina/Remmina/-/raw/master/po/ru.po
- **FileZilla** — https://sources.debian.org/data/main/f/filezilla/3.72.1-1/locales/ru.po
- **MS-Style** — https://download.microsoft.com/download/c/8/a/c8ab1532-a15d-4f94-96c2-9740bc230757/rus-rus-StyleGuide.pdf (Microsoft Russian style guide, opened via https://aka.ms/russian-styleguide)
- **Learn** — Microsoft Learn ru-ru: https://learn.microsoft.com/ru-ru/windows-server/administration/openssh/openssh_overview , .../openssh_keymanagement , .../openssh_server_configuration , https://learn.microsoft.com/ru-ru/azure/virtual-desktop/users/connect-remote-desktop-client , https://learn.microsoft.com/ru-ru/windows-server/remote/remote-desktop-services/clients/remote-desktop-allow-access
- **Site** — website/i18n/glossary.ru.md (project website glossary, in this repository)
- Not read: Apple Russian style pages, WinSCP (zip distribution only). Microsoft Terminology Search was not used.
- Counts in the sources are text lookups of English strings, not an exhaustive survey.

## Terms
| English | Chosen | Rejected alternatives | Sources | Note |
|---|---|---|---|---|
| session (saved host entry / live connection) | сессия | сеанс (Microsoft, VS Code, Konsole, WT) | VSC, WT, Konsole (сеанс); Remmina, FileZilla mixed; Site (сессия) | Network engineers say «SSH-сессия». OPEN QUESTION 1. |
| tab | вкладка |  | WT, Konsole, GNOME-T, Remmina | Site agrees |
| pane | панель | область (WT) | Site; WT uses «область» | Site fixes «панель» |
| split pane | разделённая панель |  | Site | Verb: «Разделить» |
| window | окно |  | all |  |
| workspace | рабочая область | рабочее пространство, воркспейс | VSC, WT («рабочая область») | Saved set of tabs. Was «рабочее пространство» in the draft. |
| sidebar | боковая панель |  | VSC («боковая панель») |  |
| session tree | дерево сессий |  | Site |  |
| folder | папка | каталог (FileZilla, for remote dirs) | all | «Папка» for session groups and local folders; «каталог» only in «домашний/начальный каталог» (Unix term) |
| favorite | избранное | закладка (Konsole, FileZilla) | VSC | Bookmarks in Konsole are a different feature |
| Quick connect | Быстрое подключение |  | Remmina («Быстрое подключение») |  |
| command palette | палитра команд |  | WT, VSC | Site agrees |
| environment (PROD/STG/LAB label) | окружение | среда | Site («метка окружения») | «Среда» is ambiguous (Wednesday, medium). OPEN QUESTION 8. |
| label (environment label) | метка |  | Site |  |
| identity strip | полоса идентификации | полоса идентичности | Site | Fixed at idx 482 |
| production | боевой (хост/окружение) | продакшн, продуктив | Site («боевые хосты») | PROD plate itself stays PROD |
| inactive tab | неактивная вкладка |  |  |  |
| recent | недавние |  |  |  |
| profile | профиль |  | WT, Konsole, Remmina |  |
| template | шаблон |  | VSC |  |
| snippet | фрагмент | сниппет | WT («Фрагменты») |  |
| command history | история команд |  |  |  |
| notification | уведомление | оповещение | VSC |  |
| status bar | строка состояния | статус-бар | VSC, WT |  |
| title bar | строка заголовка |  |  |  |
| context menu | контекстное меню |  | all |  |
| SSH | SSH |  |  | Never translated |
| host | хост | узел (Windows), сервер | Learn, Site, Remmina | «Узел» avoided: collides with «узел сети» and WT «узел консоли» |
| host key | ключ хоста |  | Site |  |
| fingerprint | отпечаток |  | Site, Learn | Full phrase «отпечаток ключа» |
| known hosts | known_hosts | известные хосты | Konsole, FileZilla | File name stays Latin |
| jump host | промежуточный хост | jump-хост (Site) | Learn, VSC («промежуточный») | OPEN QUESTION 3. Site says «jump-хост» (website must follow or app changes) |
| hop (traceroute) | хоп | прыжок (Windows tracert), переход |  | Network engineers say «хоп». OPEN QUESTION 4. |
| hop chain | цепочка переходов | цепочка хопов | Site | Site wording kept for the jump chain |
| private key | закрытый ключ | приватный ключ | Learn («закрытый ключ»); Remmina «приватный» in places | Learn is the Microsoft SSH reference |
| public key | открытый ключ | публичный ключ | Learn; Remmina «открытый» |  |
| passphrase | парольная фраза | пароль ключа | Learn («парольная фраза») |  |
| password | пароль |  | all |  |
| credentials | учётные данные |  | MS-Style | With «ё» (MS style guide spells без ё, owner/site use ё) |
| user name | имя пользователя | логин | Remmina, Konsole, FileZilla | «Логин» only in «логин из учётных данных» where it names a stored value |
| account | учётная запись | аккаунт | MS-Style |  |
| authentication | аутентификация | проверка подлинности (MS) | Remmina, FileZilla | Network engineers say «аутентификация» |
| authentication agent | агент аутентификации |  | Learn | Short form «агент SSH» |
| agent forwarding | перенаправление агента | переадресация агента | VSC | See forwarding |
| certificate | сертификат |  | all |  |
| untrusted certificate | недоверенный сертификат | ненадёжный сертификат |  |  |
| trust (verb) | доверять |  |  |  |
| keychain (OS generic) | хранилище ключей ОС | связка ключей | Site | «Связка ключей» only for macOS |
| macOS Keychain | Связка ключей macOS |  | Site, Apple |  |
| credential store | хранилище учётных данных |  |  |  |
| vault (password manager / encrypted file) | хранилище | сейф | VSC | Encrypted vault file: «файл хранилища» |
| master password | мастер-пароль | главный пароль |  |  |
| encryption | шифрование |  | Remmina, FileZilla |  |
| encrypted | зашифрованный |  |  |  |
| unencrypted | без шифрования | нешифрованный |  | Plain text on the wire |
| man-in-the-middle | атака «человек посередине» | MITM |  |  |
| lock / unlock | заблокировать / разблокировать |  |  |  |
| permission | право доступа | разрешение | FileZilla («Права») | Unix file permissions: «права» |
| allow / deny | разрешить / запретить |  |  |  |
| insecure | небезопасный |  |  |  |
| weak (cipher) | слабый |  |  |  |
| verification | проверка | верификация |  |  |
| TOFU (trust on first use) | доверие при первом подключении |  |  | Description in full; abbreviation not used |
| port forwarding | перенаправление портов | проброс портов, переадресация портов | VSC, Remmina («перенаправление») | OPEN QUESTION 7. Draft had 24 «переадресация» and 4 «проброс». |
| local forward | локальное перенаправление |  |  |  |
| remote forward | удалённое перенаправление |  |  |  |
| dynamic forward (SOCKS) | динамическое перенаправление (SOCKS) |  |  |  |
| X11 forwarding | перенаправление X11 |  | Remmina («SSH-перенаправление X11») |  |
| tunnel | туннель |  | Site |  |
| proxy | прокси |  | Remmina, FileZilla | Indeclinable |
| proxy jump | ProxyJump |  |  | Config key, never translated |
| listen | слушать, принимать подключения |  |  | «Слушает» ok in technical text |
| bind address | адрес привязки |  |  |  |
| loopback | loopback | петлевой интерфейс |  | Network term used as is |
| port | порт |  | all |  |
| terminal | терминал |  | all |  |
| local terminal | локальный терминал |  |  |  |
| shell | оболочка | шелл | Konsole, GNOME-T |  |
| login shell | оболочка входа |  | GNOME-T («оболочка входа») |  |
| prompt | приглашение | промпт |  | Shell prompt |
| scrollback | буфер прокрутки | история вывода, журнал | GNOME-T, Site | Konsole uses «журнал»; Site wins |
| cursor | курсор |  | all |  |
| selection | выделение |  |  |  |
| copy | копировать |  | all | Button «Копировать» |
| paste | вставить |  | all | Button «Вставить» |
| paste guard | защита вставки |  | Site |  |
| clipboard | буфер обмена |  | all |  |
| search / find | поиск / найти |  |  |  |
| clear | очистить |  |  |  |
| reset | сбросить |  |  |  |
| font | шрифт |  | all |  |
| font size | размер шрифта |  |  |  |
| color scheme | цветовая схема |  | WT, Konsole |  |
| theme | тема |  | VSC |  |
| opacity | непрозрачность | прозрачность | WT |  |
| bell | сигнал | звонок | WT («звуковой сигнал») | Terminal bell |
| bracketed paste | вставка в скобках (bracketed paste) |  |  | Technical term shown with the English name |
| multi-input / broadcast input | групповой ввод | мультиввод, широковещательный ввод | WT («широковещательный ввод») | OPEN QUESTION 2 |
| read-only | только просмотр | только для чтения | Remmina («Только просмотр») | «Только чтение» for files |
| keep-alive | keepalive | проверка активности | Remmina | Technical word kept |
| timeout | тайм-аут | таймаут, время ожидания | FileZilla («Время ожидания») | Heading may use «Тайм-аут» |
| encoding | кодировка |  |  |  |
| line ending | конец строки |  |  |  |
| logging (session log) | журналирование | запись журнала | VSC |  |
| log | журнал | лог |  |  |
| transcript | запись сессии |  |  |  |
| macro | макрос |  |  |  |
| trigger / highlight rule | правило подсветки |  |  |  |
| keyword highlighting | подсветка |  |  |  |
| SFTP | SFTP |  |  | Never translated |
| file browser / Files panel | панель «Файлы» |  | Site |  |
| upload | отправить (на сервер) | закачать, загрузить | VSC («отправка») | OPEN QUESTION 5. «Загрузить» is ambiguous |
| download | скачать | загрузить | Remmina, FileZilla | Noun «Скачивание» |
| transfer | передача |  | all | «Передача файлов» |
| queue | очередь |  | FileZilla |  |
| overwrite | перезаписать | заменить | FileZilla, Remmina |  |
| skip | пропустить |  | FileZilla |  |
| resume (transfer) | возобновить | докачать (FileZilla) | Remmina, WT |  |
| rename | переименовать |  | all |  |
| delete | удалить |  | all |  |
| new folder | новая папка | новый каталог |  |  |
| permissions (chmod) | права доступа |  | FileZilla |  |
| owner / group | владелец / группа |  | Konsole, Remmina |  |
| symlink | символьная ссылка | симлинк | FileZilla |  |
| hidden files | скрытые файлы |  | Remmina, FileZilla |  |
| checksum | контрольная сумма |  | Remmina, FileZilla |  |
| conflict | конфликт |  |  |  |
| edit in external editor | править в | редактировать в | FileZilla («Править») | Menu «Править в» |
| open in | открыть в |  |  |  |
| drag and drop | перетаскивание | drag-and-drop |  |  |
| working copy | изменяемая копия |  |  |  |
| serial port | последовательный порт | COM-порт | Remmina |  |
| baud rate | скорость (бод) |  |  | Label «Скорость»; unit «бод» |
| data bits | биты данных |  |  |  |
| stop bits | стоповые биты |  |  |  |
| parity | чётность |  |  | Values «Нет / Чётная / Нечётная» |
| flow control | управление потоком |  | Konsole |  |
| RDP | RDP |  |  | Never translated |
| VNC | VNC |  |  | Never translated |
| VNC viewer / client | VNC-клиент | VNC-просмотрщик | Remmina | Fixed in 8 entries |
| Screen Sharing (macOS) | Общий экран | Screen Sharing | Apple |  |
| remote desktop | удалённый рабочий стол |  | Learn |  |
| full screen | полноэкранный режим |  | WT |  |
| display / screen | экран | дисплей |  |  |
| network level authentication (NLA) | проверка подлинности на уровне сети (NLA) |  | Learn |  |
| Telnet | Telnet |  |  | Never translated |
| Mosh | Mosh |  |  | Never translated |
| WSL | WSL |  |  | Never translated |
| ping | ping |  |  | Command name kept |
| traceroute | traceroute |  |  | Command name kept |
| latency | задержка |  |  |  |
| packet loss | потеря пакетов |  |  |  |
| bandwidth | пропускная способность |  |  |  |
| connection | подключение | соединение | Remmina («подключение»), FileZilla («соединение») | «Подключение» as a user action; «соединение» for the transport |
| reconnect | переподключиться |  | FileZilla |  |
| settings | настройки | параметры | VSC, WT | «Параметры» only for option groups in dialogs |
| preferences | настройки |  |  |  |
| update | обновление |  |  |  |
| check for updates | проверить обновления |  | Owner-chosen | Kept |
| release notes | примечания к релизу | заметки о выпуске | Site |  |
| release | релиз | выпуск | Site | OPEN QUESTION 9 |
| release candidate | релиз-кандидат |  | Site |  |
| stable release | стабильный релиз |  | Site |  |
| about | о программе |  | all |  |
| language | язык |  | WT |  |
| appearance | внешний вид | оформление | Konsole, Remmina |  |
| shortcut | сочетание клавиш | горячая клавиша | MS-Style, WT | Sentences: «нажмите клавиши …» |
| key names | Ctrl, Shift, Alt, Enter, Esc, Tab, Space | ВВОД, ПРОБЕЛ (MS style) |  | Kept in English as in the app hints; owner choice |
| accessibility | специальные возможности | доступность | VSC, MS |  |
| crash report | отчёт о сбое |  |  |  |
| offline mode | автономный режим | оффлайн |  |  |
| import | импорт |  |  |  |
| export | экспорт |  |  |  |
| backup | резервная копия | бэкап |  |  |
| undo | отменить |  |  |  |
| click | щелчок | клик | MS-Style (щёлкните) | «Правая кнопка» in labels. OPEN QUESTION 10 |
| select | выбрать |  | MS-Style |  |
| press (key) | нажать |  | MS-Style |  |
| warning | предупреждение |  | all |  |
| error | ошибка |  |  |  |
| failed | не удалось |  |  |  |
| batch (bulk run) | пакет | пачка |  |  |
| run on N hosts | выполнить на {n} хостах |  |  |  |
| MCP server | MCP-сервер |  |  | Name kept |
| plugin | плагин |  |  |  |
| Save | Сохранить |  | FileZilla, VSC | Button glossary |
| Cancel | Отмена |  | all | Button glossary |
| Delete | Удалить |  | all | Button glossary |
| Close | Закрыть |  | all | Button glossary |
| Connect | Подключиться | Подключить | FileZilla, Learn | Button glossary. Draft had «Подключить» in 2 buttons. |
| Disconnect | Отключиться | Отключить | Remmina | Button glossary. «Отключить «{name}»?» in questions stays transitive. |
| Overwrite | Перезаписать |  | FileZilla |  |
| Skip | Пропустить |  | FileZilla |  |
| Rename | Переименовать |  | all |  |
| OK | OK | ОК |  | Latin as in WT |
| Open | Открыть |  | all |  |
