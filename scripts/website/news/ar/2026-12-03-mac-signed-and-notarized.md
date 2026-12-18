---
title: MyXterm لنظام Mac موقّع الآن وموثّق من Apple؛ وMicrosoft Store يأتي مع RC1
slug: mac-signed-and-notarized
publish: 2026-12-03
kind: announcement
summary: بنيات Mac موقّعة الآن بـ Developer ID وموثّقة من Apple، فيفتحها macOS دون تحذيرات. ويأتي Microsoft Store وHomebrew مع RC1.
source: 52271690d222
---

كان كل تنزيل لـ MyXterm على Mac غير موقّع حتى اليوم، وكان macOS يقول ذلك: "مطوّر غير معروف"، أو حتى "تالف". هذا يتغير الآن. كل ما يلي هو الحال في 3 ديسمبر 2026.

## الجديد

### التوقيع والتوثيق على macOS

بنيات Mac من الفرع الرئيسي موقّعة الآن بمعرّف Apple Developer ID الخاص بالمشروع، **Developer ID Application: Pavel Stegnii**، وموثّقة من Apple ([#98](https://github.com/adramelech/MyXterm/pull/98)). تحققنا من أولها، البنية 0bbbf8d، في سجل البناء: يبلغ `spctl` عن `source=Notarized Developer ID` للتطبيق وللملف .dmg معًا، وتذكرة التوثيق مثبّتة (stapled) في كليهما. ومعنى "مثبّتة" أن Mac يستطيع فحص التذكرة دون أن يسأل Apple أولًا.

وبالنسبة إليك، يعني ذلك أن النقر المزدوج يفتح MyXterm. في المرة الأولى يسأل macOS مرة واحدة هل تريد فتح تطبيق نُزِّل من الإنترنت، كما يفعل مع أي تطبيق من خارج App Store. لا حاجة إلى زيارة **Privacy & Security** لاختيار **Open Anyway**، ولا إلى أمر `xattr`. يبيّن مقالنا [هل تثبيت MyXterm آمن؟](/articles/is-myxterm-safe-to-install) كيف تتحقق من التوقيع بنفسك في Terminal.

أيقونة **Trail** الجديدة موجودة في التطبيق أيضًا: يعرضها Dock وFinder الآن ([#96](https://github.com/adramelech/MyXterm/pull/96)، [#108](https://github.com/adramelech/MyXterm/pull/108)). ولا تزال نافذة About تعرض البلاطة القديمة؛ وإصلاح ذلك قيد المراجعة.

### Homebrew، مع RC1

جاهز مستودع Homebrew (tap). بعد نشر v0.1.0-rc.1 سيثبّت هذا الأمر النسخ المرشحة للإصدار:

```
brew install --cask adramelech/tap/myxterm@rc
```

لا يعمل بعد: يحصل الـ tap على أول cask له مع RC1.

### Microsoft Store، مع RC1

أُعدّ حساب المطوّر واسم المتجر. أما المهمة التي تقدّم كل إصدار إلى المتجر من خط الإصدار فهي قيد المراجعة. تذهب النسخة الأولى إلى Microsoft مع RC1. تستغرق مراجعة Microsoft عادةً من يوم إلى ثلاثة أيام عمل. وبعد الموافقة ستكون صفحة المتجر apps.microsoft.com/detail/9P17PJMVCL8P. وهي غير متاحة بعد، وMyXterm ليس في المتجر اليوم.

لماذا يهم المتجر: توقّع Microsoft ما تسلّمه، فلا يُظهر التثبيت من المتجر تحذير SmartScreen. أما ملفا .msi و.zip على GitHub فلا يزالان غير موقّعين حاليًا، فقد يحذّر Windows منهما.

## ما أُصلح

- رسالتا "تالف" و"مطوّر غير معروف" على macOS، للبنيات من 0bbbf8d فصاعدًا.
- أيقونة Dock الفارغة على أحدث macOS ([#88](https://github.com/adramelech/MyXterm/discussions/88)).

## لم يُختبر بعد

- فُحص التوقيع في سجل البناء، ولم يُفحص بعد بتنزيل معاينة على Mac جديد وفتحها.
- بنيات Mac لمعالجات Apple silicon فقط. ولا توجد بنية لمعالجات Intel بعد.
- لا يمكن اختبار أمر Homebrew وصفحة المتجر إلا بعد وجود RC1.

يأتي كل تنزيل ومعه ملف `SHA256SUMS` كما كان، ويبقى MyXterm مجانيًا، بلا حساب وبلا قياس عن بُعد. لديك أسئلة أو تحذير لا تزال تراه؟ أخبرنا في [GitHub Discussions](https://github.com/adramelech/MyXterm/discussions).
