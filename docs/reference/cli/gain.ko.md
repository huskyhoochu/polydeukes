# `pdks gain`

[English](./gain.md) · **한국어**

`pdks gain`은 추가 전용 텔레메트리 로그(`telemetry.logPath`, 기본 `.polydeukes/roi.log`)를 읽어 6종
판정 분포, 규율별 집계, 동일 대상 후속 통과 기준 권고 소비율, 기간 내 발화가 0건인 설정 규율을
요약합니다. 완전한 읽기 전용 명령입니다.

<a id="gain-syntax"></a>
## 구문

```sh
pdks gain [--since <duration|timestamp>] [--json]
```

| 플래그         | 설명                                                                                                                                                                                        |
| -------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `--since <값>` | `timestamp >= 기준 시각`인 행만 집계합니다. 상대 기간(`<N>m`, `<N>h`, `<N>d`, `<N>w`, `N >= 1`) 또는 UTC 시각(`YYYY-MM-DD`, `YYYY-MM-DDTHH:MM:SSZ`, `YYYY-MM-DDTHH:MM:SS.sssZ`)을 받습니다. |
| `--json`       | 사람용 텍스트 대신 기계 판독 가능한 JSON 문서(`schemaVersion: 1`)를 출력합니다.                                                                                                             |

플래그는 순서와 무관하게 각 1회까지 쓸 수 있습니다. `gain`은 내장 명령이므로 잘못된 플래그가 오면
`PATH`의 `pdks-gain`을 실행하지 않고 stdout 0바이트 · stderr 오류와 함께 종료 코드 `2`로 끝납니다.

<a id="gain-log-and-config"></a>
## 로그 경로와 설정 해석

`pdks gain`은 다음 우선순위로 로그 파일을 찾습니다.

1. `POLYDEUKES_TELEMETRY_PATH` (비어 있지 않은 경우)
2. 작업 디렉터리 설정 파일(`polydeukes.config.{yaml,yml,json}`)의 `telemetry.logPath`
3. `.polydeukes/roi.log`

상대 경로는 현재 작업 디렉터리 기준으로 해석합니다.

- 설정 파일이 없어도 기본 로그나 환경변수 로그를 읽고 `deadDisciplines: []`로 정상 종료합니다.
- 설정 파일이 모호하거나 읽을 수 없거나 유효하지 않으면 stdout 0바이트 · stderr 오류와 함께 종료
  코드 `2`로 끝납니다.
- 로그 파일이 없거나(`NotFound`) 비어 있으면 종료 코드 `0`으로 끝나며 파일이나 디렉터리를 만들지
  않습니다. 텍스트 모드에서는 `no telemetry collected`를 출력하고, `--json`에서는
  `logPresent: false` 또는 `rows.total: 0`인 JSON 보고서를 출력합니다. `NotFound` 외의 로그 읽기
  오류(디렉터리 경로 · 권한 오류 등)는 stdout 0바이트와 함께 종료 코드 `2`로 끝납니다.
- 구 `bypassed` 행은 `witnessed`로 접어 읽습니다. 손상 행(비유효 UTF-8, 필드 수 불일치, 알 수 없는
  이벤트, 잘못된 5번째 필드, 잘못된 UTC 타임스탬프)은 건너뛰고 `--since` 기간과 무관하게 파일 전체
  기준으로 `rows.malformed`에 누적합니다.

<a id="gain-metrics"></a>
## 집계 지표

- **6종 판정 분포**: `passed`, `blocked`, `witnessed`, `advised`, `skipped`, `unattributed`.
- **권고 소비율 (`advisoryConsumption`)**: 기간 내 행을 기록 순으로 1회 순회해 추적합니다.
  - 대상 경로가 있는 행(`subject != "-"`)은 `trackable`에 누적되며, 뒤이어 같은 `(label, subject)`의
    `passed` 행이 나오면 대기 중인 `advised` 건수가 모두 `consumed`로 전환됩니다.
  - 대상 경로가 없는 행(`subject == "-"`, 예: 셸 전용 규율)은 무관한 후속 통과로 소비율이 부풀려지지
    않도록 `untrackable`로 별도 집계하며 `consumed`에 포함하지 않습니다.
  - `trackableRate`는 `trackable / advised`(소수점 4자리 반올림)이며, `advised == 0`이면
    `null`입니다.
  - `rate`는 `consumed / trackable`(소수점 4자리 반올림)이며, `trackable == 0`이면 `null`입니다.
  - 텍스트 출력에서는 추적 범위(`tracked <trackable>/<advised> (<비율|n/a>)`)와 후속
    통과율(`pass <consumed>/<trackable> (<비율|n/a>)`)을 나란히 보여 주어, 추적 불가 권고가 많은
    경우에도 전체 범위를 함께 읽을 수 있습니다.
- **규율 정렬 순서**: `(blocked + advised)` 내림차순 → `total` 내림차순 → `label` 오름차순.
- **미발화 규율 (`deadDisciplines`)**: 설정의 활성 규율(`disciplines` + `sessionDisciplines`,
  `draft: true` 제외) 중 기간 내 행이 0건인 ID를 설정 순서대로 나열합니다.

<a id="gain-json"></a>
## JSON 계약 (`schemaVersion: 1`)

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
## 실패 조건

| 상황                                                | 결과                          |
| --------------------------------------------------- | ----------------------------- |
| 로그 읽기(부재 · 빈 로그 · 손상 행 포함)            | 종료 코드 `0`                 |
| 알 수 없거나 중복된 플래그 또는 잘못된 `--since` 값 | 종료 코드 `2`, stdout 0바이트 |
| 모호하거나 읽을 수 없거나 유효하지 않은 설정 파일   | 종료 코드 `2`, stdout 0바이트 |
| 읽을 수 없는 로그 경로(`NotFound` 외 I/O 오류)      | 종료 코드 `2`, stdout 0바이트 |
