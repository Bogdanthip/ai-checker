# AI Checker — development guide

This folder contains the Windows desktop application source. The repository root contains the public project page, release links, CI workflow, and project policies.

## Get the installer

The latest published installer is available from [GitHub Releases](https://github.com/Bogdanthip/ai-checker/releases).

For version 1.0.0, download [AI.Checker_1.0.0_x64-setup.exe](https://github.com/Bogdanthip/ai-checker/releases/download/v1.0.0/AI.Checker_1.0.0_x64-setup.exe).

## Build locally on Windows

Install the following prerequisites:

- Node.js 20 or later.
- Rust stable toolchain.
- Visual Studio Build Tools with **Desktop development with C++**.
- Microsoft Edge WebView2 Runtime.

From this folder, run:

\`\`\`powershell
npm ci
npm run dev
\`\`\`

To create the Windows NSIS installer:

\`\`\`powershell
npm run tauri build
\`\`\`

The installer is written to:

\`\`\`text
src-tauri/target/release/bundle/nsis/
\`\`\`

The generated installer name follows the pattern \`AI.Checker_X.Y.Z_x64-setup.exe\`.

## GitHub Actions builds

The workflow in the parent repository builds installers automatically when relevant application files are pushed to \`main\` or \`dev\`. It can also be started manually from **Actions → Windows installer → Run workflow**.

The uploaded artifacts are named:

- \`AI-Checker-Windows-Installer-main\` — build from the stable branch.
- \`AI-Checker-Windows-Installer-dev\` — build from the test branch.

CI artifacts are temporary and expire after 30 days. They are not substitutes for a published GitHub Release.

## Application overview

- Browser-profile groups for organizing AI services.
- Manual recovery-time tracking with countdowns.
- Windows notifications for selected services.
- System-tray behavior and optional startup with Windows.
- One running application instance and remembered window size.
- Local JSON state storage and settings export.
- English by default and Russian as an alternative. The installer and app settings provide language selection; the interface, tray menu, and notifications follow the selected language. Browser and service names entered by the user are not translated.
- The installer includes \`Instructions.txt\` (English and Russian), which can also be opened from Settings.

## Localization and source files

- Webview interface translations: \`src/index.html\`, in the \`I18N\` dictionary.
- Tray menu and native notification translations: \`src-tauri/src/lib.rs\`.
- Installer language selection and bundled instructions: \`src-tauri/tauri.conf.json\`.

The application stores language preferences and other user state in:

\`\`\`text
%APPDATA%\\com.aichecker.app\\state.json
\`\`\`

Use **Settings → Export** to create a backup. Do not commit real user state files or personal browser data.
