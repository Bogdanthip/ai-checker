<div align="center">

<img src="ai-checker/src-tauri/icons/icon.png" width="104" alt="AI Checker app icon" />

# AI Checker

### Keep your AI workflow moving.

**Track AI service cooldowns across browser profiles — without keeping reset times in your head.**

[🇷🇺 Русский](#-русский) · [🇬🇧 English](#-english) · [Download](https://github.com/Bogdanthip/ai-checker/releases) · [Report a bug](https://github.com/Bogdanthip/ai-checker/issues/new?template=bug_report.yml) · [Suggest an idea](https://github.com/Bogdanthip/ai-checker/issues/new?template=feature_request.yml)

[![Stable build](https://github.com/Bogdanthip/ai-checker/actions/workflows/build.yml/badge.svg?branch=main)](https://github.com/Bogdanthip/ai-checker/actions/workflows/build.yml?query=branch%3Amain) [![Test build](https://github.com/Bogdanthip/ai-checker/actions/workflows/build.yml/badge.svg?branch=dev)](https://github.com/Bogdanthip/ai-checker/actions/workflows/build.yml?query=branch%3Adev)
![Platform](https://img.shields.io/badge/platform-Windows-2675E8?logo=windows&logoColor=white)
![Tauri](https://img.shields.io/badge/Tauri-2-24C8DB?logo=tauri&logoColor=black)
![Version](https://img.shields.io/badge/version-1.0.0-64748B)
![License](https://img.shields.io/badge/license-proprietary-red)

</div>


---

## 📸 App preview / Скриншот приложения

<p align="center">
  <img src="docs/screenshots/01-dashboard.webp" width="100%" alt="AI Checker main dashboard" />
</p>
<p align="center"><strong>AI Checker — main dashboard</strong></p>

<p align="center"><strong>AI Checker — main dashboard</strong></p>

<table>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/screenshots/02-browser-profile-settings.webp" width="100%" alt="Browser profile settings" />
      <p align="center"><strong>Browser profile settings</strong></p>
    </td>
    <td width="50%" valign="top">
      <img src="docs/screenshots/05-ai-services-settings.webp" width="100%" alt="AI services in a browser profile" />
      <p align="center"><strong>AI services</strong></p>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <img src="docs/screenshots/03-recovery-time-setup.webp" width="100%" alt="Set a service recovery time" />
      <p align="center"><strong>Recovery time setup</strong></p>
    </td>
    <td width="50%" valign="top">
      <img src="docs/screenshots/04-time-picker.webp" width="100%" alt="Visual time picker" />
      <p align="center"><strong>Time picker</strong></p>
    </td>
  </tr>
</table>


## 🧭 Development branches / Ветки разработки

| Branch | Purpose | Build |
|---|---|---|
| `main` | Stable, verified application code | Stable installer artifact |
| `dev` | Testing and integrating upcoming changes | Test installer artifact |

Relevant code changes pushed to either branch trigger a Windows installer build. You can also start one manually from **Actions → Windows installer → Run workflow**, then choose the branch.

Artifacts are named by branch:
- `AI-Checker-Windows-Installer-main` — stable build.
- `AI-Checker-Windows-Installer-dev` — test build.

Actions artifacts are temporary downloads, not official releases. Publish tested versions separately through **[GitHub Releases](https://github.com/Bogdanthip/ai-checker/releases)**.

---

## 🇷🇺 Русский

### Не запоминайте время восстановления каждой нейросети

Если вы работаете с несколькими браузерными профилями и десятками AI-сервисов, легко забыть, где закончился лимит и когда можно вернуться к работе.

**AI Checker собирает эти отметки в одном месте.** Создайте группу для браузерного профиля, добавьте используемые нейросети и, когда лимит закончится, укажите ожидаемое время восстановления. Программа покажет обратный отсчёт и поможет не забыть вернуться к сервису.

> **Важно:** AI Checker не входит в аккаунты нейросетей, не управляет браузерами и не определяет лимиты автоматически. Время восстановления пользователь указывает самостоятельно.

### ✨ Возможности

- **Группы браузерных профилей.** Например, «Chrome — Работа», «Chrome — Личное» или «Firefox — Проекты».
- **Несколько нейросетей в каждой группе.** Разделяйте сервисы так, как они организованы у вас в браузерах.
- **Два понятных статуса.** Видно, что уже доступно, а что ожидает восстановления.
- **Обратный отсчёт.** Для закрытого сервиса отображается время до заданного момента восстановления.
- **Уведомления Windows.** Включайте напоминание для нужной нейросети.
- **Работа в системном трее.** Закрытие окна скрывает приложение, не завершая его работу.
- **Автозапуск.** Приложение может запускаться вместе с Windows.
- **Резервное копирование.** Пользовательские данные можно экспортировать из настроек.
- **Русский и English.** Язык выбирается в установщике и в настройках приложения (по умолчанию — English).
- **Инструкция.** После установки в папке программы лежит `Instructions.txt` (EN/RU): горячая клавиша, трей, резервная копия.

### 🚀 Как это работает

1. Создайте группу для нужного браузерного профиля.
2. Добавьте в неё нейросети, которыми пользуетесь в этом профиле.
3. Когда лимит закончится, отметьте сервис как закрытый и укажите время восстановления.
4. Следите за обратным отсчётом и ближайшими открытиями на главном экране.
5. При необходимости включите уведомление Windows.

### ⬇️ Скачать

Готовые установщики будут публиковаться в разделе **[GitHub Releases](https://github.com/Bogdanthip/ai-checker/releases)**.

**На момент подготовки этой страницы опубликованного релиза с установщиком ещё нет.** Последние сборки можно проверить во вкладке [Actions](https://github.com/Bogdanthip/ai-checker/actions): после успешного запуска workflow скачайте артефакт `AI-Checker-Windows-Installer` внизу страницы запуска. Артефакт сборки — временная загрузка CI, а не постоянный релиз.

### 🧰 Сборка из исходников

Для локальной сборки на Windows понадобятся Node.js 20+, Rust toolchain и Visual Studio Build Tools с компонентом **Desktop development with C++**.

```powershell
cd ai-checker
npm install
npm run dev
```

Чтобы собрать установщик:

```powershell
npm run tauri build
```

Конфигурация Tauri настроена на создание Windows NSIS installer с выбором языка (English / Русский). Программа ставится в собственную папку вместе с `Instructions.txt`. Готовый установщик появляется в:

```text
ai-checker/src-tauri/target/release/bundle/nsis/
```

Подробная инструкция также находится в [`ai-checker/README.md`](ai-checker/README.md).

### 💾 Где хранятся данные

Пользовательское состояние хранится локально в файле:

```text
%APPDATA%\com.aichecker.app\state.json
```

Резервную копию можно создать через **Настройки → Экспорт**. Не публикуйте этот файл: в нём находятся ваши пользовательские группы и настройки.

### 💬 Обратная связь

Нашли ошибку — создайте [Bug report](https://github.com/Bogdanthip/ai-checker/issues/new?template=bug_report.yml). Есть идея — отправьте [Feature request](https://github.com/Bogdanthip/ai-checker/issues/new?template=feature_request.yml). Для общих вопросов используйте [Discussions](https://github.com/Bogdanthip/ai-checker/discussions).

---

## 🇬🇧 English

### Stop keeping every AI reset time in your head

When you work across multiple browser profiles and several AI services, it is easy to forget which service has reached its limit and when you can return to it.

**AI Checker keeps those cooldown notes in one place.** Create a group for a browser profile, add the AI services you use there, and enter the expected recovery time when a limit is reached. The app shows the countdown and helps you remember when to come back.

> **Important:** AI Checker does not sign in to AI accounts, control browsers, or detect usage limits automatically. Recovery times are entered manually by the user.

### ✨ Features

- **Browser-profile groups.** Organize services into groups such as “Chrome — Work”, “Chrome — Personal”, or “Firefox — Projects”.
- **Multiple AI services per group.** Organize services to match your browser profiles.
- **Two clear statuses.** See what is available and what is waiting for recovery.
- **Countdown timers.** Track the time remaining until the recovery time you entered.
- **Windows notifications.** Enable reminders for selected services.
- **System-tray support.** Closing the window hides the app instead of exiting it.
- **Automatic startup.** Configure the app to start with Windows.
- **Backups.** Export your user data from the settings.
- **English and Russian.** Choose the language in the installer and in the app settings (English by default).
- **Instructions.** The program folder contains `Instructions.txt` (EN/RU): hotkey, tray, backups.

### 🚀 How it works

1. Create a group for a browser profile.
2. Add the AI services you use in that profile.
3. When a service limit is reached, mark it as unavailable and enter its expected recovery time.
4. Follow the countdown and upcoming recoveries from the main window.
5. Enable a Windows notification when you need a reminder.

### ⬇️ Download

Published installers will be available from **[GitHub Releases](https://github.com/Bogdanthip/ai-checker/releases)**.

**There is no published installer release yet.** You can check the [Actions](https://github.com/Bogdanthip/ai-checker/actions) page for the latest successful build. Open a completed workflow run and download the `AI-Checker-Windows-Installer` artifact. CI artifacts are temporary build outputs, not permanent releases.

### 🧰 Build from source

To build locally on Windows, install Node.js 20+, the Rust toolchain, and Visual Studio Build Tools with **Desktop development with C++** selected.

```powershell
cd ai-checker
npm install
npm run dev
```

Build the Windows installer:

```powershell
npm run tauri build
```

Tauri is configured to create a Windows NSIS installer with a language selector (English / Russian). The app is installed into its own folder together with `Instructions.txt`. The output is placed in:

```text
ai-checker/src-tauri/target/release/bundle/nsis/
```

See [`ai-checker/README.md`](ai-checker/README.md) for additional build notes.

### 💾 Data storage

Application state is stored locally at:

```text
%APPDATA%\com.aichecker.app\state.json
```

You can export a backup from **Settings → Export**. Do not publish this file: it contains your personal groups and preferences.

### 💬 Feedback

Found a bug? Open a [Bug report](https://github.com/Bogdanthip/ai-checker/issues/new?template=bug_report.yml). Have an idea? Submit a [Feature request](https://github.com/Bogdanthip/ai-checker/issues/new?template=feature_request.yml). For general questions, use [Discussions](https://github.com/Bogdanthip/ai-checker/discussions).


## 🔒 License and source availability

AI Checker is proprietary software. This repository is public so the project can be presented and its source can be inspected, but it is **not open source** and no general license to reuse, modify, or redistribute the software is granted. See [NOTICE.md](NOTICE.md).

**Note:** GitHub's terms allow users to view and fork public repositories through GitHub. A proprietary notice does not make a public repository private. If the source must not be accessible to the public, the repository must be made private and public installers distributed separately.

---

<div align="center">

**AI Checker — mark it once. Get back to work.**

Copyright © 2026 Bogdanthip. All rights reserved.

</div>
