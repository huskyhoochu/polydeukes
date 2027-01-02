# 설치하고 첫 판정 확인하기

[English](./first-judgment.md) · **한국어**

연습용 Git 프로젝트와 POSIX 셸을 사용합니다. 모의 요청 두 건은 Claude Code를 열지 않고 확인할 수
있습니다.

<a id="claude-code"></a>
## 연습용 프로젝트 만들기

[설치 안내](../how-to/install.ko.md)에 따라 `pdks`와 `pdks-claude-code`를 설치하세요. 보호된
프로젝트 밖에서 터미널을 열고 실행하세요.

```sh
mkdir pdks-example
cd pdks-example
git init
pdks-claude-code init
```

[초기 설정 명령](../reference/cli/init.ko.md#init-claude-code)은 기본 설정 파일을 만들고
`.claude/settings.json`에 훅을 등록합니다.

<a id="compare-writes"></a>
## 두 쓰기 요청 비교하기

> 같은 터미널에서 모의 `PreToolUse` 이벤트를 보내세요. 두 요청 모두 파일을 쓰지 않습니다.

**보호된 설정 파일**

```sh
printf '%s\n' '{"hook_event_name":"PreToolUse","tool_name":"Write","tool_input":{"file_path":".claude/settings.json","content":"{}"}}' \
  | pdks-claude-code hook --project-root "$PWD" --pdks "$(command -v pdks)"
printf 'exit=%s\n' "$?"
tail -n 5 .polydeukes/roi.log
```

보호된 경로와 `exit=2`가 출력되고 로그에 `blocked`가 기록됩니다.

**일반 파일**

```sh
printf '%s\n' '{"hook_event_name":"PreToolUse","tool_name":"Write","tool_input":{"file_path":"example.txt","content":"hello"}}' \
  | pdks-claude-code hook --project-root "$PWD" --pdks "$(command -v pdks)"
printf 'exit=%s\n' "$?"
tail -n 5 .polydeukes/roi.log
```

`exit=0`과 `passed`가 보이면 성공입니다. `advised`와 `skipped`도 종료 코드가 0일 수 있으므로
[판정 기록](../troubleshooting.ko.md#reading-verdict)을 함께 확인하세요.

<a id="live-session"></a>
## 실제 Claude Code 세션 확인하기

앞에서는 어댑터를 직접 호출했습니다. 훅 등록까지 확인하려면 `pdks-example`에서 Claude Code를 열고
Write 도구로 `example.txt`를 만들도록 요청하세요.

`.polydeukes/roi.log`에서 이 파일의 기록이 **한 줄 더** 생겼는지 확인하세요. 없다면
[훅 등록](../how-to/connect-surfaces.ko.md#claude-code)과
[판정기 경로](../troubleshooting.ko.md#judge-cannot-be-loaded)를 확인하세요.

<a id="next-step"></a>
## 내 프로젝트에 적용하기

[호스트나 Git을 연결](../how-to/connect-surfaces.ko.md)하고
[프로젝트를 설정](../how-to/configure-project.ko.md)한 뒤
[규율 하나를 시험하세요](../how-to/write-disciplines.ko.md#discipline-draft).

설정 편집이 차단되면 직접 터미널에서 작업하거나
[증인 절차](../troubleshooting.ko.md#opening-a-blocked-call)를 따르세요.
[잘못된 설정](../troubleshooting.ko.md#invalid-config)은 먼저 복구하세요.
