# `pdks init`

[English](./init.md) · **한국어**

프로젝트 루트에서 설정을 만들고, 설치한 어댑터로 호스트를 연결합니다. 각 init은 현재 디렉터리에
설치합니다.

<a id="init-syntax"></a>
## 문법

```sh
pdks init
pdks-claude-code init
pdks-codex init
pdks-antigravity init
```

어댑터는 선택 설치입니다. [설치 안내](../../how-to/install.ko.md)를 참고하세요.

<a id="init-common"></a>
## 프로젝트 설정

새로 만든 `polydeukes.config.yaml`을 커밋하세요. `disciplines:` 주석 예제는 문장으로 적은 초안과
`src/` 아래에 추가한 TODO 줄을 찾는 규율 작성 키워드 `forbid.added`를 보여 줍니다.
`enforce: advise`와 `locked: false`로 시작하세요. 새 설정을 만들면 `locks:` 요약이 출력됩니다.
`pdks explain`으로 다시 확인할 수 있습니다.

init은 `.gitignore`에 `.polydeukes/`를 추가합니다. 어댑터 init은 등록 파일을 보호합니다. 기존
YAML·YML·JSON 루트는 유지하며 루트가 여러 개면 거부합니다.

<a id="init-claude-code"></a>
## claude-code

```sh
pdks-claude-code init
```

`pdks init`을 실행하고 `PreToolUse`를 등록합니다. 보호 경로는
`.claude/settings.json, .claude/settings.local.json`입니다. 등록에는 프로젝트 루트, 어댑터, PATH에서
찾은 판정기의 절대 경로가 들어갑니다. 다른 도구의 핸들러와 사용자 설정을 유지합니다.

`.claude/rules/polydeukes.md`와 `discipline-draft` 스킬을 없을 때 만듭니다. Claude Code를 다시 열어
실제 호출의 새 텔레메트리 행을 확인합니다.

<a id="init-codex"></a>
## codex

```sh
pdks-codex init
```

`pdks init`을 실행하고 `PreToolUse, PostToolUse, SessionEnd`를 등록합니다. 보호 경로는
`.codex/hooks.json, .codex/config.toml`입니다. 등록에는 프로젝트 루트, 어댑터, PATH에서 찾은
판정기의 절대 경로가 들어갑니다. 다른 도구의 핸들러와 사용자 설정을 유지합니다.

`.agents/skills/discipline-draft/SKILL.md`가 없으면 생성합니다.

Codex `/hooks`에서 정의를 승인합니다. Codex 0.172.0에서 실제 측정한 결과, PostToolUse는
`.polydeukes/codex-sessions/`에 주 에이전트와 각 서브에이전트의 도구 이력을 각자의 증거 파일로
저장하며, 주 세션의 SessionEnd에서 `pdks-codex`가 그 세션의 주 에이전트와 모든 서브에이전트 증거
파일을 함께 지웁니다. [사람 증거 행](../host-support.ko.md#human-evidence)을 확인하고, 호스트에 사람
채널이 없으면 보호 편집은 소유자 터미널에서 합니다.

<a id="init-antigravity"></a>
## antigravity

```sh
pdks-antigravity init
```

`pdks init`을 실행하고 `.agents/hooks.json`을 `protectedPaths`에 추가합니다. 이 파일의 `polydeukes`
아래에 `PreToolUse`, `PostToolUse`, `PostInvocation`, `Stop`을 등록합니다.
`.agents/skills/discipline-draft/SKILL.md`가 없으면 생성합니다.

<a id="init-results"></a>
## 결과와 경로 변경

성공은 exit 0, 인자·설정·쓰기 오류는 exit 2입니다. 프로젝트나 실행 파일을 옮기면 init을 다시
실행하고 호스트 신뢰를 확인합니다. 등록에는 `onFailure`나 `|| exit 2`가 없습니다. 어댑터가 시작되지
않으면 호스트가 조용히 호출을 진행할 수 있습니다. 어댑터가 판정기를 시작하지 못하면 설치 안내를
출력하고 호출을 진행합니다. 실제 판정 여부는 로그로 확인하세요.

옛 TypeScript 핸들러와 `.mjs` 파일은 자동 삭제되지 않습니다.
[이행 절차](../../how-to/migrate-to-rust.ko.md#hooks)를 따르세요. 쓰기 실패 뒤에는 일부 파일이 남을
수 있으므로 오류를 고치고 다시 실행합니다.

<a id="init-examples"></a>
## 직접 검사

```sh
pdks-claude-code hook --project-root /absolute/project --pdks /absolute/bin/pdks < event.json
```

두 경로는 절대 경로이며 플래그 순서를 유지합니다. 이 명령은 도구를 실행하지 않고 이벤트를
판정합니다.
[첫
판정](../../tutorials/first-judgment.ko.md)에서
완전한 예제를 실행하세요.

<a id="init-see-also"></a>
## 관련 문서

[Connection guide](../../how-to/connect-surfaces.ko.md)
