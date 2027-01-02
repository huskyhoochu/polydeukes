# Claude Code 훅, Codex CLI, Antigravity, Git 연결하기

[English](../how-to/connect-surfaces.md) · **한국어**

[판정기와 어댑터를 설치](./install.ko.md)하고 프로젝트 루트에서 사용하는 도구의 명령을 실행한 뒤
[연결을 확인하세요](#what-to-check). [Git](#change-set-surface)에는 판정기만 필요합니다.

<a id="claude-code"></a>
## Claude Code 연결하기

```sh
pdks-claude-code init
```

훅은 즉시 적용될 수 있습니다. 현재 세션에서 다음 호출의 텔레메트리를 확인하세요. 기록이 없으면
프로젝트를 다시 열고 다시 확인하세요. 증인 밸브 지원은
[사람 증거 행](../reference/host-support.ko.md#human-evidence)을 참고하세요.

[등록 상세](../reference/cli/init.ko.md#init-claude-code)

<a id="codex"></a>
## Codex CLI 연결하기

```sh
pdks-codex init
```

`/hooks`에서 정의를 승인하세요. Code Mode의 중첩 호출이 훅에 닿는지는 Codex 버전에 따라 다르므로,
실제 중첩 호출이 판정되는지 확인하세요. 대화 기록 파일은 읽지 않습니다. 증인 밸브 지원은
[사람 증거 행](../reference/host-support.ko.md#human-evidence)을 참고하세요. 보호 변경은 사용자
터미널에서 수행하세요.

[등록 상세](../reference/cli/init.ko.md#init-codex)

<a id="antigravity"></a>
## Antigravity 연결하기

```sh
pdks-antigravity init
```

`.agents/hooks.json`에 `polydeukes` 항목이 생겼는지 확인하세요. Antigravity에서 프로젝트를 열고
[도구 호출을 확인하세요](#what-to-check). 규율을 고를 때는
[호스트별 지원 범위](../reference/host-support.ko.md)를 참고하세요.

[등록 상세](../reference/cli/init.ko.md#init-antigravity)

<a id="change-set-surface"></a>
## Git에 스테이징한 변경 검사하기

```sh
git diff --cached --no-color --no-ext-diff --no-textconv --no-renames --src-prefix=a/ --dst-prefix=b/ | pdks covenant check --diff
```

- 기본값에서는 보호 경로 위반을 포함해 위반 사유를 알리고 종료 코드 0을 반환합니다.
- 보호 경로와 `block` 규율의 위반에 종료 코드 2를 반환하려면 `--enforce block`을 추가하세요.
  [훅이나 CI](./git-hooks.ko.md)에서 이 코드를 확인하도록 설정하세요.
- 판정 준비 오류는 종료 코드 2, 입력을 읽지 못한 경우는 3입니다. Git 검사에서는 증인을 요청하지
  않습니다.

<a id="what-to-check"></a>
## 연결 확인하기

`pdks explain`으로 어떤 규율을 불러왔는지 확인하세요. 이어서 연결한 환경에서 직접 검사하세요.

- **에이전트**를 연결한 연습용 프로젝트에서 새 텍스트 파일을 만들도록 요청하세요. 기본 설정에서는
  `.polydeukes/roi.log`에 해당 파일 이름이 적힌 행이 생깁니다. 없다면 프로젝트의 훅 등록과 승인
  여부, [실행 파일 경로](../troubleshooting.ko.md#executable-path)를 확인하고 새 파일로 다시
  시도하세요.
- **Git**에서 변경 사항을 스테이징한 뒤 [검사 명령](#change-set-surface)을 실행하세요.
  [종료 코드와 판정 기록](../reference/cli/covenant-check.ko.md#covenant-check-results)을 함께
  확인하세요. 종료 코드가 0이어도 권고나 건너뛴 검사가 있을 수 있습니다.

특정 규율이 실행됐는지 확인하려면 [판정 기록](../troubleshooting.ko.md#reading-verdict)에서 그
규율의 ID를 찾으세요.

추적 중인 파일의 작업 내용을 확인하려면 `git diff HEAD | pdks covenant check --diff`를 실행하세요.
풀 리퀘스트에서는 `git diff <base>..<head> | pdks covenant check --diff`로 비교할 커밋을 지정하세요.

<a id="witness-and-recovery"></a>
## 차단된 세션 복구하기

호스트가 [사람의 발화 기록](../reference/host-support.ko.md#human-evidence)을 제공하면
[증인 절차](../troubleshooting.ko.md#opening-a-blocked-call)를 따르세요. 제공하지 않으면 보호된
파일을 직접 터미널에서 수정하세요.

프로젝트나 실행 파일을 옮겼다면 [다시 등록](../reference/cli/init.ko.md#init-results)하고 호스트
승인과 실제 호출을 확인하세요.

<a id="linked-worktrees"></a>
## 연결된 Git 작업 트리

연결된 작업 트리의 쓰기 요청은 등록한 프로젝트의 설정으로 판정하고 해당 프로젝트에 기록합니다. 보호
경로는 파일의 절대 경로로 확인합니다. 프로젝트 상대 경로를 쓰는 `target.path` 패턴은 적용되지
않습니다.
