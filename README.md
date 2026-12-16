<div align="center">

<img src="ai-checker/src-tauri/icons/icon.png" width="104" alt="AI Checker app icon" />

# AI Checker

### Keep your AI workflow moving.

**Track AI service cooldowns across browser profiles — without keeping reset times in your head.**

[RU Русский](#ru-русский) · [EN English](#en-english) · [Download v1.0.0](https://github.com/Bogdanthip/ai-checker/releases/download/v1.0.0/AI.Checker_1.0.0_x64-setup.exe) · [Releases](https://github.com/Bogdanthip/ai-checker/releases) · [Report a bug](https://github.com/Bogdanthip/ai-checker/issues/new?template=bug_report.yml)

[![Main build](https://github.com/Bogdanthip/ai-checker/actions/workflows/build.yml/badge.svg?branch=main)](https://github.com/Bogdanthip/ai-checker/actions/workflows/build.yml?query=branch%3Amain) [![Dev build](https://github.com/Bogdanthip/ai-checker/actions/workflows/build.yml/badge.svg?branch=dev)](https://github.com/Bogdanthip/ai-checker/actions/workflows/build.yml?query=branch%3Adev)
![Platform](https://img.shields.io/badge/platform-Windows-64748B?logo=windows&logoColor=white)
![Tauri](https://img.shields.io/badge/Tauri-2-64748B?logo=tauri&logoColor=white)
![Version](https://img.shields.io/badge/version-1.0.0-64748B)
![License](https://img.shields.io/badge/license-proprietary-64748B)

</div>

---

## Contents

[🧭 Development branches](#development-branches) · [🇷🇺 RU Русский](#ru-русский) · [🌐 EN English](#en-english) · [⚖️ License](#license-and-source-availability)

---

<a id="development-branches"></a>
## 🧭 Development branches

| Branch | Purpose | Build |
|---|---|---|
| \`main\` | Stable application code | Stable installer artifact |
| \`dev\` | Testing and integrating upcoming changes | Test installer artifact |

Changes to application files in either branch trigger a Windows installer build. A build can also be started manually from **Actions → Windows installer → Run workflow**.

Artifacts are named by branch:

- \`AI-Checker-Windows-Installer-main\` — build from \`main\`.
- \`AI-Checker-Windows-Installer-dev\` — build from \`dev\`.

Actions artifacts are temporary CI downloads and are retained for 30 days. Official, versioned installers are published separately through [GitHub Releases](https://github.com/Bogdanthip/ai-checker/releases).

---

<a id="ru-русский"></a>
## 🇷🇺 RU Русский

### Следите за восстановлением лимитов в одном месте

Если вы работаете с несколькими браузерными профилями и AI-сервисами, легко забыть, где закончился лимит и когда можно вернуться к работе.

**AI Checker собирает эти отметки в одном месте.** Создайте группу для браузерного профиля, добавьте используемые нейросети и укажите ожидаемое время восстановления, когда лимит закончится. Приложение покажет обратный отсчёт и напомнит, когда можно вернуться к сервису.

> **Важно:** AI Checker не входит в аккаунты нейросетей, не управляет браузерами и не определяет лимиты автоматически. Время восстановления пользователь указывает самостоятельно.

### ⚙️ Возможности

- **Группы браузерных профилей.** Например, «Chrome — Работа», «Chrome — Личное» или «Firefox — Проекты».
- **Несколько AI-сервисов в каждой группе.** Организуйте их так же, как в своих браузерах.
- **Статусы доступности.** Сразу видно, какие сервисы готовы к работе, а какие ожидают восстановления.
- **Обратный отсчёт.** Показывает время до указанного вами момента восстановления.
- **Уведомления Windows.** Включайте напоминания для выбранных сервисов.
- **Системный трей.** Закрытие окна скрывает приложение, не завершая таймеры.
- **Автозапуск.** Приложение может запускаться вместе с Windows.
- **Резервное копирование.** Экспортируйте и восстанавливайте пользовательские данные из настроек.
- **Два языка интерфейса.** Русский и English; язык выбирается в установщике и настройках. По умолчанию используется English.
- **Инструкция.** В папке программы находится \`Instructions.txt\` на русском и английском языках.

### ↪️ Как это работает

1. Создайте группу для нужного браузерного профиля.
2. Добавьте в неё нейросети, которыми пользуетесь в этом профиле.
3. Когда лимит закончится, отметьте сервис как ожидающий и укажите время восстановления.
4. Следите за обратным отсчётом и ближайшими восстановлениями на главном экране.
5. При необходимости включите уведомление Windows.

### ⬇️ Скачать

[**Скачать AI Checker v1.0.0 для Windows (.exe)**](https://github.com/Bogdanthip/ai-checker/releases/download/v1.0.0/AI.Checker_1.0.0_x64-setup.exe) · [Описание релиза](https://github.com/Bogdanthip/ai-checker/releases/tag/v1.0.0)

Имя файла: \`AI.Checker_1.0.0_x64-setup.exe\`

SHA-256:

\`B20677BAC8EB7A6EEABE271696FF6D86F9FE7D362DA3250C235E4EAEBA569C0E\`

### 🛠️ Сборка из исходников

Для локальной сборки на Windows понадобятся Node.js 20+, Rust stable toolchain и Visual Studio Build Tools с компонентом **Desktop development with C++**.

\`\`\`powershell
cd ai-checker
npm ci
npm run dev
\`\`\`

Чтобы собрать установщик:

\`\`\`powershell
npm run tauri build
\`\`\`

Tauri создаёт Windows NSIS installer с выбором языка (English / Русский). Приложение устанавливается в отдельную папку вместе с \`Instructions.txt\`. Готовый установщик появляется в:

\`\`\`text
ai-checker/src-tauri/target/release/bundle/nsis/
\`\`\`

Подробности находятся в [руководстве по разработке](ai-checker/README.md).

### 💾 Где хранятся данные

Пользовательские данные хранятся локально:

\`\`\`text
%APPDATA%\com.aichecker.app\state.json
\`\`\`

Резервную копию можно создать через **Настройки → Экспорт**. Не публикуйте этот файл: в нём находятся ваши группы и настройки.

### Обратная связь

Нашли ошибку — создайте [Bug report](https://github.com/Bogdanthip/ai-checker/issues/new?template=bug_report.yml). Есть идея — отправьте [Feature request](https://github.com/Bogdanthip/ai-checker/issues/new?template=feature_request.yml). Для общих вопросов используйте [Discussions](https://github.com/Bogdanthip/ai-checker/discussions).

---

<a id="en-english"></a>
## 🌐 EN English

### Keep your AI cooldowns organized

When you work across multiple browser profiles and AI services, it is easy to forget which service has reached its limit and when you can return to it.

**AI Checker keeps those cooldown notes in one place.** Create a group for a browser profile, add the AI services you use there, and enter the expected recovery time when a limit is reached. The app displays a countdown and helps you remember when to come back.

> **Important:** AI Checker does not sign in to AI accounts, control browsers, or detect usage limits automatically. Recovery times are entered manually by the user.

### ⚙️ Features

- **Browser-profile groups.** Organize services into groups such as “Chrome — Work”, “Chrome — Personal”, or “Firefox — Projects”.
- **Multiple AI services per group.** Organize services to match your browser profiles.
- **Availability statuses.** See which services are ready and which are waiting for recovery.
- **Countdown timers.** Track the time remaining until the recovery time you entered.
- **Windows notifications.** Enable reminders for selected services.
- **System-tray support.** Closing the window hides the app instead of exiting it.
- **Automatic startup.** Configure the app to start with Windows.
- **Backups.** Export and restore your user data from the settings.
- **Two interface languages.** English and Russian; choose in the installer or app settings. English is selected by default.
- **Instructions.** The application folder contains \`Instructions.txt\` in English and Russian.

### ↪️ How it works

1. Create a group for a browser profile.
2. Add the AI services you use in that profile.
3. When a service limit is reached, mark it as waiting and enter its expected recovery time.
4. Follow the countdown and upcoming recoveries from the main window.
5. Enable a Windows notification when you need a reminder.

### ⬇️ Download

[**Download AI Checker v1.0.0 for Windows (.exe)**](https://github.com/Bogdanthip/ai-checker/releases/download/v1.0.0/AI.Checker_1.0.0_x64-setup.exe) · [Release notes](https://github.com/Bogdanthip/ai-checker/releases/tag/v1.0.0)

File name: \`AI.Checker_1.0.0_x64-setup.exe\`

SHA-256:

\`B20677BAC8EB7A6EEABE271696FF6D86F9FE7D362DA3250C235E4EAEBA569C0E\`

### 🛠️ Build from source

To build locally on Windows, install Node.js 20+, the Rust stable toolchain, and Visual Studio Build Tools with **Desktop development with C++** selected.

\`\`\`powershell
cd ai-checker
npm ci
npm run dev
\`\`\`

Build the Windows installer:

\`\`\`powershell
npm run tauri build
\`\`\`

Tauri creates a Windows NSIS installer with a language selector (English / Russian). The app is installed into its own folder together with \`Instructions.txt\`. The output is placed in:

\`\`\`text
ai-checker/src-tauri/target/release/bundle/nsis/
\`\`\`

See the [development guide](ai-checker/README.md) for additional details.

### 💾 Data storage

Application state is stored locally at:

\`\`\`text
%APPDATA%\com.aichecker.app\state.json
\`\`\`

You can export a backup from **Settings → Export**. Do not publish this file: it contains your personal groups and preferences.

### Feedback

Found a bug? Open a [Bug report](https://github.com/Bogdanthip/ai-checker/issues/new?template=bug_report.yml). Have an idea? Submit a [Feature request](https://github.com/Bogdanthip/ai-checker/issues/new?template=feature_request.yml). For general questions, use [Discussions](https://github.com/Bogdanthip/ai-checker/discussions).

---

<a id="license-and-source-availability"></a>
## ⚖️ License and source availability

AI Checker is proprietary software. This repository is public so the project and its source code can be viewed, but it is **not open source**. No general permission to reuse, modify, or redistribute the software is granted. See [NOTICE.md](NOTICE.md).

GitHub allows users to view and fork public repositories under its terms. A proprietary notice does not make a public repository private. If the source must not be publicly accessible, the repository must be made private and installers distributed separately.

---

<div align="center">

**AI Checker — mark it once. Get back to work.**

Copyright © 2026 Bogdanthip. All rights reserved.

</div>
