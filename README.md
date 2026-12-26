# بدّل · Baddel

<div dir="rtl">

**اكتب باللغة التانية طول ما إنت ضاغط على الاختصار.** أول ما تسيب أي زر، بدّل بيرجّع لغة الكتابة الأصلية. مثلًا، لو بتكتب بالعربي وعايز تكتب اسم بالإنجليزي، اضغط على الاختصار واكتب الاسم وسيبه وكمّل بالعربي.

</div>

**Hold a shortcut to type in your other language.** Release it to return to your original keyboard layout. Baddel is a portable Windows utility written in Rust using Win32.

[**تحميل البرنامج · Download Baddel.exe**](https://github.com/ABDELRHMAN-MOHAMED2/Baddel/releases/download/v2.2/Baddel.exe) · [ZIP + guide](https://github.com/ABDELRHMAN-MOHAMED2/Baddel/releases/download/v2.2/Baddel-Windows-v2.2.zip) · [Release notes & checksums](https://github.com/ABDELRHMAN-MOHAMED2/Baddel/releases/tag/v2.2)

Windows 10 / 11 · x64 · 454 KiB · v2.2

<p align="center">
  <img src="docs/arabic.png" alt="واجهة بدّل بالعربي مع اختيار Ctrl وCaps Lock" width="47%">
  <img src="docs/english.png" alt="Baddel settings in English" width="47%">
</p>

<div dir="rtl">

## طريقة الاستخدام

1. نزّل <code>Baddel.exe</code> وافتحه مباشرة. لو عندك نسخة قديمة شغّالة، اختار «خروج» من الأيقونة جنب الساعة الأول.
2. اختار لغتين من اللي مثبتين على ويندوز. جرّب الكتابة في خانة التجربة.
3. اضغط باستمرار على <bdi>Ctrl + Alt</bdi> الشمال واكتب باللغة التانية. سيب أي زر عشان ترجع للغتك.
4. اقفل النافذة عشان تفضل الأداة شغّالة في الخلفية. من الأيقونة جنب الساعة تقدر توقفها مؤقتًا أو تخرج منها.

ممكن تختار <bdi>Ctrl + Caps Lock</bdi> بالـ <bdi>Ctrl</bdi> اليمين أو الشمال وبأي ترتيب. في الوضع ده، لو ضغطت <bdi>Caps Lock</bdi> لوحده بيتفعّل لما تسيبه. الاختيار التالت هو <bdi>Alt</bdi> اليمين لوحده، فتجنّبه لو بتستخدم <bdi>AltGr</bdi>.

### تشغيل مع ويندوز

حطّ ملف <code>Baddel.exe</code> في مكان ثابت، وبعدها فعّل **تشغيل مع ويندوز** من نافذة بدّل أو من قائمة الأيقونة جنب الساعة. عند تسجيل الدخول هتلاقي الأيقونة جنب الساعة من غير ما تفتح نافذة الإعدادات. لو فتحت الملف بنفسك هتظهر نفس النسخة الشغّالة.

الخيار مقفول افتراضيًا. لو وقفت بدّل من إعدادات ويندوز، رجّع تفعيله من **الإعدادات ← التطبيقات ← بدء التشغيل**. قبل حذف البرنامج اقفل الخيار، ولو نقلت الملف فعّله من مكانه الجديد.

البرنامج مش موقّع رقميًا، فممكن ويندوز يعرض تنبيه. بدّل بيحفظ الإعدادات على جهازك بس. مبيسجّلش اللي بتكتبه ومبيتصلش بالإنترنت.

</div>

## Getting started

1. Quit any earlier copy from the system tray, then run `Baddel.exe`. No installation is required. Windows may show a warning because the executable is unsigned.
2. Pick two keyboard layouts already installed in Windows and choose a shortcut.
3. Try typing in the test field while holding the shortcut. Release either key to restore the original layout.
4. Close the window to keep Baddel in the tray. Use the tray icon to reopen, pause or quit.

| Shortcut | Behaviour |
| --- | --- |
| Left Ctrl + Left Alt | Default. Choose another shortcut if these keys conflict with your apps. |
| Ctrl + Caps Lock | Either Ctrl key, in either order. Caps Lock alone toggles on release. |
| Right Alt | Hold one key. Avoid this mode if you need AltGr. |

If you start from a layout outside the selected pair, Baddel temporarily uses the first layout. Some games, elevated windows and applications that control their own input language may ignore the switch.

## Start with Windows

Keep `Baddel.exe` in a permanent folder, then turn on **Start with Windows** in the window or tray menu. This option is off by default. At sign-in Baddel starts quietly in the system tray. Opening the executable manually brings up the existing window.

The switch registers this copy for your Windows account. If you disabled Baddel separately in **Settings → Apps → Startup**, re-enable it there. Turn off the switch before deleting the app. If you move it, enable the switch from the new location.

## Privacy and source

Baddel uses a Windows keyboard hook to detect the shortcut. It does not log typing or send network requests. It saves the interface language, shortcut and two layout IDs in `%LOCALAPPDATA%\Baddel\preferences.txt`.

See [BUILDING.md](BUILDING.md) for the Rust build, tests and memory measurement procedure. To [report an issue](https://github.com/ABDELRHMAN-MOHAMED2/Baddel/issues), include your Windows version, the two layouts, the shortcut and the affected app.
