# Open questions: ru

Real choices only. Each has a best option already applied in `l10n/app/ru.toml`. Reply with a different option and it is a mechanical replace.

1. **session: «сессия» or «сеанс»?** Applied: **сессия** (about 160 entries unified; the draft mixed 190 «сессия» and 159 «сеанс»). Microsoft, VS Code, Konsole and Windows Terminal say «сеанс»; Remmina and FileZilla are mixed; network engineers and the website glossary say «сессия» («SSH-сессия»). Alternative: «сеанс» everywhere.
2. **multi-input.** Applied: **групповой ввод** (draft had the invented «мультиввод»). Alternatives: «широковещательный ввод» (Windows Terminal wording, longer), «ввод во все панели».
3. **jump host.** Applied: **промежуточный хост** (Microsoft Learn, VS Code). The website glossary says «jump-хост». Pick one; the other side then follows.
4. **traceroute hop.** Applied: **хоп** (what engineers say). Alternatives: «прыжок» (Windows tracert), «переход» (draft). The jump-chain phrase «цепочка переходов» is kept from the website.
5. **upload.** Applied: **отправить** (VS Code), download = **скачать**. «Закачать» (FileZilla, Remmina) is slang to many; «загрузить» is ambiguous in both directions.
6. **Connect / Disconnect buttons.** Applied: **Подключиться / Отключиться / Переподключиться** (FileZilla, Remmina). The draft had «Подключить» on two buttons. Questions such as «Отключить «{name}»?» stay transitive, which is correct.
7. **forwarding.** Applied: **перенаправление** (VS Code, Remmina) for all port, agent and X11 forwarding. Draft used «переадресация» (24) and «проброс» (4). Engineers also say «проброс портов» in speech; it is shorter. Alternative: «проброс» for ports only.
8. **environment label.** Applied: **окружение** (matches website «метка окружения»). Alternative «среда» is ambiguous.
9. **release.** Applied: **релиз**, «примечания к релизу» (website). Alternative: «выпуск», «заметки о выпуске».
10. **mouse click.** Applied: **щелчок** in sentences, «Правая кнопка / Средняя кнопка» in labels (MS style: «щёлкните»). The draft used «клик» in 14 places. Alternative: «клик» is common in speech.
11. **workspace.** Applied: **рабочая область** (VS Code, Windows Terminal). Draft had «рабочее пространство».
12. **Free software line (idx 6).** Applied: «Бесплатно и с открытым исходным кодом — навсегда.» Alternative: «Свободное ПО» is a different claim (free as in freedom) and was not used.
13. **Key names.** Kept in English (Ctrl, Space). Microsoft style localizes some (ВВОД, ПРОБЕЛ). Say if you want the localized caps.
14. **Safety texts.** All 313 safety entries were read; only terminology and grammar were touched, no meaning changed. If you see one that reads ambiguous, mark it and it gets a second look.

## Website must follow
`website/i18n/glossary.ru.md` was not edited. It now disagrees with the app here:
- Rule «app UI labels stay English» is outdated: the app UI is now Russian.
- session = «сессия»: consistent. If question 1 changes, the site changes too.
- jump host: site «jump-хост», app «промежуточный хост» (question 3).
- hop / hop chain: site «цепочка переходов»; app uses «хоп» for traceroute (question 4).
- scrollback = «буфер прокрутки», release notes = «примечания к релизу», production = «боевые хосты»: now identical in the app.
- Add to the site glossary: «перенаправление» (forwarding), «рабочая область», «групповой ввод», «Подключиться / Отключиться», «отправить / скачать».
