---
title: تمرير X11، وعلامة تبويب لمفاتيح SSH، وتنزيلات تعمل على نظام نظيف
slug: x11-forwarding-and-ssh-keys
publish: 2026-11-30
kind: announcement
summary: تمرير X11 في محركَي SSH، وعلامة تبويب مفاتيح SSH تولّد المفاتيح وتنشرها، ومعاينة بعد كل دمج، وإصلاحات لتنزيلات Windows وmacOS.
source: a97b0713b782
---

استقر كل هذا في الفرع الرئيسي في 30 نوفمبر 2026. الميزات الجديدة شرائح أولى، وموسومة بأنها جزئية. يدخل تمرير X11 وعلامة تبويب مفاتيح SSH وإصلاحات SFTP في بنية المعاينة التالية؛ أما الإصلاحات الأخرى فهي موجودة في [بنية المعاينة](/download) الصادرة في 30 نوفمبر.

## ما أُضيف

### تمرير X11

في الإعدادات المتقدمة للجلسة خيار **X11 forwarding** وتحته **Trusted X11** ([#50](https://github.com/adramelech/MyXterm/pull/50)).

- الوضع غير الموثوق هو الافتراضي: تُقيَّد برامج X البعيدة بإضافة X SECURITY، ولا تصبح موثوقة بصمت أبدًا.
- يدعمه محركا SSH كلاهما. ويتحقق المحرك المدمج من كوكي عشوائي في كل اتصال X قبل أن يصل أي شيء إلى خادم X لديك.
- يعثر MyXterm على خادم X لديك (XQuartz وXorg وXWayland وWSLg وVcXsrv وX410). وبدون واحد يوضح الجزء السبب.
- يحتاج جعل جلسة PROD موثوقة إلى حفظ ثانٍ.

اختُبر يدويًا من macOS مع XQuartz إلى خادم Ubuntu، وفي CI بالمحركين مقابل خادم OpenSSH حقيقي وXvfb. [التفاصيل](https://github.com/adramelech/MyXterm/blob/main/docs/user/X11_FORWARDING.md).

### مفاتيح SSH والمضيفات المعروفة

**Tools → SSH keys and known hosts** ([#51](https://github.com/adramelech/MyXterm/pull/51)):

- **Keys** في `~/.ssh` مع النوع والبصمات وانتهاء صلاحية الشهادة والمشكلات، مثل ملف `.pub` لا يطابق مفتاحه الخاص. لا يُعرض المفتاح الخاص ولا يُنسخ أبدًا.
- **Generate** لمفاتيح Ed25519 أو ECDSA أو RSA. ولا تُستبدل الملفات الموجودة أبدًا.
- **Agent**: المفاتيح التي يحتفظ بها ssh-agent أو Pageant.
- **Known hosts**: تصفية الإدخالات وإزالتها. تؤكد بكتابة نهاية البصمة؛ وتبقى كل الأسطر الأخرى كما هي.
- تضيف **Deploy…** مفتاحًا عامًا إلى `authorized_keys` على مضيف عبر علامة تبويب SSH مفتوحة، دون تسجيل دخول ثانٍ ([#52](https://github.com/adramelech/MyXterm/pull/52)). تعرض البطاقة الحساب ومفتاح المضيف أولًا؛ ولا يُعاد كتابة الملف. علامات تبويب المحرك المدمج فقط.

### البنيات والمشروع

- يُنشر الآن مع كل دمج في main معاينة غير موقّعة، وذلك فقط عندما تجتاز الحزم الثماني فحوصها ([#56](https://github.com/adramelech/MyXterm/pull/56)). ولا يعرض مُحدّث التطبيق المعاينات أبدًا.
- حُجز اسم MyXterm في Microsoft Store وبُنيت حزمة المتجر ([#44](https://github.com/adramelech/MyXterm/pull/44)، [#45](https://github.com/adramelech/MyXterm/pull/45)). ولم تُقدَّم بعد.
- أضاف بحث المستخدمين 10 عناصر إلى قائمة الميزات ([#47](https://github.com/adramelech/MyXterm/pull/47))، وحُدّثت صفحات الوثائق ([#49](https://github.com/adramelech/MyXterm/pull/49)).

## ما أُصلح

- **لم تكن تنزيلات Windows تبدأ على Windows نظيف** ("VCRUNTIME140.dll was not found"). صارت مكتبة C وقت التشغيل ساكنة من جديد، ويتحقق البناء من ذلك ([#48](https://github.com/adramelech/MyXterm/pull/48)). اختُبر على Windows Server 2022 بـ `--self-check`.
- **كانت تنزيلات macOS تُعرض على أنها "تالفة".** يُوقَّع التطبيق كله الآن توقيعًا مخصصًا (ad hoc)، فيعرض macOS رسالته المعتادة "لا يمكن التحقق" بدلًا من ذلك ([#54](https://github.com/adramelech/MyXterm/pull/54)).
- **الإملاء الصوتي والكتابة الاصطناعية في علامات تبويب RDP** كانت تصل إلى طرفيات Windows على شكل بضعة أحرف شاردة. اختُبر الإصلاح مباشرة على Windows Server 2022 ([#46](https://github.com/adramelech/MyXterm/pull/46)).
- **SFTP على الروابط البطيئة** لم يعد يفشل بـ "Timeout" في منتصف النقل، ويعمل Cancel على رابط متوقف. ارتفعت عمليات الرفع عند 50 ms مُحاكاة من 6.4 إلى 22.3 MiB/s ([#55](https://github.com/adramelech/MyXterm/pull/55)).
- يرفض محرك SSH المدمج القنوات التي يفتحها الخادم ما لم يكن MyXterm قد طلبها ([#50](https://github.com/adramelech/MyXterm/pull/50)).
- لم يصل صف ".." في لوحة Files والأعمدة المحاذاة والتفاف نص صفحة البدء إلى تنزيل إلا في معاينة 30 نوفمبر ([80e4ddb](https://github.com/adramelech/MyXterm/commit/80e4ddb)، [ef9d779](https://github.com/adramelech/MyXterm/commit/ef9d779)).
- اختبار CI غير مستقر ([#59](https://github.com/adramelech/MyXterm/pull/59)).

**قيد المراجعة:** روابط الطرفية، وقائمة علامة التبويب، وإعدادات السجل، وZMODEM، وكلمات المرور المحفوظة.

## لم يُختبر بعد

أجهزة Windows 10 و11 المكتبية (Windows Server فقط)، وحزم Linux يدويًا. وSFTP على رابط WAN حقيقي أو من Windows. وX11 من عملاء Windows أو Linux. وعلامة تبويب مفاتيح SSH على Windows وعلى الشاشة. وDeploy مقابل أجهزة الشبكات. ورسالة macOS على الشاشة. وشهادة اعتماد Microsoft Store.

جرّبتها؟ أخبرنا بما نجح في [Issue](https://github.com/adramelech/MyXterm/issues).
