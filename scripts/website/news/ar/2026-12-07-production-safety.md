---
title: سلامة الإنتاج: معرفة المضيف الذي تعمل عليه
slug: production-safety
publish: 2026-12-07
summary: كيف يميّز MyXterm بيئة الإنتاج: شرائط هوية على كل جزء، وكلمة PROD مكتوبة، وتلميحات “Connect to PROD”، وتأكيدات لا يكفي لتجاوزها ضغط Enter وحده.
image: assets/crops/hosts-detail.png
image_alt: صفحة Hosts في MyXterm: جلسات محفوظة على شكل بطاقات، لكل منها مستخدمها وعنوانها ووسم PROD أو STG.
image_full: assets/shots1120/hosts-dark.png
image_caption: بطاقات مضيفات موسومة بـ PROD وSTG. بيانات تجريبية مصطنعة.
source: 877ee61b6e49
---

معظم حوادث الطرفية ليست غريبة. شخص يكتب الأمر الصحيح في النافذة الخطأ. يعامل MyXterm سؤال “أي مضيف هذا، وهل هو بيئة إنتاج؟” على أنه سؤال يجب أن تجيب عنه الواجهة في كل مكان، دون الاعتماد على اللون وحده. وصل معظم ما يلي في 27 و28 نوفمبر 2026.

## شريط الهوية

لكل جزء طرفية شريط هوية لا يمكن إخفاؤه. منذ 28 نوفمبر يبدأ بلوحة بيئة ممتلئة (PROD أو STG أو LAB أو وسمك الخاص) وشريطها الملوّن، يتبعها المضيف والقفزات ([c281596](https://github.com/adramelech/MyXterm/commit/c281596)). ومنذ 3 ديسمبر يمكنك تعريف وسومك الخاصة بلون، ويحصل الوسم المعلَّم بأنه شبيه بالإنتاج على كل ضمانات PROD ([#105](https://github.com/adramelech/MyXterm/pull/105)). في علامة التبويب المقسّمة يكون لكل جزء شريطه. وتعرض علامة التبويب نفسها أشد البيئات خطورة بين أجزائها، فتُقرأ علامة التبويب التي فيها جزء إنتاج واحد على أنها إنتاج.

تحتفظ جلسات Telnet بلوحة تحذير تقول إنها غير مشفّرة.

## التحديد ليس اتصالًا

- في صفحة Hosts تحدد النقرة الواحدة بطاقةً، ويتصل النقر المزدوج أو Enter ([8b14f13](https://github.com/adramelech/MyXterm/commit/8b14f13)).
- يضع تحديد مضيف إنتاج هويته في شريط الحالة مع التلميح **↩ Connect to PROD** بالأحمر، بالكلمات ([8cda239](https://github.com/adramelech/MyXterm/commit/8cda239)).
- تحدد لوحة الأوامر مسبقًا مضيفًا محفوظًا فقط عندما يبقي مرشّحك مضيفًا واحدًا بالضبط، ولا تحدد أبدًا مضيف إنتاج. ويقول تذييلها “Connect to PROD” عندما يفعل Enter ذلك ([326babf](https://github.com/adramelech/MyXterm/commit/326babf)، [b5bf93a](https://github.com/adramelech/MyXterm/commit/b5bf93a)، [#106](https://github.com/adramelech/MyXterm/pull/106)).

## تأكيدات لا يتجاوزها Enter

في بيئة الإنتاج لا يكون لبطاقات التأكيد إجراء افتراضي على Enter، فلا يفعل Enter المنعكس شيئًا. يصل Tab إلى كل زر، ولا يضغط Enter إلا الزر الذي عليه التركيز ([#104](https://github.com/adramelech/MyXterm/pull/104)). وتحتاج معظم البطاقات أيضًا إلى ضغطة ثانية على الزر الخطر. وتشمل القاعدة:

- إغلاق علامات التبويب أو الأجزاء التي فيها جلسات حية ([258fce5](https://github.com/adramelech/MyXterm/commit/258fce5))؛
- الكتابة فوق الملفات وحذفها وتغيير الأذونات في لوحة Files ([7ffb76b](https://github.com/adramelech/MyXterm/commit/7ffb76b))؛
- النسخ والنقل والحذف في Commander ذي اللوحتين ([f6e63d2](https://github.com/adramelech/MyXterm/commit/f6e63d2))؛
- إعادة الاتصال بجزء إنتاج انقطع اتصاله: لا يفعل Enter شيئًا، ويجب ضغط R أو Reconnect مرتين ([bcb06b5](https://github.com/adramelech/MyXterm/commit/bcb06b5)، [#104](https://github.com/adramelech/MyXterm/pull/104)، [#124](https://github.com/adramelech/MyXterm/pull/124))؛
- الوثوق بمفتاح مضيف جديد في جلسة إنتاج ([fef3cb5](https://github.com/adramelech/MyXterm/commit/fef3cb5))؛
- فتح جلسة RDP أو VNC موسومة بـ PROD ([5c7f4b9](https://github.com/adramelech/MyXterm/commit/5c7f4b9))؛
- اللصق في جزء إنتاج: يسأل أي لصق فيه فاصل سطر أولًا، لأن فاصل السطر ينفّذ الأمر ([#102](https://github.com/adramelech/MyXterm/pull/102)).

وتستثني بعض الإجراءات الإنتاج افتراضيًا. فالإدخال المتعدد (الكتابة في كل أجزاء علامة التبويب دفعة واحدة) يتخطى أجزاء PROD حتى تضمّها بنقرة ثانية متعمدة ([cd56c0b](https://github.com/adramelech/MyXterm/commit/cd56c0b)). ولا تختار الأنفاق مضيفًا حاملًا نيابةً عنك أبدًا، ولا تبدأ تلقائيًا عبر مضيف PROD ([737b696](https://github.com/adramelech/MyXterm/commit/737b696)، [387de43](https://github.com/adramelech/MyXterm/commit/387de43)). وأمر “Open all” على مجلد يسأل أولًا عندما يضم المجلد جلسة إنتاج ([4b07f1b](https://github.com/adramelech/MyXterm/commit/4b07f1b)).

وبعض تعديلات جلسة الإنتاج تعرض التغييرات بدقة وتحتاج إلى حفظ ثانٍ: تغيير مكان الاتصال (المضيف أو المستخدم أو المنفذ أو المضيف الوسيط أو المفتاح أو بيانات الاعتماد)، أو تفعيل تمرير الوكيل (agent forwarding)، أو خفض بيئتها ([b4ff64b](https://github.com/adramelech/MyXterm/commit/b4ff64b)).

## أين كُتب ذلك

تأتي القواعد من قسم سلامة الإنتاج في مواصفة الواجهة ([UI_SPEC.md](https://github.com/adramelech/MyXterm/blob/main/docs/design/UI_SPEC.md))، وعلى كل ميزة أن تتبعه. حتى 28 نوفمبر 2026 لا يوجد ملف سياسة بعد يمكنه مثلًا فرض التسجيل على أجزاء الإنتاج. وهذا مخطَّط.
