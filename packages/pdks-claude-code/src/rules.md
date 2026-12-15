---
paths:
  - "polydeukes.config.yaml"
  - "polydeukes.config.yml"
  - "polydeukes.config.json"
  - ".claude/**"
---

# Polydeukes — query the installed docs

This project is judged by Polydeukes. Query the offline bundled docs matching the installed `pdks`
version instead of guessing from memory or web search (`--lang ko` for Korean):

- `pdks docs` — list topics
- `pdks docs search "<words>"` — search sections
- `pdks docs show write-disciplines` — walkthrough for authoring declarations

| Before you                                 | Run                    |
| ------------------------------------------ | ---------------------- |
| install Polydeukes or wire another surface | `pdks docs install`    |
| pick a starter discipline to copy          | `pdks docs recipes`    |
| edit `polydeukes.config.*` keys            | `pdks docs config`     |
| add or edit a `disciplines` declaration    | `pdks docs discipline` |
| open a blocked call in person              | `pdks docs witness`    |
| inspect a verdict or fail-closed error     | `pdks docs covenant`   |
