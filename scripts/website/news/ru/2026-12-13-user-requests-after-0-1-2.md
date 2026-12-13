---
title: О чём просили пользователи после 0.1.2 и что мы сделали
slug: user-requests-after-0-1-2
publish: 2026-12-13
kind: announcement
summary: После 0.1.2 вы просили шрифты, более чёткий текст, масштаб и VNC. Что уже в main для 0.1.3, что в работе, что запланировано и что не проверено.
source: 1c1e1c1ff400
---

[0.1.2](/news/myxterm-0-1-2-mouse-and-jump-hosts) вышла 12 декабря. С тех пор вы продолжали писать на GitHub и на Хабре. Спасибо. Вот как обстоит дело с каждой просьбой на 13 декабря 2026 года. **0.1.3 ещё не выпущена.** Всё из раздела «Добавлено» пока только в `main`.

## Добавлено

- **Шрифт, размер и цвета терминала** ([#225](https://github.com/adramelech/MyXterm/issues/225), часть про шрифты из [#212](https://github.com/adramelech/MyXterm/issues/212), [PR #276](https://github.com/adramelech/MyXterm/pull/276)). В Settings > Terminal есть выбор шрифта, размер шрифта по умолчанию и цветовая схема, которая больше не зависит от темы приложения: Automatic, Night, Day, Night HC и две новые, Slate и Sand.
- **Масштаб Ctrl и колесом мыши** ([#278](https://github.com/adramelech/MyXterm/issues/278), [PR #283](https://github.com/adramelech/MyXterm/pull/283)) во всех системах.
- **Проверка обновлений включена по умолчанию** ([PR #274](https://github.com/adramelech/MyXterm/pull/274)). Метаданные подписаны, ничто вас не идентифицирует, проверку можно выключить. Обновление никогда не перезапускает приложение, пока открыты сессии.
- **VNC во вкладке MyXterm, в том числе через SSH-туннель** ([PR #268](https://github.com/adramelech/MyXterm/pull/268)). Буфер обмена и сохранённый пароль для VNC пока впереди.

## Исправлено

- **Чёткий текст в Windows** ([#277](https://github.com/adramelech/MyXterm/issues/277), [PR #283](https://github.com/adramelech/MyXterm/pull/283)). При выключенном сглаживании шрифтов текст выглядел мягким. Теперь он рисуется без размытия, а ячейки терминала во всех системах попадают в целые пиксели. Это тоже пока только в `main`.

## В работе

Исправления написаны; pull request’ы открыты и проходят проверку.

- Окно нельзя было перемещать при скрытой панели команд ([PR #284](https://github.com/adramelech/MyXterm/pull/284), сообщение с Хабра).
- В Windows 10 1809 окно не перетаскивалось и теряло фокус ([#287](https://github.com/adramelech/MyXterm/issues/287), [PR #290](https://github.com/adramelech/MyXterm/pull/290)).
- Выделение текста длиннее одного экрана и расширение выделения по Shift+клик ([#275](https://github.com/adramelech/MyXterm/issues/275), [PR #291](https://github.com/adramelech/MyXterm/pull/291)).
- Имена пользователей SSH с символом @, например `a@b.com` ([#261](https://github.com/adramelech/MyXterm/issues/261)).
- Files запоминает вид списком или сеткой, а панель SFTP больше не открывается заново каждый раз ([#212](https://github.com/adramelech/MyXterm/issues/212)).
- Настройка, чтобы Ctrl+PgUp и Ctrl+PgDn доходили до vim, а не переключали вкладки ([#201](https://github.com/adramelech/MyXterm/issues/201)).

## Запланировано

Сроков пока нет. См. [дорожную карту](/roadmap).

- Шаги после входа по SSH: стать root через `su -` или `sudo -i`, пароль берётся из связки ключей ОС и никогда не попадает в файл сессий ([#292](https://github.com/adramelech/MyXterm/issues/292)).
- Keep-alive для RDP, чтобы удалённый компьютер не блокировался при простое ([#288](https://github.com/adramelech/MyXterm/issues/288)).
- Правка удалённого файла из панели Files во внешнем редакторе ([#270](https://github.com/adramelech/MyXterm/issues/270)).
- Открытие подключения в новой вкладке средней кнопкой мыши ([#259](https://github.com/adramelech/MyXterm/issues/259)).
- Палитра ANSI ([#238](https://github.com/adramelech/MyXterm/issues/238)).
- Ручной порядок сессий ([#228](https://github.com/adramelech/MyXterm/issues/228)).
- Параметр «не спрашивать при закрытии» ([#227](https://github.com/adramelech/MyXterm/issues/227)).
- Показ содержимого буфера обмена перед вставкой нескольких строк ([#226](https://github.com/adramelech/MyXterm/issues/226)).
- Перетаскивание вкладки на текущую, чтобы видеть обе рядом, как в Termius ([#213](https://github.com/adramelech/MyXterm/issues/213)).
- Журнал всех команд ([#202](https://github.com/adramelech/MyXterm/issues/202)).
- Полная переназначаемость клавиш в настройках ([#201](https://github.com/adramelech/MyXterm/issues/201)).

Приложения для iOS и Android появятся после того, как настольное приложение станет стабильным и полным.

## Ждём вашего ответа

По трём исправлениям из 0.1.2 нам нужен ответ тех, кто о них писал: вход по SSH с паролем ([#208](https://github.com/adramelech/MyXterm/issues/208)), зависания COM-порта ([#217](https://github.com/adramelech/MyXterm/issues/217)) и окно на маленьких экранах ([#221](https://github.com/adramelech/MyXterm/issues/221)). Теперь в 0.1.2 всё работает? Достаточно короткого комментария в issue.

## Что ещё не проверено

Большинство пунктов 0.1.3 пока покрыто только автоматическими тестами. Перед выпуском мы проверим их вручную в Windows и Linux. До тех пор считайте их непроверенными.

## Напишите нам

Что-то не работает или чего-то не хватает? [Откройте issue](https://github.com/adramelech/MyXterm/issues) или начните [обсуждение на GitHub](https://github.com/adramelech/MyXterm/discussions). Обычно мы исправляем за часы или несколько дней.
