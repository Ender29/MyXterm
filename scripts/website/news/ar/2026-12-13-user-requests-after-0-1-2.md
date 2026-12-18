---
title: ما طلبه المستخدمون منذ 0.1.2 وما فعلناه
slug: user-requests-after-0-1-2
publish: 2026-12-13
kind: announcement
summary: طلبتم منذ 0.1.2 الخطوط ونصًا أوضح والتكبير وVNC. هذا ما هو في main للإصدار 0.1.3، وما هو قيد العمل، وما هو مخطط، وما لم يُختبر.
source: 1c1e1c1ff400
---

صدر [0.1.2](/news/myxterm-0-1-2-mouse-and-jump-hosts) في 12 ديسمبر. ومنذ ذلك الحين واصلتم الكتابة على GitHub وعلى Habr. شكرًا لكم. هنا حال كل طلب في 13 ديسمبر 2026. **الإصدار 0.1.3 لم يصدر بعد.** كل ما ورد تحت "Added" موجود في `main` فقط.

## ما أُضيف

- **خط الطرفية وحجمه وألوانها** ([#225](https://github.com/adramelech/MyXterm/issues/225)، وجزء الخطوط من [#212](https://github.com/adramelech/MyXterm/issues/212)، و[PR #276](https://github.com/adramelech/MyXterm/pull/276)). في Settings > Terminal منتقي خطوط وحجم خط افتراضي ونظام ألوان لم يعد يتبع مظهر التطبيق: Automatic وNight وDay وNight HC، ونظامان جديدان هما Slate وSand.
- **التكبير بـ Ctrl وعجلة الماوس** ([#278](https://github.com/adramelech/MyXterm/issues/278)، [PR #283](https://github.com/adramelech/MyXterm/pull/283))، على كل أنظمة التشغيل.
- **فحص التحديثات مفعّل افتراضيًا** ([PR #274](https://github.com/adramelech/MyXterm/pull/274)). البيانات الوصفية موقّعة، ولا شيء يعرّف بك، ويمكنك إيقافه. ولا يعيد التحديث تشغيل التطبيق أبدًا فوق جلسات قائمة.
- **VNC في علامة تبويب MyXterm، وعبر نفق SSH أيضًا** ([PR #268](https://github.com/adramelech/MyXterm/pull/268)). الحافظة وكلمة مرور محفوظة لـ VNC ما زالتا قادمتين.

## ما أُصلح

- **نص أوضح على Windows** ([#277](https://github.com/adramelech/MyXterm/issues/277)، [PR #283](https://github.com/adramelech/MyXterm/pull/283)). كان النص باهتًا عند إيقاف تنعيم الخطوط. صار يُرسم الآن دون تمويه، وتقع خلايا الطرفية على بكسلات كاملة على كل أنظمة التشغيل. هذا أيضًا في `main` فقط.

## قيد العمل

الإصلاحات مكتوبة، وطلبات السحب مفتوحة وقيد الاختبار.

- تعذّر تحريك النافذة عند إخفاء شريط الأوامر ([PR #284](https://github.com/adramelech/MyXterm/pull/284)، أُبلغ عنه على Habr).
- على Windows 10 الإصدار 1809 تعذّر سحب النافذة وفقدت التركيز ([#287](https://github.com/adramelech/MyXterm/issues/287)، [PR #290](https://github.com/adramelech/MyXterm/pull/290)).
- تحديد نص أطول من شاشة واحدة، وتوسيع التحديد بـ Shift+النقر ([#275](https://github.com/adramelech/MyXterm/issues/275)، [PR #291](https://github.com/adramelech/MyXterm/pull/291)).
- أسماء مستخدمي SSH التي تحتوي على علامة @، مثل `a@b.com` ([#261](https://github.com/adramelech/MyXterm/issues/261)).
- تذكّر عرض Files كقائمة أو شبكة، وتوقف لوحة SFTP عن إعادة الفتح في كل مرة ([#212](https://github.com/adramelech/MyXterm/issues/212)).
- إعداد يجعل Ctrl+PgUp وCtrl+PgDn تصلان إلى vim بدل تبديل علامات التبويب ([#201](https://github.com/adramelech/MyXterm/issues/201)).

## مخطط

بلا مواعيد بعد. راجع [خارطة الطريق](/roadmap).

- خطوات بعد تسجيل الدخول عبر SSH: أن تصبح root بـ `su -` أو `sudo -i`، مع كلمة المرور من سلسلة مفاتيح النظام وليس في ملف الجلسات أبدًا ([#292](https://github.com/adramelech/MyXterm/issues/292)).
- إبقاء اتصال RDP حيًا كي لا يُقفل الجهاز البعيد عند الخمول ([#288](https://github.com/adramelech/MyXterm/issues/288)).
- تعديل ملف بعيد من لوحة Files في محرر خارجي ([#270](https://github.com/adramelech/MyXterm/issues/270)).
- فتح اتصال في علامة تبويب جديدة بالنقر الأوسط ([#259](https://github.com/adramelech/MyXterm/issues/259)).
- لوحة ألوان ANSI ([#238](https://github.com/adramelech/MyXterm/issues/238)).
- ترتيب يدوي للجلسات ([#228](https://github.com/adramelech/MyXterm/issues/228)).
- خيار لتخطي تأكيد الإغلاق ([#227](https://github.com/adramelech/MyXterm/issues/227)).
- عرض نص الحافظة قبل لصق متعدد الأسطر ([#226](https://github.com/adramelech/MyXterm/issues/226)).
- سحب علامة تبويب إلى الحالية لعرض الاثنتين جنبًا إلى جنب، كما في Termius ([#213](https://github.com/adramelech/MyXterm/issues/213)).
- تسجيل جميع الأوامر ([#202](https://github.com/adramelech/MyXterm/issues/202)).
- إعادة ربط كاملة للمفاتيح في الإعدادات ([#201](https://github.com/adramelech/MyXterm/issues/201)).

تأتي تطبيقات الجوال لـ iOS وAndroid بعد أن يصبح تطبيق سطح المكتب مستقرًا ومكتملًا.

## بانتظار ردّكم

تحتاج ثلاثة إصلاحات في 0.1.2 إلى ردّ ممن أبلغوا عنها: تسجيل الدخول بكلمة مرور SSH ([#208](https://github.com/adramelech/MyXterm/issues/208))، وتجمّد منفذ COM ([#217](https://github.com/adramelech/MyXterm/issues/217))، والنافذة على الشاشات الصغيرة ([#221](https://github.com/adramelech/MyXterm/issues/221)). هل يعمل 0.1.2 معكم الآن؟ يكفي تعليق قصير على المشكلة.

## لم يُختبر بعد

تغطي الاختبارات الآلية وحدها معظم عناصر 0.1.3. نختبر يدويًا على Windows وLinux قبل الإصدار. وحتى ذلك الحين، اعتبروها غير مختبرة.

## أخبرونا

ما زال هناك خطأ أو نقص؟ [افتح Issue](https://github.com/adramelech/MyXterm/issues) أو ابدأ [نقاشًا على GitHub](https://github.com/adramelech/MyXterm/discussions). نصلح الأمور عادةً خلال ساعات إلى أيام.
