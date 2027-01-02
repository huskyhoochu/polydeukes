# `pdks explain`

[English](./explain.md) · **한국어**

`pdks explain`은 등록된 항목을 판정 없이 보여 줍니다. 실제 세션·커밋 실행에 쓰는 조립 함수를
호출하므로, 별도로 추정한 결과가 아니라 실제 등록 내용을 확인할 수 있습니다.

<a id="explain-syntax"></a>
## 구문

```sh
pdks explain [--ir | --host <host>@<version>]
```

플래그 없이 실행하면 작업 디렉터리의 설정을 읽고 두 표면을 조립한 뒤, 호스트 증거를 요구하는 세션
규율의 실측 호스트 지원 범위를 함께 출력합니다. 특정 호스트 버전을 대조하려면
`--host <host>@<version>`을 한 번 이상 지정합니다. 실측 표에 없는 호스트나 버전은 호스트 이름만으로
추정하지 않고 `unverified`로 표시합니다. 그 밖의 인자는 허용하지 않습니다.

`pdks explain --ir`로 컴파일된 YAML을 확인하세요. `pdks compile`은 같은 내용을 읽기 전용 스냅샷
`.polydeukes/generated.yaml`에 저장합니다. 판정기는 스냅샷을 읽지 않으므로 판정을 바꾸려면 루트
설정을 수정하세요. `--ir`은 `--host`와 함께 사용할 수 없습니다.

<a id="explain-what-it-shows"></a>
## 무엇을 보여 주는가

출력은 표면별로 나뉩니다. 각 표면의 등록 항목과 집계를 보여 주며, 등록 항목은 한 줄씩 표시합니다.

행 종류는 다음과 같습니다.

- `meta` — 판정 사슬 자체를 지키는 등록
- `declare` — 컴파일된 규율 항목 하나
- `skip` — 판정할 수 없는 사유를 표시하는 등록
- `draft` — 아직 판정 대상으로 전환하지 않은 `draft: true` 항목

이 명령은 판정기에 입력을 전달하지 않으며 텔레메트리나 대화 기록 파일도 읽고 쓰지 않습니다. 세션
표면에는 파일을 읽지 않는 대화 기록 대체물을 넘겨 `transcript-mod` 등록도 실제 훅을 조립할 때처럼
표시합니다.

두 표면 다음에 나오는 `locks:`는 잠긴 항목 수와 규율·초안·정책 블록별 `[locked]` 또는 `[unlocked]`
상태를 표시합니다. 다른 잠금으로 `witness`가 보호되면 `implied`가 붙습니다. 블록이 없으면
`witness · absent`로 잠금이 있는 동안 사람만 추가할 수 있다고 알립니다. 초안 외에 잠기지 않은 항목이
있으면 `locked: true`를 제안합니다. 원본에 `sessionDisciplines:`가 있으면 항목을 그대로
`disciplines:`로 옮길 수 있다고 안내합니다.

<a id="explain-failure-conditions"></a>
## 실패 조건

| 상황                                      | 결과                           |
| ----------------------------------------- | ------------------------------ |
| 설정이 유효하고 두 표면이 조립됨          | 종료 `0`                       |
| 추가 인자                                 | 종료 `2`, stderr에 사용법 출력 |
| 설정이 없거나 여러 개이거나 유효하지 않음 | 종료 `2`                       |
| 그 밖의 조립 실패                         | 종료 `2`                       |

실패 시 stdout은 0바이트로 남습니다. 중간 테이블을 출력하지 않습니다.

<a id="explain-example"></a>
## 예제

```sh
pdks explain
```

출력은 설정 파일 경로로 시작하고, 그다음 세션 표면 블록 하나와 변경 집합 표면 블록 하나가 나옵니다.
아래는 `pdks init` 직후의 출력 일부입니다. `N`은 조립 단계에서 세는 보호 경로 개수입니다. `skip`
행은 쓰기 대상을 판정할 수 없는 셸 명령을 설명합니다.

```text
pdks explain — polydeukes.config.yaml

input: call IR (one call, stdin) · disciplines 0 · sessionDisciplines 0 · disciplines: advise unless enforce: block · meta: block
  registrations 3 · declare 0 · skip 1 · meta 2 · draft 0
  meta     self-mod          paths N
  meta     transcript-mod    content predicate · conditional: session.evidencePath
  skip     shell-unjudgeable a shell command whose write target this layer cannot determine

input: --diff (change set, stdin) · disciplines 0 · disciplines: advise unless enforce: block
  registrations 2 · declare 0 · skip 1 · meta 1 · draft 0
  meta     self-mod          paths N
  skip     shell-unjudgeable a shell command whose write target this layer cannot determine

locks: 0 of 2 locked · unlocked unless `locked: true`
  [unlocked] block      witness
  [unlocked] block      protectedPaths
```

**표면 머리줄은 목록 이름과 조립 전 항목 수를 적습니다.** 세션 머리줄은 다음과 같습니다.
`input: call IR (one call, stdin) · disciplines <n> · sessionDisciplines <m> · disciplines: advise unless enforce: block · meta: block`.
변경 집합 머리줄은 다음과 같습니다.
`input: --diff (change set, stdin) · disciplines <n> · disciplines: advise unless enforce: block`.
이 수치는 근거의 종류로 자동 분류한 결과입니다. 세션 전용 항목 수가 0보다 커도 설정에 예전 키가
남았다는 뜻은 아닙니다. 이전이 필요하면 별도 안내가 표시됩니다.

`declare` 행의 라벨은 항목 `id`이고 설명은 카탈로그 좌표입니다. 세션 절에서 `changes`를 읽는 항목은
설정에 적힌 위치에 `skip` 행으로 나타나며 설명은
`reads changes — judged on the change-set surface`입니다. 집계에서는 `skip`으로 셉니다. 실행 중인
호출의 대상이 범위 안에 있으면 `skipped <id> <path> no-observation`을 기록합니다. `draft` 행은
`unpromoted — no judgment`입니다.

세션 절에서 그 밖의 선언 규율 행은 ` · unattended: judge` 또는 ` · unattended: skip`으로 끝납니다.
선언 본체에 `userTexts` 단계가 있으면 `skip`입니다. `--unattended`를 지정한 호출, 곧 사람이 없는 SDK
호출에서는 그 본체를 판정하지 않습니다. 그 밖의 본체는 `judge`입니다. `select`/`field`로 대화 기록의
`userMessages`를 읽으면 `judge`로 표시하고, 무인 호출에서는 빈 메시지 목록으로 판정합니다. 증인
블록에 `userTexts` 단계가 있으면 행 끝에 ` · unattended: valve closed`도 붙습니다. 무인 호출에서는
그 규율의 증인 밸브가 열리지 않습니다.

세션 규율이 호스트별 증거(`succeeded` 필터, `read`·`spawn` 액션, `actor`, `userTexts`)를 요구하면
`declare` 행 바로 아래에 들여쓴 `hosts:` 줄을 출력해 실측 버전(`claude-code@2.1.325`,
`codex@0.172.0`, `antigravity@1.6.2`) 기준으로 `supported` · `partial (<사유>)` ·
`unsupported (<사유>)`를 표시합니다. `--host <spec>`을 지정하면 해당 `<host>@<version>`만 대조하며
미측정 호스트나 버전은 `unverified (no measurement for <spec>)`로 표시합니다. 각 셀의 실측 근거는
[호스트 지원](../host-support.ko.md)을 참고하세요.

<a id="explain-see-also"></a>
## 함께 보기

- [`pdks covenant check`](./covenant-check.ko.md)
- [`pdks init`](./init.ko.md)
- [판정기(`covenant` 모듈)](../packages/polydeukes.ko.md#covenant-module)
- [설정 참조](../configuration/index.ko.md)
