# `pdks covenant check`

[English](./covenant-check.md) · **한국어**

`pdks covenant check`는 설치된 패키지로 변경 집합 표면의 판정을 실행합니다. 작업 디렉터리에서 설정을
읽고 **stdin**에서 관측 하나를 받아, 세션 훅에서도 사용하는 판정 본체에 전달합니다. 저장소를 열지
않고 `git`을 부르지도 않습니다. 관측은 호출자가 만들고, 이 명령은 그것을 판정해 종료 코드로
답합니다.

<a id="covenant-check-syntax"></a>
## 구문

```sh
pdks covenant check [--diff | --input-failure] [--enforce advise|block] [--unattended] [--config-layer <path>] [--telemetry-path <path>]
```

입력 모드 플래그가 없으면 stdin은 약속(covenant) 입력 IR입니다. 저장소 입력 스키마가 정의하는 JSON
문서(`toolCalls` · `subagentSpawns` · `userMessages`, 그리고 호스트가 더하는 선택 키 둘, 도구 명부
`tools`와 살아 있는 에이전트 세션의 증거 `session`)입니다. `--diff`를 주면 stdin은 unified diff이고,
명령이 먼저 그것을 IR로 번역합니다. `--enforce`는 이 실행의 관측자 자세이며 기본값은 `advise`입니다.
기본값에서 판정한 위반은 보통 행으로 기록되고 종료 코드 0입니다. `--enforce block`을 주면 보호 경로
위반과 `enforce: block` 항목의 위반이 종료 코드 2가 됩니다. `--config-layer`는 프로젝트 설정과 함께
판정할 규율 목록을 담은 [설정 층](../configuration/index.ko.md#config-layer)을 가리키며, 상대 경로는
작업 디렉터리를 기준으로 해석합니다. `--telemetry-path`는 이 실행의 행을 덧붙일 파일을 가리키며,
`POLYDEUKES_TELEMETRY_PATH`와 설정의 `telemetry.logPath`보다 앞섭니다. 플래그는 각각 한 번씩, 순서는
무관하고, 플래그의 값은 비어 있거나 `--`로 시작할 수 없습니다. 그 밖의 인자는 사용법 오류입니다.
stdin은 EOF까지 읽습니다.

파일 도구로 루트 설정을 편집하면 규율과 정책 블록의 잠금을 항목별로 확인합니다. 세션에서 잠금을
위반하면 사람이 증인 밸브를 열지 않는 한 `policy-lock`이 `--enforce`와 무관하게 차단합니다.
`--diff`에서는 `--enforce`를 따르며 기본값은 `advise`입니다. 변경 집합 표면에는 증인 밸브가
없습니다.

diff 검사는 작업 트리의 설정을 읽습니다. 스테이징한 설정은 diff 검사 전에 저장소 루트에서
`pdks covenant validate --staged`로 따로 검증하세요.

`--input-failure`는 어댑터가 관측을 만들지 못한 사유를 전달합니다. stdin은 비어 있지 않은 문자열
`reason`을 가진 JSON 객체입니다. 예를 들면 `{"reason":"payload must be an object"}`입니다. 명령은
사유를 한 번 출력하고 `blocked covenant-check` 행 하나를 기록하며, 호출을 판정하지 않고 종료 코드
`3`을 돌려줍니다. 설정과 기록 경로는 기존 방식으로 해석하고 설정 오류가 우선합니다.
`--input-failure`와 `--diff`는 함께 사용할 수 없습니다.

`--unattended`는 이 호출에 사람이 참여하지 않는다는 뜻입니다. 판정기(judge)는
`session.userMessages`를 사람의 메시지로 읽지 않습니다. 모든 입력 모드에서 한 번만 사용할 수 있으며,
두 번째 지정은 사용법 오류입니다. 메타 약속의 증인 밸브(witness valve)
(`witness: { token, ttlMinutes }`)는 열리지 않고, 증인 상태 줄도 출력하지 않습니다.
`--enforce block`에서 보호 경로 위반은 `blocked`(exit 2)로 남습니다. `{ transcript: true }` 소스로
읽는 대화 기록(transcript)은 빈 사용자 메시지 목록을 담으므로, `userTexts`나 대화 기록의
`select`/`field`를 포함한 어떤 선언 단계도 호출자의 `session.userMessages`를 보지 못하며 `witness`
블록은 사용자 메시지로 열리지 않습니다.

선언 본체의 추출 단계에 `userTexts`가 있는 규율(discipline)은 범위 안의 호출마다 사유
`no-observation`과 함께 `skipped`를 기록합니다. 범위 밖의 호출은 행을 남기지 않습니다. `witness`
블록만 `userTexts`를 읽으면 본체는 판정하지만 그 블록은 열리지 않습니다. 항목과 호출이 모두
`block`이면 위반은 `blocked`로 남습니다. `toolUses` 같은 다른 대화 기록(transcript) 단계는 그대로
판정하며, 변경의 `post`처럼 다른 증거를 읽는 증인 블록은 열릴 수 있습니다. `--unattended`가 없으면
이 판정과 밸브는 평소대로 작동합니다.

SDK의 IR 동사는 항상 `--unattended`를 전달합니다. 호출자는 프로그램이며, 제공한 텍스트는 사람이
보냈다는 증거가 아니기 때문입니다. 판정기는 어댑터 입력과 SDK 입력을 구별할 수 없으므로 SDK가 이를
명시합니다. Claude Code 훅 어댑터는 이 플래그를 전달하지 않고 사람의 메시지를 직접 걸러냅니다.

<a id="covenant-check-boundaries"></a>
## 관측 경계

이 명령은 stdin이 담은 것만 판정합니다. 어떤 diff를 파이프로 넘기느냐가 관측을 정합니다.

| 파이프                                                  | 관측 집합                                        |
| ------------------------------------------------------- | ------------------------------------------------ |
| `git diff --cached \| pdks covenant check --diff`       | 스테이징한 변경. pre-commit 형태                 |
| `git diff HEAD \| pdks covenant check --diff`           | HEAD 대비 작업 트리                              |
| `git diff <base>..<head> \| pdks covenant check --diff` | 두 ref 사이의 변경 집합(`...`는 merge-base 기준) |
| `pdks covenant check < input.json`                      | 호출자가 만든 IR 그대로                          |

git · jj · hg · `diff -u`로 만든 unified diff를 읽을 수 있습니다.

호스트가 만든 IR은 저장소 디스크에 없는 것을 담습니다. `tools`는 어느 도구 이름이 파일을 바꾸고 어느
것이 명령줄을 담는지(`mutating` · `shell` · `commandArgs`)를 값으로 적습니다. 어휘가 아니라 값이며,
이것이 없으면 명령은 diff가 만드는 staged 이름만 라우팅합니다. `session`은 타임스탬프가 있는 사람의
메시지(TTL 증인이 읽는 것), 이미 실행된 호출과 그 결과(선행 조건 선언이 읽는 것), 증거를 읽어 온
파일의 절대 경로(이 실행 동안 동일성으로 보호), 스폰 사이드카 텍스트를 담습니다. 선언이 지정한
파일은 명령이 작업 트리에서 직접 읽고, 자체 `world` 키를 담은 IR은 거부합니다. 세션 입력은 이 명령이
관측하지 못하는 변경 집합의 한 호출이므로 변경 집합 선언은 거기서 `skipped`로 기록됩니다. 판정
전후에는 세션 표면과 같은 방식으로 보호 항목을 저장된 기준선과 비교합니다.

<a id="diff-translation"></a>
## diff가 IR이 되는 방식

`pdks init`이 주석으로 제공하는 TODO 규율을 파일 전체로 시험하려면
[로컬 사례와 후보 설정](#covenant-test)을 보세요.

파일 블록 하나가 `toolCall` 하나가 되며 입력 순서를 지킵니다. 도구 이름은 생성·수정이
`staged-write`, 삭제가 `staged-delete`입니다. `args.file_path`는 저장소 기준 상대 경로이며 `a/` 또는
`b/` 접두 한 단계를 벗기고 따옴표 경로는 이스케이프를 풉니다.

| diff 블록                                    | 증거                                                                      |
| -------------------------------------------- | ------------------------------------------------------------------------- |
| `--- /dev/null` → `+++ b/P`                  | `create`, `post` = 모든 `+` 줄                                            |
| `--- a/P` → `+++ /dev/null`                  | `delete`, `pre` = 모든 `-` 줄                                             |
| `--- a/P` → `+++ b/P`, hunk 있음             | `modify`, `pre` = `-` 줄, `post` = `+` 줄                                 |
| 같은 경로, hunk 없음(모드 변경)              | `pre`와 `post`가 빈 `modify`                                              |
| `rename from O` / `rename to N`              | `staged-delete` O, 그다음 hunk 줄을 `modify` 증거로 담은 `staged-write` N |
| `Binary files … differ` / `GIT binary patch` | 경로만. 증거가 없으므로 경로 판정만 적용                                  |

**수정의 `pre`와 `post`는 hunk 줄이지 파일 전체가 아닙니다.** 문맥 줄과
`\ No newline at end of file` 표시는 버립니다. 이 저장소가 배포하는 규율 가운데 `pre`·`post`를 읽는
것은 모두 줄 단위로 키를 뽑아 비교하므로 파일 전체로 판정한 것과 같은 판정이 나옵니다. 두 표지가
함께 있어야 한다거나 한 표지가 있어야 한다는 관계처럼 hunk 밖의 줄에 기대는 관계는 hunk만으로
판정합니다. 그래서 표지 하나를 지운 diff는 통과하고, 이미 표지가 있는 파일에 줄 하나를 더한 diff는
위반이 될 수 있습니다. 같은 선언을 세션 표면은 파일 전체로 판정합니다. `source`로 지정한 파일은
아래의 세계 축에서 전체를 읽지만, `source`는 고정 경로를 가리킬 뿐 바뀌는 파일 자체를 가리키지
못합니다. 생성과 삭제가 별도 블록으로 나오면 각각 전체 텍스트를 담습니다.

`rename from O` / `rename to N` 블록에는 두 경로가 담기며, 내용이 바뀌면 해당 hunk도 담깁니다. O의
삭제에는 `pre` 텍스트가 없습니다. 이 텍스트가 필요한 규율은 `passed` 대신 `skipped`를 기록합니다.

**세계 축은 작업 트리입니다.** 선언이 `source`로 지정한 파일은 작업 디렉터리의 디스크에서 읽습니다.
index도 ref도 아닙니다. index와 디스크가 다르면(부분 스테이징) 판정되는 텍스트는 디스크의 것입니다.
변경 집합(`world.changes`)은 증거를 지닌 toolCall들의 경로 목록입니다.

**주체는 없습니다.** diff는 작성자를 증명하지 못하므로 번역된 IR에는 `actor` 키가 없습니다. 주체
범위의 규율은 이 표면에서 건너뜁니다.

<a id="covenant-check-results"></a>
## 결과와 종료 코드

| 상황                                                                                                                                                            | 결과                                                                                                                                  |
| --------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------- |
| 약속(covenant) 위반 없음                                                                                                                                        | exit `0`. 어느 등록에도 라우팅되지 않은 toolCall은 `covenant-check` 라벨의 `passed` 행 하나를 남깁니다                                |
| 규율 항목 위반(기본 `advise`)                                                                                                                                   | exit `0`, `advised` 행 하나, stderr에 `why`와 권고 요약 한 줄                                                                         |
| 보호 경로 위반 또는 `enforce: block` 항목 위반, 기본 자세                                                                                                       | exit `0`, `advised` 행 하나. 이 표면에는 사람이 답할 밸브가 없고, 스테이징된 관문 파일 변경은 이미 세션 표면에서 판정을 받은 것입니다 |
| 같은 위반, `--enforce block`                                                                                                                                    | exit `2`, `blocked` 행 하나                                                                                                           |
| `--diff`에 0바이트 stdin                                                                                                                                        | exit `0`, 행 없음. 스테이징이 없으면 판정할 것도 없습니다                                                                             |
| 입력 모드 플래그 없이 0바이트 stdin                                                                                                                             | exit `3`, stderr에 `covenant check failed closed: input is not JSON: …`. 빈 페이로드는 IR이 아닙니다                                  |
| `--input-failure`에 비어 있지 않은 문자열 `reason`                                                                                                              | exit `3`, stderr에 사유 한 번, `blocked covenant-check` 행 하나                                                                       |
| `--input-failure`에 잘못된 JSON 또는 없거나 비었거나 문자열이 아닌 `reason`                                                                                     | exit `3`, stderr에 입력 오류, `blocked covenant-check` 행 하나                                                                        |
| JSON 파싱 실패 · 객체가 아님 · `toolCalls`·`subagentSpawns`·`userMessages` 배열 부재 · 잘못된 `actor`                                                           | exit `3`, `covenant-check`의 `blocked` 행 하나, stderr에 사유(`covenant check failed closed: input carries no subagentSpawns array`)  |
| IR이 자체 `world` 키를 담은 경우                                                                                                                                | exit `3`. 세계 축은 이 명령이 채웁니다                                                                                                |
| `tools`의 목록이 빠졌거나 문자열 아닌 이름을 담은 경우, `session`에 `userMessages`·`toolCalls` 배열이 없는 경우                                                 | exit `3`, `blocked` `covenant-check` 행 1건. 판정할 수 없는 형상은 기본값으로 바꾸지 않고 거부합니다                                  |
| `--unattended` 없이 `session`의 토큰 메시지가 설정의 `witness` 안에서 신선한 경우                                                                               | 차단 판정이 `witnessed`로 기록되고 exit `0`. 세션 표면이 여는 것과 같은 밸브입니다                                                    |
| `--unattended`에서 `--enforce block`인 보호 경로 위반                                                                                                           | exit `2`, `blocked` 행 하나. 증인 상태 줄은 출력하지 않습니다                                                                         |
| `--unattended`에서 본체가 `userTexts`를 읽는 규율의 범위 안 호출                                                                                                | `skipped` 행, 사유 `no-observation`. 범위 밖에는 행이 없습니다                                                                        |
| 병합 diff(`diff --cc`) · 짝이 맞지 않는 `---`/`+++` · 알 수 없는 hunk 줄 · 선언한 hunk 줄 수를 채우기 전에 입력이 끝난 경우                                     | exit `3`, `covenant-check`의 `blocked` 행 하나                                                                                        |
| GNU `diff -r` 출력에서 `diff --git` 헤더가 없는 `Binary files … differ` 줄 또는 `Only in …` 줄                                                                  | exit `3`, `covenant-check`의 `blocked` 행 하나. `git diff` 또는 `git diff --no-index <a> <b>`를 사용하세요.                           |
| 다른 인자                                                                                                                                                       | exit `2`, stderr에 사용법 줄. stdin은 읽지 않습니다                                                                                   |
| 설정 부재 · 중복 · 무효                                                                                                                                         | exit `2`                                                                                                                              |
| `--config-layer` 파일이 없거나, 파싱되지 않거나, [설정 층](../configuration/index.ko.md#config-layer)에서 허용하지 않는 키를 담았거나, 설정의 id를 다시 쓴 경우 | exit `2`, `covenant-check`의 `blocked` 행 하나. 층을 빼고 판정하는 일은 없습니다                                                      |
| 판정 본체 로드 실패                                                                                                                                             | exit `2`                                                                                                                              |

exit `3`은 이 명령이 입력을 읽지 못해 판정이 일어나지 않았다는 뜻입니다. 판정 결과가 아니며, 이
상태를 받은 호스트도 호출을 거부합니다. stderr 줄은 읽지 못한 것을 알려 줍니다. 설정 적재를 먼저
확인하므로, 설정이 깨진 상태에서는 같은 입력도 설정 오류와 함께 exit `2`로 끝납니다.

자세는 설정이 아니라 명령줄에 있고, 프롬프트는 없습니다. 이 명령은 성공 또는 실패를 답하고, 커밋을
진행할지는 이 명령을 스폰한 훅이 정합니다. 행은 판정만 기록하고, 커밋이 진행됐는지는 기록하지
않습니다. 배선이 종료 코드를 무시해 커밋이 진행됐더라도 `blocked` 행은 그대로 남습니다.

<a id="reading-rows"></a>
## 한 실행의 행 읽기

한 번의 판정에서 telemetry 로그에 여러 행이 기록될 수 있습니다. 각 행에는 탭으로 구분된 필드가 네 개
또는 다섯 개 있습니다.

| 필드 | 값                                                                                                                                                                                                                                                                                                          |
| ---- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1    | ISO 8601 시각                                                                                                                                                                                                                                                                                               |
| 2    | 판정 결과 단어 여섯 중 하나: `passed` · `blocked` · `witnessed` · `advised` · `skipped` · `unattributed`                                                                                                                                                                                                    |
| 3    | 라벨: 메타 약속(`self-mod` · `shell-mod` · `transcript-mod` · `policy-lock`), 규율 ID, 명령 자체를 뜻하는 `covenant-check`, `unattributed` 행의 `baseline`, 또는 어느 규율도 읽지 못한 셸 호출의 `shell-unjudgeable`                                                                                        |
| 4    | 대상: `self-mod`는 설정 순서상 처음 일치한 보호 항목, `shell-mod`는 사유에 명시된 보호 항목입니다. 셸 호출을 읽지 못하면 첫 보호 항목이나 `-`를 기록합니다. `transcript-mod`는 세션 기록 경로, `policy-lock`은 설정 파일 경로, 규율과 `covenant-check`는 판정한 경로를 기록합니다. 대상이 없으면 `-`입니다. |
| 5    | 선택. `skipped`에서는 건너뛴 사유(`no-observation` · `config-fault` · `supply-pass`), 그 밖의 단어에서는 JSON 배열로 된 증거 목록(witness list)                                                                                                                                                             |

변경 집합은 호출할 때마다 `--telemetry-path`에 새 파일을 주면, 그 파일에는 그 실행의 행만 남습니다.
세션 입력은 다릅니다. 세션 입력의 baseline 비교는 같은 세션의 앞선 호출이 같은 파일에 남긴 행을
읽으므로, 호스트는 호출마다가 아니라 세션 전체에 파일 하나를 씁니다. 사유를 값으로 받아야 하는
호출자는 이 파일을 읽습니다.

- **판정 결과는 종료 코드가 정하고, 행은 그 사유를 설명합니다.** telemetry 기록은 실패해도 판정을
  막지 않으므로 행이 빠질 수 있습니다. exit `2`인데 `blocked` 행이 없어도 차단이고, 어떤 행도 exit
  `0`을 차단으로 바꾸지 않습니다.
- **보호 항목**은 라벨이 `self-mod` 또는 `shell-mod`인 행의 대상입니다. `--enforce block`에서는
  `blocked`, 기본 자세에서는 `advised`로 기록됩니다. 디렉터리 항목은 변경이 그 아래의 어느 파일을
  건드렸든 디렉터리 이름으로 기록됩니다.
- **규율 위반**은 라벨이 규율 id인 `blocked` 또는 `advised` 행입니다. 다섯째 필드가 있으면 판정이
  찾아낸 것을 나열합니다.
- `witnessed`는 사람이 증인 밸브로 연 차단 판정입니다.

**증언을 받은 세션을 변경 집합으로 다시 판정할 때.** 이 표면에는 증인 밸브가 없습니다. 사람이 세션
표면에서 연 보호 경로 편집은 그 세션의 telemetry에 `witnessed⇥self-mod⇥<entry>`를 남기고, 같은
편집을 담은 diff를 `--enforce block`으로 판정하면 `blocked⇥self-mod⇥<entry>`가 남습니다. 세션 입력이
파일을 절대 경로로 주었더라도 두 표면은 설정의 같은 보호 항목을 대상으로 적습니다. 따라서 호출자는
두 행 묶음을 보호 항목으로 대조합니다. diff를 고쳐 다시 판정할 필요는 없습니다. 이 대조가 말할 수
있는 범위는 다음과 같습니다.

- `witnessed` 행은 그 세션만 담은 파일에서 읽습니다. 행에는 세션 식별자가 없으므로,
  `.polydeukes/roi.log` 같은 공유 로그에는 다른 세션과 다른 날의 행이 섞입니다.
- 일치는 세션이 그 항목 아래의 편집을 열었다는 뜻이지, diff에 그 편집만 있다는 뜻이 아닙니다.
  디렉터리 항목 아래에서는 서로 다른 파일의 편집이 같은 대상으로 기록되고, 어떤 항목이든 세션이
  관측하지 못한 편집은 세션이 연 편집과 같은 diff 행에 함께 기록됩니다.

<a id="covenant-check-examples"></a>
## 예제

```sh
git diff --cached | pdks covenant check --diff                    # pre-commit, 기록만
git diff --cached | pdks covenant check --diff --enforce block    # pre-commit, 위반을 거부
git diff HEAD | pdks covenant check --diff                        # 작업 뒤
git diff main...HEAD | pdks covenant check --diff                 # PR 전
pdks covenant check < input.json                                   # 다른 프로그램이 만든 IR
```

<a id="pin-the-producer"></a>
## 생산자를 고정하기

관측은 이 패키지 밖의 프로세스가 만들고, git 자체의 설정이 그 텍스트를 바꿀 수 있습니다. 판정되는
텍스트가 스테이징한 텍스트이도록 훅에는 다음 플래그를 씁니다.

| 플래그                            | 막는 것                                                                                                                           |
| --------------------------------- | --------------------------------------------------------------------------------------------------------------------------------- |
| `--no-color`                      | `color.ui=always`는 모든 줄을 이스케이프 코드로 감쌉니다. 번역기가 블록을 인식하지 못해 exit 3으로 fail-closed됩니다              |
| `--no-ext-diff` / `--no-textconv` | `diff.external`이나 `.gitattributes`의 textconv 드라이버는 디스크 어디에도 없는 텍스트를 내고, 규율은 그 텍스트를 판정하게 됩니다 |
| `--no-renames`                    | 이름 변경을 감지하면 Git은 이전 경로의 전체 텍스트를 생략합니다. 이 플래그를 쓰면 삭제와 생성을 각각 전체 텍스트로 보여 줍니다    |
| `--src-prefix=a/ --dst-prefix=b/` | `diff.mnemonicPrefix`는 `c/`·`i/`·`w/`를 찍습니다. 번역기는 정확히 `a/`와 `b/`만 벗기므로 다른 접두는 판정 경로에 남습니다        |

생산자가 도중에 죽으면 stdin은 0바이트가 되고, 그것은 빈 관측이라 exit 0입니다. 셸이 지원하면 파이프
앞에 `set -o pipefail;`을 두어 git의 실패를 훅의 실패로 만듭니다.

모든 판정 결과를 기록하고 판정 불가일 때만 커밋을 멈추는 훅의 명령줄입니다.

```sh
git diff --cached --no-color --no-ext-diff --no-textconv --no-renames --src-prefix=a/ --dst-prefix=b/ | pdks covenant check --diff
```

보호 경로 위반에도 커밋을 멈추려면 그 줄에 `--enforce block`을 덧붙입니다.

훅 도구 설정은 [git에서 변경 집합 판정 실행하기](../../how-to/git-hooks.ko.md)를 참고하세요.

다른 프로그램에서 판정을 쓰려면 `pdks covenant check`를 실행하고 그 프로세스의 표준 입력에 입력
IR이나 diff를 씁니다. 종료 코드가 판정 결과입니다.

<a id="covenant-test"></a>
## 로컬 사례로 선언 검증하기

`pdks covenant test <config> <id> <cases.json>`으로 `disciplines`에서 활성 규율 하나를 시험합니다.
명시한 설정을 검증하고 해당 항목만 판정합니다. 설정, 로그, 기준선은 그대로 유지합니다.

빈 디렉터리에 아래 두 블록을 각각 `before.yaml`과 `cases.json`으로 저장합니다. `pdks init`이 생성한
`no-todo-in-shipped-code` 예제의 주석을 해제했다면 `polydeukes.config.yaml`을 `before.yaml`로
복사해도 됩니다. 이때 `forbid.added.pattern`이 줄 전체와 일치하는 `.*TODO.*`인지 확인합니다.

```yaml
disciplines:
  - id: no-new-todo-lines
    enforce: advise
    forbid:
      added:
        files: "^src/"
        pattern: ".*TODO.*"
        message: "Resolve this TODO: {value}"
```

```json
[
  {
    "name": "keep",
    "path": "src/example.rs",
    "pre": "TODO A",
    "post": "TODO A",
    "expected": "passed"
  },
  {
    "name": "repeat",
    "path": "src/example.rs",
    "pre": "TODO A",
    "post": "TODO A\nTODO A",
    "expected": "advised"
  },
  {
    "name": "replace",
    "path": "src/example.rs",
    "pre": "TODO A",
    "post": "TODO B",
    "expected": "advised"
  },
  {
    "name": "add",
    "path": "src/example.rs",
    "pre": "TODO A",
    "post": "TODO A\nTODO B",
    "expected": "advised"
  }
]
```

아래 명령은 예제의 권고 항목 하나만 있는 파일을 기준으로 합니다. `pdks init`의 주석을 해제한 예제를
쓴다면 첫 줄을 `id=no-todo-in-shipped-code`로 바꿉니다.

```sh
id=no-new-todo-lines
pdks covenant test before.yaml "$id" cases.json
sed 's/^    enforce: advise$/    enforce: block/' before.yaml > candidate.yaml
pdks covenant test candidate.yaml "$id" cases.json
```

첫 실행은 `keep`이 `passed`, `repeat`·`replace`·`add`가 `advised`로 기대와 일치해 종료 코드가
`0`입니다. 후보 파일에서는 뒤의 세 판정 결과가 `blocked`로 바뀌어 종료 코드가 `1`입니다. 두 실행
모두 입력 순서대로 JSON 배열을 표준 출력에 씁니다. 사례명으로 행을 대조합니다.
`{"name":"add","expected":"advised","actual":"blocked","match":false}`

**같은 줄의 개수.** 각 사례는 세션 편집 전후의 파일 전체를 공급합니다.
[`forbid.added`](../configuration/index.ko.md#forbid-added)는 일치한 줄이 각각 몇 번 나오는지
비교하므로, `repeat`는 `pre`에 이미 같은 줄이 있어도 권고가 나옵니다. `check --diff`에서는 기존 줄이
문맥에만 있으면 `pre`에 들어가지 않습니다. 이때도 같은 줄을 추가하면 권고가 나옵니다.

- 배열에 사례를 하나 이상 넣고 예제의 문자열 필드 다섯 개만 사용합니다. 이름은 서로 달라야 하며
  공백만으로 지을 수 없습니다. 파일 경로는 현재 디렉터리 기준 상대 경로입니다. 파일은 없어도 됩니다.
- 관찰자의 강제 수준은 `block`입니다. 위반 시 규율의 강제 수준에 따라 `advised` 또는 `blocked`가
  됩니다. 선언 자체의 증인만 `witnessed`를 낼 수 있습니다. 대상 파일 바인딩은 `post`를 읽습니다.
  다른 파일과 세션 이력은 공급하지 않습니다. 소스가 없으면 공급 정책에 따라 `skipped`나 `blocked`가
  나올 수 있습니다. 판정을 받고 지나가면 `passed`, 범위 밖이면 `unmatched`입니다.
- 모두 일치하면 종료 코드가 `0`, 하나라도 다르면 `1`입니다. 입력이나 읽기 오류는 `2`입니다. 설정과
  사례가 유효해도 `disciplines`에 해당 ID의 활성 규율이 없으면(초안·세션 전용 등) `3`입니다. 두 오류
  모두 표준 오류에 이유를 쓰고 표준 출력은 비워 둡니다.

<a id="covenant-compare"></a>
## Git에서 규율 변경 비교하기

저장소 최상위에서 `pdks covenant compare --staged`로 HEAD와 인덱스를,
`pdks covenant compare --worktree`로 인덱스와 작업 트리를 비교합니다. 양쪽은 각 시점의 루트 설정을
사용합니다. 명령은 인덱스와 설정, 운영 로그를 그대로 둡니다.

[로컬 예제](#covenant-test)의 임시 디렉터리에서 같은 `id`, `before.yaml`, `candidate.yaml`,
`cases.json`을 사용하세요. 준비 과정에서 로컬 커밋을 하나 만듭니다.

```sh
git init -q
cp before.yaml polydeukes.config.yaml
git add polydeukes.config.yaml
pdks covenant compare --staged
git -c user.name=Example -c user.email=example@example.invalid commit -qm initial
cp candidate.yaml polydeukes.config.yaml
pdks covenant compare --worktree --cases "$id" cases.json
git add polydeukes.config.yaml
pdks covenant compare --staged --cases "$id" cases.json
pdks covenant compare --worktree
```

첫 커밋 전에는 HEAD가 비어 있어 첫 비교에 `added`가 나옵니다. 다음 두 비교에는 `raised`가 나옵니다.
두 번 모두 `keep`은 `passed`를 유지하고 나머지 세 사례는 `advised`에서 `blocked`로 바뀝니다. 마지막
비교는 `"changes":[]`를 반환합니다.

`changes`에는 바뀐 규율 ID마다 한 행이 있습니다. 규율의 잠금과 해제는 `changes[].kinds`에 `locked`와
`unlocked`로 표시합니다. 정책 블록이 바뀌면 최상위 `policy` 배열에 블록 이름(`block`)과 변경
유형(`kinds`)만 표시합니다.

- `kinds`는 추가와 삭제를 `added`와 `deleted`로 표시합니다. 이름을 바꾸면 삭제와 추가가 나옵니다.
  초안 전환과 활성화는 `draft`와 `activated`, 강제 수준 상향과 하향은 `raised`와 `lowered`입니다.
  강제 수준을 생략하면 `advise`입니다. 초안도 설명이 바뀌면 `why`로 표시하며 본문은 출력하지
  않습니다.
- 컴파일된 선언의 `scope`, `extract` 같은 필드가 바뀌면 영향 미확정(`unknown-impact`)입니다.
  `forbid.added.pattern`을 바꾸면 `extract`로 표시합니다. 정규식 변경만으로 어떤 수정이 통과할지 알
  수 없습니다. 선택 인자 `--cases <id> <cases.json>`은 입력한 사례에 한해 순서대로 이름(`name`),
  기대(`expected`), 전후 판정 결과(`before`, `after`)를 보여 줍니다. 한쪽에 활성 일반 규율이 없으면
  그쪽은 `null`입니다.

한쪽에 루트 설정이 없으면 빈 목록으로 봅니다. 기대와 달라도 비교가 끝나면 종료 코드는 `0`입니다.
잘못된 입력, Git 오류, 양쪽 모두 설정이 없는 경우, `--cases`의 ID가 양쪽 모두 비활성 또는 부재인
경우, 출력할 ID·사례명에 어느 한쪽의 증인 토큰이 든 경우에는 표준 출력을 비우고 표준 오류에 이유를
쓰며 `2`로 종료합니다.

<a id="covenant-check-see-also"></a>
## 같이 보기

- [`pdks explain`](./explain.ko.md)
- [입력 IR과 스키마](../packages/core.ko.md)
- [판정기(`covenant` 모듈)](../packages/polydeukes.ko.md#covenant-module)
- [설정 레퍼런스](../configuration/index.ko.md)
