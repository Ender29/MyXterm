---
title: ثبّت MyXterm على Windows باستخدام Scoop
slug: windows-scoop-install
publish: 2026-12-04
kind: announcement
summary: لدى MyXterm مستودع (bucket) خاص به في Scoop: أمران يثبّتان النسخة المرشحة على Windows، ويُتحقق من التنزيل، وتبقى بياناتك عند التحديثات.
source: e53cd93dee50
---

منذ 4 ديسمبر 2026 أصبح لدى MyXterm مستودع (bucket) خاص به في [Scoop](https://scoop.sh/)، هو [adramelech/scoop-bucket](https://github.com/adramelech/scoop-bucket). إذا كنت تستخدم Scoop على Windows، فإن أمرين في PowerShell يثبّتان النسخة المرشحة الحالية:

```
scoop bucket add myxterm https://github.com/adramelech/scoop-bucket
scoop install myxterm/myxterm-rc
```

## ما أُضيف

- **الحزمة `myxterm-rc`.** هي ملف `.zip` المحمول من [GitHub Releases](https://github.com/adramelech/MyXterm/releases)، يفكّ Scoop ضغطه، مع اختصار في قائمة Start. لا حاجة إلى صلاحيات المسؤول. النسخ المرشحة غير موقّعة رقميًا بعد.
- **تنزيل يُتحقق منه.** يقارن Scoop الملف بقيمة SHA-256 المنشورة مع الإصدار ويرفضه إذا اختلفا.
- **بيانات تبقى عند التحديثات.** الإعدادات والجلسات والسجلات ومضيفات SSH الموثوقة موجودة في مجلد الحفظ الدائم الخاص بـ Scoop، `~\scoop\persist\myxterm-rc\data`، فتبقى عبر التحديثات وإعادات التثبيت. ويزيلها أيضًا الأمر `scoop uninstall --purge myxterm-rc`. أما كلمات المرور المحفوظة فهي في مدير بيانات الاعتماد في Windows (Credential Manager)، كما كانت دائمًا.
- **إصدارات جديدة تلقائيًا.** يفحص المستودع GitHub Releases كل أربع ساعات ويلتقط نسخة مرشحة جديدة دون أن يلمسه أحد.
- **MyXterm يعرف أنه جاء من Scoop.** ابتداءً من النسخة المرشحة التالية، لن تستبدل النسخة المثبّتة بهذه الطريقة ملفاتها بنفسها عندما يجد فحص التحديث إصدارًا جديدًا. تعرض صفحة Updates الأمر بدلًا من ذلك: `scoop update myxterm-rc`. وهذا يُبقي الإصدار المسجّل لدى Scoop صحيحًا. وإلى ذلك الحين، في 0.1.0-rc.5، حدّث بهذا الأمر لا من داخل التطبيق.

التفاصيل في [صفحة تنزيل Windows](/download-windows) وفي [أين يحتفظ MyXterm ببياناتك](https://github.com/adramelech/MyXterm/blob/main/docs/user/DATA_LOCATIONS.md).

## الإصلاحات

لا شيء في هذا المنشور.

## لم يُختبر

- ينجح التثبيت على مشغّل `windows-latest` في GitHub Actions، ضمن [فحوص](https://github.com/adramelech/scoop-bucket/actions) المستودع نفسه. لم يجرّبه أحد يدويًا بعد على سطح مكتب Windows 10 أو 11.
- طريقة تعرّف MyXterm على تثبيت Scoop مغطاة باختبارات آلية لبنية المجلدات، ولم تُجرَّب بعد داخل تثبيت Scoop حقيقي.

إذا جرّبته، فأخبرنا كيف جرى في [GitHub Discussions](https://github.com/adramelech/MyXterm/discussions).
