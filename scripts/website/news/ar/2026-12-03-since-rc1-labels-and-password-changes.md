---
title: منذ RC1: وسوم بيئات خاصة بك، وتغيير كلمات المرور، وإصلاحات إضافية
slug: since-rc1-labels-and-password-changes
publish: 2026-12-03
kind: announcement
summary: وسوم بيئات مخصصة، وخياران Change وForget لكلمات المرور المخزّنة، وحماية لصق أشد في PROD، وإصلاحات لـ RDP. متوفرة الآن في النسخ المعاينة، وستكون في RC2.
source: e790c9a5a601
---

دُمج كل ما يلي في الفرع الرئيسي في 3 ديسمبر 2026، بعد بناء [RC1](/news/release-candidate-1). وهو موجود في أحدث بنية معاينة، [preview-1843de1](https://github.com/adramelech/MyXterm/releases/tag/preview-1843de1)، وسيكون في RC2. RC2 قيد التحضير ولم يصدر بعد. طُلب عنصران منها في [GitHub Discussions](https://github.com/adramelech/MyXterm/discussions)؛ شكرًا لكم.

## ما أُضيف

- **وسوم بيئات خاصة بك** ([#105](https://github.com/adramelech/MyXterm/pull/105)، بناءً على طلب في [#86](https://github.com/adramelech/MyXterm/discussions/86)). يتيح **Settings → Hosts → Environment labels** إضافة وسوم مثل DEV أو QA أو اسم عميل، لكل منها لون ومفتاح **production-like**. ينال الوسم الشبيه بالإنتاج كل ضمانات PROD: حماية اللصق، وعدم إعادة الاتصال تلقائيًا، وشريط PROD. أما PROD نفسه فيبقى مدمجًا. وإذا تعذّرت قراءة ملف الوسوم، يُعامل كل وسم مخصص على أنه شبيه بالإنتاج إلى أن تتاح قراءته، ويُعرض إشعار بذلك.
- **تغيير كلمة مرور مخزّنة أو نسيانها** ([#101](https://github.com/adramelech/MyXterm/pull/101)، بناءً على طلب في [#87](https://github.com/adramelech/MyXterm/discussions/87)). في محرر الجلسة، ضمن **Sign in with**: يفتح **Change password…** حقلين مقنّعين، ويتطلب **Forget password** ضغطتين ويحذف كلمة المرور من سلسلة مفاتيح النظام. وتحمل أزرار نافذة Credentials التسمية نفسها.
- **Option as Meta** على macOS (مفتاح Option الأيسر أو الأيمن أو كلاهما) و**Alt as Meta** على Windows وLinux، وكلاهما معطّل افتراضيًا ([#106](https://github.com/adramelech/MyXterm/pull/106)).
- **Move Tab Left** و**Move Tab Right** في قائمة Window على macOS ([#106](https://github.com/adramelech/MyXterm/pull/106)).

## الإصلاحات

- **تذكّر كلمة المرور بعد خطأ في الكتابة.** إذا فعّلت هذا الخيار ثم كتبت كلمة مرور خاطئة ثم الصحيحة، لم يكن يُحفظ شيء. أصبح الخيار يبقى مفعّلًا عند المحاولة الثانية ([#101](https://github.com/adramelech/MyXterm/pull/101)).
- **حماية اللصق في PROD.** كان أمر واحد ينتهي بفاصل سطر يذهب مباشرة إلى جلسة PROD وينفَّذ هناك. الآن يسأل PROD قبل أي لصق يحتوي على فاصل سطر، أيًّا كان نوعه ([#102](https://github.com/adramelech/MyXterm/pull/102)).
- **RDP بعد تغيير الحجم.** كان سطح مكتب xrdp قد يبقى أسود بعد تغيير حجم علامة التبويب ([#97](https://github.com/adramelech/MyXterm/pull/97)).
- **الملفات الكبيرة عبر حافظة RDP.** كان ملف بحجم 16 MB لا يصل ولا يظهر أي خطأ. تصل الملفات الكبيرة الآن، وتعرض علامة التبويب التقدم، ويذكر أي فشل اسم الملف والسبب ([#103](https://github.com/adramelech/MyXterm/pull/103)).
- **أسماء مستخدمي RDP التي تحتوي على مسافات** أو أحرف غير لاتينية، مثل حساب Windows باسم “John Smith”، كانت تُرفض ([#117](https://github.com/adramelech/MyXterm/pull/117)).
- يصل **Shift+F10** الآن إلى برنامج الطرفية؛ ويسأل **Cmd-click** على عنوان ويب عادي قبل الفتح؛ وتصفية القائمة إلى مضيف محفوظ واحد تفتحه بالمفتاح **Enter**، ما لم يكن PROD؛ وإغلاق صدفة محلية خاملة لم يعد يطلب تأكيدًا ([#106](https://github.com/adramelech/MyXterm/pull/106)).
- تعرض نافذة About أيقونة Trail الجديدة ([#110](https://github.com/adramelech/MyXterm/pull/110)).

## لم يُختبر بعد

فُحصت هذه العناصر باختبارات آلية فقط، لا في التطبيق وهو قيد التشغيل:

- صفحة إعدادات الوسوم على الشاشة، في المظهر الداكن والفاتح والتباين العالي؛
- Change وForget، وتسلسل Remember بعد خطأ في الكتابة، على أي من محركَي SSH؛
- حماية اللصق في جلسة PROD حقيقية، وعلى Windows وLinux؛
- نسخ الملفات الكبيرة مقابل خادم Windows (أما إصلاح تغيير حجم xrdp فقد اختُبر مقابل xrdp حقيقي في CI)؛
- Option as Meta على لوحة مفاتيح حقيقية، وأسماء مستخدمي RDP التي تحتوي على مسافات في عميل Windows الأصلي وفي Remmina.

جرّبت النسخة المعاينة؟ أخبرنا بما يعمل وما لا يعمل في [GitHub Discussions](https://github.com/adramelech/MyXterm/discussions).
