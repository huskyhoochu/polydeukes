# AI가 AGENTS.md의 지시를 따르지 않으면 어떻게 하나요?

[English](./claude-md.md) · **한국어**

`AGENTS.md`에 “커밋 검사를 절대 건너뛰지 마세요”라고 적었는데도 AI가 `git commit --no-verify`를
시도할 수 있습니다. 지시를 읽었는지와 실행 전에 위반을 막을 수 있는지는 별개의 문제입니다.

<a id="check-instruction"></a>
## 지시가 전달됐는지 확인하세요

1. 사용하는 도구가 [AGENTS.md](https://agents.md/)를 지원하는지 확인하세요. 예를 들어 Claude
   Code에서는 [CLAUDE.md](https://code.claude.com/docs/en/memory)도 확인합니다.
2. 작업 디렉터리에 적용되는 지침과 하위 디렉터리의 예외, 충돌하는 지시를 확인하세요.
3. 기대하는 행동과 허용할 예외를 구체적으로 적으세요. “깔끔하게 작성하세요”처럼 사람마다 판단이
   다르면 코드 예시와 이유가 도움이 됩니다.

<a id="stop-command"></a>
## 같은 실수가 반복된다면

“절대”를 여러 번 써도 명령 실행 직전에 검사하는 절차가 생기지는 않습니다. 도구 전체를 제한하려면
호스트 권한 설정을, 코드에 남은 문제를 찾으려면 [린터나 테스트](../when-to-use-polydeukes.ko.md)를
먼저 쓰세요.

특정 커밋 명령을 실행 전에 막으려면 [어댑터를 연결](./connect-surfaces.ko.md)하고
[커밋 훅 규율](../recipes/hooks-stay-armed.ko.md)을 적용하세요. 일반 커밋은 허용되고 검사를 건너뛰는
요청만 차단되는지 레시피로 확인하세요. 연결되지 않은 터미널의 명령은 판정할 수 없습니다.

이미 설정했는데도 판정 기록이 없다면
[연결 문제를 진단하세요](../troubleshooting.ko.md#diagnose-setup).
