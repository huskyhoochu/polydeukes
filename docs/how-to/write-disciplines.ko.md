# 규율 작성하기

[English](../how-to/write-disciplines.md) · **한국어**

<a id="discipline-draft"></a>
## 반복되는 실수를 말로 설명하기

어떤 실수가 반복되는지, 어디에서는 허용해야 하는지 에이전트에게 알려 주세요. YAML 문법이나 정규식을
몰라도 됩니다.

> `discipline-draft`로 규율을 만들어 줘. `src/` 아래 TypeScript 코드에서 `fetch()`를 직접 써서 공통
> 타임아웃을 자꾸 건너뛰고 있어. `src/http/client.ts` 안에서는 허용하고, 다른 파일에서는
> `request()`를 쓰라고 알려 줘. 두 경우 모두 확인해 줘.

이 스킬은 [에이전트 어댑터](./install.ko.md)에 들어 있습니다. 처음이라면 프로젝트 루트에서
[사용하는 어댑터의 `init`](./connect-surfaces.ko.md)을 실행하세요.

에이전트는 설치된 버전의 `pdks docs discipline`을 읽고 프로젝트 설정에 규율을 추가합니다.
[이 예시의 판정 기록](#test-request-entry)에서 같은 규율 ID로 직접 호출은 `advised`, `request()`
호출은 `passed`인지 확인하세요. 검사에서 제외한 파일은 통과 사례로 쓸 수 없습니다. 처음에는 경고만
합니다. 결과를 확인한 뒤 차단할지 결정하세요.

<a id="authoring"></a>
## 직접 작성하기

1. “`src/` 아래에 `fetch()` 직접 호출을 추가하지 않습니다”처럼 관측할 수 있는 약속을 한 문장으로
   쓰세요.
2. 필요한 증거에 따라 키워드를 고르세요.

| 막으려는 일                        | 키워드             |
| ---------------------------------- | ------------------ |
| 셸 명령 실행                       | `forbid.command`   |
| 일치하는 텍스트 추가               | `forbid.added`     |
| 금지한 경로 변경                   | `forbid.path`      |
| 하위 에이전트의 편집이나 명령 실행 | `forbid.actor`     |
| 허용한 에이전트 외의 편집          | `forbid.edit`      |
| 앞서 성공한 호출 없이 진행         | `requireBefore`    |
| 표식 삭제                          | `keepLines`        |
| 짝 중 한 파일만 변경               | `requireCompanion` |
| 두 JSON 값의 불일치                | `matchJson`        |

세션에서는 명령, 행위자, 호스트가 제공한 이력을 관측합니다. 파일 편집은 변경 전후의 파일 전체를
제공합니다. diff에서는 변경 경로 전체를 보지만 수정한 파일은 삭제한 줄과 추가한 줄만 봅니다.

3. 루트 설정의 `disciplines` 목록에
   [키워드 예제](../reference/configuration/index.ko.md#disciplines)를 복사하세요. 고유한 `id`를
   붙이고 기본값 `advise`를 유지하세요.
4. `pdks explain`으로 ID와 판정 표면을 확인하세요.
5. 범위 안에서 위반과 통과를 한 건씩 만드세요. 연결한 세션에서 시도하거나 변경마다
   `git diff | pdks covenant check --diff`를 실행하세요. `.polydeukes/roi.log`에서 `advised`와
   `passed`를 확인하세요. `forbid.edit`의 `passed`는 범위 밖 경로로 확인하세요.

`enforce: block`과 `locked: true`는 프로젝트 담당자가 각각 결정합니다. 키워드로 표현할 수 없는
약속에는 `declare`를 쓰세요.

<a id="convert-declarations"></a>
## 선언을 키워드로 옮기기

1. 먼저 `pdks` 실행 파일을 업그레이드하세요. Git 인덱스에는 원래 설정을 유지하세요.
2. `declare` 또는 `sessionDisciplines` 항목을 한 번에 하나씩 ID를 유지하며 `disciplines`에 다시
   쓰세요.
3. 스테이징하기 전에 `pdks covenant compare --worktree`를 실행하세요. `changes`에 없는 ID는 같은
   선언으로 컴파일됩니다. 나온 ID는 위반과 통과를 한 건씩 확인하세요. 추출이나 관계의 이름만
   바뀌어도 변경으로 집계합니다.
4. 소유자가 선택한 대로 잠금을 설정하고 스테이징한 뒤 커밋하세요. 다음 항목도 같은 순서로 옮기세요.

<a id="added-line-check"></a>
## 요청은 요청 래퍼를 거치게 하기

이 항목은 관측 범위 안의 파일에서 `fetch(`를 포함한 줄이 변경 전보다 늘면 보고합니다.
`src/http/client.ts`를 제외한 `src/` 아래 TypeScript 파일을 검사합니다. 해당 래퍼를 거치는 요청에는
래퍼의 타임아웃이 적용됩니다.

[`pdks` 실행 파일](./install.ko.md)을 설치한 뒤, 예제용 빈 Git 프로젝트를 만듭니다:

```sh
mkdir pdks-request-example
cd pdks-request-example
git init
```

아래 전체 YAML을 이 예제 프로젝트의 `polydeukes.config.yaml`로 저장합니다.

기존 프로젝트에서는 규율 항목만 `disciplines:` 아래에 넣습니다. 사람이 여는 최상위 증인 밸브
설정(`witness`)을 비롯해 기존 보호 설정과 텔레메트리 설정을 유지합니다. 프로젝트의 래퍼 파일에 맞게
`files`와 `exclude` 경로를 조정하고, `pattern`을 해당 프로젝트의 직접 호출 문법에 맞게 바꿉니다.
`id`와 `why`도 프로젝트의 용어로 다시 씁니다.

```yaml
telemetry:
  logPath: ".polydeukes/roi.log"
disciplines:
  - id: "requests-go-through-the-client"
    why: "a request made outside src/http/client.ts skips the timeout that file applies"
    forbid:
      added:
        files: '^src/.+\.ts$'
        exclude: '^src/http/client\.ts$'
        pattern: '\bfetch\('
        message: "adds a direct request: {value}"
```

`files`는 `src/` 아래 TypeScript 경로를 선택하고, `exclude`는 래퍼를 관측 범위에서 제외합니다.
`pattern`은 한 줄에서 첫 번째 일치만 세어 변경 전후에 일치하는 줄 수를 비교합니다. 일치하는 줄을
다른 일치하는 줄로 바꾸면 수는 같습니다. 파일을 만들면 일치하는 줄이 추가될 수 있고, 삭제하면
추가되지 않습니다. `message`의 `{value}`는 일치하는 줄입니다. `enforce`를 생략하면 위반을 권고로
기록합니다.

각 필드는 [`forbid.added` 참조](../reference/configuration/index.ko.md#forbid-added)를 참고하세요.
`pdks explain --ir`은 컴파일된 선언을 출력하며, 문법은
[선언 언어 참조](../reference/declaration-language/index.ko.md)에 있습니다.

<a id="check-request-entry"></a>
### 등록 결과 확인하기

[`pdks explain`](../reference/cli/explain.ko.md)을 실행하세요. 세션과 diff 입력에 각각
`requests-go-through-the-client`가 `declare`로 표시돼야 합니다.
[diff 검사](../reference/cli/covenant-check.ko.md#diff-translation)에서는 변경 구간에서 일치하는 줄
수를 비교합니다.

<a id="test-request-entry"></a>
### 위반, 수정, 제외 경로 시험하기

연습용 프로젝트에서 비교 기준이 될 커밋을 만드세요. 로컬 Git 작성자 정보가 필요합니다.

```sh
mkdir -p src/http
printf 'export const request = (url: string) => fetch(url, { signal: AbortSignal.timeout(5000) });\n' > src/http/client.ts
printf "import { request } from './http/client';\n\nexport const loadOrders = () => request('/orders');\n" > src/orders.ts
git add src
git commit -m 'docs: prepare request example'
```

직접 요청을 추가하고 diff를 검사합니다:

```sh
printf "\nexport const loadUsers = () => fetch('/users');\n" >> src/orders.ts
git diff HEAD | pdks covenant check --diff
```

명령은 종료 코드 0으로 끝나고 표준 오류에 다음 줄을 출력합니다:

```text
discipline 'requests-go-through-the-client' broken on src/orders.ts: adds a direct request: export const loadUsers = () => fetch('/users'); — why: a request made outside src/http/client.ts skips the timeout that file applies
covenant advisory: 1 verdict(s) recorded as advised, not blocked
```

래퍼를 사용하도록 변경을 수정하고 다시 검사합니다:

```sh
git restore -- src/orders.ts
printf "\nexport const loadUsers = () => request('/users');\n" >> src/orders.ts
git diff HEAD | pdks covenant check --diff
```

명령은 아무것도 출력하지 않고 종료 코드 0으로 끝납니다. 이제 래퍼 자체에 관측 범위 밖 변경을 만들어
봅니다:

```sh
git restore -- src/orders.ts
printf "export const ping = () => fetch('/ping');\n" >> src/http/client.ts
git diff HEAD | pdks covenant check --diff
```

명령은 아무것도 출력하지 않고 종료 코드 0으로 끝납니다. 이 경로에서는 이 규율을 판정하지 않습니다.
확인이 끝나면 래퍼를 되돌립니다:

```sh
git restore -- src/http/client.ts
```

<a id="read-request-results"></a>
### 세 판정 기록 비교하기

`.polydeukes/roi.log`에서 판정 결과와 ID를 함께 확인하세요.

1. 직접 호출하면 `requests-go-through-the-client`에 `advised`가 기록됩니다. `witnesses`에 일치한
   줄이 담깁니다.
2. 래퍼를 거치면 같은 ID에 `passed`가 기록됩니다.
3. 래퍼 내부를 수정하면 `passed covenant-check`만 기록됩니다. 이 파일은 규율 적용 범위 밖입니다.

[다른 판정 결과 읽기](../troubleshooting.ko.md#reading-verdict) ·
[사람의 증인 역할](../concepts/judgment.ko.md#enforcement-and-witness)

<a id="locale-key-pairing"></a>
## 번역 파일을 함께 바꾸기

이 항목은 한쪽에만 키를 추가하는 경우를 포함해 번역 파일 하나만 바꾸면 보고합니다.

아래 YAML은 완전한 설정 파일입니다. 새 디렉터리에서 `git init`으로 만든 빈 예제 프로젝트에
`polydeukes.config.yaml`로 저장합니다. 예제 프로젝트를 만드는 명령은
[요청 래퍼 예제](#added-line-check)에 있습니다.

기존 프로젝트에서는 규율 항목만 `disciplines:` 아래에 넣어 텔레메트리와 보호 설정을 유지합니다.

앞 절의 예제 프로젝트를 이어서 쓴다면 앞 절의 항목 아래에 이 항목을 추가해도 됩니다.

```yaml
telemetry:
  logPath: ".polydeukes/roi.log"
disciplines:
  - id: "locale-files-change-together"
    why: "a key added to one locale must reach the other"
    requireCompanion:
      files: '^locales/(ko|en)\.json$'
      pair:
        left: '^(locales)/ko\.json$'
        right: '^(locales)/en\.json$'
      message:
        left: "{value} changed without locales/en.json"
        right: "{value} changed without locales/ko.json"
```

`requireCompanion`은 파일 내용이 아니라 변경된 경로를 비교합니다. 양쪽 캡처 그룹 1은 같은 쌍을
가리켜야 하며, 여기서는 둘 다 `locales`를 캡처합니다. 기본 강제 수준은 `advise`입니다. diff
표면에서만 판정합니다. 에이전트 세션에 대해 `pdks explain`은
`skip ... reads changes — judged on the change-set surface`로 표시합니다.

한 파일의 값만 바꿔도 보고합니다. 두 파일을 모두 바꾸면 키가 달라도 통과합니다. 두 파일의 키를
비교하는 키워드는 없습니다. `matchJson`은 선택한 값을 비교하며, 번역 값은 서로 다릅니다.

키 자체가 같은지 확인하려면 두 파일을
[`json`과 `flattenKeys`](../reference/declaration-language/index.ko.md#extract-steps)로 읽고
[`equal`](../reference/declaration-language/index.ko.md#relations)로 비교하는 `declare`를
작성하세요. 선택한 JSON 값이 같은지 확인하려면
[`matchJson` 레시피](../recipes/schema-enums-agree.ko.md)를 사용하세요.

<a id="test-locale-pair"></a>
### 한 파일만 바꾼 뒤 두 파일 모두 바꿔 보기

예제 프로젝트 루트에서 키가 같은 파일을 만들고 git 추적 대상으로 등록합니다. 아래 커밋에는 평소
사용하는 git 작성자 설정이 필요합니다. 이 커밋이 작업 트리 비교의 기준이 됩니다.

```sh
mkdir -p locales
printf '{"home":"Home"}\n' > locales/en.json
printf '{"home":"홈"}\n' > locales/ko.json
git add locales/en.json locales/ko.json
git commit -m 'docs: prepare locale example'
printf '{"home":"Home","settings":"Settings"}\n' > locales/en.json
git diff HEAD | pdks covenant check --diff
```

명령은 종료 코드 0으로 끝나고 표준 오류에 다음 줄을 출력합니다:

```text
discipline 'locale-files-change-together' broken on locales/en.json: locales/en.json changed without locales/ko.json — why: a key added to one locale must reach the other
covenant advisory: 1 verdict(s) recorded as advised, not blocked
```

한국어 파일에 빠진 키를 추가하고 다시 검사합니다:

```sh
printf '{"home":"홈","settings":"설정"}\n' > locales/ko.json
git diff HEAD | pdks covenant check --diff
```

명령은 아무것도 출력하지 않고 종료 코드 0으로 끝납니다. 두 파일을 모두 바꿨기 때문입니다. 확인이
끝나면 두 예제 파일을 커밋한 기준 상태로 되돌립니다.

```sh
git restore -- locales/en.json locales/ko.json
```

`git diff HEAD`는 마지막 커밋과의 차이를 냅니다. 아직 git이 추적하지 않는 파일은 `git add -N`을
거쳐야 diff에 나타납니다. 이 예제는 수정 사례를 검사하고 쉽게 원상 복구하기 위해 기준 상태를
커밋합니다. 관측된 변경 중 하나 이상이 해당 항목의 적용 범위와 일치해야 합니다.

<a id="locale-key-pairing-many"></a>
### 번역 파일이 셋 이상일 때

`en`을 공통 파일로 두고 쌍마다 항목 하나를 작성합니다. `en`, `ko`, `fr`의 경우
`locale-files-change-together` 항목을 다음 두 항목으로 바꿉니다:

```yaml
- id: "locale-en-ko-change-together"
  why: "a key added to one locale must reach the other"
  requireCompanion:
    files: '^locales/(en|ko)\.json$'
    pair: { left: '^(locales)/en\.json$', right: '^(locales)/ko\.json$' }
- id: "locale-en-fr-change-together"
  why: "a key added to one locale must reach the other"
  requireCompanion:
    files: '^locales/(en|fr)\.json$'
    pair: { left: '^(locales)/en\.json$', right: '^(locales)/fr\.json$' }
```

세 파일 중 하나나 둘만 바꾸면 적어도 한 항목이 권고를 기록합니다. 셋을 모두 바꾸면 통과합니다.
`message`를 생략하면 기본 메시지는 `{value} changed without its companion`입니다. 파일이 하나 늘
때마다 `en`과 쌍을 이루는 항목 하나를 추가합니다.

<a id="which-list"></a>
## 규율을 판정할 표면

`disciplines:` 목록 하나에 규율을 작성하세요. 읽는 증거에 따라 판정할 표면이 자동으로 정해집니다.
파일 내용과 경로는 두 표면에서, 명령줄·대화 기록·주체·생성 기록(sidecar)은 세션에서만 판정합니다.
`changes`는 변경 집합에서만 제공됩니다. 하위 호환을 위해 `sessionDisciplines:`에도 세션 전용 항목을
적을 수 있습니다.

<a id="posture"></a>
## 무인 실시간 표면의 기본 자세

사람이 지켜보지 않는 어댑터 훅이나 SDK 호출자는 차단과 권고를 받았을 때 어떻게 처리할지 정해야
합니다.

**권고만으로는 루프가 위반을 수정하지 않을 때 `enforce: block`을 사용합니다.** 호출자는 모델에게
사유와 재시도 방법을 전달해야 합니다. 루프가 진단에 따라 조치할 수 없는 항목은 `advise`로 두고,
기록된 위반을 사람이 검토할 수 있게 합니다. 해당 루프의 실제 관측 결과를 바탕으로 강제 수준을
선택하세요.

**진단을 호출자에게 돌려줍니다.** `checkCovenant`는 판정기의 stderr를 담은
`{ verdict: 'blocked', reason }` 또는 종료 코드 0인 실행의 권고를 담은
`{ verdict: 'upheld', advisories }`를 반환합니다. 호출자는 진단을 모델에게 전달할지, 이슈나 로그에
기록할지, 재시도하거나 중단할지 정합니다. 권고도 호출자가 전달해야 모델이 읽을 수 있습니다. 반환
타입은 [SDK 참조](../reference/packages/sdk-ts.ko.md#verdicts)에 있습니다.

SDK는 실행 전체에 기본값 `enforce: 'block'`을 적용합니다. 이 수준에서는 보호 경로와 `enforce: block`
항목이 호출을 멈출 수 있고, 나머지 규율 위반은 `advised`로 기록됩니다. 세 에이전트 어댑터도 같은
설정을 사용합니다.

<a id="when-to-draft"></a>
## 선언 대신 초안으로 남길 때

필요한 약속이지만 현재 문법으로 표현할 수 없다면 `draft`로 등록합니다.

```yaml
disciplines:
  - id: "benchmark-supports-performance-claim"
    why: "a performance claim must be supported by a fresh benchmark run during judgment."
    draft: true
```

`draft: true`인 항목은 판정 결과나 텔레메트리 행을 남기지 않습니다. 설정에는 등록돼 있으므로
`pdks explain`에서 확인할 수 있습니다.

<a id="proof-runs"></a>
## 규율 검증하기

1. `pdks explain`으로 ID와 적용 범위, 지원하는 입력을 확인하세요. 초안은 판정 결과가 나오지
   않습니다.
2. 위반할 변경과 허용할 변경을 한 건씩 시험하세요. [요청 예제](#read-request-results)나
   [번역 파일 예제](#test-locale-pair)와 결과를 비교하세요.
3. 로그에 규율 ID가 없다면 무시한 경로, 비교한 diff,
   [관측 가능한 근거](../concepts/judgment.ko.md#declarations)를 확인하세요. 통과로 판단하기 전에
   `no-observation`이나 `supply-pass`가 있는지 살펴보세요.
