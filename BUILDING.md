# بدّل · Baddel 2.2 for Windows x64

## تشغيل البرنامج

افتح Baddel.exe على ويندوز 10 أو 11 بمعمارية x64. لو النسخة القديمة شغّالة، اختار «خروج» من قائمة السهمين جنب الساعة الأول. اختيار «إخفاء» بيسيب الاختصار شغّال في الخلفية. النسختين بيقروا نفس ملف الإعدادات.

اختار لغتين من اللي مثبتين على جهازك. خليك ضاغط على Ctrl وAlt الشمال واكتب، وسيب أي زر عشان ترجع للغة اللي بدأت بيها. لو بتحتاج الاختصار ده في برامج تانية، اختار Alt اليمين لوحده أو أي زر Ctrl مع Caps Lock بأي ترتيب. لو ضغطت Caps Lock لوحده، بيتفعّل لما تسيبه. تجنّب Alt اليمين لو بتعتمد على AltGr. التطبيقات اللي بتمنع تغيير اللغة، وبعض الألعاب والبرامج بصلاحيات مسؤول، ممكن ما تستجيبش.

## Build

The app is Rust with native Windows controls and GDI. The release executable uses standard Windows DLLs and has no external runtime installer or Rust crate downloads. The build targets x86_64-pc-windows-gnu. The tested compiler was rustc 1.101.0, with MinGW-w64 GCC 16.2.0 and windres on the build PATH. Use the GNU host toolchain, or a Rust installation with that target installed and an x64 MinGW-w64 linker.

1. Run Build.ps1 from PowerShell in this directory. It compiles the two embedded icons, version metadata and manifest, then builds build/Baddel.exe with rustc. The local link.specs keeps GCC from adding a second application manifest.
2. Use the -Verify switch to run the Rust unit tests and build the separate measurement target.
3. Run Page.ps1 to create build/index.html for the specific build. It includes the file size and SHA-256. Update the unsigned-release text if you later sign the file, then refresh the page.
4. Distribute only build/Baddel.exe and build/index.html. Check physical typing on the intended devices and applications before wider release. Binaries from separate builds may have different hashes.

## Design

- src/main.rs handles the tray, single-instance logic, commands and event-driven Windows message loop. Closing or minimizing the window hides it. Quit removes the hook.
- src/keyboard.rs handles only the active combination. It changes the input layout of the focused thread and restores the saved layout on release. A short timer follows focus only during a hold. If the original language was outside the selected pair, the first selected layout is temporary.
- src/draw.rs draws the right-to-left and left-to-right views with Windows GDI. The test field is a native edit control.
- src/settings.rs reads the original four-line preferences file in %LOCALAPPDATA%\Baddel\preferences.txt. The app does not save practice text or make network requests.
- src/startup.rs manages only the Baddel value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`. Enabling it registers the quoted executable path followed by `--startup`. The switch shows whether this copy is registered. Windows can separately disable the entry. The app never changes that Windows approval state.
- src/win.rs contains the x64 Windows API bindings and compile-time size checks.

## Startup checks

The normal launch shows the window. Run `Baddel.exe --startup` after quitting Baddel to test a tray launch without changing registration. A duplicate startup launch leaves the running window alone. Opening the app normally again brings it to the foreground.

For scripted setup, `--enable-startup` and `--disable-startup` change registration for the current user and exit with 0 on success or 1 on failure. Neither switch starts the keyboard utility. Use the exact copy you intend to run. A different registered Baddel path is replaced only on explicit enable. The disable command removes only the current copy's entry.

## Test methodology

The separate C# measurement controller is a development tool, outside the Rust app. It queries the specific child PID with GetProcessMemoryInfo and PROCESS_MEMORY_COUNTERS_EX2, so its own memory is excluded. No manual working set trimming is used. The release build is measured for the open window, tray and repeated reopen cases. The hold probe is compiled separately from the same source with --cfg probe. It substitutes simulated modifier events and an isolated target, bypassing system-wide key injection. It verifies Windows keyboard layout changes and A-key translation. The probe-only message handlers are absent from the release.

Use an isolated desktop named BaddelTest- followed by a unique suffix, with US English and Egyptian Arabic (101) installed. The measurement controller refuses to run on the ordinary interactive desktop. Run Measure.ps1 on that test desktop after Build.ps1 -Verify. It produces build/memory.csv and screenshots, using independent sample settings. It requires the .NET Framework C# compiler for the controller only. The report includes resident private bytes, full working set and private commit. The three figures overlap and must not be added together.

The controller checks hidden startup, duplicate suppression and manual reopening without changing Startup Apps. Manual checks should also cover enabling and disabling from the window and tray, signing in to Windows, both shortcut press and release orders, a fast re-press, Caps Lock alone, Right Alt, pause while held, changing focus, quitting and restarting, and applications that already use Ctrl + Alt. Check non-US layouts separately.

