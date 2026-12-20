---
title: MyXterm 0.1.2: الماوس في mc وvim وبقاء المضيفات الوسيطة
slug: myxterm-0-1-2-mouse-and-jump-hosts
publish: 2026-12-12
kind: announcement
summary: يدعم MyXterm 0.1.2 الماوس في mc وhtop وvim وtmux، ويحافظ على المضيفات الوسيطة في ~/.ssh/config، ويصلح ما أبلغ عنه المستخدمون بعد 0.1.0.
source: 665698d1261f
---

صدر [MyXterm v0.1.2](https://github.com/adramelech/MyXterm/releases/tag/v0.1.2) على GitHub. يصلح هذا الإصدار ما أبلغ عنه المستخدمون بعد [0.1.1](/news/myxterm-0-1-1-terminal-scrollbar). شكرًا لكل من كتب لنا، وللمستخدم الذي أرسل إصلاحًا للمشكلة [#196](https://github.com/adramelech/MyXterm/issues/196) مع اختباراته.

## ما أُضيف

- **الماوس في برامج الطرفية.** يستقبل Midnight Commander وhtop وvim مع `mouse=a` وtmux النقرات والسحب وعجلة الماوس عندما تطلب الماوس ([#220](https://github.com/adramelech/MyXterm/issues/220)). اضغط **Shift** لتحديد النص أو للتمرير إلى الخلف كما في السابق. جرى التحقق يدويًا على Windows 11 وLinux وmacOS.
- **تتذكر النافذة حجمها ومكانها**، وتعود مكبّرة أو بملء الشاشة إذا كانت كذلك ([#212](https://github.com/adramelech/MyXterm/issues/212)).
- **جلسات RDP وVNC في استيراد MobaXterm**، مع المضيف والمنفذ واسم المستخدم (RDP) والمجلد والتعليق. تُتخطى الجلسات التي تمر عبر بوابة SSH أو RD Gateway مع ذكر السبب. أما كلمات المرور فلا تُستورد أبدًا.

## ما أُصلح

- كانت مضيفات `~/.ssh/config` تتجاوز مضيفها الوسيط عند تحديده بـ `ProxyCommand`، أو في كتلة بأحرف بدل مثل `Host *.lab`، أو في كتلة `Match` ([#205](https://github.com/adramelech/MyXterm/issues/205)). صار كل مضيف يُحلّ الآن بالطريقة نفسها التي يحلّه بها `ssh`. وإذا لم يتأكد MyXterm من مسار مضيف ما فلا يستورده، ويذكر إشعار اسمه.
- لم تكن لوحة Files تتبع مجلد الطرفية عندما لا تبلّغ الصدفة (shell) عنه عبر OSC 7، كما في bash الافتراضي ([#207](https://github.com/adramelech/MyXterm/issues/207)). على خوادم Linux صارت تسأل الخادم عبر قناة مستقلة عند الضغط على Enter، ولا يُكتب شيء في طرفيتك.
- كانت جلسات MobaXterm ذات بيانات الاعتماد المخزنة تُستورد باسم المستخدم `[admin]`، وصار الآن `admin`.
- يذكر رفض تسجيل الدخول الآن الطرق التي عرضها الخادم ([#208](https://github.com/adramelech/MyXterm/issues/208))، وما زال الفشل المبلّغ عنه هناك قيد البحث.
- تتمرر صفحة الإعدادات وصفحات الأدوات الأخرى عندما تكون أطول من النافذة ([#175](https://github.com/adramelech/MyXterm/issues/175)، [#203](https://github.com/adramelech/MyXterm/issues/203)).
- على الشاشات الصغيرة أو المكبّرة كان شريط عنوان النافذة الأولى يقع فوق حدود الشاشة ([#221](https://github.com/adramelech/MyXterm/issues/221)). صارت النافذة تتسع للشاشة.
- ظهر بعض نص صفحة Tunnels باللون الأسود في المظهرين Dark وHigh contrast ([#219](https://github.com/adramelech/MyXterm/issues/219)).
- كان يمكن أن تنتهي علامة تبويب SSH تعمل على OpenSSH الخاص بالنظام برسالة "too long for Unix domain socket" ([#196](https://github.com/adramelech/MyXterm/issues/196)).
- فشل RDP إلى Windows Server مع ترخيص Remote Desktop برسالة "invalid securityHeaderFlags" ([#199](https://github.com/adramelech/MyXterm/pull/199)). جرى التحقق يدويًا مع خادم من هذا النوع.
- تتبع حزمة Microsoft Store الآن سياسة المحاكاة الافتراضية في المتجر ([#209](https://github.com/adramelech/MyXterm/pull/209))، لذلك تتطلب Windows 11. على Windows 10 استخدم حزمة .msi أو zip أو winget.
- كانت الكتابة على منفذ COM في Windows تتوقف بينما ينتظر المنفذ وصول البيانات ([#217](https://github.com/adramelech/MyXterm/issues/217)).
- إغلاق النافذة بزر X صار ينهي سجلات الجلسات كما يفعل الأمر Quit.

تحتوي [ملاحظات الإصدار](/docs/changelog#v0.1.2) على كل التغييرات، ومنها تحديث أمني لشيفرة التوقيع P-521.

## لم يُختبر بعد

- Serial على Windows، وإصلاح المقبس (socket)، وملاءمة الشاشات الصغيرة: اختبارات آلية فقط.
- التحديد بـ Shift+السحب فوق mc وhtop وvim وtmux: اختبارات آلية فقط.
- حجم النافذة ومكانها: جرى التحقق يدويًا على macOS، وعلى Linux في حالة التكبير، ولم يُتحقق على Windows.
- عمليتا الاستيراد: جرى التحقق يدويًا بملفات اختبار، وليس عبر مضيف وسيط حقيقي.
- تتبع مجلد الطرفية: لم يُجرَّب بعد على Check Point.
- ألوان Tunnels: لم يُتحقق منها بالكامل على Linux.
- حزمة Store: لم تُثبَّت من المتجر بعد.

## التحديث

نزّل 0.1.2 من [صفحة التنزيل](/download). تحقق من كل ملف منزَّل مقابل `SHA256SUMS` ([الطريقة](/articles/is-myxterm-safe-to-install)).

ما زال هناك خطأ أو نقص؟ ابدأ نقاشًا في [GitHub Discussions](https://github.com/adramelech/MyXterm/discussions) أو [افتح Issue](https://github.com/adramelech/MyXterm/issues). نرد عادةً خلال ساعات، وفي أبعد الحالات خلال بضعة أيام.
