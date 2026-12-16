# Changelog

All notable user-facing changes to AI Checker will be recorded here.

The application metadata currently declares version `1.0.0`. This entry records the feature set described by the current project documentation; it does not mean that a public GitHub Release has been published.

## [Unreleased] — Beta preparation

- Localization: English (default) and Russian. Language selector in the installer (NSIS) and in Settings; the interface, tray menu and Windows notifications follow the selected language. Names of browsers and AI services are not translated.
- The time picker now opens at the user's current local time, including the picker opened from the quick-mark window.
- The installer places the app in its own folder together with `Instructions.txt` (English and Russian): hotkey setup, tray, backups. The file can also be opened from Settings.
- Repository presentation: aligned interface screenshots, a bilingual screenshot gallery and a ready-to-upload social preview image.
- Build workflow: separate automatic installer artifacts for `main` and `dev`, plus manual workflow dispatch.

## [1.0.0] — Initial project version

- Browser-profile groups for organizing AI services.
- Manual recovery-time tracking with countdowns.
- Windows notifications for selected services.
- System-tray behavior and optional startup with Windows.
- Local JSON state storage and settings export.
- Windows NSIS installer build through GitHub Actions.
