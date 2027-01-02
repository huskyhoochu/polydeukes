# Claude Code가 CLAUDE.md를 무시하면 어떻게 하나요?

[English](./claude-md.md) · **한국어**

Claude Code가 `CLAUDE.md`에서 “커밋 훅을 항상 실행한다”를 읽고도 `git commit --no-verify`를 시도할
수 있습니다. 이 파일은 Claude에 작업 맥락을 알려 줍니다. Git이 실행되기 직전에 명령을 검사하는
기능은 없습니다.

<a id="check-instruction"></a>
## 지침을 읽었는지 확인하기

세션에서 `/memory`를 실행하세요. 어떤 파일을 읽었는지, 편집 중인 디렉터리에 해당 지침이 적용되는지,
다른 파일과 내용이 충돌하는지 확인합니다. 하위 디렉터리의 `CLAUDE.md`는 Claude가 그 안의 파일을 읽을
때 불러올 수 있습니다. [Claude Code 메모리 문서](https://code.claude.com/docs/en/memory)에서 범위를
확인하세요.

<a id="stop-command"></a>
## 명령을 어디서 막을지 정하기

도구 사용을 일괄 제한하려면 Claude Code 권한 설정을 쓰세요. 명령 내용에 따라 차단하려면
[PreToolUse 훅](https://code.claude.com/docs/en/hooks#pretooluse)에서 호출 직전에 검사할 수
있습니다. Git의 pre-commit 훅은 자신을 건너뛰는 커밋을 검사할 기회가 없습니다.

1. [판정기와 Claude Code 어댑터를 설치](./install.ko.md)하고 프로젝트 루트에서
   `pdks-claude-code init`을 실행해 [훅을 연결](./connect-surfaces.ko.md#claude-code)합니다.
2. `polydeukes.config.yaml`에 [커밋 훅 규율](../recipes/hooks-stay-armed.ko.md)을 추가합니다.
   일치하는 명령을 거부하려면 `enforce: block`을 유지하세요. 조언으로 설정하면 실행이 계속됩니다.
3. 레시피의 예시로 일반 커밋과 검사를 건너뛰는 커밋을 비교하세요. 이 규율은 후자에만 일치해야
   합니다.

어댑터가 전달받은 호출만 검사합니다. 별도 터미널에서 실행한 명령까지 포함해 모든 변경에 적용해야
하는 검사는 CI에서도 실행하세요.
