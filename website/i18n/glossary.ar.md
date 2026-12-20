# Arabic glossary for myxterm.org/ar/

For translators and reviewers of website/i18n/ar.toml. The reader is a network engineer, sysadmin or SRE who knows the
English terms and uses many of them in Arabic. Write for them, not word for word: a Modern Standard Arabic (MSA)
technical writer's sentence, neutral and clear (no dialect), facts exactly as in the English source. The page is
right to left; the build wraps Latin runs in `<bdi dir="ltr">`, so do not insert direction marks.

## Register

- Modern Standard Arabic, formal but plain, in the style of Microsoft's Arabic documentation and Microsoft's Arabic
  style guide: second person is addressed with the neutral imperative (انقر، افتح، أدخل) or the impersonal passive;
  avoid long nominal chains; one idea per sentence.
- Where a Microsoft Arabic term exists (Windows UI: بيانات الاعتماد، سطح المكتب البعيد، جدار الحماية) it is used;
  for terminal and Linux terms the GNOME/KDE Arabic catalogs are followed (لسان is NOT used: Microsoft uses
  "علامة تبويب", which is the site's choice).
- Keep well-known English technical terms in Latin script where Arabic engineers do (SSH, SFTP, token, scrollback in
  code context); otherwise use the Arabic term in the table.

## Quotes and punctuation

- Quotes: “…” (CLDR `ar`), inner ‘…’, one style everywhere; guillemets are not used.
- Arabic comma `،`, semicolon `؛`, question mark `؟`. Colon and full stop as in English. Inside `<code>` nothing changes.
- Arrows in prose point in the reading direction (`←`); `›` in menu paths stays `›` (bidi-mirrored). Never change
  arrows inside `<kbd>`/`<code>`.

## Digits

Western digits 0-9 everywhere (README rule; CLDR default numbering system of `ar` is `latn`). Never use ٠-٩.
Dates: `{d}/{m}/{y}` short; long form "28 نوفمبر 2026". Months: يناير، فبراير، مارس، أبريل، مايو، يونيو، يوليو، أغسطس،
سبتمبر، أكتوبر، نوفمبر، ديسمبر (the form used by Microsoft and most Gulf/Levant/Egypt media).

## Never translated

- Product and company names: MyXterm, MobaXterm, Mobatek, PuTTY, SecureCRT, VanDyke, Termius, Royal TS / TSX, Remote Desktop
  Manager, Devolutions, Tabby, Xshell, NetSarang, OpenSSH, GitHub (Releases, Actions, Discussions), Homebrew, MacPorts,
  Remmina, FreeRDP, TigerVNC, RealVNC, TightVNC, UltraVNC, 1Password, Bitwarden, KeePassXC, GNOME Keyring, KWallet,
  Secret Service, Wine, Zed, GPUI, Rust, JetBrains Mono, Windows App, Windows, macOS, Linux.
- Protocols and standards: SSH, SFTP, FTP/FTPS, Telnet, RDP, VNC, mosh, SOCKS, X11, Wayland, Vulkan, Direct3D, D-Bus, OSC 7,
  MFA, keyboard-interactive, ProxyJump, ed25519, SHA-256, DCO, CI, GPU, CLI, TLS, PREVIEW, RC.
- Environment tags: PROD, STG, LAB.
- Everything in `<code>`, `<kbd>`, `<pre>`, `<samp>`: commands, paths, file names, keys (Ctrl, Shift, Alt), package names,
  feature IDs (APP-102), versions, hashes, URLs.
- Licence names: Apache-2.0, MIT.
- **The app's own UI labels** (the app is English-only; ar is not an app UI language): Hosts page, Sessions sidebar, Files
  dock, Commander, "Connect to PROD", menu commands such as File → Import MobaXterm Sessions, "Run on N hosts". Quote them
  exactly as the app shows them (the build isolates them as LTR) and name the place in Arabic around them:
  "صفحة Hosts"، "الشريط الجانبي Sessions"، "لوحة Files".
- Third-party UI labels (Windows, macOS, GNOME): give the Arabic label the reader sees on an Arabic system when sure,
  then the English in parentheses at the first mention: "مزيد من المعلومات" (More info), "تشغيل على أي حال" (Run anyway),
  "فتح على أي حال" (Open Anyway), "إعدادات النظام" (System Settings) › "الخصوصية والأمان" (Privacy & Security),
  "مدير بيانات الاعتماد" (Credential Manager), "سلسلة المفاتيح" (Keychain Access), "اتصال سطح المكتب البعيد"
  (Remote Desktop Connection), "مشاركة الشاشة" (Screen Sharing).

## Terms

| English | Arabic |
|---|---|
| SSH client | عميل SSH |
| SFTP client | عميل SFTP |
| connection manager | مدير الاتصالات (SSH connection manager: مدير اتصالات SSH) |
| SSH manager | مدير SSH |
| MobaXterm alternative | بديل لـ MobaXterm |
| free, open-source | مجاني ومفتوح المصدر |
| release candidate | نسخة مرشحة للإصدار (RC) |
| stable release | إصدار مستقر |
| release | إصدار |
| preview build | بنية معاينة (build) |
| unsigned | غير موقّع |
| code-signed | موقّع رقميًا |
| notarized (Apple) | موثّق من Apple (notarized) |
| build from source | البناء من الشيفرة المصدرية |
| source code | الشيفرة المصدرية |
| open source | مفتوح المصدر |
| session / saved session | جلسة / جلسة محفوظة |
| saved hosts | المضيفات المحفوظة |
| host | مضيف |
| server | خادم |
| client | عميل |
| terminal (emulator) | الطرفية / محاكي الطرفية |
| tab | علامة تبويب |
| tabbed terminals | طرفيات في علامات تبويب |
| pane / split panes | جزء / أجزاء مقسّمة |
| window | نافذة |
| jump host | مضيف وسيط (jump host) |
| hop chain | سلسلة القفزات |
| proxy | وكيل (بروكسي) |
| host key | مفتاح المضيف |
| fingerprint | البصمة |
| a changed host key is a hard stop | تغيّر مفتاح المضيف يوقف الاتصال فورًا |
| known hosts | المضيفات المعروفة |
| private key / public key | المفتاح الخاص / المفتاح العام |
| SSH key | مفتاح SSH |
| passphrase | عبارة المرور |
| password | كلمة المرور |
| username | اسم المستخدم |
| authentication | المصادقة |
| two-factor / MFA | المصادقة متعددة العوامل (MFA) |
| credentials | بيانات الاعتماد |
| secrets | الأسرار |
| vault (encrypted file) | خزنة مشفّرة |
| master password | كلمة المرور الرئيسية |
| keychain (generic) | سلسلة مفاتيح النظام |
| macOS Keychain | سلسلة مفاتيح macOS |
| Windows Credential Manager | مدير بيانات الاعتماد في Windows |
| encryption / encrypted | التشفير / مشفّر |
| tunnel / port forwarding | نفق / تمرير المنافذ |
| local / remote / dynamic forward | تمرير محلي / بعيد / ديناميكي |
| port | منفذ |
| serial console / serial port | وحدة تحكم تسلسلية / منفذ تسلسلي |
| baud rate | معدل الباود |
| remote desktop | سطح المكتب البعيد |
| RDP in a tab | RDP في علامة تبويب |
| file transfer | نقل الملفات |
| upload / download (verb, transfer) | رفع / تنزيل |
| download (the app from the site) | تنزيل |
| verified transfers | عمليات نقل موثّقة |
| file browser / Files panel | مستعرض الملفات / لوحة Files |
| folder / file | مجلد / ملف |
| clipboard | الحافظة |
| copy / paste | نسخ / لصق |
| paste guard | حماية اللصق |
| scrollback | سجل التمرير (scrollback) |
| command palette | لوحة الأوامر |
| command / command line | أمر / سطر الأوامر |
| shell | الصدفة (shell) |
| script | سكربت |
| run on many hosts | التشغيل على عدة مضيفات |
| identity strip | شريط الهوية |
| environment tag | وسم البيئة |
| production | بيئة الإنتاج |
| staging / lab | بيئة التجهيز / المختبر |
| wrong-host protection | الحماية من الاتصال بمضيف خاطئ |
| import / export | استيراد / تصدير |
| settings | الإعدادات |
| preferences | التفضيلات |
| theme (dark / light) | المظهر (داكن / فاتح) |
| keyboard shortcut | اختصار لوحة المفاتيح |
| search | بحث |
| log / logging | سجل / تسجيل السجلات |
| monitoring | المراقبة |
| plugin | مكوّن إضافي |
| update / auto-update | تحديث / تحديث تلقائي |
| offline mode | وضع عدم الاتصال |
| telemetry | القياس عن بُعد (telemetry) |
| account | حساب |
| paid edition | إصدار مدفوع |
| licence key | مفتاح الترخيص |
| licence | ترخيص |
| free forever | مجاني دائمًا |
| privacy | الخصوصية |
| security | الأمان |
| firewall | جدار الحماية |
| issue (GitHub) | Issue (مشكلة على GitHub) |
| pull request | طلب سحب (pull request) |
| release notes | ملاحظات الإصدار |
| changelog | سجل التغييرات |
| roadmap | خارطة الطريق |
| planned / partial / done (status) | مخطط / جزئي / منجز |
| bug | خلل |
| fix (noun) | إصلاح |
| performance | الأداء |
| latency | زمن الاستجابة |
| idle | الخمول |
| memory / CPU | الذاكرة / المعالج |
| network engineer | مهندس شبكات |
| sysadmin | مسؤول نظام |
| SRE | مهندس موثوقية المواقع (SRE) |
| router / switch | جهاز توجيه (راوتر) / مبدّل (سويتش) |
| legacy network gear | أجهزة الشبكات القديمة |
| demo mode | وضع العرض التجريبي |

## Phrases to avoid

- The English rules of website/README.md apply: no "free MobaXterm", "MobaXterm clone", "MobaXterm 2", "MobaXterm for
  Mac/Linux" as a description of MyXterm; allowed: "بديل لـ MobaXterm على macOS". No superlatives ("الأفضل"،
  "الأسرع"، "رقم 1") unless the English page makes the claim. Nothing about how the text was produced.
- Do not use لسان for tab; do not use الأرقام الهندية (٠-٩); no machine-translation calques ("حفظ الجلسات" for
  "saved sessions" is fine; "جلسات محفوظة" preferred).

## Sources opened

- Microsoft Learn Arabic pages (learn.microsoft.com/ar-sa/): OpenSSH for Windows overview, Remote Desktop clients, WSL; Windows
  UI terms from Microsoft's Arabic localisation (بيانات الاعتماد، سطح المكتب البعيد، جدار الحماية).
- GNOME Terminal ar.po, GNOME Nautilus ar.po, GNOME Control Center ar.po, GNOME Keyring ar.po, KDE Konsole ar.po, Remmina ar.po
  (terms such as طرفية، لسان، منفذ تسلسلي، المضيف، المنفذ، التشفير، الإعدادات، الخصوصية).
- Microsoft's Windows Terminal and VS Code do not ship Arabic, so no .resw/vscode-loc source exists.
