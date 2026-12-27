# 설치하고 첫 판정 확인하기

[English](./first-judgment.md) · **한국어**

새 예제 프로젝트에서 보호된 파일과 일반 파일에 대한 쓰기 요청을 판정합니다.

<a id="claude-code"></a>

## Claude Code 연동 설치와 첫 쓰기 요청 검사

이미 보호된 프로젝트가 아닌 곳에서, 자신의 터미널로 다음 명령을 실행하세요.

```sh
mkdir pdks-example
cd pdks-example
git init
```

두 실행 파일 `pdks`와 `pdks-claude-code`가 이미 `PATH`에 있으면 이 블록은 건너뛰세요. 다른 설치
경로(crates.io, npm, PyPI)는 [설치 안내의 경로 절](../how-to/install.ko.md#routes)을 보세요.

```sh
brew install huskyhoochu/polydeukes/pdks
brew install huskyhoochu/polydeukes/pdks-claude-code
```

이제 Claude Code 연동을 등록하세요.

```sh
pdks-claude-code init
```

설치기는 초기 설정, `.claude/settings.json`의 훅 등록, 문서 안내, `discipline-draft` 스킬을 만들고
텔레메트리 파일을 Git 추적에서 제외하도록 설정합니다. 기존 설정과 다른 훅 처리 항목도 그대로 둡니다.

아래 JSON은 Claude Code가 `.claude/settings.json`에 쓰기 전에 보내는 이벤트를 흉내 냅니다. 이 입력을
어댑터에 보내 설치한 판정기가 해당 요청을 어떻게 처리하는지 확인하세요.

```sh
printf '%s\n' '{"hook_event_name":"PreToolUse","tool_name":"Write","tool_input":{"file_path":".claude/settings.json","content":"{}"}}' \
  | pdks-claude-code hook --project-root "$PWD" --pdks "$(command -v pdks)"
printf 'exit=%s\n' "$?"
tail -n 5 .polydeukes/roi.log
```

로그에서 `blocked`를 찾으세요. 보호된 파일에 대한 쓰기 요청을 차단했다는 뜻입니다. 종료 코드는
`exit=2`이며, stderr에는 보호 경로를 알려 주는 메시지가 나옵니다. 이 명령은 판정만 요청하며
**실제로 파일을 쓰지 않습니다**. 설정 파일은 그대로이므로 되돌릴 변경도 없습니다.

이번에는 보호 목록 밖의 경로로 같은 검사를 하세요.

```sh
printf '%s\n' '{"hook_event_name":"PreToolUse","tool_name":"Write","tool_input":{"file_path":"example.txt","content":"hello"}}' \
  | pdks-claude-code hook --project-root "$PWD" --pdks "$(command -v pdks)"
printf 'exit=%s\n' "$?"
tail -n 5 .polydeukes/roi.log
```

초기 설정에서는 `exit=0`과 `passed` 행이 나와야 합니다. 이 명령도 파일을 쓰지는 않습니다. 설치된
판정기로 차단할 요청과 허용할 요청을 각각 확인한 것입니다.

앞의 직접 검사는 Claude Code 없이도 실행되지만, 실제 세션을 관측하려면 Claude Code가 필요합니다.
실제 도구 호출에 훅을 적용하려면 이 프로젝트에서 Claude Code를 여세요. 일반 텍스트 파일을 만들도록
요청한 뒤 `.polydeukes/roi.log`에 새 행이 생기는지 확인하세요. 앞의 직접 호출 검사만으로는 특정
호스트 세션이 훅 등록을 읽었다고 판단할 수 없습니다.

**처음 설정을 바꾸기 전에 확인하세요.** 기본적으로 파일 도구의 편집 결과를 불러올 수 있고 잠금을
모두 유지하면 통과합니다. 설정 파일을 언급하는 셸 명령은 읽기 전용임을 확인할 수 있어야
`shell-mod`를 통과합니다. 차단된 편집을 허용하려면 `witness.token`을 확인하고 사람이 직접 메시지 첫
줄에 그 토큰만 입력합니다. 초기 토큰은 `pdks witness`이며 유효 시간은 10분입니다. 증인(witness)
밸브는 판정기가 차단한 결과에만 적용됩니다. 에이전트가 사람을 대신해 메시지를 공급할 수는 없습니다.
자신의 터미널에서 의도한 설정 변경을 직접 수행해도 됩니다.

패키지나 설정을 읽지 못해 검사가 실패하면 자신의 터미널에서 지목된 파일을 고치거나 패키지를 다시
설치합니다. 밸브를 조립하는 단계에 이르기 전에 발생한 오류는 증인으로 해결할 수 없습니다.
[설정 오류](../troubleshooting.ko.md#invalid-config)와
[판정기 로드
실패](../troubleshooting.ko.md#judge-cannot-be-loaded)를
참고하세요.

<a id="next-step"></a>

## 실제 프로젝트에 적용하기

- [프로젝트 설정](../how-to/configure-project.ko.md)에서 위반을 권고로 둘지 차단할지 정합니다.
- Codex, [git pre-commit 훅](../how-to/git-hooks.ko.md)은
  [관측 표면 연결](../how-to/connect-surfaces.ko.md)을 참고합니다.
- [규율 작성](../how-to/write-disciplines.ko.md) 예제를 실행하고, 권고 결과를 확인한 뒤 차단 여부를
  결정합니다.

종료 코드만으로 모든 관측 결과를 알 수는 없습니다. `advised`나 `skipped`가 있어도 exit 0일 수
있습니다. 진단 메시지와
[판정 결과
어휘](../troubleshooting.ko.md#reading-verdict)를
함께 확인하세요.
