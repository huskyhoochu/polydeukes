# 설정 참조

[English](index.md) · **한국어**

루트 설정에 쓸 수 있는 키는 여덟 가지입니다.

`$schema`, `disciplines`, `sessionDisciplines`, `witness`, `protectedPaths`, `telemetry`,
`adapters`, `memory`

`pdks explain --ir`로 컴파일된 YAML을 확인하세요. `pdks compile`은 같은 내용을 읽기 전용 스냅샷
`.polydeukes/generated.yaml`에 저장합니다. 판정기는 스냅샷을 읽지 않으므로 판정을 바꾸려면 루트
설정을 수정하세요.

[Polydeukes 설정하기](../../how-to/configure-project.ko.md)에서 설정 파일을 찾는 방법과 파일을 찾지
못했을 때의 동작, 편집기 연결 방법을 설명합니다. 판정 예시는
[권고와 차단 중 선택하기](../../how-to/configure-project.ko.md#choose-advise-or-block)를 참고하세요.

관계와 추출 연산의 전체 문법은 [선언 언어 참조](../declaration-language/index.ko.md)에서 확인할 수
있습니다.

<a id="protectedpaths"></a>
## `protectedPaths`

선택 항목입니다. 파일 도구와 셸 명령이 변경할 수 없도록 보호할 경로를 지정합니다. Polydeukes는
목록을 해석할 때 항목 양끝의 공백과 중복 항목을 제거합니다. 빈 문자열은 로드할 때 거부합니다.

```yaml
protectedPaths:
  - "packages/core/src"
  - ".claude/hooks"
```

저장소 상대 경로 항목은 깊이에 관계없이 같은 이름과 그 상위 및 하위 경로에 일치합니다.
`biome.json`을 보호하면 `<root>/sub/biome.json`에 대한 Write는 약속을 위반합니다. 파일 도구로 저장소
밖의 `/tmp/x/biome.json`을 변경할 때는 이름이 같다는 이유만으로 막지 않습니다. 셸 명령은 저장소
밖에서도 이름을 비교하므로 `rm /tmp/x/biome.json`은 위반입니다. 일치한 경로가 프로젝트 밖에 있으면
위반 사유에 그 사실을 밝히고 파일 도구로 변경하라고 안내합니다. 홈 디렉터리의 호스트 설정 파일처럼
저장소 밖의 파일을 보호하려면 `/`나 `..`로 시작하는 항목을 사용하세요.

파일 도구(Edit, Write, apply_patch 등)를 판정할 때는 도구의 대상 경로와 보호 항목 양쪽에서 심볼릭
링크를 따라갑니다. 쓰기로 바뀌는 링크의 목적지와 삭제나 이동으로 바뀌는 링크 자체를 모두 비교합니다.
다른 링크를 거쳐 보호 디렉터리 안의 링크를 삭제해도 약속을 위반합니다. 세션 대화 기록(증거 파일)도
같은 방식으로 링크를 따라가되 전체 경로가 일치할 때만 보호합니다. 하드 링크는 감지하지 못합니다.

보호 링크가 프로젝트 루트나 그 상위 디렉터리를 가리켜도 링크 이름을 거치지 않고 경로를 적은 프로젝트
안의 파일은 보호하지 않습니다. `real → .`인 경우 `ordinary`에 쓰면 통과하고 `real/ordinary`에 쓰면
약속을 위반합니다. 링크의 목적지가 저장소 밖에 있으면 전체 경로로 비교합니다. 다른 경로 중간에 같은
이름이 같은 순서로 나와도 일치하지 않습니다.

보호 항목 `real`이 `stored`를 가리키면 `stored/a`를 변경할 때 약속을 위반합니다. Git이 `stored/a`만
기록하는 변경 집합에서도 마찬가지입니다. 판정 시점의 작업 트리에서 링크를 읽습니다. 변경 집합의
위반은 기본적으로 `advised`로 표시합니다. 차단하려면 `--enforce block`을 사용하세요.

파일 변경 증거가 있으면 저장소 루트를 기준으로 대상의 상대 경로를 해석합니다. 증거가 없으면 인자에
언급된 이름을 비교하고 호출의 작업 디렉터리에서 링크도 따라갑니다.

셸 명령을 비교하기 전에 `{a,b}`처럼 따옴표로 감싸지 않은 중괄호 목록을 셸과 같은 방식으로 여러
낱말로 나눕니다. `lefthook.yml`을 보호하면 `rm {README.md,lefthook.yml}`은 위반입니다. 보호 파일을
읽기만 하는 `cp lefthook.yml{,.bak}`도 위반입니다.

이름을 비교하고 일치하는 이름이 없으면 링크를 따라갑니다. `protectedPaths: [gate/inner]`로 설정하고
`alias`가 `gate/inner`를 가리키면 `rm alias/item`은
`rm reaches protected path gate/inner through alias/item`이라는 사유로 위반 판정을 받습니다.
`cat alias/item`처럼 읽기만 해도 위반입니다. 루트 설정과 세션 기록에도 같은 비교 방식을 적용하되
세션 기록은 전체 경로만 비교합니다.

짧은 옵션에 붙여 쓴 두 글자 이상의 경로도 비교합니다. `gate/inner`를 보호하면
`tar -xf x -Cgate/inner`와 `tar -xf x -C gate/inner`는 모두 위반입니다. 옵션 값이 보호 경로와 이름만
같아도 위반입니다. 예를 들어 `real`을 보호하면 `gcc -Ireal x.c`도 위반입니다.

링크를 따라갈 때는 상대 경로를 호출의 작업 디렉터리와 같은 명령에서 앞선 `cd`나 `pushd`로 이동할 수
있는 디렉터리(최근 순으로 최대 일곱 곳)를 기준으로 해석합니다. `~`와 `$HOME`은 홈 디렉터리를 뜻하며,
대상 없이 `cd`를 실행해도 홈 디렉터리로 이동한다고 봅니다.

이름과 링크가 모두 일치하지 않으면 파일 인자와 리디렉션 대상에서 따옴표로 감싸지 않은 패턴을
비교합니다. 경로의 각 구간에서 `*`는 임의의 문자열에, `?`는 한 글자에 일치합니다. 이름이 `.`으로
시작하면 패턴도 `.`으로 시작해야 합니다. 보호 경로나 그 하위 경로, 프로젝트 안의 상위 디렉터리와
일치하면 읽기만 해도 위반입니다. 세션 기록은 전체 경로만 비교합니다. 프로젝트 루트에서 `grep x *`는
루트 설정과 일치합니다. `grep x *.md`와 `ls */src`는 일치하는 보호 항목이 없으면 통과합니다.
`sed -i s/a/b/ polydeukes.config.*`는
`sed may expand polydeukes.config.* to protected path polydeukes.config.yaml`이라는 사유로 위반
판정을 받습니다.

디렉터리 목록을 읽지 않고 이름을 비교하므로 디스크에 없는 보호 항목도 일치하며 `al*/item`에서
`al*`에 일치하는 링크는 따라가지 않습니다. 상대 경로 패턴은 각 `cd`나 `pushd`가 성공했다고 보고 그
시점의 작업 디렉터리 한 곳에서만 해석합니다. `cd "$DIR"`이나 `popd` 뒤에는 절대 경로로 이동할 때까지
상대 경로 패턴을 비교하지 않습니다. `[...]`과 전체를 작은따옴표로 감싼 패턴은 확장하지 않습니다.
따라서 `find . -name '*.yml'`은 통과하며 `git rm '*.yml'`의 패턴은 Git이 확장합니다. `$(...)` 안의
패턴이나 서브셸의 닫는 괄호 `)`가 바로 붙은 패턴은 따로 비교하지 않습니다.

`{1..3}` 같은 범위 표현은 확장하지 않습니다. `$(...)` 안이나 `bash -c '...'`의 따옴표 안에 있는
중괄호 목록도 확장하지 않습니다. 목록을 나눌 때 낱말이 1,024개를 넘거나 크기가 64 KiB를 넘으면
목록을 나누지 않고 해당 낱말을 셸만 알 수 있는 값으로 봅니다.

파일 이름일 수 있는 값을 셸만 알 수 있으면 `skipped shell-unjudgeable`을 기록합니다. 리디렉션이나
`tee`, `sed -i`의 쓰기 대상을 하나 알아도 `rm "$DIR/a" 2> log`처럼 다른 대상이 불분명하면 이 행을
남깁니다. 쓰기 대상을 아는 명령에서 `echo`와 `printf`의 인자는 출력할 내용으로 보므로 이 행을 남기지
않습니다. 다만 `$(…)`, `` `…` ``, `<(…)`, `>(…)`로 명령을 실행하는 인자는 예외입니다.

`"$DIR"/item`이나 `$(cat list)/item`처럼 경로의 시작 부분을 셸만 알 수 있으면 그 경로를 따라갈 수
없습니다. `$(...)` 안에 직접 적은 경로는 비교하므로 `rm $(echo alias/item)`과
`echo $(rm "alias/item")`은 모두 차단합니다. `$(...)` 안의 `cd`는 이 경로를 해석할 때 기준이 되는
디렉터리를 바꾸지 않습니다.

명령 실행 중에 생기는 링크, 명령이 실행하는 스크립트 안의 쓰기 작업, `git -C dir`이나
`make -C dir`처럼 다른 프로그램의 옵션으로 바뀌는 작업 디렉터리는 감지하지 못합니다.

배열 형태는 기본적으로 잠기지 않습니다. 목록을 잠그려면
`protectedPaths: { locked: true, paths: ["packages/core/src"] }`로 적으세요. 파일 도구로 루트 설정을
편집하면 `policy-lock`이 항목별로 판정합니다. 파일 전체를 `self-mod`로 보호하려면 설정 파일명을
명시하세요. `shell-mod`는 `advise`를 포함한 모든 강제 수준에서 루트 설정을 직접 언급하거나 링크로
접근하거나 루트 설정으로 확장될 수 있는 패턴을 쓰는 셸 명령을 `cat polydeukes.config.yaml`처럼
읽기만 하는 경우에도 차단합니다.

<a id="adapters"></a>
## `adapters`

선택 항목입니다. 설정 파일 하나에 어댑터별 네임스페이스를 둡니다. 각 키는 어댑터 이름이며, 값은 해당
어댑터의 설정 객체입니다. 코어는 객체의 구조만 검증하고 내부 키와 값은 각 어댑터가 검증합니다.
네임스페이스 _안에_ 알 수 없는 키가 있으면 해당 검증기가 이를 거부하고 오류 메시지에 전체 필드
경로를 표시합니다.

```yaml
adapters:
  example:
    someKey: "예시 어댑터가 정의하는 값"
```

**`protectedPaths`는 두 표면이 함께 쓰는 목록 하나입니다.** 변경 집합 표면에만 더해지는 목록도,
설정의 표면 단위 강제 수준 키도 없습니다. 변경 집합 표면은 세션 표면과 같은 정규화 목록을
판정합니다. 위반은 세션 표면에서 종료 코드 2이고, 변경 집합 표면에서는 검사를 `--enforce block`으로
실행하지 않는 한 종료 코드 0에 `advised`로 기록됩니다. 판정기가 내는 것은 그 종료 코드뿐이며 커밋을
멈출지는 사용자의 훅 배선이 정합니다. 그래서 텔레메트리 행은 판정 결과만 기록하고 커밋이
진행됐는지는 기록하지 않습니다. 훅 배선이 종료 코드를 무시해 커밋이 진행돼도 `blocked` 행은 그대로
남습니다.

세션 표면(편집 시점 훅)에도 강제 수준 설정이 없습니다. 그곳에서 차단하는 것은 판정 사슬 자신의
보호입니다. 도구 축과 셸 축의 `protectedPaths` 변경과 언급, 세션 대화 기록, 판정할 수 없는 조립(설정
없음·무효, 빌드되지 않은 판정기, 파싱할 수 없는 페이로드, 답하지 못한 라우팅), 그리고
`enforce: block`으로 승격한 항목입니다. 그 밖의 모든 규율 항목은 위반 시 `advised`로 기록합니다.

[증거에 따른 판정 위치](#discipline-lists)를 참고하세요.

표면이 등록은 하되 호스트가 증명하지 못하는 통로는 여전히 선언의 `supply` 정책이 처리합니다. 세션을
싣지 않는 호스트에서는 `sources: { session: { transcript: true } }` 항목의 소스가 없는 상태가 되고,
`supply: { session: 'pass' }`가 사유 `supply-pass`와 함께 `skipped`를 기록하며 호출을 지나가게
합니다. 이 정책이 없으면 없는 소스는 판정 불가(exit 2)이지 자동 건너뛰기가 아닙니다.

`--unattended`(SDK의 IR 동사)에서는 `userTexts`를 읽는 선언 본체가 범위 안의 호출마다 사유
`no-observation`과 함께 `skipped`를 기록하고, 범위 밖의 호출은 행을 남기지 않습니다. `userTexts`를
읽는 `witness` 블록은 열리지 않으며, 본체가 `userTexts`를 읽지 않으면 본체는 판정합니다. `toolUses`
같은 다른 대화 기록 단계는 그대로 판정합니다. `{ transcript: true }` 소스로 읽는 대화
기록(transcript)은 빈 사용자 메시지 목록을 담으므로, `userTexts`나 대화 기록의 `select`/`field`를
포함한 어떤 선언 단계도 호출자의 `session.userMessages`를 보지 못하며 `witness` 블록은 사용자
메시지로 열리지 않습니다.

<a id="telemetry"></a>
## `telemetry`

선택입니다.

```yaml
telemetry:
  logPath: ".polydeukes/roi.log" # 생략 시 기본값. gitignore에 두는 것을 권장
```

정상 판정, 차단, 증언, 권고, 미판정은 각각 한 줄의 기록을 남깁니다. 텔레메트리는 의도적으로
fail-open입니다. 기록 실패가 판정을 바꾸는 일은 없습니다. 다만 경로 값 자체는 로드 시점에 검증되어,
비어 있거나 공백뿐인 `logPath`는 거부됩니다.

`pdks covenant check`의 로그는 별도 파일로 지정하세요. 설정 로드 실패나 복구를 포함해 행을 쓰기 전에
선택한 경로를 루트 설정 후보 및 `--config-layer` 파일과 대조합니다. 심볼릭 링크를 따라가며
유닉스에서는 하드 링크도 확인합니다. 경로가 서로 다른지 확인할 수 없으면 행을 쓰지 않고 종료 코드
2로 끝납니다. 로그를 지정한 플래그, 환경 변수 또는 설정 경로를 바꾸고 다시 시도하세요.

<a id="witness"></a>
## `witness`

선택입니다.

```yaml
witness:
  token: "pdks witness" # 사람이 대화에 직접 입력하는 합의 문구
  ttlMinutes: 10 # 그 메시지 시점부터의 유효 시간(분)
```

사람이 설정된 토큰을 대화에 입력하면 증인(witness) 밸브가 열립니다. 그 메시지의 타임스탬프부터
`ttlMinutes` 동안 차단된 판정을 통과시킬 수 있으며, 시간이 지나면 차단이 재개됩니다. 이 섹션을 쓰면
두 키 모두 필수입니다. `token`은 공백을 제거한 뒤에도 값이 있어야 하고, `ttlMinutes`는 0보다 큰
유한한 수여야 합니다.

판정기는 밸브를 확인하기 전에 판정을 실행합니다. 차단된 판정만 `witnessed`로 바뀌며, 정상 판정과
권고는 기존 결과를 유지합니다.

**토큰은 메시지 첫 줄에 단독으로 놓여야 합니다.** 증언을 발동하는 것과 증언을 이야기하는 것은
다릅니다. 문장 안에서 토큰을 인용하거나 묻거나 설명하는 메시지는, 백틱으로 감싼 경우까지 포함해
밸브를 열지 않습니다. 첫 줄에 토큰만 있으면 발동하고, 이어지는 줄은 작업 내용으로 자유롭게 씁니다.

발동하는 메시지입니다. 첫 줄에 토큰만 두고 나머지 줄은 자유롭게 씁니다.

```text
pdks witness

이제 훅 파일을 고쳐줘
```

언급일 뿐인 메시지입니다. 밸브는 닫힌 채입니다.

```text
그런데 `pdks witness` 는 언제 만료되나요?
```

토큰 값 자체는 자유입니다. 어떤 문구든 쓸 수 있고, 접두사나 명령 형태를 검사하지 않습니다. 제약을
받는 것은 놓이는 자리뿐입니다.

어댑터가 토큰을 담은 메시지를 사람의 입력으로 확인해야 밸브가 열립니다. 토큰을 아는 것만으로는
증언할 수 없습니다. 밸브로 통과한 판정은 모두 `witnessed`로 기록됩니다. 출처가 사람이라고 명시된
메시지만 증인 입력으로 받습니다. [사람 증거 행](../host-support.ko.md#human-evidence)을 참고하세요.
출처가 없는 일반 prompt 이벤트는 밸브를 열지 않습니다. 호스트가 출처를 증명하지 못하면 보호된 변경은
사용자 터미널에서 처리합니다.

<a id="memory"></a>
## `memory`

선택 항목입니다. `pdks memory`만 이 절을 읽으며, 판정기는 읽지 않습니다. 선택 설치 패키지
`@polydeukes/memory`가
필요합니다([`pdks
memory`](../cli/memory.ko.md)).

```yaml
memory:
  include:
    - "docs/**/*.md"
  exclude:
    - "docs/releases/**"
  typeMap:
    adr: decision
  ticket:
    - from: frontmatter
      key: issue
    - type: plan
      from: title
      pattern: "[A-Z]+-[0-9]+"
  weights:
    decision: 2
  obligations:
    - line: '^\s*[-*] \[ \]'
      key: "[A-Z]+-[0-9]+"
    - section: "^Unresolved questions$"
  supersedes:
    - line: "superseded by"
      key: "(?<=RFC )[0-9]+"
      direction: superseded-by
```

| 키            | 필수   | 하는 일                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| ------------- | ------ | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `include`     | 예     | 비어 있지 않은 glob 목록이며, `pdks memory`를 실행한 디렉터리 기준입니다. 이 glob이 가리키는 `.md` 파일을 매번 읽습니다                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                           |
| `exclude`     | 아니요 | glob 목록이며, `include`와 같은 디렉터리를 기준으로 합니다. 이 glob 중 하나에 맞는 파일은 `include`가 가리키더라도 읽지 않습니다. 디렉터리에 맞는 glob은 그 아래 파일을 모두 뺍니다. `docs/releases/*`는 `docs/releases/old/v1.md`도 뺍니다                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| `typeMap`     | 아니요 | 문서 frontmatter의 `type`을 저장할 종류로 바꿉니다. 이 표에 없는 종류는 쓰인 그대로 저장합니다                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| `ticket`      | 아니요 | 문서와 함께 저장할 티켓 값을 얻는 방법의 순서 있는 목록입니다. `from: title`은 제목을, `from: frontmatter`는 `key`로 지정한 frontmatter 필드를 읽고, `from: path`는 문서 ID, 즉 `pdks memory`를 실행한 디렉터리를 기준으로 한 파일 경로에서 `.md`를 뗀 문자열(`text/2094-nll`)을 읽습니다. `type`은 frontmatter의 `type`이 그 값과 같은 문서로 항목을 한정하고, `pattern`은 정규식의 첫 일치 부분만 남깁니다. 비어 있지 않은 값을 처음 낸 항목이 이깁니다                                                                                                                                                                                                                                                                                                                                                                                                         |
| `weights`     | 아니요 | 저장된 종류를 음이 아닌 수에 대응시킵니다. 가중치가 클수록 그 종류의 절이 검색 결과에서 앞에 옵니다                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| `obligations` | 아니요 | [`pdks memory obligations`](../cli/memory.ko.md#obligations)가 나열할 의무(obligation)를 추출하는 추출 설정의 목록입니다. 줄 추출 설정은 `line`과 `key`를 가집니다. 모든 절에서 `line`에 맞는 줄마다, 그 줄 안에서 `key`에 맞는 부분 하나당 의무 하나를 만들고 맞은 문자열을 키로 삼습니다. 절 추출 설정은 `section` 하나만 가집니다. 제목이 `section`에 맞는 H2 절 하나가 의무 하나이고, 키는 `ticket` 추출 설정이 얻은 문서의 티켓입니다. 티켓이 없는 문서에서는 의무가 생기지 않습니다. 한 항목은 두 형태 중 하나만 씁니다                                                                                                                                                                                                                                                                                                                                     |
| `supersedes`  | 아니요 | 어느 문서가 어느 문서를 대체(supersede)하는지 기록하는 추출 설정의 목록입니다. 추출 설정마다 `line`, `key`, `direction`을 가집니다. 모든 절에서 `line`에 맞는 줄마다, 그 줄 안에서 `key`에 맞는 부분 하나당 대상 하나를 적은 것으로 봅니다. `direction: supersedes`는 이 문서가 대상을 대체한다는 뜻이고, `direction: superseded-by`는 대상이 이 문서를 대체한다는 뜻입니다. 대상은 먼저 위키링크 이름과 같은 방식으로 문서 이름에서 찾고(문서 ID가 대상과 같거나 `/<대상>`으로 끝나는 문서, 대소문자 무시, 여럿이면 선언한 문서와 같은 디렉터리의 것), 그다음 티켓이 대상과 같은 다른 문서가 하나일 때 그 문서로 정합니다. 둘 다 아니면 미해소로 남고 [`pdks memory lint`](../cli/memory.ko.md#lint)가 보고합니다. 대체된 문서의 절은 검색 결과에서 다른 결과 뒤에 오고, [`pdks memory supersession`](../cli/memory.ko.md#supersession)이 대체 사슬을 나열합니다 |

설정 변경은 다음 기억 질의에서 현재 마크다운과 함께 다시 계산됩니다.

<a id="discipline-lists"></a>
## 규율 목록

`disciplines:` 목록 하나에 규율을 작성하세요. 읽는 증거에 따라 판정할 표면이 자동으로 정해집니다.
파일 내용과 경로는 두 표면에서, 명령줄·대화 기록·주체·생성 기록(sidecar)은 세션에서만 판정합니다.
`changes`는 변경 집합에서만 제공됩니다. 하위 호환을 위해 `sessionDisciplines:`에도 세션 전용 항목을
적을 수 있습니다.

<a id="channel-to-list"></a>
### 증거 채널

추출 단계를 비롯해 선언의 어느 위치에서든 세션 증거를 읽으면 항목 전체를 세션 표면으로 보냅니다.

<a id="placement-rule"></a>
### 배치 조건

초안은 `disciplines`에 적으세요. `changes`와 세션 증거를 함께 제공하는 표면이 없으므로 두 검사를
분리하세요. 목록 전체에서 ID가 고유해야 합니다. 다음 일곱 ID는 예약되어 있습니다.

`self-mod`, `shell-mod`, `transcript-mod`, `covenant-check`, `shell-unjudgeable`, `baseline`,
`policy-lock`

<a id="lists-in-practice"></a>
### 표면마다 무엇을 컴파일하는가

표준 입력으로 입력 IR을 읽는 `pdks covenant check`는 `disciplines`의 모든 항목을 컴파일한 다음
`sessionDisciplines`를 컴파일합니다. 그중 `changes`를 읽는 항목은 범위 안의 파일 변경에 대해
판정하는 대신 `skipped`로 기록합니다. 그 항목의 컴파일 오류는 두 표면 모두에서 로드 오류입니다.
`--diff`에서는 `disciplines`만 컴파일합니다. `pdks explain`의 세션 머리줄은
`disciplines <n> · sessionDisciplines <m>`을, 변경 집합 머리줄은 `disciplines <n>`을 표시합니다.
수는 증거 채널에 따라 분류한 결과를 나타내고, 세션 집계는 `changes`를 읽는 항목을 `skip`으로 셉니다.

```yaml
disciplines:
  - id: "covenant-vocabulary"
    declare:
      mechanism: "added-only"
      scope: { source: "target.path", include: ["^packages/"] }
      supply: { pre: "empty", post: "empty" }
      extract:
        before: [{ op: "source", of: "pre" }, { op: "lines" }]
        after: [{ op: "source", of: "post" }, { op: "lines" }]
        added: [{ op: "onlyIn", of: "after", notIn: "before" }]
      relate:
        - { id: "nothing-added", relation: { op: "empty", of: "added" }, message: "adds {value}" }

  - id: "docs-stay-bilingual"
    declare:
      mechanism: "companion"
      scope: { source: "target.path", include: ['\.md$'] }
      extract:
        en:
          - { op: "source", of: "target.path" }
          - { op: "keyByPattern", re: '^(.+?)(?<!\.ko)\.md$' }
        koChanged:
          - { op: "source", of: "changes" }
          - { op: "items" }
          - { op: "keyByPattern", re: '^(.+)\.ko\.md$' }
      relate:
        - id: "ko-follows"
          relation: { op: "implies", of: "en", requires: "koChanged" }
          message: "{value} changed without {key}.ko.md"

  - id: "pnpm-only"
    declare:
      mechanism: "forbidden-command"
      scope: { source: "command" }
      extract:
        hits:
          - { op: "source", of: "command" }
          - { op: "lines" }
          - { op: "matches", re: '\bnpm install\b' }
      relate:
        - { id: "no-npm", relation: { op: "empty", of: "hits" }, message: "{value}" }
```

`sessionDisciplines:`의 항목은 본문을 바꾸지 않고 `disciplines:`로 옮길 수 있습니다.

<a id="delegation"></a>
### 정책 잠금

규율과 정책 블록 다섯 가지(`witness`, `protectedPaths`, `telemetry`, `adapters`, `memory`)의
기본값은 `locked: false`입니다. 에이전트는 증인 없이 `locked: true`로 강화할 수 있습니다. 잠금 해제,
완화, 삭제, 이름 변경, 컴파일된 정규 IR 변경이나 잠긴 블록 수정은 `policy-lock` 위반입니다. 잠긴
항목이 하나라도 있으면 `witness` 추가·수정·삭제도 위반입니다.

세션에서 잠금을 위반하면 사람이 증인 밸브를 열지 않는 한 `policy-lock`이 `--enforce`와 무관하게
차단합니다. `--diff`에서는 `--enforce`를 따르며 기본값은 `advise`입니다. 변경 집합 표면에는 증인
밸브가 없습니다.

<a id="config-layer"></a>
### 설정 층

여러 저장소를 판정하는 프로그램은 자기 규율을 판정받는 모든 트리 밖의 파일에 두고
`pdks covenant check --config-layer <path>`(SDK의 `configLayer` 필드)로 넘길 수 있습니다. 층은
`disciplines`, `sessionDisciplines`, `$schema`만 담는 yaml 또는 json 파일이며, 그 밖의 키가 있으면
그 키를 대며 층을 거부합니다.

```yaml
sessionDisciplines:
  - id: "no-flushall"
    why: "tests share one Redis server"
    declare:
      mechanism: "forbidden-command"
      scope: { source: "command" }
      extract:
        hits:
          - { op: "source", of: "command" }
          - { op: "lines" }
          - { op: "matches", re: '\bFLUSHALL\b' }
      relate:
        - { id: "no-flush", relation: { op: "empty", of: "hits" }, message: "{value}" }
```

층의 각 목록은 설정의 같은 이름 목록 뒤에 이어 붙고, 합친 설정을 하나로 검증합니다. 배치 조건은 층
항목에도 적용되고, 같은 id가 두 파일에 함께 있을 수 없습니다. 그 밖의 모든 것, 곧 `protectedPaths` ·
`witness` · `telemetry`와 세계를 읽는 위치는 판정받는 프로젝트의 설정과 트리에서 그대로 옵니다. 층은
`protectedPaths`에 더해지지 않습니다. 판정받는 에이전트가 쓸 수 없는 곳에 층을 두는 것은 호출자의
배치입니다. 읽거나 로드할 수 없는 층은 실행을 fail-closed로 막습니다.

<a id="disciplines"></a>
## `disciplines`

항목마다 고유한 `id`와 키워드 하나를 쓰세요. 선택 항목 `why`는 차단 이유를 설명합니다. 키워드로
표현할 수 없으면 [`declare`](../declaration-language/index.ko.md)를 사용하세요. 경로는 저장소 기준
상대 경로에 ECMAScript 정규식으로 맞춥니다. 메시지의 `{value}`와 `{key}`에는 첫 위반 항목의 값과
키가 들어갑니다.

<a id="forbid"></a>
### `forbid`

항목마다 금지할 대상 하나를 고르세요.

| 키        | 필수 여부 | 뜻과 기본값                |
| --------- | --------- | -------------------------- |
| `command` | 택일      | 셸 명령줄(세션)            |
| `added`   | 택일      | 추가한 텍스트(세션과 diff) |
| `path`    | 택일      | 파일 경로(세션과 diff)     |
| `actor`   | 택일      | 하위 에이전트의 작업(세션) |
| `edit`    | 택일      | 파일 편집(세션)            |

```yaml
disciplines:
  - id: no-publish
    forbid:
      command: { pattern: "^npm publish", message: "Use the release job" }
```

<a id="forbid-command"></a>
### `forbid.command`

셸 호출에서 here 문서 본문을 포함해 일치하는 줄을 금지합니다(세션 전용).

| 키        | 필수 여부 | 뜻과 기본값                                       |
| --------- | --------- | ------------------------------------------------- |
| `pattern` | 필수      | ECMAScript 정규식 하나 또는 목록 중 하나라도 일치 |
| `message` | 필수      | 위반 메시지                                       |

```yaml
disciplines:
  - id: no-force
    forbid:
      command: { pattern: '--force\b', message: "Check this command: {value}" }
```

<a id="forbid-added"></a>
### `forbid.added`

일치 횟수가 늘어나는 변경을 금지합니다(세션과 diff). 기본적으로 줄마다 첫 일치만 셉니다.

| 키               | 필수 여부 | 뜻과 기본값                                                       |
| ---------------- | --------- | ----------------------------------------------------------------- |
| `files`          | 필수      | 파일 경로 정규식 하나 또는 목록                                   |
| `exclude`        | 선택      | 규율에서 제외할 파일 경로 정규식 하나 또는 목록(기본값 없음)      |
| `pattern`        | 택일      | ECMAScript 정규식 하나 또는 목록                                  |
| `patterns`       | 택일      | `pattern`과 같은 뜻이며 둘 중 하나만 사용                         |
| `multiline`      | 선택      | 여러 줄에 걸쳐 검색(false). 켜면 `ignoreComments: true` 사용 불가 |
| `ignoreComments` | 선택      | 앞 공백 뒤에 `//`, `/*`, `*`로 시작하는 줄 제외(false)            |
| `message`        | 필수      | 위반 메시지                                                       |

```yaml
disciplines:
  - id: no-new-todo
    forbid:
      added:
        files: "^src/"
        exclude: '\.test\.ts$'
        pattern: "TODO"
        message: "Resolve {key} in {value}"
```

<a id="forbid-path"></a>
### `forbid.path`

지정한 경로와 일치하는 파일의 변경을 금지합니다(세션과 diff).

| 키        | 필수 여부 | 뜻과 기본값                                                  |
| --------- | --------- | ------------------------------------------------------------ |
| `files`   | 필수      | 파일 경로 정규식 하나 또는 목록                              |
| `exclude` | 선택      | 규율에서 제외할 파일 경로 정규식 하나 또는 목록(기본값 없음) |
| `pattern` | 필수      | 금지할 경로 정규식 하나                                      |
| `message` | 필수      | 위반 메시지                                                  |

```yaml
disciplines:
  - id: no-temp
    forbid:
      path: { files: "^src/", pattern: '\.tmp$', message: "Remove {value}" }
```

<a id="forbid-actor"></a>
### `forbid.actor`

해당 하위 에이전트의 편집이나 명령을 금지합니다(세션 전용).

| 키          | 필수 여부 | 뜻과 기본값                                               |
| ----------- | --------- | --------------------------------------------------------- |
| `files`     | 택일      | 편집할 파일 경로 정규식 하나 또는 목록                    |
| `onCommand` | 택일      | 셸 명령 정규식 하나 또는 목록                             |
| `actor`     | 필수      | 에이전트 유형 정규식 또는 모든 하위 에이전트를 뜻하는 `*` |
| `message`   | 필수      | 위반 메시지                                               |

```yaml
disciplines:
  - id: reviewers-read-only
    forbid:
      actor: { files: "^src/", actor: "^reviewer$", message: "Leave edits to the author" }
```

<a id="forbid-edit"></a>
### `forbid.edit`

범위 안의 편집을 금지합니다(세션 전용). 허용한 에이전트의 편집은 `block`과 `advise` 모두에서
`passed`로 기록합니다. 판정기는 아무것도 출력하지 않고 종료 코드 0으로 끝납니다.

| 키           | 필수 여부 | 뜻과 기본값                                                  |
| ------------ | --------- | ------------------------------------------------------------ |
| `files`      | 필수      | 파일 경로 정규식 하나 또는 목록                              |
| `exclude`    | 선택      | 규율에서 제외할 파일 경로 정규식 하나 또는 목록(기본값 없음) |
| `allowActor` | 선택      | 허용할 에이전트 유형 정규식(기본값 없음)                     |
| `message`    | 필수      | 위반 메시지                                                  |

```yaml
disciplines:
  - id: generated-only
    forbid:
      edit: { files: "^generated/", allowActor: "^generator$", message: "Run the generator" }
```

<a id="require-before"></a>
### `requireBefore`

앞서 성공한 호출이 없으면 편집이나 명령을 금지합니다(세션 전용). 기록을 제공받지 못하면 `skipped`로
남깁니다.

| 키          | 필수 여부 | 뜻과 기본값                                                                         |
| ----------- | --------- | ----------------------------------------------------------------------------------- |
| `files`     | 택일      | 편집할 파일 경로 정규식 하나 또는 목록                                              |
| `onCommand` | 택일      | 셸 명령 정규식 하나 또는 목록                                                       |
| `require`   | 필수      | 하나 이상의 항목을 모두 충족해야 합니다. 항목마다 아래 네 종류 중 하나를 선택하세요 |
| `command`   | 택일      | 셸 명령 정규식                                                                      |
| `read`      | 택일      | 읽기 도구나 `cat`의 경로 끝에 맞출 정규식. `^`, `$` 앵커 금지                       |
| `tool`      | 택일      | 도구 이름 정규식                                                                    |
| `anyOf`     | 택일      | 각각 `command`, `read`, `tool` 중 하나만 담은 대안 목록. 하나 이상 성공해야 함      |
| `message`   | 조건부    | 항목별 메시지가 공통 메시지보다 우선합니다. 모든 항목에 두 위치 중 하나는 필수      |

```yaml
disciplines:
  - id: read-design
    requireBefore:
      files: "^src/"
      require:
        - read: 'design/architecture\.md'
      message: "Read the design first"
```

<a id="keep-lines"></a>
### `keepLines`

일치한 키가 사라지는 변경을 금지합니다(세션과 diff).

| 키        | 필수 여부 | 뜻과 기본값                                                  |
| --------- | --------- | ------------------------------------------------------------ |
| `files`   | 필수      | 파일 경로 정규식 하나 또는 목록                              |
| `exclude` | 선택      | 규율에서 제외할 파일 경로 정규식 하나 또는 목록(기본값 없음) |
| `pattern` | 필수      | 줄에 적용할 정규식. 첫 캡처 또는 일치한 전체 문자열이 키     |
| `message` | 필수      | 위반 메시지                                                  |

```yaml
disciplines:
  - id: keep-license
    keepLines:
      files: "^src/"
      pattern: "^License: (.+)$"
      message: "Keep license {key}"
```

<a id="require-companion"></a>
### `requireCompanion`

짝 중 한 파일만 바꾸는 변경을 금지합니다(diff 전용). 양쪽 첫 캡처 그룹이 같은 짝 이름을 담아야
합니다.

| 키           | 필수 여부 | 뜻과 기본값                                                                                                 |
| ------------ | --------- | ----------------------------------------------------------------------------------------------------------- |
| `files`      | 필수      | 파일 경로 정규식 하나 또는 목록                                                                             |
| `exclude`    | 선택      | 규율에서 제외할 파일 경로 정규식 하나 또는 목록(기본값 없음)                                                |
| `pair`       | 필수      | 경로 정규식 두 개                                                                                           |
| `pair.left`  | 필수      | `left`는 첫 경로와 일치                                                                                     |
| `pair.right` | 필수      | `right`는 짝 경로와 일치                                                                                    |
| `message`    | 선택      | 문자열 또는 단독 변경한 쪽별 `left`, `right` 메시지 둘 다. 기본값은 `{value} changed without its companion` |

```yaml
disciplines:
  - id: paired-guides
    requireCompanion:
      files: "^guides/"
      pair:
        left: '^guides/(.+)\.en\.md$'
        right: '^guides/(.+)\.ko\.md$'
```

<a id="match-json"></a>
### `matchJson`

두 JSON 선택값이 다르면 위반입니다(세션과 diff). diff에서는 작업 트리의 두 파일 전체를 읽습니다.

| 키        | 필수 여부 | 뜻과 기본값                                                                        |
| --------- | --------- | ---------------------------------------------------------------------------------- |
| `files`   | 선택      | 판정을 시작할 경로 정규식 하나 또는 목록. 생략하면 두 파일 중 하나만 바뀌어도 판정 |
| `left`    | 필수      | 첫 선택값                                                                          |
| `right`   | 필수      | 두 번째 선택값                                                                     |
| `file`    | 필수      | `left.file`과 `right.file`은 저장소 기준 상대 경로 문자열                          |
| `path`    | 필수      | `left.path`와 `right.path`는 점으로 구분한 필드 경로                               |
| `message` | 필수      | 위반 메시지                                                                        |

```yaml
disciplines:
  - id: same-version
    matchJson:
      left: { file: package.json, path: version }
      right: { file: release.json, path: app.version }
      message: "Align the release versions"
```

<a id="enforce"></a>
### `enforce`

기본값 `advise`는 `advised`로 기록하고 계속합니다. `block`은 세션 호출과 `--enforce block`을 지정한
diff 검사를 중단합니다(종료 코드 2). 판정할 수 없는 본문은 두 수준 모두 차단합니다.

<a id="locked"></a>
### `locked`

기본값은 `false`입니다. `true`이면 `policy-lock`이 컴파일한 항목의 변경과 삭제, 잠금 해제를
제한합니다. [정책 잠금](#delegation)을 참고하세요.

<a id="draft"></a>
### `draft`

아직 판정할 수 없는 약속에는
`{ id: benchmark, why: "성능 주장의 근거를 측정합니다", draft: true }`를 쓰세요. `locked`만 선택
사항입니다. `pdks explain`에는 `unpromoted`로 나오며 두 표면 모두 판정을 기록하지 않습니다.
