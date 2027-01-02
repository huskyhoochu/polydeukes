# Polydeukes

**한국어** · [English](./README.md) · [polydeukes.dev](https://polydeukes.dev/ko/)

[![Ask DeepWiki](https://deepwiki.com/badge.svg)](https://deepwiki.com/huskyhoochu/polydeukes)

Polydeukes는 Claude Code, Codex CLI, Antigravity에서 AI가 파일을 편집하거나 명령을 실행하기 전에
검사하는 오픈소스 도구입니다. Claude Code에서는 `CLAUDE.md`에 적어 둔 개발 규율을 `PreToolUse`
훅으로 검사할 수 있는 조건으로 선언합니다. Git 변경 사항을 검사하고 로컬 기억에서 프로젝트 결정을
찾을 수도 있습니다.

[Claude Code가 CLAUDE.md를 무시하면 어떻게 하나요?](./docs/how-to/claude-md.ko.md)

<a id="quick-start"></a>
## 빠른 시작 (Quick start)

[네 설치 경로](./docs/how-to/install.ko.md) 중 하나를 선택합니다. Homebrew 예제입니다.

```sh
brew install huskyhoochu/polydeukes/pdks
brew install huskyhoochu/polydeukes/pdks-claude-code
```

첫 명령은 Rust 판정기를, 둘째 명령은 선택 확장인 Claude Code 어댑터를 설치합니다. Codex는
`pdks-codex`, Antigravity는 `pdks-antigravity`, 프로젝트 기억(memory)은 `pdks-memory`를 각각
설치합니다.

### 1. 에이전트 연결

프로젝트 루트에서 실행하세요. 새 프로젝트에서는 에이전트에게 `init`을 맡겨도 됩니다. 기존 훅이
설치를 차단하면 에이전트 세션 밖의 터미널에서 직접 실행하세요.

```sh
pdks-claude-code init
# Codex 확장을 설치했다면:
# pdks-codex init
# Antigravity 확장을 설치했다면:
# pdks-antigravity init
```

Claude Code에서는 `init` 직후 현재 세션에서도 훅이 적용될 수 있습니다. 다음 도구 호출이
`.polydeukes/roi.log`에 남는지 확인하세요. 행이 없으면 프로젝트를 다시 열고 시도하세요. Codex에서는
`/hooks`에서 승인한 뒤 확인하세요. Git diff만 검사한다면 `pdks init`을 실행하세요.

### 2. 첫 규율 설정하기

모든 규율은 루트 설정의 `disciplines` 목록에 둡니다. 세션 밖의 터미널에서 생성된
`polydeukes.config.yaml`을 스테이징하고 커밋하세요. 그래야 복구할 때 Git `HEAD`의 정상 설정을
기준으로 삼을 수 있습니다. 세션에서는 `shell-mod`가 이 파일의 `git add`도 차단할 수 있습니다.

설정을 불러오지 못하면 훅이 `pdks docs`까지 차단할 수 있습니다. 본인 터미널에서
`pdks docs show troubleshooting --lang ko --section invalid-config`를 실행하세요. Git `HEAD`에서
설정을 불러올 수 있으면 Edit 한 번으로 [설정을 복구](./docs/troubleshooting.ko.md#invalid-config)할
수 있습니다. 현재 디스크 내용에서 시작해 설정 파일 하나만 유효하게 고치고 `HEAD`의 잠금을 모두
유지하세요. 아직 설정을 커밋하지 않았거나 커밋한 설정을 불러올 수 없다면 세션 밖에서 직접 고친 뒤
`pdks explain`으로 확인하고 커밋하세요.

생성된 `polydeukes.config.yaml`을 편집기에서 여세요. `protectedPaths`와 `witness` 설정은 유지하세요.
사람의 메시지를 공급하는 세션에서는 보호 경로나 `block`으로 설정한 규율이 호출을 차단할 때 사람이
최상위 `witness` 토큰으로 증인 밸브(witness valve)를 열어 호출을 허용할 수 있습니다. 로그에는 이
판정 결과가 `witnessed`로 기록됩니다.

아래 `disciplines` 목록을 추가하거나, 이미 목록이 있다면 항목만 덧붙이세요. 생성된 예제의 주석을
해제해도 됩니다. 이 경우 아래의 `no-new-todo-lines` 대신 활성 규율 ID인 `no-todo-in-shipped-code`를
사용하세요. 두 예제 모두 `src/`에서 같은 `TODO` 줄의 등장 횟수가 늘어나면 알려 줍니다.

```yaml
disciplines:
  - id: "no-new-todo-lines"
    why: "소스에 줄을 추가하기 전에 TODO를 해결합니다."
    enforce: advise
    forbid:
      added:
        files: "^src/"
        pattern: ".*TODO.*"
        message: "이 TODO를 해결하세요: {value}"
```

앞뒤 공백을 제거한 줄 전체를 비교합니다. 기존 TODO를 그대로 둔 편집은 이 약속을 지킵니다. 같은 줄을
복제하거나, 문구를 바꾸거나, 다른 TODO 줄을 추가하면 권고를 기록합니다. 파일 수정 시
[diff 검사](./docs/reference/cli/covenant-check.ko.md#diff-translation)는 삭제한 줄과 추가한 줄을
비교합니다. 세션 편집은 변경 전후 파일 내용 전체를 비교합니다.

`advise`는 위반을 기록하고 작업을 계속 진행합니다. 위반한 세션 호출을 멈추려면 `enforce: block`을
선택하세요. diff 검사에서도 차단 항목을 적용하려면 명령에 `--enforce block`을 붙이세요.

세션에서 설정 파일을 언급하는 셸 명령은 읽기 전용임을 확인할 수 없으면 `shell-mod`가 차단합니다.
기본적으로 파일 도구로 편집한 결과를 불러올 수 있고 잠금을 모두 유지하면 통과합니다. 차단된 편집을
허용하려면 [증인 밸브 절차](./docs/how-to/connect-surfaces.ko.md#witness-and-recovery)를 따르세요.
Claude Code에서는 설치된 `discipline-draft` 스킬에 문제를 설명하면 규율 항목 작성을 도와줍니다.

### 3. 결과 확인하기

```sh
pdks explain
git diff HEAD | pdks covenant check --diff
```

`explain`은 두 표면 모두에서 컴파일한 `no-new-todo-lines`를 `declare`로 표시합니다. 위반을
확인하려면 `src/` 아래 Git이 추적 중인 파일에 `// TODO: quick-start check` 줄을 새로 추가하고 diff
명령을 다시 실행하세요. 규율 이름이 담긴 진단 메시지, `.polydeukes/roi.log`의 `advised` 행, 종료
코드 0을 확인할 수 있습니다. 로그의 `witnesses` 목록에 규율을 어긴 줄이 담깁니다. 추가한 줄을 지우고
다시 실행해 진단 메시지가 사라지는지 확인하세요.

이어서 [다른 규율 예제](./docs/how-to/write-disciplines.ko.md),
[pre-commit
연결](./docs/how-to/connect-surfaces.ko.md#change-set-surface)을
읽거나, `pdks docs`로 설치된 판본의 문서를 확인하세요.

<a id="supported-platforms"></a>
## 지원 플랫폼

| 호스트      | 실행 파일          | 설치 또는 연결                         |
| ----------- | ------------------ | -------------------------------------- |
| Claude Code | `pdks-claude-code` | 어댑터 설치 후 `pdks-claude-code init` |
| Codex CLI   | `pdks-codex`       | 어댑터 설치 후 `pdks-codex init`       |
| Antigravity | `pdks-antigravity` | 어댑터 설치 후 `pdks-antigravity init` |
| Git         | `pdks`             | 판정기만 설치하고 `pdks init`          |

미리 빌드한 실행 파일은 macOS arm64, Linux x64, Linux arm64, Windows x64, Windows arm64를
지원합니다. Homebrew는 macOS arm64와 Linux에서 사용하고, Windows에서는 npm, PyPI, `cargo binstall`,
GitHub Release 압축본 중 하나로 설치하세요. 호스트별 증거는
[호스트 지원](./docs/reference/host-support.ko.md), 설치 방법은
[설치 안내](./docs/how-to/install.ko.md)를 확인하세요.

<a id="status-and-cli"></a>
## 현재 상태와 CLI

Rust 본체와 선택 확장 네 개, TypeScript·Rust·Python SDK를 제공합니다. 판정은 기본적으로 권고를
기록하며, 작성자가 규율별로 차단을 선택합니다. 설정과 등록 경로의 보호는 별도로 동작합니다.

v1.0.0부터 적용하는 [호환성 정책](./docs/reference/compatibility.ko.md)은 v1.x 릴리스가 호환성을
유지하는 범위를 정의합니다.

Node 판정기나 이전 단일 실행 파일에서 업그레이드한다면
[이행 안내](./docs/how-to/migrate-to-rust.ko.md)를 따르세요.

```sh
pdks init
pdks explain
git diff --cached | pdks covenant check --diff
git diff main...HEAD | pdks covenant check --diff
pdks docs install
pdks docs search 'configuration'
```

기억 확장을 설치하고 문서 모음을 설정한 뒤에는 `pdks memory search <질의>`와
`pdks memory show <ID>`로 근거를 찾습니다.
[사용
예제](./docs/how-to/use-memory.ko.md)를
따라 하세요.

<a id="what-it-is"></a>
## 무엇인가

개발자는 테스트를 먼저 쓰고, 커밋 전에 결과를 확인하고, 중요한 결정을 기록해 왔습니다. Polydeukes는
이런 관행을 AI 코딩 파트너에게 전하는 규율 프레임워크입니다.

파일 이름을 어떻게 짓는지, 다른 패키지를 어디까지 참조해도 되는지 개발자가 약속(covenant)으로
정합니다. Polydeukes는 에이전트의 작업이 그 기준을 벗어날 때 권고하거나 차단합니다. 판정을
통과했다고 해서 설계가 좋은지까지 알 수는 없습니다. 왜 규율을 선물이라고 부르는지
[이름에 담긴 이야기](./docs/story.ko.md)에서 읽어 보세요.

설계는 실제 운영 중인 모노레포의 AI 개발 장치에서 출발했습니다. 그 장치를 범용 규율 프레임워크로
분리할 수 있는지 분석한 결과가 청사진의 바탕이 되었습니다.

<a id="thin-core-and-packages"></a>
## 실행 파일과 SDK

| 구성 요소                | 역할                                      |
| ------------------------ | ----------------------------------------- |
| `pdks`                   | 설정, 판정, 설명, 내장 문서               |
| `pdks-claude-code`       | Claude Code 이벤트 번역과 훅 등록         |
| `pdks-codex`             | Codex 이벤트 번역, 도구 이력, 훅 등록     |
| `pdks-antigravity`       | Antigravity 이벤트 번역과 훅 등록         |
| `pdks-memory`            | 현재 마크다운 조회, 링크와 로컬 사용 이력 |
| `@polydeukes/sdk-ts`     | TypeScript 프로세스 클라이언트            |
| `polydeukes-sdk` (crate) | Rust 프로세스 클라이언트                  |
| `polydeukes-sdk` (PyPI)  | Python 프로세스 클라이언트                |

<a id="design-blueprint"></a>
## 설계 원칙

어댑터가 관측 증거를 공급하고 판정기는 선언된 약속과 비교합니다. 증거가 없으면 그 한계를 결과로
드러냅니다. [설계 설명](./docs/why-polydeukes.ko.md)은 관측 경계, 증인 밸브, 권고와 차단의 이유를
설명합니다.

<a id="documents"></a>
## 문서

[`docs/README.ko.md`](./docs/README.ko.md)는 문서 색인입니다. 아래 목록과 함께 프레임워크의 동작을
한 페이지로 요약했습니다. 필요한 문서 유형을 골라 읽으면 됩니다.

<a id="tutorials-and-guides"></a>
### 튜토리얼과 가이드

| 문서                                                                           | 내용                                                                           |
| ------------------------------------------------------------------------------ | ------------------------------------------------------------------------------ |
| [`docs/tutorials/first-judgment.ko.md`](./docs/tutorials/first-judgment.ko.md) | 첫 판정 확인 — 설치하고 Claude Code를 연결한 뒤 보호된 파일의 편집 요청을 판정 |
| [`docs/how-to/connect-surfaces.ko.md`](./docs/how-to/connect-surfaces.ko.md)   | 세션과 변경 집합 표면 연결, Codex 포함                                         |
| [`docs/how-to/configure-project.ko.md`](./docs/how-to/configure-project.ko.md) | 프로젝트 파일, IDE 지원, advise와 block                                        |
| [`docs/how-to/write-disciplines.ko.md`](./docs/how-to/write-disciplines.ko.md) | 추가된 줄 검사로 시작하는 실전 선언 예제                                       |
| [`docs/troubleshooting.ko.md`](./docs/troubleshooting.ko.md)                   | fail-closed 상태, 증인 밸브, 텔레메트리 로그                                   |

<a id="reference-layer"></a>
### 레퍼런스

| 문서                                                                                                   | 내용                                                                |
| ------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------- |
| [`docs/reference/configuration/index.ko.md`](./docs/reference/configuration/index.ko.md)               | 설정 레퍼런스 — 모든 키와 각 키의 규칙·함정                         |
| [`docs/reference/declaration-language/index.ko.md`](./docs/reference/declaration-language/index.ko.md) | 선언 언어 참조 — 모든 소스, 추출 단계, 관계, 메커니즘의 문법과 제약 |
| [`docs/reference/packages/polydeukes.ko.md`](./docs/reference/packages/polydeukes.ko.md)               | 패키지 레퍼런스 — 서브커맨드와 종료 코드, 패키지 계약               |
| [호환성 정책](./docs/reference/compatibility.ko.md)                                                    | v1.0.0부터 적용하는 v1.x 호환성 계약                                |

<a id="why-and-the-journal"></a>
### 배경과 릴리스

| 문서                                                                    | 내용                                                                                     |
| ----------------------------------------------------------------------- | ---------------------------------------------------------------------------------------- |
| [Polydeukes 소개 글](https://funes-days.com/dev/polydeukes-open-source) | 개발자가 funes-days 블로그에 쓴 프로젝트 소개                                            |
| [`docs/story.ko.md`](./docs/story.ko.md)                                | 이름의 유래와 설계 철학 (창업자 서사)                                                    |
| [`docs/why-polydeukes.ko.md`](./docs/why-polydeukes.ko.md)              | 왜 Polydeukes인가? — 설계 백서. 원칙과 그 원칙을 만든 실패 사례, 각 결정을 뒷받침한 측정 |
| [`CHANGELOG.md`](./CHANGELOG.md)                                        | 마일스톤별 릴리스 노트                                                                   |

<a id="license"></a>
## 라이선스

[MIT](./LICENSE)

<a id="learning-path"></a>
## 가이드 읽는 순서

처음 사용하는 사람은 **설치 → 첫 판정 → 연결·설정 → 규율 작성** 순서로 시작하세요.

| 하고 싶은 일                | 안내                                                      |
| --------------------------- | --------------------------------------------------------- |
| 설치 경로와 확장 선택       | [설치](./docs/how-to/install.ko.md)                       |
| 정상·차단 결과를 직접 보기  | [첫 판정](./docs/tutorials/first-judgment.ko.md)          |
| 에이전트·Git·CI에 연결      | [표면 연결](./docs/how-to/connect-surfaces.ko.md)         |
| 반복되는 실수를 규율로 표현 | [규율 작성](./docs/how-to/write-disciplines.ko.md)        |
| 결정과 근거를 다시 찾기     | [기억 사용](./docs/how-to/use-memory.ko.md)               |
| 프로그램에서 판정 호출      | [SDK와 참조 문서](./docs/README.ko.md#reference-packages) |
| 건너뜀·차단·설치 오류 해결  | [문제 해결](./docs/troubleshooting.ko.md)                 |

전체 학습 경로와 명령별 참조는 [문서 홈](./docs/README.ko.md)에 있습니다.
