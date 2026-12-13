---
title: Про що просили користувачі після 0.1.2 і що ми зробили
slug: user-requests-after-0-1-2
publish: 2026-12-13
kind: announcement
summary: Після 0.1.2 ви просили шрифти, чіткіший текст, масштаб і VNC. Що вже в main для 0.1.3, що в роботі, що заплановано і що ще не перевірено.
source: 1c1e1c1ff400
---

[0.1.2](/news/myxterm-0-1-2-mouse-and-jump-hosts) вийшла 12 грудня. Відтоді ви й далі писали на GitHub і на Хабрі. Дякуємо. Ось як стоїть кожне прохання станом на 13 грудня 2026 року. **0.1.3 ще не випущена.** Усе з розділу «Додано» поки лише в `main`.

## Додано

- **Шрифт, розмір і кольори термінала** ([#225](https://github.com/adramelech/MyXterm/issues/225), частина про шрифти з [#212](https://github.com/adramelech/MyXterm/issues/212), [PR #276](https://github.com/adramelech/MyXterm/pull/276)). У Settings > Terminal є вибір шрифту, типовий розмір шрифту та колірна схема, яка більше не залежить від теми застосунку: Automatic, Night, Day, Night HC і дві нові, Slate та Sand.
- **Масштаб Ctrl і колесом миші** ([#278](https://github.com/adramelech/MyXterm/issues/278), [PR #283](https://github.com/adramelech/MyXterm/pull/283)) в усіх системах.
- **Перевірка оновлень увімкнена типово** ([PR #274](https://github.com/adramelech/MyXterm/pull/274)). Метадані підписані, ніщо вас не ідентифікує, перевірку можна вимкнути. Оновлення ніколи не перезапускає застосунок, поки відкриті сесії.
- **VNC у вкладці MyXterm, зокрема через SSH-тунель** ([PR #268](https://github.com/adramelech/MyXterm/pull/268)). Буфер обміну та збережений пароль для VNC ще попереду.

## Виправлено

- **Чіткий текст у Windows** ([#277](https://github.com/adramelech/MyXterm/issues/277), [PR #283](https://github.com/adramelech/MyXterm/pull/283)). За вимкненого згладжування шрифтів текст виглядав розмитим. Тепер він малюється без розмиття, а комірки термінала в усіх системах потрапляють у цілі пікселі. Це теж поки лише в `main`.

## В роботі

Виправлення написані; pull request’и відкриті й перевіряються.

- Вікно не можна було переміщувати за прихованої панелі команд ([PR #284](https://github.com/adramelech/MyXterm/pull/284), повідомлення з Хабра).
- У Windows 10 1809 вікно не перетягувалося й втрачало фокус ([#287](https://github.com/adramelech/MyXterm/issues/287), [PR #290](https://github.com/adramelech/MyXterm/pull/290)).
- Виділення тексту довшого за один екран і розширення виділення за Shift+клік ([#275](https://github.com/adramelech/MyXterm/issues/275), [PR #291](https://github.com/adramelech/MyXterm/pull/291)).
- Імена користувачів SSH із символом @, наприклад `a@b.com` ([#261](https://github.com/adramelech/MyXterm/issues/261)).
- Files запам’ятовує вигляд списком або сіткою, а панель SFTP більше не відкривається щоразу заново ([#212](https://github.com/adramelech/MyXterm/issues/212)).
- Налаштування, щоб Ctrl+PgUp і Ctrl+PgDn доходили до vim, а не перемикали вкладки ([#201](https://github.com/adramelech/MyXterm/issues/201)).

## Заплановано

Строків поки немає. Див. [дорожню карту](/roadmap).

- Кроки після входу по SSH: стати root через `su -` або `sudo -i`, пароль береться зі зв’язки ключів ОС і ніколи не потрапляє у файл сесій ([#292](https://github.com/adramelech/MyXterm/issues/292)).
- Keep-alive для RDP, щоб віддалений комп’ютер не блокувався в простої ([#288](https://github.com/adramelech/MyXterm/issues/288)).
- Редагування віддаленого файлу з панелі Files у зовнішньому редакторі ([#270](https://github.com/adramelech/MyXterm/issues/270)).
- Відкриття підключення в новій вкладці середньою кнопкою миші ([#259](https://github.com/adramelech/MyXterm/issues/259)).
- Палітра ANSI ([#238](https://github.com/adramelech/MyXterm/issues/238)).
- Ручний порядок сесій ([#228](https://github.com/adramelech/MyXterm/issues/228)).
- Параметр «не питати під час закриття» ([#227](https://github.com/adramelech/MyXterm/issues/227)).
- Показ вмісту буфера обміну перед вставкою кількох рядків ([#226](https://github.com/adramelech/MyXterm/issues/226)).
- Перетягування вкладки на поточну, щоб бачити обидві поруч, як у Termius ([#213](https://github.com/adramelech/MyXterm/issues/213)).
- Журнал усіх команд ([#202](https://github.com/adramelech/MyXterm/issues/202)).
- Повне перепризначення клавіш у налаштуваннях ([#201](https://github.com/adramelech/MyXterm/issues/201)).

Застосунки для iOS та Android з’являться після того, як настільний застосунок стане стабільним і повним.

## Чекаємо на вашу відповідь

За трьома виправленнями з 0.1.2 нам потрібна відповідь тих, хто про них писав: вхід по SSH з паролем ([#208](https://github.com/adramelech/MyXterm/issues/208)), зависання COM-порту ([#217](https://github.com/adramelech/MyXterm/issues/217)) і вікно на малих екранах ([#221](https://github.com/adramelech/MyXterm/issues/221)). Тепер у 0.1.2 усе працює? Достатньо короткого коментаря в issue.

## Що ще не перевірено

Більшість пунктів 0.1.3 поки покрита лише автоматичними тестами. Перед випуском ми перевіримо їх вручну в Windows і Linux. До того вважайте їх неперевіреними.

## Напишіть нам

Щось не працює чи чогось бракує? [Відкрийте issue](https://github.com/adramelech/MyXterm/issues) або почніть [обговорення на GitHub](https://github.com/adramelech/MyXterm/discussions). Зазвичай ми виправляємо за години або кілька днів.
