# Polydeukes 문서

[English](./README.md) · **한국어**

Polydeukes는 Claude Code, Codex CLI, Antigravity에서 AI가 파일을 편집하거나 명령을 실행하기 전에
검사하는 오픈소스 도구입니다.

- **처음 사용하시나요?** [설치 방법](./how-to/install.ko.md)을 확인하거나 예제 프로젝트에서
  [두 가지 쓰기 요청을 판정해 보세요](./tutorials/first-judgment.ko.md).
- **작업이 막혔나요?** [증상별 해결 방법](#help)이나
  [판정 기록 읽는 법](./troubleshooting.ko.md#reading-verdict)을 확인하세요.
- **정확한 값이 필요한가요?** [설정 키](#reference-configuration),
  [종료 코드](./reference/cli/covenant-check.ko.md#covenant-check-results),
  [호스트별 지원 범위](./reference/host-support.ko.md)를 찾아보세요.

<a id="choose-a-tool"></a>

<a id="start-here"></a>
## 시작

1. [판정기를 설치](./how-to/install.ko.md)하고 `pdks --version`으로 버전이 출력되는지 확인하세요.
2. [Claude Code](./how-to/connect-surfaces.ko.md#claude-code),
   [Codex CLI](./how-to/connect-surfaces.ko.md#codex),
   [Antigravity](./how-to/connect-surfaces.ko.md#antigravity) 중 사용하는 도구를 연결하세요.
   [Git이나 CI](./how-to/git-hooks.ko.md)에는 판정기만 필요합니다.
3. [실제 호출을 확인하세요](./how-to/connect-surfaces.ko.md#what-to-check). 기본 설정에서는 해당
   호출의 기록이 `.polydeukes/roi.log`에 새로 생깁니다.
4. [프로젝트를 설정](./how-to/configure-project.ko.md)하고 허용할 예와 위반할 예로
   [규율 하나를 시험하세요](./how-to/write-disciplines.ko.md#authoring).

도입을 검토 중이라면 [지침, 훅, 린터와 어떻게 다른지](./when-to-use-polydeukes.ko.md) 비교해 보세요.

<a id="guides"></a>
## 가이드

- [위반을 알릴지 차단할지 정하기](./how-to/configure-project.ko.md#choose-advise-or-block)
- [스테이징한 변경이나 풀 리퀘스트 검사하기](./how-to/git-hooks.ko.md)
- [프로젝트 기억에서 이전 결정 찾기](./how-to/use-memory.ko.md)

<a id="help"></a>
### 증상별 해결 방법

- [Claude Code가 CLAUDE.md 지침을 무시합니다](./how-to/claude-md.ko.md).
- [도구 호출이 차단됐습니다](./troubleshooting.ko.md#opening-a-blocked-call).
  [커밋이 막혔습니다](./troubleshooting.ko.md#blocked-commit).
- [검사를 건너뛰었습니다](./troubleshooting.ko.md#reading-verdict).
  [설정 변경 후 훅이 작동하지 않습니다](./troubleshooting.ko.md#invalid-config).
- [문제 해결 전체 보기](./troubleshooting.ko.md)

<a id="recipes"></a>
## 레시피

[자동 생성된 SQL 파일 보호하기](./recipes/migrations-are-generated.ko.md)부터 시작하거나
[레시피 전체](./recipes/index.ko.md)를 살펴보세요. 규율을 복사하기 전에 사용 중인 호스트가 필요한
근거를 제공하는지 확인하세요.

<a id="further-reading"></a>

<a id="concepts"></a>
## 핵심 개념

[판정 모델과 관측 한계](./concepts/judgment.ko.md)에서 규율이 확인할 수 있는 범위를 읽고,
[설계 설명](./why-polydeukes.ko.md)에서 프로젝트의 설계 근거를 읽으세요.
[Polydeukes의 이야기](./story.ko.md)에서는 쌍둥이자리 신화에서 이름을 따온 이유를 소개합니다.

[프로젝트 기억](./concepts/memory.ko.md)에서 어떤 변경이 팀원에게 보이는지 확인하세요.

<a id="the-shape-of-the-thing-in-one-page"></a>

<a id="shape-of-the-thing"></a>
### 한 페이지로 보는 구조

**에이전트 호출과 Git diff를 하나의 판정기로 검사합니다.** Claude Code, Codex CLI, Antigravity
어댑터는 도구 호출을 관측값으로 바꿔 Rust 실행 파일 `pdks`에 전달합니다. Git diff는 `pdks`가 직접
받습니다. TypeScript, Rust, Python SDK도 이 실행 파일을 호출합니다. 선택 확장인 `pdks-memory`는
프로젝트 문서를 검색합니다.

**약속(covenant)은 개발자가 쌓아 온 관행을 에이전트에게 전달합니다.** 예를 들어 원본 스키마는 수정할
수 있어도 자동 생성된 마이그레이션 파일은 직접 고치지 못하도록 규율을 정할 수 있습니다.

**판정과 차단은 별도로 정합니다.** 선언된 규율은 적용 범위에 해당하는 호출을 판정합니다.
기본값으로는 위반 사유를 기록하고 호출을 계속합니다. 위반을 차단하려면 항목에 `enforce: block`을
설정합니다. 프레임워크 자체의 보호 기능은 세션 호출을 기본으로 차단합니다.

**판정 결과를 기록합니다.** `.polydeukes/roi.log`에 판정 결과와 관련 정보가 쌓입니다. 이 로그로
위반, 건너뛴 검사, 예상과 다른 결과를 조사할 수 있습니다. [설계 설명](./why-polydeukes.ko.md)에서는
기록을 바탕으로 프로젝트를 개선한 과정을 다룹니다.
[Polydeukes가 맞는 경우와 다른 도구가 맞는 경우](./when-to-use-polydeukes.ko.md)에서 검사에 맞는
도구를 고를 수 있습니다.

<a id="two-surfaces"></a>
### 언제 검사하나요?

- **세션**에서는 어댑터가 도구 실행 전에 호출 내용을 판정기에 전달합니다.
  [에이전트 연결 방법](./how-to/connect-surfaces.ko.md)을 확인하세요.
- **변경 집합**에서는 판정기가 Git diff를 읽습니다.
  [로컬이나 CI에서 검사](./how-to/git-hooks.ko.md)하고 종료 코드로 다음 작업을 결정하세요.

<a id="reference"></a>
## 참조

정확한 키와 종료 코드가 필요하면 참조 문서를 사용하세요.

<a id="reference-configuration"></a>
### 설정

[설정 참조](./reference/configuration/index.ko.md)에서 `polydeukes.config.yaml`의 키와 강제 수준,
규율 목록, 증인 설정을 확인합니다.

<a id="reference-cli"></a>
### CLI 명령어

| 명령어                                                        | 용도                                                      |
| ------------------------------------------------------------- | --------------------------------------------------------- |
| [`pdks covenant check`](./reference/cli/covenant-check.ko.md) | 입력 IR이나 unified diff를 판정하고 결과와 종료 코드 확인 |
| [`pdks init`](./reference/cli/init.ko.md)                     | 프로젝트 설정 생성                                        |
| [`pdks explain`](./reference/cli/explain.ko.md)               | 등록된 규율과 강제 수준 확인                              |
| [`pdks gain`](./reference/cli/gain.ko.md)                     | 텔레메트리 판정 분포 · 권고 소비율 · 미발화 규율 요약     |
| [`pdks docs`](./reference/cli/docs.ko.md)                     | 설치된 문서 검색과 조회                                   |
| [`pdks memory`](./reference/cli/memory.ko.md)                 | 현재 마크다운 문서를 검색하고 원문 조회                   |

<a id="reference-hosts"></a>
### 호스트와 어댑터

[호스트 지원](./reference/host-support.ko.md)

| 패키지                                                               | 담당 기능                                                                               |
| -------------------------------------------------------------------- | --------------------------------------------------------------------------------------- |
| [`pdks-claude-code`](./reference/packages/adapter-claude-code.ko.md) | Claude Code 세션 표면. 훅 페이로드를 입력 IR로 변환                                     |
| [`pdks-codex`](./reference/packages/adapter-codex.ko.md)             | Codex 세션 표면. 패치로 바뀌는 파일마다 원소 하나를 만들어 훅 페이로드를 입력 IR로 변환 |
| [`pdks-antigravity`](./reference/host-support.ko.md#capabilities)    | Antigravity 세션 훅이 도구 호출을 판정기 입력으로 변환                                  |

<a id="reference-packages"></a>
### SDK와 실행 파일

| 패키지                                                             | 담당 기능                                                                                                |
| ------------------------------------------------------------------ | -------------------------------------------------------------------------------------------------------- |
| [`polydeukes` (`pdks` CLI)](./reference/packages/polydeukes.ko.md) | 패키지 계약과 그 안에 있는 판정기. 서브커맨드는 [`reference/cli/`](./reference/cli/covenant-check.ko.md) |
| [`pdks-memory`](./reference/packages/memory.ko.md)                 | 현재 마크다운에서 답을 계산하는 선택 확장입니다                                                          |
| [`@polydeukes/sdk-ts`](./reference/packages/sdk-ts.ko.md)          | TypeScript에서 판정기를 호출하고 결과를 처리하는 방법                                                    |

[Rust SDK](./reference/packages/sdk-rust.ko.md) ·
[Python
SDK](./reference/packages/sdk-python.ko.md)

<a id="reference-declaration-language"></a>
### 고급 참조

[선언 언어 참조](./reference/declaration-language/index.ko.md)에서 소스, 추출 단계, 조합 연산, 관계,
메커니즘의 전체 문법과 제약을 확인합니다.

| 패키지                                              | 담당 기능                                  |
| --------------------------------------------------- | ------------------------------------------ |
| [입력 IR / 스키마](./reference/packages/core.ko.md) | 프로토콜, 입력 IR, 설정 스키마, 텔레메트리 |

<a id="reference-maintenance"></a>
### 정책과 유지보수

[호환성 정책](./reference/compatibility.ko.md)

| 하고 싶은 일                                    | 안내                                        |
| ----------------------------------------------- | ------------------------------------------- |
| Node 판정기·이전 단일 실행 파일 업그레이드 안내 | [Rust 이행](./how-to/migrate-to-rust.ko.md) |
| 문서 작성과 유지                                | [문서 기여](./contributing.ko.md)           |
