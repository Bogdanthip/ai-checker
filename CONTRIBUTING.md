# Feedback and contribution policy

Thank you for taking an interest in AI Checker.

AI Checker is currently maintained as a proprietary project. The source repository is public for transparency and review, but external code contributions are not accepted unless the maintainer has agreed to them in advance.

## How to help

- **Report a bug:** use the Bug report issue form and include clear reproduction steps.
- **Suggest a feature:** use the Feature request issue form and explain the problem it would solve.
- **Ask a question:** use GitHub Discussions.
- **Discuss a proposed code change:** contact the maintainer before opening a pull request.

Please do not include passwords, API keys, personal browser data, application state files, or unredacted personal information in issues. Remove or blur personal data before attaching images or logs.

Submitting feedback does not guarantee that it will be implemented and does not transfer ownership of intellectual property. Any separately agreed contribution terms must be handled explicitly with the maintainer.

## Maintainer branch workflow

The default branch remains `main`.

- `main` contains the stable code intended for official releases.
- `dev` is the integration and testing branch. New changes should be checked here before they reach `main`.
- Short-lived branches such as `feature/shortcut-improvements` or `fix/time-picker` can be used for isolated work and merged into `dev`.

The Windows installer workflow runs on relevant pushes to `main` and `dev`. It can also be started manually from **Actions → Windows installer → Run workflow**. The resulting artifacts include the branch name so stable and test builds are easy to tell apart.
