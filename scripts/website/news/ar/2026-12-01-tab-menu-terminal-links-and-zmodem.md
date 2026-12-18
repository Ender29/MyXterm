---
title: قائمة علامة التبويب، وروابط الطرفية، وZMODEM، وتسجيل لكل جلسة
slug: tab-menu-terminal-links-and-zmodem
publish: 2026-12-01
kind: announcement
summary: قائمة لعلامة التبويب فيها Disconnect، وروابط طرفية تعرض عنوانها الحقيقي، وZMODEM، وتسجيل لكل جلسة، وكلمات مرور SSH محفوظة، وإصلاح لـ known_hosts.
source: c2866611fc79
---

استقر كل هذا في الفرع الرئيسي في 1 ديسمبر 2026. الميزات الجديدة شرائح أولى، وموسومة بأنها جزئية. وكلها موجودة في [بنية المعاينة f1fe4e2 الصادرة في 1 ديسمبر](https://github.com/adramelech/MyXterm/releases/tag/preview-f1fe4e2).

## ما أُضيف

### قائمة لكل علامة تبويب

انقر بزر الفأرة الأيمن على علامة تبويب أو اضغط Shift+F10 عليها ([#57](https://github.com/adramelech/MyXterm/pull/57)):

- **Duplicate** و**Rename** (⌘⇧R على macOS، وCtrl+Shift+F2 في غيره) و**Edit session** و**Open Files** و**Split right** و**Copy SSH command**.
- ينهي **Disconnect** الاتصال لكنه يُبقي علامة التبويب ومخرجاتها. ولا يعيد الاتصال إلا الضغط على R أو زر Reconnect.
- **Close other tabs**، أو علامات التبويب على اليسار أو اليمين. وتُذكر مضيفات PROD بالاسم دائمًا.
- اسحب علامات التبويب لإعادة ترتيبها، أو استخدم Move tab left وright.

### روابط الطرفية وعلامات الأوامر

تعرض روابط OSC 8 (`ls --hyperlink` و`gcc` و`git`) عنوانها الحقيقي قبل أن يُفتح أي شيء ([#53](https://github.com/adramelech/MyXterm/pull/53)). تُفتح روابط الويب بالنقر مع ⌘ أو Ctrl؛ وتسأل روابط ssh وmailto وrdp أولًا؛ ولا تُفتح روابط javascript وdata أبدًا. ومع علامات OSC 133 من الصدفة تحصل على القفز بين المحثّات (prompts) وعلامة على الأوامر الفاشلة و**Copy last command output** ([إعداد الصدفة](https://github.com/adramelech/MyXterm/blob/main/docs/user/LINKS_AND_PROMPTS.md)).

### التسجيل وZMODEM وكلمات المرور

- لمحرر الجلسة علامة تبويب **Logging**: تسجيل تلقائي أو عدم تسجيل، والمجلد، واسم الملف مع معاينة حية، والإلحاق أو ملف جديد، ونص عادي أو بايتات خام، والطوابع الزمنية. لا يُسجَّل ما تكتبه أبدًا. ويحفظ **Edit → Save output to file** أو **as HTML** سجل التمرير ([#58](https://github.com/adramelech/MyXterm/pull/58)).
- شغّل `sz` أو `rz` على خادم أو مبدّل أو وحدة تحكم تسلسلية، فيعرض الجزء استلام الملفات أو إرسالها عبر الطرفية نفسها ([#60](https://github.com/adramelech/MyXterm/pull/60)). ولا تستبدل الملفات المستلمة ملفات موجودة أبدًا.
- مع ssh الافتراضي للنظام على macOS وLinux، يعرض سؤال كلمة المرور بطاقة فيها **Remember this password**، غير محددة افتراضيًا أبدًا ([#25](https://github.com/adramelech/MyXterm/pull/25)). وكما في MobaXterm، تسجّل الجلسة المحفوظة الدخول بنفسها بعد ذلك، لكن إلى مضيف موجود أصلًا في known_hosts فقط.

### X11 والموقع

- يستخدم X11 برنامج XQuartz العامل مباشرة بعد تثبيته، دون تسجيل خروج، ويعرض **Start XQuartz**. ولم تعد ملاحظات الجزء تغطي الطرفية ([#62](https://github.com/adramelech/MyXterm/pull/62)).
- للموقع [مقالات](/articles/) وأدلة تحت [الوثائق](/docs/guides/) وصفحة [مقارنة](/alternatives) تضم 12 أداة، منها mRemoteNG وRemmina وWindTerm وelecterm ([#64](https://github.com/adramelech/MyXterm/pull/64)، [#68](https://github.com/adramelech/MyXterm/pull/68)). صار اسم قائمة اللغة يتضمن نصها المرئي، وهو ما نبّه إليه Lighthouse ([#65](https://github.com/adramelech/MyXterm/pull/65)).

## ما أُصلح

- **Windows: قد يفشل اتصال فُتح أثناء حفظ MyXterm لـ known_hosts.** صارت الكتابة تقفل ملفًا منفصلًا وتستبدل known_hosts بملف جديد دفعة واحدة، ويوقف ملف known_hosts غير المقروء الاتصال بدل أن يُعدّ "لا مضيفات معروفة" ([#67](https://github.com/adramelech/MyXterm/pull/67)). اكتشفه CI على Windows.
- عاد محرر الجلسة إلى التمرير، وتقبل حقول النص النقر في أي مكان من مربعها، ويعمل "Edit selected session" في اللوحة ([#57](https://github.com/adramelech/MyXterm/pull/57)).
- لا يحتوي الناتج المحفوظ أبدًا على علامات الأوامر المخفية ([03be1dc](https://github.com/adramelech/MyXterm/commit/03be1dc)).

## لم يُختبر بعد

شوهد على الشاشة في macOS: روابط الطرفية، وقائمة علامة التبويب، وRename وDisconnect منها، وإغلاق علامات التبويب على اليسار أو اليمين. لم يُشاهد على الشاشة بعد: سحب علامات التبويب، و⌘⇧R، وعلامة تبويب Logging، وSave output، وشريط ملاحظات X11، وبطاقة ZMODEM، وبطاقة تذكّر كلمة المرور. لم يُختبر: سطحا مكتب Windows وLinux، وZMODEM عبر Telnet حقيقي، وDisconnect مقابل مضيف حقيقي، وكلمات المرور المحفوظة مع ssh الخاص بنظام Windows (دون تغيير، فهو لا يزال يسأل في الطرفية).

جرّبتها؟ أخبرنا بما نجح في [Issue](https://github.com/adramelech/MyXterm/issues).
