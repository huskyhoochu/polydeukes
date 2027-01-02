# Claude Code 훅, Codex CLI, Antigravity, Git 연결하기

[English](../how-to/connect-surfaces.md) · **한국어**

[판정기와 어댑터를 설치](./install.ko.md)한 뒤 프로젝트 루트에서 사용하는 호스트의 명령을
실행하세요. 도구 실행 전에 검사하려면 [Claude Code](#claude-code), [Codex CLI](#codex),
[Antigravity](#antigravity) 중 하나를 연결하세요. 변경 사항만 검사하려면 판정기만 설치하고
[Git](#change-set-surface)을 사용하세요. 설정이 끝나면 [실제 호출을 확인하세요](#what-to-check).

Claude Code와 Codex는 기존 설정과 다른 훅을 유지하며 프로젝트와 실행 파일의 절대 경로를 등록합니다.
위치가 바뀌면 [다시 등록하세요](../reference/cli/init.ko.md#init-results).

등록한 프로젝트의 git worktree 안에서 일어나는 쓰기는 파일의 절대 경로로, 등록한 프로젝트의 설정에
따라 판정합니다. 보호 항목은 그대로 일치하지만, 프로젝트 기준 `target.path` 정규식으로 범위를 정한
규율은 적용되지 않습니다. 판정 행은 등록한 프로젝트의 telemetry에 남습니다.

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

스테이징한 변경을 이력으로 기록하기 전에 Git에서 판정하려면 이 표면을 사용합니다.

```sh
git diff --cached --no-color --no-ext-diff --no-textconv --no-renames --src-prefix=a/ --dst-prefix=b/ | pdks covenant check --diff
```

직접 실행하거나 CI 또는 커밋 훅에서 실행할 수 있습니다. 훅 도구 설정과 훅 없이 실행하는 방법은
[git에서 변경 집합 판정 실행하기](./git-hooks.ko.md)를 참고하세요.

판정기는 종료 코드 0, 2, 3(입력을 읽지 못함) 중 하나만 내고 사람에게 묻지 않습니다. 기본값에서는
`protectedPaths` 위반을 포함한 이 표면의 모든 위반이 stderr에 진단 한 줄을 남기고 행으로 기록되며
종료 코드 0입니다. 스테이징된 관문 파일 변경은 이미 세션 표면에서 판정을 받았거나 사람이 직접 한
것이고, 이 표면에는 사람이 답할 밸브가 없기 때문입니다. `protectedPaths` 위반이나 `enforce: block`
항목의 위반을 종료 코드 2로 받으려면 명령에 `--enforce block`을 붙입니다. 커밋을 멈출지는 훅 배선이
정합니다. 훅이 종료 코드를 따르도록 설정하세요. 조립 실패는 언제나 종료 코드 2입니다.

<a id="witness-and-recovery"></a>
## 증인으로 의도한 변경 다시 시도하기

호스트가 [사람 증거](../reference/host-support.ko.md#human-evidence)를 제공하는 세션에서는 설정된
토큰을 메시지 첫 줄에 단독으로 보낸 뒤 의도한 변경을 재시도할 수 있습니다. 증인 밸브는 차단 결과
뒤에 확인하며 TTL 안에서만 적용됩니다. 호스트가 사람 증거를 제공하지 않으면 사용자 터미널에서 보호
변경을 수행하세요. 변경 집합 표면에는 증인 프롬프트가 없으며 훅이 exit code에 따라 커밋을
처리합니다.

실행 파일 부재·신뢰 미승인·비활성 훅은 증인으로 복구하지 못합니다. 경로와 호스트 승인을 고친 뒤 실제
호출·telemetry를 다시 확인하세요.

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
