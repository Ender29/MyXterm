---
title: "عميل SSH مجاني لنظام Windows: MyXterm 0.1.0"
slug: windows-what-works
publish: 2026-12-08
kind: announcement
summary: MyXterm 0.1.0، عميل SSH مجاني مع SFTP لنظامي Windows 10 و11: حزمة MSI أو zip أو Scoop، وعلامات تبويب PowerShell وWSL، وRDP، وما لم يُختبر بعد.
image: assets/os/windows-hosts-dark.png
image_alt: صفحة Hosts على Windows 11 مع جلسات محفوظة موسومة بـ PROD وSTG وLAB، بالمظهر الداكن.
image_caption: Windows 11، 6 ديسمبر 2026. مضيفات تجريبية على عناوين مخصصة للتوثيق.
source: c871430e8463
---

MyXterm 0.1.0 عميل SSH مجاني ومفتوح المصدر مع مستعرض SFTP لنظامي Windows 10 و11 على أجهزة x64. هذا المنشور هو النسخة المختصرة: ما يعمل، وكيف تثبّته، وما لم نختبره بعد. التفاصيل كلها، من علامات تبويب WSL إلى منافذ COM، في الدليل الجديد [MyXterm على Windows](/articles/myxterm-on-windows).

## التثبيت

- **المثبّت:** يثبّت ملف `.msi` لكل المستخدمين في `C:\Program Files\MyXterm` ويحدّث في مكانه. للتثبيت الصامت: `msiexec /i <file>.msi /qn`.
- **المحمول:** لا يحتاج ملف `.zip` إلى مثبّت ولا إلى صلاحيات المسؤول. تبقى الجلسات والإعدادات والمضيفات الموثوقة في مجلد `data` بجوار `myxterm.exe`، فيعمل أيضًا من ذاكرة USB.
- **Scoop:** `scoop bucket add myxterm https://github.com/adramelech/scoop-bucket`، ثم `scoop install myxterm/myxterm`.
- **Microsoft Store:** قُدّم في 4 ديسمبر وما زال في مرحلة الاعتماد.

ملفات Windows غير موقّعة رقميًا بعد، لذا يعرض SmartScreen الرسالة “Windows protected your PC”. تحقق من الملف بمقارنته بالملف `SHA256SUMS`، ثم اختر **مزيد من المعلومات** (More info) و**تشغيل على أي حال** (Run anyway). كل الملفات في [صفحة التنزيل](/download-windows).

## ما يعمل

- **علامات التبويب المحلية:** PowerShell 7 أو Windows PowerShell افتراضيًا؛ وcmd وGit Bash وMSYS2 وCygwin وكل توزيعة WSL في منتقي الصدفة.
- **SSH:** المحرك المدمج افتراضيًا، لأن عميل OpenSSH في Windows لا يستطيع مشاركة اتصال واحد بين الأجزاء؛ ويمكن اختيار OpenSSH الخاص بالنظام لكل جلسة. تُفحص مفاتيح المضيفات عند أول اتصال وتُحفظ في ملف `known_hosts` نفسه الذي يستخدمه OpenSSH.
- **الملفات وCommander:** SFTP بجوار الطرفية على الاتصال نفسه، ونسخ بلوحتين بين الحاسوب والخادم.
- **سطح المكتب البعيد** في علامة تبويب (ما زال تجريبيًا)، أو في اتصال سطح المكتب البعيد (Remote Desktop Connection) إن فضّلت ذلك. ويُفتح VNC في عارض VNC لديك؛ وعلامة تبويب VNC مدمجة في [خارطة الطريق](/roadmap). ووحدات التحكم التسلسلية على منافذ COM.
- **كلمات المرور** في مدير بيانات الاعتماد في Windows، لا في ملف أبدًا.
- **الاختصارات** بـ Ctrl+Shift، كما في Windows Terminal. وتعمل أحرف AltGr مثل @ و{ في الطرفيات.

اختُبر كل إصدار منذ 0.1.0-rc.1 يدويًا على Windows 11 وWindows Server 2022 قبل نشره، بما في ذلك SSH وSFTP وسطح المكتب البعيد. وفي النسخة المرشحة 5 شمل ذلك المثبّت وعلامتي تبويب PowerShell وcmd والتقسيم وSSH بمفتاح وSFTP وتمرير منفذ ووكيل SOCKS. هذه اللقطات من Windows 11 في 6 ديسمبر، مع SSH إلى الحاسوب نفسه:

![جزآن PowerShell في علامة تبويب واحدة، كل منهما موسوم بـ LOCAL](/assets/os/windows-terminal-split-dark.png)
![بطاقة مفتاح مضيف جديد مع بصمة SHA256 والأزرار Trust and save وTrust once وCancel](/assets/os/windows-hostkey-dark.png)
![طرفية SSH مع لوحة Files (SFTP) بجوارها](/assets/os/windows-files-dark.png)
![Commander: هذا الحاسوب والخادم جنبًا إلى جنب، مع نسخ موثّق](/assets/os/windows-commander-dark.png)
![إغلاق علامة تبويب PROD يسأل أولًا](/assets/os/windows-prod-strip-dark.png)

## القيود المعروفة

- لا توقيع رقمي بعد، ولا بنية ARM64.
- لم يُختبر يدويًا على Windows بعد: المنفذ التسلسلي بمحوّل حقيقي، وتمرير X11، وتحجيم العرض 125 % و150 %، والتحديث من داخل التطبيق.
- تتبع الاختصارات التي تضم Shift ومفتاح علامة ترقيم تخطيط US: ففي تخطيط ألماني لا يفتح Ctrl+Shift+, الإعدادات.

## أخبرنا

وجدت مشكلة، أو شيئًا يعمل بشكل مختلف على حاسوبك؟ ابدأ [نقاشًا في GitHub](https://github.com/adramelech/MyXterm/discussions) أو افتح [Issue](https://github.com/adramelech/MyXterm/issues). تصدر معظم الإصلاحات خلال ساعات إلى أيام.
