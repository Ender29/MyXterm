---
title: صدور النسخة المرشحة الأولى من MyXterm 0.1.0
slug: release-candidate-1
publish: 2026-12-03
kind: announcement
summary: النسخة المرشحة الأولى v0.1.0-rc.1: تطبيق Mac موقّع رقميًا وموثّق من Apple، وحزم لنظامي Windows وLinux، وكل ما أُضيف منذ 1 ديسمبر.
source: c9dbda3c0002
---

نُشرت [MyXterm v0.1.0-rc.1](https://github.com/adramelech/MyXterm/releases/tag/v0.1.0-rc.1) على GitHub في 3 ديسمبر 2026. النسخة المرشحة للإصدار (RC) هي بنية سنطلقها بوصفها 0.1.0 إذا لم يكشف الاختبار عن مشكلات جدية. وهي ما زالت إصدارًا تجريبيًا: لا يوجد إصدار مستقر بعد.

## التنزيلات

| النظام | الملفات |
|---|---|
| macOS (Apple silicon) | `.dmg` أو `.zip` أو `brew install --cask adramelech/tap/myxterm@rc` |
| Windows (x64) | `.msi` أو `.zip` محمول |
| Linux (x64) | `.deb` أو `.rpm` أو AppImage أو `.tar.gz` |

تطبيق Mac موقّع بمعرّف المطوّر (Developer ID) الخاص بنا وموثّق من Apple ([الخبر](/news/mac-signed-and-notarized)). أما ملفات Windows وLinux فغير موقّعة رقميًا بعد، لذا يعرض Windows SmartScreen تحذيرًا: انقر **مزيد من المعلومات** (More info)، ثم **تشغيل على أي حال** (Run anyway). تحقق من كل ملف بمقارنته مع `SHA256SUMS`. يتضمن الإصدار أيضًا حزمة Microsoft Store (`.msix`) لطلب النشر في المتجر؛ وMyXterm غير متوفر في المتجر حتى الآن. تنتقل الجلسات المحفوظة والإعدادات وإدخالات سلسلة المفاتيح من النسخ المعاينة السابقة.

## ما أُضيف منذ منشوراتنا السابقة

- **Workspaces:** احفظ علامات التبويب والأجزاء المقسّمة والعناوين باسم، ثم افتحها مجددًا كعلامات تبويب باردة لا تتصل إلا عند طلبك. اختياريًا: استعادة آخر جلسة عند البدء، وفتح مجلد كامل أو مجموعة محددة دفعة واحدة ([#70](https://github.com/adramelech/MyXterm/pull/70)).
- **RDP في علامة تبويب:** مدمج افتراضيًا، فلا يحتاج Mac إلى أي تطبيق من Microsoft ([#93](https://github.com/adramelech/MyXterm/pull/93))؛ ودعم الخوادم التي لا تستخدم NLA مثل xrdp، ودعم مسار الرسوميات في GNOME ([#28](https://github.com/adramelech/MyXterm/pull/28))؛ ونسخ النصوص والملفات ولصقها ([#74](https://github.com/adramelech/MyXterm/pull/74)).
- **النسخ عند التحديد** واللصق بزر الفأرة، وكلاهما معطّل افتراضيًا ([#95](https://github.com/adramelech/MyXterm/pull/95)).
- **تقارير الأعطال** التي تبقى على حاسوبك، مع تنبيه عند التشغيل التالي. لا يُرسل شيء إلى أي جهة ([#83](https://github.com/adramelech/MyXterm/pull/83)).
- **إشعارات التحديث الموقّعة:** مفاتيح توقيع التحديثات مدمجة في التطبيق، وبيانات التحديث الخاصة بـ RC1 موقّعة، ولذلك يمكن إعلام RC1 بالإصدار التالي ([#94](https://github.com/adramelech/MyXterm/pull/94)).
- أيقونة **Trail** في Dock وFinder وقائمة Start ومشغّلات Linux ([#96](https://github.com/adramelech/MyXterm/pull/96)، [#108](https://github.com/adramelech/MyXterm/pull/108)).
- **خلف الكواليس:** نموذج تهديدات يشمل التطبيق بأكمله ([#92](https://github.com/adramelech/MyXterm/pull/92))، واختبار fuzzing لمحلّلي الطرفية وZMODEM في كل تشغيل لـ CI، وقد كشف عن خلل واحد في أسماء الملفات ([#85](https://github.com/adramelech/MyXterm/pull/85)، [#91](https://github.com/adramelech/MyXterm/pull/91)).

## الإصلاحات

- **التحكم في تدفق SSH.** كان المحرك المدمج يغلق القناة عندما يتجاوز خادم سريع علامة تبويب مشغولة. الآن ينتظر الخادم بدلًا من ذلك ([#80](https://github.com/adramelech/MyXterm/pull/80)). ولم يعد فحص عبارة المرور يعطّل علامات التبويب الأخرى ([#75](https://github.com/adramelech/MyXterm/pull/75)).
- **تنجو الملفات المحفوظة من انهيار يحدث في منتصف الحفظ**، ويُحتفظ بملف الإعدادات التالف جانبًا بدل فقدانه ([#73](https://github.com/adramelech/MyXterm/pull/73)).
- كان حفظ بيانات اعتماد قد يجمّد النافذة على macOS ([#99](https://github.com/adramelech/MyXterm/pull/99)).
- يمكن استخدام مربعات حوار PROD بالكامل من لوحة المفاتيح ([#104](https://github.com/adramelech/MyXterm/pull/104)).
- كانت الحزم المحمولة لنظام Linux تنهار عند البدء ([#107](https://github.com/adramelech/MyXterm/pull/107)).
- تفتح جلستا RDP إلى المضيف نفسه على منفذين مختلفين الآن في علامتي تبويب منفصلتين ([#100](https://github.com/adramelech/MyXterm/pull/100)).

## المشكلات المعروفة في RC1

أُضيفت بعد RC1 الوسوم المخصصة للبيئات، وتغيير كلمة مرور مخزّنة أو نسيانها، وإصلاحات حماية اللصق في PROD، وتغيير حجم RDP، وملفات الحافظة الكبيرة في RDP، وأسماء مستخدمي RDP التي تحتوي على مسافات. وهي موجودة في أحدث النسخ المعاينة وستكون في RC2. تجدها في [المنشور التالي](/news/since-rc1-labels-and-password-changes).

## لم يُختبر بعد

- ملفات RC1 على Windows وLinux يدويًا: حتى الآن يثبّتها CI ويشغّلها، أما الاختبار اليدوي فأُجري على البنية التي سبقت RC1.
- أمر `brew install` على جهاز Mac نظيف.
- إشعار التحديث من RC1 إلى إصدار أحدث: يتطلب RC2.

وجدت مشكلة؟ أخبرنا في [GitHub Discussions](https://github.com/adramelech/MyXterm/discussions).
