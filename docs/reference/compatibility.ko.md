# 호환성 정책

[English](./compatibility.md) · **한국어**

이 정책은 v1.0.0부터 적용합니다.

<a id="versioning"></a>
## 버전 관리

| 릴리스 | 변경 내용                                                                                                                                               |
| ------ | ------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Major  | 보장 대상의 호환성을 깨는 변경입니다. 항목을 삭제하거나 이름을 바꾸는 변경, 의미를 바꾸는 변경, 이전에 유효했던 입력을 무효로 만드는 변경이 해당합니다. |
| Minor  | 기존 호환성을 유지하면서 설정 키, 추출 연산, 플래그, 선택적 JSON 필드, SDK 공개 항목을 추가합니다.                                                      |
| Patch  | 버그, 문서, 문구를 수정하거나 내부를 리팩터링합니다.                                                                                                    |

<a id="deprecation"></a>
## 사용 중단 예고

보장 대상 항목을 제거하려면 해당 major 릴리스 전에 최소 한 번의 minor 릴리스에서 사용 중단 예정임을
표시합니다. 항목은 제거하는 major 릴리스 전까지 계속 작동합니다.

<a id="before-1-0"></a>
### 1.0 전 설정 이전 안내

0.x 설정의 두 표기는 1.0 전에 제거할 예정입니다. 현재 버전에서 먼저 이전하세요.

- `sessionDisciplines`의 항목을 ID와 본문 그대로 `disciplines` 목록 뒤에 옮기고 옛 키를 삭제하세요.
  세션 전용 규율은 읽는 근거에 따라 자동으로 분류됩니다.
- `toolUses`의 `subagentType`은 원래 호출의 인자를 읽습니다. 호스트가 역할을 제공하는지
  [확인](./host-support.ko.md#normalized-actions)하고 `actions: ['spawn']`과 `role` 필터로 같은
  호출을 고르는지 시험하세요. 필터를 빼기만 하면 다른 역할도 일치할 수 있습니다.

`pdks explain`으로 등록을 확인하고 변경한 규율마다 위반과 정상 사례를 하나씩 실행하세요. 출력의 세션
전용 항목 수는 원본에 옛 키가 있는지와 무관합니다.

<a id="guaranteed"></a>
## 보장 대상

<a id="guaranteed-configuration"></a>
### 설정

각 프로젝트는 루트 설정 파일 하나를 사용합니다. `polydeukes.config.yaml`, `polydeukes.config.yml`,
`polydeukes.config.json` 중 하나를 사용하세요. 아래 표의 최상위 키와 예약된 규율 ID는
`schema/polydeukes.schema.json`에 정의합니다.

| 항목                                | 보장하는 이름                                                                                                         |
| ----------------------------------- | --------------------------------------------------------------------------------------------------------------------- |
| 최상위 키 7개                       | `$schema`, `protectedPaths`, `adapters`, `memory`, `telemetry`, `disciplines`, `witness`                              |
| 규율 작성 키워드 5개                | `forbid` (`command`, `added`, `path`, `actor`, `edit`), `requireBefore`, `keepLines`, `requireCompanion`, `matchJson` |
| 잠글 수 있는 정책 블록 5개          | `witness`, `protectedPaths`, `telemetry`, `adapters`, `memory`                                                        |
| 항상 예약된 규율(discipline) ID 7개 | `self-mod`, `shell-mod`, `transcript-mod`, `covenant-check`, `shell-unjudgeable`, `baseline`, `policy-lock`           |

**통합 규율 목록과 자동 분류.** 모든 규율은 루트 설정 파일의 단일 `disciplines` 목록에 작성할 수
있습니다. `pdks`는 로드 시 각 항목을 컴파일한 뒤 선언이 바인딩하는 증거 채널에 따라 결정론적으로
분류합니다. 세션 채널(`transcript`, `channel`, `command`, `actor`)을 바인딩하는 항목은 세션 표면으로
분류되고, 세션 채널을 바인딩하지 않는 항목은 `disciplines`로 분류되어 양쪽 표면에서 판정합니다(단,
`changes`를 읽는 항목은 변경 집합 표면에서 판정하고 세션 표면에서는 `skipped`로 기록합니다). 단일
항목은 `changes`와 세션 채널을 함께 바인딩할 수 없습니다.

**규율 작성 키워드와 파생 IR 스냅샷.** 판정 대상 규율은 규율 작성 키워드 5개(`forbid`와 상호 배타
대상 키 `command`·`added`·`path`·`actor`·`edit` 중 하나, `requireBefore`, `keepLines`,
`requireCompanion`, `matchJson`) 중 하나 또는 선언을 직접 작성하는 `declare` 블록을 사용합니다.
`pdks`는 매 실행마다 루트 설정을 메모리에서 선언 IR로 직접 컴파일합니다.
`.polydeukes/generated.yaml`은 점검과 도구 연동을 위한 파생 IR 스냅샷으로 유지합니다. 판정기는 이
파일을 런타임 정본으로 읽거나 신뢰하지 않으므로 이 스냅샷은 읽기 전용으로 사용하세요.

**규율·정책 블록 단위 잠금(`policy-lock`).** 규율과 정책 블록 5개(`witness`, `protectedPaths`,
`telemetry`, `adapters`, `memory`)는 모두 기본값이 `locked: false`이므로 잠그기 전에 자유롭게
작성하고 조정할 수 있습니다(`protectedPaths`는 경로 배열이나 `{ locked, paths }` 객체 형식을 모두
허용합니다). 잠금은 한 방향으로만 강화할 수 있습니다. `locked: false`를 `true`로 올리거나
`enforce`를 `advise`에서 `block`으로 높이는 변경은 증인 없이 허용합니다. 반면 잠긴 규율의 잠금
해제(`true`에서 `false`로 변경하거나 `locked` 생략), 약화(`block`에서 `advise`로 하향하거나
`draft: true`로 전환), 삭제, 이름 변경, 컴파일된 정규화 IR 변경이나 잠긴 정책 블록의 수정·삭제는
`policy-lock` 위반에 해당합니다. 규율이나 정책 블록이 하나라도 `locked: true`이면 `witness` 블록은
신뢰 루트로 암묵적으로 보호되며, `witness`를 수정·삭제·추가하는 변경도 `policy-lock` 위반에
해당합니다. 세션에서는 `--enforce` 설정과 관계없이 `policy-lock`이 이러한 변경을 차단합니다. 사람이
증인(witness) 밸브를 열면 허용합니다. `--diff`에서는 `--enforce` 설정을 따르며 기본값은
`advise`입니다. 변경 집합 표면에는 증인 밸브가 없습니다.

파일 편집 도구를 통한 루트 설정 파일 수정은 파일 전체 `self-mod` 잠금 대신 `policy-lock`으로
판정합니다. 루트 설정 파일을 언급하는 셸 명령은 읽기 전용임을 확인할 수 없으면 `shell-mod`가
차단합니다. 파일명을 `protectedPaths`에 넣으면 파일 전체가 `self-mod`로 잠깁니다.

[설정 레퍼런스](./configuration/index.ko.md)를 참고하세요.

<a id="guaranteed-declarations"></a>
### 선언 언어

선언 계약은 `schema/algebra-declaration.schema.json`에 정의합니다. 규율 작성 키워드 5개는 이 선언
IR로 컴파일되며, 선언을 직접 작성하는 `declare` 블록은 변환 없이 그대로 전달합니다.

| 항목            | 보장하는 이름                                                             |
| --------------- | ------------------------------------------------------------------------- |
| 블록            | `sources`, `scope`, `supply`, `extract`, `relate`, `witness`              |
| 메커니즘 17개   | [메커니즘 표](./declaration-language/index.ko.md#mechanisms)에 있는 이름  |
| 관계 7개        | `empty`, `nonEmpty`, `equal`, `subset`, `implies`, `ordered`, `unchanged` |
| 조합 연산자 3개 | `union`, `onlyIn`, `intersect`                                            |
| 축 4개          | `change`, `world`, `history`, `actor`                                     |

`algebra-declaration.schema.json`을 따르는 독립 선언에는 `discipline`이 필수입니다. 설정 파일에서는
항목의 `id`가 선언 이름이므로 `declare` 블록에서 `discipline`을 생략합니다.

<a id="guaranteed-cli"></a>
### CLI와 프로세스

`pdks`, `pdks-memory`, `pdks-claude-code`, `pdks-codex`, `pdks-antigravity`의 문서화된 하위 명령과
플래그를 보장합니다.

각 실행 파일은 `--version` 또는 `-V`를 유일한 인자로 받습니다. stdout에 `<binary-name> <version>`과
줄바꿈을 출력하고 `0`으로 종료합니다.

`pdks covenant check`는 stdout에 아무것도 출력하지 않습니다. 종료 코드는 다음과 같습니다.

| 종료 코드 | 의미                                                      |
| --------- | --------------------------------------------------------- |
| `0`       | 판정이 차단하지 않았습니다.                               |
| `2`       | 위반을 차단했거나 사용법, 설정, 로드 오류가 발생했습니다. |
| `3`       | 입력을 읽지 못하여 아무것도 판정하지 않았습니다.          |

`schema/covenant-input.schema.json`의 입력 구조와 `schema/memory-search-output.schema.json`의
`memory search --json` 출력 구조를 보장합니다. [입력 IR과 스키마](./packages/core.ko.md),
[`pdks covenant check`](./cli/covenant-check.ko.md)를 참고하세요.

<a id="guaranteed-sdks"></a>
### SDK

| SDK                                                           | 보장하는 함수                                         |
| ------------------------------------------------------------- | ----------------------------------------------------- |
| [TypeScript `@polydeukes/sdk-ts`](./packages/sdk-ts.ko.md)    | `checkCovenant`, `checkChangeSet`, `memorySearch`     |
| [Rust crate `polydeukes-sdk`](./packages/sdk-rust.ko.md)      | `check_covenant`, `check_change_set`, `memory_search` |
| [Python 패키지 `polydeukes-sdk`](./packages/sdk-python.ko.md) | `check_covenant`, `check_change_set`, `memory_search` |

각 SDK가 내보내는 spec, verdict, outcome 타입도 보장합니다.

세 SDK 모두 선택적 JSON 필드 추가는 Minor 변경입니다. Rust SDK에서 스키마로 생성한 `ir`과 `memory`의
타입에는 `#[non_exhaustive]`가 붙습니다. 구조체는 `::builder()`로 필드를 설정한 뒤 `try_into()?`로
생성합니다. `FileChange::Create` 같은 기존 열거형 변형이나 직접 작성한 `*Spec` 구조체에 필드를
추가하려면 Major 릴리스가 필요합니다.

<a id="guaranteed-telemetry"></a>
### 텔레메트리

기본 로그 경로는 `.polydeukes/roi.log`이며 `telemetry.logPath`로 설정합니다.

각 줄에는 탭으로 구분한 필드가 4개 또는 5개 있습니다. 순서대로 타임스탬프, 이벤트, 레이블, 대상,
선택적인 다섯 번째 필드입니다. `skipped`의 다섯 번째 필드는 건너뛴 이유입니다. 다른 이벤트에서는
증인(witness)을 담은 JSON 배열입니다.

| 항목            | 보장하는 값                                                            |
| --------------- | ---------------------------------------------------------------------- |
| 이벤트 6개      | `passed`, `blocked`, `witnessed`, `advised`, `skipped`, `unattributed` |
| 건너뛴 이유 3개 | `no-observation`, `config-fault`, `supply-pass`                        |

이벤트 이름이나 건너뛴 이유를 추가하는 것은 Minor 변경입니다. `pdks`와 외부 로그 처리 도구는 형식이
올바른 행에서 모르는 이벤트 이름을 만나면 그 행을 무시해야 합니다. `skipped` 행에서는 처음 보는
이유도 빈 문자열이 아니면 허용해야 합니다. 두 경우 모두 형식 오류로 처리하지 않습니다.

[텔레메트리 행 읽기](./cli/covenant-check.ko.md#reading-rows)를 참고하세요.
[`pdks gain --json`의 키(`schemaVersion: 1`)](./cli/gain.ko.md#gain-json)를 보장합니다.

<a id="not-guaranteed"></a>
## 보장하지 않는 대상

다음은 어느 릴리스에서든 변경할 수 있습니다.

- 사람이 읽는 stderr와 stdout의 문구와 형식입니다. 계약으로 문서화한 부분 문자열과 `--json` 출력은
  제외합니다.
- `pdks explain`과 `pdks gain`의 텍스트 배치입니다. 프로그램에서는 `pdks gain --json`을 사용하세요.
  `pdks explain`은 JSON 출력을 제공하지 않습니다.
- 내부 런타임 파일(`.polydeukes/*-sessions/`, `.polydeukes/memory-log.jsonl`)과 파생 IR 스냅샷인
  `.polydeukes/generated.yaml`의 출력 형식입니다(이 스냅샷은 읽기 전용으로 사용하세요. 판정기는
  런타임 정본으로 읽지 않습니다).

<a id="upgrade-skill"></a>
## 작성 스킬 업그레이드

어댑터의 `init`은 기존 `discipline-draft` 스킬을 덮어쓰지 않습니다. 새 스킬을 받으려면 기존
`discipline-draft/SKILL.md`를 삭제하고 [어댑터의 init을 다시 실행하세요](./cli/init.ko.md).

<a id="upgrade-v0-30"></a>
## v0.28.x · v0.29.x에서 v0.30.0으로 업그레이드

v1.0.0에서 계약을 동결하기 전의 1.0 미만 minor 릴리스에서는 설정 계약이 바뀔 수 있습니다. v0.30.0은
설정을 단일 루트 파일로 통합하고 보호 경계를 파일 전체 잠금에서 항목 단위 잠금으로 전환합니다.

- **파일 전체 `self-mod` 잠금을 `policy-lock`으로 대체합니다.** v0.28.x와 v0.29.x에서는 발견된 루트
  설정 파일이 `protectedPaths`에 자동으로 추가되어 파일 전체가 `self-mod`로 잠겼습니다.
  v0.30.0에서는 파일 편집 도구를 통한 루트 설정 파일 수정을 `policy-lock`이 규율·정책 블록 단위로
  판정합니다. `shell-mod`는 루트 설정 파일을 언급하는 셸 명령을 계속 차단합니다. 파일 전체
  `self-mod` 잠금이 여전히 필요하면 루트 설정 파일 이름을 `protectedPaths`에 명시적으로 추가하세요.
- **전역 기본값 `locked: false`와 단방향 잠금.** `locked`를 생략하면 규율과 정책 블록 모두 기본값이
  `false`이므로, v0.28.x나 v0.29.x에서 업그레이드한 기존 항목은 잠기지 않은 상태로 시작합니다.
  잠금은 한 방향으로만 강화할 수 있습니다. `false`에서 `true`로 올리는 변경은 증인 없이 허용하지만,
  `true`에서 `false`로 풀거나 약화·삭제·이름 변경·정규화 IR 변경을 하면 `policy-lock` 위반에
  해당합니다. 세션에서는 `--enforce` 설정과 관계없이 차단하며 사람이 증인 밸브를 열면 허용합니다.
  `--diff`에서는 `--enforce` 설정을 따르며 기본값은 `advise`이고, 변경 집합 표면에는 증인 밸브가
  없습니다. 업그레이드 직후 `pdks explain`을 실행해 활성 규율을 확인하고 안전 핵심 규율과 정책
  블록에 `locked: true`를 설정하세요.
- **`witness` 신뢰 루트를 암묵적으로 보호합니다.** 규율이나 정책 블록이 하나라도 `locked: true`로
  설정되면 `witness` 블록을 수정·삭제·추가하는 변경도 같은 세션 및 `--diff` 기준으로 `policy-lock`
  위반에 해당합니다.
- **`delegation` 키가 제거되었습니다.** v0.30.0에서는 최상위 `delegation` 키와 예약 ID
  `delegation-review`를 제거했으며, `delegation` 키가 남아 있는 설정은 로드에 실패합니다. 기존 위임
  파일에 있던 규율을 루트 `disciplines` 목록으로 직접 옮기고 `delegation` 키를 삭제한 뒤, 안전 핵심
  항목에 `locked: true`를 설정하세요.

[설정](./configuration/index.ko.md), [선언 언어](./declaration-language/index.ko.md),
[CLI](./cli/covenant-check.ko.md), [SDK 레퍼런스](./packages/core.ko.md#consumer-contract)를
참고하세요.
