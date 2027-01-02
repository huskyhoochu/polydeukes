# AI가 AGENTS.md의 지시를 따르지 않으면 어떻게 하나요?

[English](./claude-md.md) · **한국어**

`AGENTS.md`나 `CLAUDE.md`에 “커밋 검사를 절대 건너뛰지 마세요”라고 적었는데도 AI 코딩 에이전트가
`git commit --no-verify`를 시도하거나 자동 생성된 파일을 직접 수정할 수 있습니다. 프롬프트 문서는
모델의 행동을 안내할 뿐 실행 전에 도구 호출을 검사하지 않습니다. `AGENTS.md`와 `CLAUDE.md` 지시를
결정적으로 강제하고 파일 쓰기나 명령 실행 전에 에이전트를 차단하려면 Claude Code, Codex CLI,
Antigravity의 `PreToolUse` 훅 같은 실행 전 검사가 필요합니다.

<a id="check-instruction"></a>
## 지시가 전달됐는지 확인하세요

1. 사용하는 도구가 [AGENTS.md](https://agents.md/)를 지원하는지 확인하세요. 예를 들어 Claude
   Code에서는 [CLAUDE.md](https://code.claude.com/docs/en/memory)도 확인합니다.
2. 작업 디렉터리에 적용되는 지침과 하위 디렉터리의 예외, 충돌하는 지시를 확인하세요.
3. 기대하는 행동과 허용할 예외를 구체적으로 적으세요. “깔끔하게 작성하세요”처럼 사람마다 판단이
   다르면 코드 예시와 이유가 도움이 됩니다.

<a id="stop-command"></a>
## PreToolUse 훅으로 AGENTS.md와 CLAUDE.md 강제하기

`AGENTS.md`나 `CLAUDE.md`에 “절대”를 여러 번 써도 명령 실행 직전에 검사하는 절차가 생기지는
않습니다. 도구 전체를 제한하려면 호스트 권한 설정을, 파일이 저장된 뒤 코드에 남은 문제를 찾으려면
[린터, 테스트, Git 훅](../when-to-use-polydeukes.ko.md)을 먼저 쓰세요.

특정 파일 편집이나 셸 명령을 실행 전에 막아야 한다면 해당 지시를 `polydeukes.config.yaml`의
Polydeukes **규율**(discipline)과 **약속**(covenant)으로 옮기세요.

1. [어댑터를 연결](./connect-surfaces.ko.md)해 Claude Code, Codex CLI, Antigravity의 `PreToolUse`
   훅이 도구 호출을 실행 전에 `pdks`로 전달하게 합니다.
2. [커밋 훅 규율](../recipes/hooks-stay-armed.ko.md)이나
   [생성된 마이그레이션 규율](../recipes/migrations-are-generated.ko.md) 같은 레시피를 적용합니다.
3. 일반 작업은 허용되고 금지된 요청만 차단되는지 확인하세요. 연결되지 않은 터미널의 명령은 판정할 수
   없습니다.

Polydeukes는 여러 호스트 어댑터에서 하나의 선언형 YAML 파일을 사용합니다. 호스트가 사람이 보낸
메시지의 증거를 제공하는 세션에서만 **증인**(witness) 토큰으로 예외를 승인할 수 있습니다. 기본적으로
`pdks`는 판정 결과를 탭으로 구분해 `.polydeukes/roi.log`에 기록합니다. 자세한 내용은
[다른 도구와의 비교](../when-to-use-polydeukes.ko.md#comparison-axes)를 참고하세요.

이미 설정했는데도 판정 기록이 없다면
[연결 문제를 진단하세요](../troubleshooting.ko.md#diagnose-setup).
