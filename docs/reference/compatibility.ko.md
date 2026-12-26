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

<a id="guaranteed"></a>
## 보장 대상

<a id="guaranteed-configuration"></a>
### 설정

설정 파일은 `schema/polydeukes.schema.json`을 따릅니다. 파일 이름은 `polydeukes.config.yaml`,
`polydeukes.config.yml`, `polydeukes.config.json` 중 하나입니다.

| 항목                                | 보장하는 이름                                                                                                                |
| ----------------------------------- | ---------------------------------------------------------------------------------------------------------------------------- |
| 최상위 키 9개                       | `$schema`, `delegation`, `protectedPaths`, `adapters`, `memory`, `telemetry`, `disciplines`, `sessionDisciplines`, `witness` |
| 항상 예약된 규율(discipline) ID 6개 | `self-mod`, `shell-mod`, `transcript-mod`, `covenant-check`, `shell-unjudgeable`, `baseline`                                 |

[설정 레퍼런스](./configuration/index.ko.md)를 참고하세요.

`delegation.mode: review`를 사용하면 `delegation-review`도 예약됩니다.

<a id="guaranteed-declarations"></a>
### 선언 언어

선언 계약은 `schema/algebra-declaration.schema.json`에 정의합니다.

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
- 내부 런타임 파일인 `.polydeukes/*-sessions/`와 `.polydeukes/memory-log.jsonl`입니다.
- 1.0 이후에 계획한 선택 작업인 ledger, verify, 정의 시점 평가입니다. v1.0 계약에 포함하지 않습니다.
  하위 호환성을 유지하는 v1.x 추가 기능으로 계획합니다.

[설정](./configuration/index.ko.md), [선언 언어](./declaration-language/index.ko.md),
[CLI](./cli/covenant-check.ko.md), [SDK 레퍼런스](./packages/core.ko.md#consumer-contract)를
참고하세요.
