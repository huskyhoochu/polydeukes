---
paths:
  - "polydeukes.config.yaml"
  - ".claude/**"
---

# Polydeukes — query the installed docs

This repository is judged by Polydeukes. Query the offline bundled docs from the project root
(`--lang ko` for Korean):

```sh
cargo run -q -p pdks -- docs <topic>
cargo run -q -p pdks -- docs search "<words>"
cargo run -q -p pdks -- docs show write-disciplines
```

| Before you                              | Topic        |
| --------------------------------------- | ------------ |
| wire or update a surface                | `install`    |
| pick a starter discipline               | `recipes`    |
| edit `polydeukes.config.yaml` keys      | `config`     |
| add or edit a `disciplines` declaration | `discipline` |
| open a blocked call in person           | `witness`    |
| inspect a verdict or fail-closed error  | `covenant`   |
