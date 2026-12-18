---
title: MyXterm 0.1.0-rc.2: وسوم بيئات خاصة بك وتغيير كلمات المرور
slug: release-candidate-2
publish: 2026-12-04
kind: announcement
summary: يضيف RC2 وسوم بيئات مخصصة، وخياري Change وForget لكلمات المرور المخزّنة، وحماية لصق أشد في PROD، وإصلاحات لـ RDP. موقّع وموثّق على macOS.
source: 83979e32926c
---

نُشرت [MyXterm v0.1.0-rc.2](https://github.com/adramelech/MyXterm/releases/tag/v0.1.0-rc.2) على GitHub في 4 ديسمبر 2026، قبل RC3 بثوانٍ قليلة. وهي RC1 ([الخبر](/news/release-candidate-1)) مضافًا إليها كل ما دُمج في 3 ديسمبر، ويصفه منشورنا [منذ RC1](/news/since-rc1-labels-and-password-changes) بالتفصيل. ما زالت إصدارًا تجريبيًا: لا يوجد إصدار مستقر بعد. إذا كنت تثبّت اليوم، فاختر [RC3](/news/release-candidate-3) الذي يصلح المشكلات المعروفة أدناه.

## التنزيل والتحقق

تضم [صفحة الإصدار](https://github.com/adramelech/MyXterm/releases/tag/v0.1.0-rc.2) ملفي `.dmg` و`.zip` لأجهزة Mac بمعالج Apple silicon، وملفي `.msi` و`.zip` محمول لنظام Windows x64، وملفات `.deb` و`.rpm` وAppImage و`.tar.gz` لنظام Linux x64. تطبيق Mac موقّع بمعرّف المطوّر (Developer ID) الخاص بنا وموثّق من Apple. أما ملفات Windows وLinux فغير موقّعة رقميًا بعد، لذا يعرض Windows SmartScreen تحذيرًا قبل أول تشغيل. تحقق من كل ملف بمقارنته مع `SHA256SUMS`، مثلًا بالأمر `shasum -a 256 -c SHA256SUMS --ignore-missing`؛ [كيف تتحقق من ملف منزَّل](/articles/is-myxterm-safe-to-install).

## ما أُضيف

### وسوم بيئات خاصة بك

تسمّي الفرق بيئاتها بطرق مختلفة: DEV وQA وUAT واسم عميل. يقبل **Settings → Hosts → Environment labels** الآن وسومك الخاصة، لكل منها لون ومفتاح **production-like**. ينال الوسم الشبيه بالإنتاج كل ضمانات PROD: حماية اللصق، وعدم إعادة الاتصال تلقائيًا، وشريط PROD، فتُحمى شبكة العميل الحية كما يُحمى إنتاجك ([#105](https://github.com/adramelech/MyXterm/pull/105)). تجد طريقة عمل وسم PROD في [نموذج الأمان](/docs/security).

### Change وForget لكلمة مرور مخزّنة

كلمات المرور تتغير دوريًا. يحدّث **Change password…** و**Forget password** في محرر الجلسة كلمة المرور في سلسلة مفاتيح النظام أو يزيلانها دون حذف الجلسة ([#101](https://github.com/adramelech/MyXterm/pull/101)).

### Option as Meta وAlt as Meta

للتنقل بين الكلمات في Emacs والصدفة: مفتاح Option الأيسر أو الأيمن أو كلاهما على macOS، ومفتاح Alt على Windows وLinux؛ معطّل افتراضيًا ([#106](https://github.com/adramelech/MyXterm/pull/106)).

## الإصلاحات

- **حماية اللصق في PROD:** كان أمر واحد ينتهي بفاصل سطر ينفَّذ فورًا على PROD. الآن يسأل أي لصق يحتوي على فاصل سطر أولًا ([#102](https://github.com/adramelech/MyXterm/pull/102)).
- يعمل خيار **Remember this password** بعد خطأ في الكتابة ([#101](https://github.com/adramelech/MyXterm/pull/101)).
- **RDP:** لا سطح مكتب أسود بعد تغيير الحجم ([#97](https://github.com/adramelech/MyXterm/pull/97))، وتصل ملفات الحافظة الكبيرة مع عرض التقدم ([#103](https://github.com/adramelech/MyXterm/pull/103))، وتعمل أسماء المستخدمين التي تحتوي على مسافات ([#117](https://github.com/adramelech/MyXterm/pull/117)).
- يصل **Shift+F10** إلى برنامج الطرفية ([#106](https://github.com/adramelech/MyXterm/pull/106)).

## التحسينات

- يسأل **Cmd-click** على عنوان ويب عادي قبل فتحه؛ ويفتح **Enter** المضيف الوحيد المتبقي في التصفية، ما لم يكن PROD؛ وأُضيف **Move Tab Left** و**Right** في قائمة Window على macOS ([#106](https://github.com/adramelech/MyXterm/pull/106)).
- تعرض نافذة About الأيقونة الجديدة ([#110](https://github.com/adramelech/MyXterm/pull/110)).

## مشكلات معروفة، أُصلحت في RC3

- كان إغلاق علامة تبويب صدفة محلية قد يتجاوز السؤال أثناء تشغيل برنامج في بعض أنواع الصدفة ([#122](https://github.com/adramelech/MyXterm/pull/122)).
- في PROD، كانت ضغطة واحدة على Reconnect تعيد الاتصال بعد انقطاعه ([#124](https://github.com/adramelech/MyXterm/pull/124)).
- في جلسة جديدة، كان Tab يتخطى حقلي اسم المستخدم والمنفذ ([#128](https://github.com/adramelech/MyXterm/pull/128)).

## لم يُختبر بعد

- اختُبر RC1 وRC2 يدويًا على macOS؛ وكشفت هاتان الجولتان عن المشكلات أعلاه. أما على Windows فيثبّت CI الملفات ويشغّلها؛ ولم يختبر أحد RC2 يدويًا هناك.
- حزم Linux الخاصة بـ RC2 يدويًا على سطح مكتب.
- ملفات حافظة RDP الكبيرة مقابل خادم Windows.
- إشعار التحديث من RC1 إلى RC2.

لديك أسئلة أو مشكلات؟ أخبرنا في [GitHub Discussions](https://github.com/adramelech/MyXterm/discussions).
