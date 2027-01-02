# Polydeukes 문제 해결

[English](./troubleshooting.md) · **한국어**

세션에서 복구 명령까지 차단하면 세션 밖의 터미널에서 직접 실행하세요.

[판정 결과와 차단 원인](#reading-verdict) · [커밋과 변경 사항 검사](#diagnose-git) ·
[설치와 연결 복구](#diagnose-setup) · [설정 파일 문제 해결](#diagnose-config)

<a id="reading-verdict"></a>
## 판정 결과 읽기

| 기록           | 의미                                                                                                                                             |
| -------------- | ------------------------------------------------------------------------------------------------------------------------------------------------ |
| `passed`       | 관측한 입력을 판정했으며 약속(covenant)을 지켰습니다.                                                                                            |
| `blocked`      | 위반 때문에 작업을 멈췄습니다.                                                                                                                   |
| `witnessed`    | 차단 결과가 나왔지만 증인 밸브를 통해 작업을 허용했습니다.                                                                                       |
| `advised`      | 위반을 기록하되 작업을 멈추지 않았습니다. 두 표면 모두에서 나올 수 있습니다.                                                                     |
| `skipped`      | 적용 범위가 일치한 등록을 판정할 수 없었습니다. 정상 판정이 아닙니다.                                                                            |
| `unattributed` | 기준 상태와 비교해 판정으로 설명되지 않는 보호 대상의 변경을 발견했거나, 유효한 기준 상태를 읽지 못했습니다. 판정 결과가 아니라 관측 기록입니다. |

판정은 기본적으로 `.polydeukes/roi.log`에 추가됩니다. `telemetry.logPath`로 위치를 바꿀 수 있습니다.
로그 쓰기에 실패하더라도 판정 결과는 바뀌지 않습니다. 종료 코드 0은 작업을 계속해도 된다는 뜻이지
모든 규율을 지켰다는 뜻은 아닙니다.

편집한 파일이 규율의 범위 밖이어도 `passed covenant-check` 행이 남을 수 있습니다. 세션에서 호출에
대한 개별 판정이 없을 때 이 행을 기록합니다. 특정 규율이 적용됐는지 확인하려면 그 규율의 레이블을
찾으세요. 일반적인 편집에서는 호스트가 보낸 `file_path`를 그대로 써서 절대 경로가 찍힐 수 있습니다.
규율 행에는 프로젝트 기준 상대 경로가 찍힐 수 있습니다. 셸 호출처럼 호스트가 `file_path`를 제공하지
않으면 `passed covenant-check` 행의 대상 열에 `-`가 표시됩니다.

`unattributed baseline`은 대상 열을 확인하세요. 첫 실행에 기준 상태가 없으면 기준 파일 자체가 표시될
수 있습니다. 보호 파일이 표시됐다면 기준 상태 이후의 변경을 설명할 판정을 찾지 못했다는 뜻입니다. 이
행으로는 누가 변경했는지 알 수 없습니다.

<a id="shell-mod"></a>
### 읽기 명령이 차단되는 이유

`without read-only proof`는 `shell-mod`가 명령에서 보호 경로를 발견했지만 읽기만 한다고 확인할 수
없었다는 뜻입니다. `cat`, `grep`, `git diff`도 보호 경로를 언급하면 차단될 수 있습니다. 세션 밖의
본인 터미널에서 파일을 확인하세요.

<a id="opening-a-blocked-call"></a>
## 차단된 호출을 증언으로 허용하기

호스트가 [사람 증거](./reference/host-support.ko.md#human-evidence)를 제공하는 세션에서 설정된 증인
토큰을 인간 메시지의 첫 줄에 단독으로 입력한 뒤, 유효 시간 안에 다시 시도합니다. 보호 대상을
의도적으로 편집하기 전에 입력해도 됩니다. 먼저 한 번 차단돼야 하는 것은 아닙니다. 토큰은 비밀이
아니며, 밸브는 사람이 직접 입력했는지 확인하고 차단 판정에만 적용됩니다. 증언으로 허용한 호출은
`witnessed` 행을 새로 남깁니다. 앞서 기록한 `blocked` 행을 고치는 것이 아닙니다.

밸브가 열 수 있었던 차단을 열지 않았다면, 차단 메시지의 마지막 줄이 그 이유를 알려 줍니다.
`no witness is configured`는 `witness: { token, ttlMinutes }`를 추가할 설정 파일을 알려 주며,
추가하기 전까지는 어떤 메시지로도 차단을 허용할 수 없습니다.
`a person can open this for <n> minutes`는 밸브가 설정돼 있지만 유효 시간 안에 토큰 메시지가 없다는
뜻입니다. 여기에 `the last witness expired at <time>`이 붙으면 토큰을 보낸 적은 있지만 유효 시간이
지났으므로 다시 보내야 합니다. 이 줄에는 토큰이 들어가지 않습니다.

실행 파일 누락이나 잘못된 설정처럼 판정을 시작하지 못하게 하는 오류는 증인으로 해결할 수 없습니다.

<a id="codex-witness"></a>
### Codex 증인

`/hooks`에서 등록을 승인한 뒤 실제 호출과 telemetry를 확인하세요. 신뢰는 정의의 hash에 연결되므로
경로가 바뀌면 재승인이 필요할 수 있습니다. 호스트의 증거는
[사람 증거](./reference/host-support.ko.md#human-evidence)와
[이력 범위](./reference/host-support.ko.md#history-scope) 행을 참고하세요. 불안정한 대화 기록 파일은
읽지 않습니다. 필요한 보호 변경은 사용자 터미널에서 수행하세요.

<a id="diagnose-git"></a>
## 커밋과 변경 사항 검사

훅이 커밋을 중단했는지, 판정에 필요한 근거가 없었는지 구분하세요.

<a id="blocked-commit"></a>
### 커밋이 차단됐을 때

변경 집합 표면은 사람에게 묻지 않습니다. 기본값에서는 모든 판정에 종료 코드 0을 내고 위반을
`advised`로 기록합니다. 종료 코드 2는 검사를 `--enforce block`으로 실행했을 때(보호 경로나
`enforce: block` 항목의 위반) 또는 판정 자체가 불가능할 때만 냅니다. 커밋을 멈출지는 훅 배선이
정합니다. 종료 코드를 따르는 훅은 커밋을 멈추고, 무시하는 훅은 멈추지 않습니다. Git은 커밋 실패를
다른 0이 아닌 코드로 알릴 수도 있습니다.

일반 규율 항목은 자신이 `enforce: block`을 적고 검사가 `--enforce block`으로 실행될 때만 작업을
멈춥니다. 설정에는 기본값 `advise`인 항목을 일괄 차단으로 바꾸는 것이 없습니다. 수준 변경은 정책을
바꾸는 결정이지 필수 복구 절차가 아닙니다. 판정된 위반을 통과시키려면 설정이 아니라 훅 명령에서
`--enforce block`을 빼세요. 행은 그대로 남습니다.

<a id="skipped-rows-on-the-change-set-surface"></a>
### 변경 집합 표면의 미판정 기록

`disciplines:` 목록 하나에 규율을 작성하세요. 읽는 증거에 따라 판정할 표면이 자동으로 정해집니다.
파일 내용과 경로는 두 표면에서, 명령줄·대화 기록·주체·생성 기록(sidecar)은 세션에서만 판정합니다.
`changes`는 변경 집합에서만 제공됩니다. 세션에서 대상 경로가 `changes`를 읽는 항목의 범위에 들면
`skipped <id> <path> no-observation`을 기록합니다.

로더가 `unknown key 'changeSetDisciplines' in config`를 보고하면 해당 키를 삭제하세요.
[지원하는 설정 키](./reference/configuration/index.ko.md#discipline-lists)를 사용해 하나의
`disciplines` 목록에 검사를 작성하세요. `pdks explain`으로 항목이 로드되고 의도한 증거를 사용하는지
확인하세요.

변경 집합 항목이 읽는 소스가 없고 `supply` 정책이 `pass`이면 `supply-pass`를 기록합니다.
`pdks explain`과 로그의 사유를 확인하세요. 미판정은 규율을 지켰다는 증거가 아닙니다.

세션 표면에서는 호스트가 대화 기록을 공급하지 않을 때 `supply: { session: 'pass' }`로 건너뛸 수
있습니다.
[규율
목록](./reference/configuration/index.ko.md#discipline-lists)을
참고하세요.

<a id="diagnose-setup"></a>
## 설치와 연결 복구

먼저 터미널에서 명령이 실행되는지 확인하고 호스트에 등록된 경로를 점검하세요.

<a id="executable-path"></a>
### 명령이나 확장을 찾지 못할 때

`pdks: command not found` 또는 `no pdks executable on PATH`라면 판정기를 설치하고, 명령을 실행하는
터미널이나 호스트의 `PATH`에 설치 디렉터리가 있는지 확인하세요.
`no pdks-<name> executable is on PATH`라면 해당 확장도 따로 설치해야 합니다. 예를 들어
`pdks memory`에는 `pdks-memory`가 필요합니다.

```sh
command -v pdks
command -v pdks-memory
```

로컬 npm 설치는 프로젝트 루트에서 `npx --no-install pdks --version`으로 확인하세요. 셸의
`command -v`나 SDK에서도 사용하려면 그 프로젝트의 `node_modules/.bin` 절대 경로를 `PATH`에
추가합니다. 호스트는 시작할 때 받은 환경을 쓰므로 환경을 바꾼 뒤 다시 시작하세요.
[설치 경로별 안내](./how-to/install.ko.md)와 [등록 복구](#judge-cannot-be-loaded)를 참고하세요.

<a id="judge-cannot-be-loaded"></a>
### 판정기를 실행할 수 없음

등록한 판정기와 어댑터 경로에서 실행할 수 있는지 확인하세요. 프로젝트나 실행 파일을 옮겼다면
[호스트를 다시 연결](./how-to/connect-surfaces.ko.md)하고 승인 여부를 확인하세요.

어댑터가 시작되지 않으면 호스트가 메시지 없이 호출을 진행할 수 있습니다. 어댑터가 시작했지만
판정기를 찾지 못하면 설치 안내를 출력하고 진행합니다. 이때 새 판정 행이 없다는 사실을 정상 판정으로
읽으면 안 됩니다. 경로를 고친 뒤 실제 일반 호출과 직접 보호 경로 검사에서 새 텔레메트리를
확인하세요.
[첫
판정](./tutorials/first-judgment.ko.md)이
두 검사를 설명합니다.

<a id="local-state"></a>
### 다른 컴퓨터로 프로젝트를 옮길 때

텔레메트리와 `.polydeukes/baseline.json`은 로컬 상태이며 Git이 옮겨 주는 판정 이력이 아닙니다. 이
파일 없이 저장소를 복제해도 과거 판정이 복원되지는 않습니다. memory 조회 로그
`.polydeukes/memory-log.jsonl`도 로컬 상태입니다. 기억 검색은 현재 Markdown 문서를 매번 읽으므로
옮길 색인 파일은 없습니다. 과거 조회가 무엇을 돌려줬는지 적은 로그는 문서에서 다시 만들 수 없습니다.
세션 훅은 기준 상태가 없거나 유효하지 않으면 이를 기록하고 다음 비교에 쓸 기준을 만듭니다. 과거
변경을 판정했다는 증거가 생기는 것은 아닙니다. 필요한 로그는 따로 보관해 옮기세요.
`telemetry.logPath`를 바꿨다면 모든 기록이 `.polydeukes/`에 있다고 가정해서는 안 됩니다.

<a id="diagnose-config"></a>
## 설정 파일 문제 해결

프로젝트 루트에서 `pdks explain`을 실행하고 첫 오류 메시지에 해당하는 절을 찾으세요.

<a id="no-config"></a>
### 설정 파일이 없을 때

Git에서 설정 파일을 복원하세요. 새 프로젝트에서는 `pdks init`으로 만든 뒤 `pdks explain`으로
확인하세요.

오류 예시(종료 코드 2)

```text
pdks explain: no Polydeukes config found in <project-root> — expected one of: polydeukes.config.yaml, polydeukes.config.yml, polydeukes.config.json
```

<a id="multiple-config"></a>
### 설정 파일이 여러 개일 때

오류에 표시된 프로젝트 루트의 설정을 파일 하나로 합치세요. 설정 파일을 하나만 남기고
`pdks explain`을 다시 실행하세요.

오류 예시(종료 코드 2)

```text
pdks explain: ambiguous Polydeukes config in <project-root> — found polydeukes.config.yaml and polydeukes.config.json; keep exactly one
```

<a id="invalid-config"></a>
### 설정 오류 복구하기

직접 터미널을 열어 `pdks explain`을 실행하세요. 설정 오류가 있으면 세션 안에서는 `pdks docs`까지
차단될 수 있습니다. 종료 코드 2와 함께 파일명이 나오고 스키마 오류라면 필드도 표시됩니다.

```text
pdks explain: invalid config in polydeukes.config.yaml: unknown key 'unknown' in config
```

**파일 수정.** YAML 문법, 사용자 정의 태그, `protectedPath` 같은 키 오타를 확인하세요. 어댑터 이름은
임의로 쓸 수 있으므로 파일을 불러온 뒤에도 `pdks explain`으로 등록 결과를 확인하세요. 다음 호출부터
저장한 설정을 읽습니다.

**세션 안에서 복구.** Git `HEAD`에 유효한 설정이 없다면 먼저 직접 터미널에서 고치고 확인한 뒤
커밋하세요.

Edit 또는 Write 한 번으로 설정 파일만 고치세요. 디스크의 현재 내용에서 시작해 불러올 수 있는 설정을
만들어야 합니다. `HEAD`의 잠금을 깨거나 `HEAD`에서 파일 전체를 보호하면 복구를 차단합니다. 이 차단은
`HEAD`에 설정된 증인만 열 수 있습니다. 파일 전체를 보호하지 않고 잠금을 모두 유지한 복구는 종료 코드
0으로 통과합니다. 수정한 설정의 `telemetry.logPath`에 `covenant-check`의 `advised` 행 하나를 남기고
stderr에 원래 오류를 알립니다. 이 복구 방식은 세션 호출에만 적용됩니다.

**잠긴 설정.** `policy-lock`이 차단하면 `pdks explain`의 `locks:`를 확인하세요. 루트 설정의 수정안과
마지막 정상 버전을 비교하고 잠긴 항목을 복원하세요. `witness`가 암묵적으로 보호되는지도 확인하세요.
세션에서 잠금을 위반하면 사람이 증인 밸브를 열지 않는 한 `policy-lock`이 `--enforce`와 무관하게
차단합니다. `--diff`에서는 `--enforce`를 따르며 기본값은 `advise`입니다. 변경 집합 표면에는 증인
밸브가 없습니다.

**스테이징한 변경.** `pdks explain`이 성공하고 `pdks covenant validate --staged`가 실패하면
`git diff --cached`와 `git diff`를 비교하세요. 지목된 파일을 고치고 원하는 내용을 스테이징한 뒤 두
명령을 다시 실행하세요. 작업 트리만 깨졌다면 그 파일을 고친 뒤 diff 검사를 다시 실행합니다.

<a id="config-fault"></a>
### 선언을 판정으로 구성하지 못할 때

어떤 선언을 판정할 수 있는 형태로 컴파일하지 못하면 설정 전체가 오류가 됩니다. 등록되지 않은 추출
단계, 그 단계가 받지 않는 인수나 형식이 잘못된 인수, `source`나 결합자로 시작하지 않는 파이프라인,
단일 추출 결과가 필요한 자리에 쓴 쌍 추출 결과가 여기에 해당합니다. 로드는
[설정 오류](#invalid-config)에서 설명한 대로 실패하고, 메시지가 항목과 파이프라인 또는 relate 항목,
그리고 사유를 알립니다. 지목된 선언을 고친 뒤 `pdks explain`을 다시 실행하세요.

<a id="next-steps"></a>
## 다음 단계

- [표면 연결하기](./how-to/connect-surfaces.ko.md)
- [프로젝트 설정하기](./how-to/configure-project.ko.md)
- [규율 작성하기](./how-to/write-disciplines.ko.md)
