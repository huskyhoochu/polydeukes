# Polydeukes 문서

[English](./README.md) · **한국어**

[설치하기](./how-to/install.ko.md) · [문제 해결하기](#help) · [명령어 찾기](#reference-cli)

<a id="choose-a-tool"></a>

<a id="start-here"></a>
## 시작

1. [Polydeukes를 설치](./how-to/install.ko.md)하고 `pdks --version`으로 버전을 확인하세요.
2. [Claude Code](./how-to/connect-surfaces.ko.md#claude-code),
   [Codex CLI](./how-to/connect-surfaces.ko.md#codex),
   [Antigravity](./how-to/connect-surfaces.ko.md#antigravity), [Git](./how-to/git-hooks.ko.md) 중
   사용하는 도구를 연결하세요.
3. [실제 호출이 기록되는지 확인](./how-to/connect-surfaces.ko.md#what-to-check)한 뒤
   [프로젝트를 설정하세요](./how-to/configure-project.ko.md).

프로젝트를 건드리지 않고 시험하려면
[모의 쓰기 요청 두 건을 비교해 보세요](./tutorials/first-judgment.ko.md).

<a id="guides"></a>
## 가이드

- [AI가 AGENTS.md의 지시를 따르지 않을 때](./how-to/claude-md.ko.md)
- [스킬로 규율을 만들거나 직접 작성하기](./how-to/write-disciplines.ko.md#discipline-draft)
- [위반을 알릴지 차단할지 정하기](./how-to/configure-project.ko.md#choose-advise-or-block)

<a id="help"></a>
### 문제 해결

[호출 차단](./troubleshooting.ko.md#opening-a-blocked-call) ·
[검사 건너뜀](./troubleshooting.ko.md#reading-verdict) · [전체 증상](./troubleshooting.ko.md)

<a id="recipes"></a>
## 레시피

[자동 생성된 SQL 파일 보호하기](./recipes/migrations-are-generated.ko.md)부터 시작하거나
[레시피 전체](./recipes/index.ko.md)를 살펴보세요. 규율을 복사하기 전에 사용 중인 호스트가 필요한
근거를 제공하는지 확인하세요.

<a id="memory"></a>
## Polydeukes Memory

프로젝트의 결정과 근거를 마크다운에 기록하고 로컬에서 검색합니다. 기억 기능은 별도로 설치할 수
있습니다.

[설치와 첫 검색](./how-to/use-memory.ko.md) · [검색 아키텍처와 동작 원리](./concepts/memory.ko.md) ·
[검색 벤치마크](./concepts/memory-benchmarks.ko.md)

<a id="further-reading"></a>

<a id="concepts"></a>
## 핵심 개념

[규율과 약속의 차이](./concepts/judgment.ko.md#terms)부터 살펴보세요. 규율은 개발자가 정한 작업
관행이고, 약속은 그중 판정기가 확인할 수 있는 조건입니다.

[도입 기준](./when-to-use-polydeukes.ko.md) · [설계 배경](./why-polydeukes.ko.md) ·
[이름에 담긴 이야기](./story.ko.md)

<a id="the-shape-of-the-thing-in-one-page"></a>

<a id="shape-of-the-thing"></a>
### 판정기와 실행 도구

호스트 어댑터는 도구 호출을 Rust 판정기 `pdks`에 전달합니다. SDK도 같은 판정기를 호출합니다.

<a id="two-surfaces"></a>
### 판정 시점

세션에서는 실행 전에 도구 호출을 검사합니다. Git에서는 편집 후 변경 사항을 검사합니다. 각 검사에
필요한 근거는 [판정 모델](./concepts/judgment.ko.md)에서 확인하세요.

<a id="reference"></a>
## 참조

<a id="reference-configuration"></a>
### 설정과 스키마

[설정 키, 강제 수준, 증인 설정](./reference/configuration/index.ko.md)

<a id="reference-declaration-language"></a>
#### 선언과 입력

[선언 언어](./reference/declaration-language/index.ko.md) ·
[입력과 스키마](./reference/packages/core.ko.md)

<a id="reference-cli"></a>
### CLI 명령어

- 설정 · [`pdks init`](./reference/cli/init.ko.md) · [`pdks explain`](./reference/cli/explain.ko.md)
- 판정 · [`pdks covenant check`](./reference/cli/covenant-check.ko.md) ·
  [종료 코드](./reference/cli/covenant-check.ko.md#covenant-check-results) ·
  [`pdks gain`](./reference/cli/gain.ko.md)
- 검색 · [`pdks docs`](./reference/cli/docs.ko.md) · [`pdks memory`](./reference/cli/memory.ko.md)

<a id="reference-hosts"></a>
### 호스트와 어댑터

[호스트별 근거 비교](./reference/host-support.ko.md) ·
[Claude Code](./reference/packages/adapter-claude-code.ko.md) ·
[Codex](./reference/packages/adapter-codex.ko.md) ·
[Antigravity](./reference/cli/init.ko.md#init-antigravity)

<a id="reference-packages"></a>
### 실행 파일과 SDK

[pdks](./reference/packages/polydeukes.ko.md) · [pdks-memory](./reference/packages/memory.ko.md) ·
[TypeScript](./reference/packages/sdk-ts.ko.md) · [Rust](./reference/packages/sdk-rust.ko.md) ·
[Python](./reference/packages/sdk-python.ko.md)

<a id="reference-maintenance"></a>
### 유지보수

[호환성](./reference/compatibility.ko.md) · [이전 버전에서 옮기기](./how-to/migrate-to-rust.ko.md) ·
[문서 기여](./contributing.ko.md)
