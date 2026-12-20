---
title: أوائل المستخدمين يجرّبون MyXterm. هذا ما طلبوه
slug: first-user-feedback-and-plans
publish: 2026-12-02
kind: announcement
summary: أُصلح RDP المدمج افتراضيًا والنسخ عند التحديد وأيقونة Mac؛ وتغيير كلمة المرور والوسوم المخصصة قيد العمل. إضافةً إلى ملاحظات اختبار RC وخطة.
source: 2c99e403bcc2
---

بدأ أشخاص من خارج المشروع باستخدام بنيات المعاينة، ويكتبون إلينا في [GitHub Discussions](https://github.com/adramelech/MyXterm/discussions). وصلت ستة نقاشات في 1 و2 ديسمبر 2026. شكرًا لكم. هذه هي الحال في 3 ديسمبر.

## ما طلبه المختبرون

| الطلب | الحالة |
|---|---|
| فتح جلسات RDP على Mac بدون تطبيق Microsoft ([#89](https://github.com/adramelech/MyXterm/discussions/89)) | **أُصلح** في [#93](https://github.com/adramelech/MyXterm/pull/93) |
| النسخ عند التحديد، كما في PuTTY ([#90](https://github.com/adramelech/MyXterm/discussions/90)) | **أُصلح** في [#95](https://github.com/adramelech/MyXterm/pull/95) |
| أيقونة Dock فارغة على أحدث macOS ([#88](https://github.com/adramelech/MyXterm/discussions/88)) | **أُصلح** في [#96](https://github.com/adramelech/MyXterm/pull/96) |
| تغيير كلمة مرور مخزّنة أو نسيانها ([#87](https://github.com/adramelech/MyXterm/discussions/87)) | قيد العمل |
| وسوم بيئة خاصة بك بجانب PROD ([#86](https://github.com/adramelech/MyXterm/discussions/86)) | قيد العمل |
| مكوّن Git الإضافي ([#66](https://github.com/adramelech/MyXterm/discussions/66)) | يأتي مع نظام المكوّنات الإضافية، لاحقًا |

لا نكتب "أُصلح" إلا عند دمج طلب السحب.

**RDP.** قيل لأحد المختبرين أن يثبّت Windows App، مع أن لدى MyXterm علامة تبويب RDP خاصة به. تُفتح جلسات RDP الآن في علامة التبويب هذه افتراضيًا. يبدّل **Settings → Remote desktop → RDP client** بين Built-in وSystem app، ولكل جلسة اختيار **Open in** خاص بها. يبقى قيدان: الجلسة عبر نفق SSH لا تزال تحتاج تطبيق النظام، ولا يزال VNC يُفتح في عارض النظام.

**النسخ عند التحديد** إعداد معطّل افتراضيًا، مع لصق اختياري بزر في الفأرة؛ ويظل اللصق في PROD يسأل أولًا. تحمل **أيقونة Mac** الآن الصيغة التي تتوقعها إصدارات macOS الأحدث؛ لم نرَ الأيقونة الفارغة على macOS 26 لدينا، لذا سيؤكد صاحب البلاغ الإصلاح. تدخل الإصلاحات الثلاثة كلها في بنية المعاينة التالية.

**قيد العمل.** يصل **Change password** و**Forget password** إلى محرر الجلسة ونافذة Credentials. وتحصل الوسوم المخصصة (DEV وQA واسم عميل) على لون وعلامة اختيارية تعني "شبيه بالإنتاج". وإلى أن توجد المكوّنات الإضافية، تعمل `git` و`lazygit` و`tig` في أي علامة تبويب.

## ما وجده تشغيل اختبار النسخة المرشحة للإصدار

مرّت أول بنية مرشحة للإصدار باختبار يدوي مستقل على macOS وWindows وLinux. وجد مشكلات حقيقية، ولن تصدر RC1 وهي موجودة:

- على macOS، كان حفظ بيانات اعتماد قد يجمّد التطبيق. **أُصلح** في [#99](https://github.com/adramelech/MyXterm/pull/99).
- لم يكن **Remember password** يعمل دائمًا. قيد العمل.
- كان مسار لصق واحد إلى جلسة PROD يتخطى حماية اللصق. قيد العمل.
- كانت حزم Linux المحمولة تتعطل عند البدء. **أُصلح** في [#107](https://github.com/adramelech/MyXterm/pull/107).
- لم تكن علامة تبويب RDP تعيد الرسم دائمًا بعد تغيير الحجم. قيد العمل.
- لم يكن ممكنًا استخدام مربعات حوار PROD كاملةً من لوحة المفاتيح. **أُصلح** في [#104](https://github.com/adramelech/MyXterm/pull/104).

## تنزيلات Mac الموقّعة: قيد العمل

لدى MyXterm الآن حساب Apple Developer وشهادة Developer ID. دُمج التوقيع والتوثيق (notarization) في CI ([#98](https://github.com/adramelech/MyXterm/pull/98))، لكن لم يُتحقق من أي بنية موقّعة بعد. بدءًا من البنية التالية ستكون تنزيلات Mac موقّعة بـ Developer ID وموثّقة من Apple، فتُفتح دون تحذير "تالف" أو "مطوّر غير معروف". لن نستخدم Mac App Store: فصندوق الحماية (sandbox) فيه يحجب الصدفات وssh-agent والمنافذ التسلسلية و`~/.ssh`. ونخطط لـ Homebrew بدلًا منه.

## ما التالي ومتى

كل هذا **مخطط**. المواعيد تقريبية، وقد تتغير.

| متى (تقريبًا) | ماذا |
|---|---|
| ديسمبر 2026 | **RC1**، بعد الإصلاحات المتبقية أعلاه. |
| ديسمبر 2026 أو يناير 2027 | **RC2**، لاختبار إشعارات التحديث الموقّعة داخل التطبيق. صارت مفاتيح توقيع التحديثات الخاصة بالمالك مدمجة الآن ([#94](https://github.com/adramelech/MyXterm/pull/94))، فيمكن إبلاغ RC1 بوجود RC2. |
| الربع الأول من 2027 | Microsoft Store؛ وHomebrew لنظام macOS. |
| 2027 | نظام المكوّنات الإضافية (ومعه Git)، وشاشة الخزنة، وVNC مدمج. |

تحمل [خارطة الطريق](/roadmap) الخطة نفسها.

## أخبرنا بما ينقص

جرّبت بنية معاينة؟ أخبرنا بما تعطّل أو بما ينقص في [GitHub Discussions](https://github.com/adramelech/MyXterm/discussions). يُرجى حجب أسماء المضيفات والعناوين في لقطات الشاشة.
