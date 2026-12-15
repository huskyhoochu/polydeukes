# `pdks gain`

**English** · [한국어](./gain.ko.md)

`pdks gain` reads the append-only telemetry log (`telemetry.logPath`, default `.polydeukes/roi.log`)
and summarizes verdict distribution, per-discipline counts, same-target advisory consumption, and
configured disciplines with zero rows in the selected window. It is strictly read-only.

<a id="gain-syntax"></a>
## Syntax

```sh
pdks gain [--since <duration|timestamp>] [--json]
```

| Flag              | Description                                                                                                                                                                                              |
| ----------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `--since <value>` | Include rows with `timestamp >= cutoff`. Accepts relative durations (`<N>m`, `<N>h`, `<N>d`, `<N>w` with `N >= 1`) or UTC timestamps (`YYYY-MM-DD`, `YYYY-MM-DDTHH:MM:SSZ`, `YYYY-MM-DDTHH:MM:SS.sssZ`). |
| `--json`          | Emit a machine-readable JSON document (`schemaVersion: 1`) instead of human-readable text.                                                                                                               |

Flags may appear in any order, each at most once. `gain` is a builtin command: invalid flags exit
`2` with zero bytes on stdout and never forward to `pdks-gain` on `PATH`.

<a id="gain-log-and-config"></a>
## Log path and config resolution

`pdks gain` resolves the telemetry file in this order:

1. `POLYDEUKES_TELEMETRY_PATH` (when set and non-empty)
2. `telemetry.logPath` from the working directory's config file
   (`polydeukes.config.{yaml,yml,json}`)
3. `.polydeukes/roi.log`

Relative paths are resolved against the current working directory.

- If no config file is present, `pdks gain` still reads the default or overridden log and reports
  `deadDisciplines: []`.
- If the config file is ambiguous, unreadable, or invalid, `pdks gain` exits `2` with an error on
  stderr and zero bytes on stdout.
- If the log file is absent (`NotFound`) or empty, `pdks gain` exits `0`, creates no files or
  directories, and prints `no telemetry collected` in text mode (or a JSON report with
  `logPresent: false` / `rows.total: 0` under `--json`). Other log read errors (such as a directory
  path or permission failure) exit `2` with zero bytes on stdout.
- Legacy `bypassed` rows are folded into `witnessed`. Malformed lines (invalid UTF-8, wrong field
  count, unknown event, invalid fifth field, or invalid UTC timestamp) are skipped and counted in
  `rows.malformed` across the whole log file regardless of `--since`.

<a id="gain-metrics"></a>
## Metrics

- **Six verdict totals**: `passed`, `blocked`, `witnessed`, `advised`, `skipped`, `unattributed`.
- **Advisory consumption (`advisoryConsumption`)**: tracks `advised` rows in file order.
  - Rows with a target (`subject != "-"`) increment `trackable`. When a later `passed` row in the
    window has the same `(label, subject)`, all pending `advised` rows for that pair become
    `consumed`.
  - Rows without a target (`subject == "-"`, such as shell-only disciplines) are never counted as
    consumed; they are reported separately under `untrackable` so unrelated shell passes do not
    inflate consumption.
  - `trackableRate` is `trackable / advised` (rounded to 4 decimals), or `null` when `advised == 0`.
  - `rate` is `consumed / trackable` (rounded to 4 decimals), or `null` when `trackable == 0`.
  - In text mode, both ratios appear side by side
    (`tracked <trackable>/<advised> (<pct|n/a>) · pass <consumed>/<trackable> (<pct|n/a>)`) so
    follow-up pass rate is always read alongside how much of the advisory stream was trackable.
- **Discipline ordering**: sorted by `(blocked + advised)` descending, then `total` descending, then
  `label` ascending.
- **Dead disciplines (`deadDisciplines`)**: active configured entries (`disciplines` +
  `sessionDisciplines`, excluding `draft: true`) with zero rows in the selected window, in config
  order.

<a id="gain-json"></a>
## JSON contract (`schemaVersion: 1`)

```json
{
  "schemaVersion": 1,
  "logPath": ".polydeukes/roi.log",
  "logPresent": true,
  "window": {
    "since": "2026-10-31T00:00:00.000Z",
    "firstTimestamp": "2026-11-01T12:56:38.832Z",
    "lastTimestamp": "2026-11-30T03:30:33.746Z"
  },
  "rows": {
    "total": 100,
    "malformed": 0
  },
  "totals": {
    "passed": 80,
    "blocked": 5,
    "witnessed": 1,
    "advised": 10,
    "skipped": 3,
    "unattributed": 1
  },
  "advisoryConsumption": {
    "advised": 10,
    "trackable": 6,
    "trackableRate": 0.6,
    "consumed": 4,
    "unconsumed": 2,
    "untrackable": 4,
    "rate": 0.6667
  },
  "disciplines": [
    {
      "label": "english-only-sources",
      "configured": true,
      "total": 20,
      "passed": 15,
      "blocked": 2,
      "witnessed": 0,
      "advised": 3,
      "skipped": 0,
      "unattributed": 0,
      "advisoryConsumption": {
        "advised": 3,
        "trackable": 3,
        "trackableRate": 1.0,
        "consumed": 2,
        "unconsumed": 1,
        "untrackable": 0,
        "rate": 0.6667
      }
    }
  ],
  "deadDisciplines": ["changelog-keeps-every-release"]
}
```

<a id="gain-failure-conditions"></a>
## Failure conditions

| Situation                                             | Result                         |
| ----------------------------------------------------- | ------------------------------ |
| Log read (including absent, empty, or malformed rows) | exit `0`                       |
| Unknown, duplicate, or invalid flag / `--since` value | exit `2`, zero bytes on stdout |
| Ambiguous, unreadable, or invalid config file         | exit `2`, zero bytes on stdout |
| Unreadable telemetry path (non-`NotFound` I/O error)  | exit `2`, zero bytes on stdout |
