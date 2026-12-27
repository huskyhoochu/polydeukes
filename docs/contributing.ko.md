# 문서에 기여하기

[English](./contributing.md) · **한국어**

`docs/`의 문서를 편집하고 유지하는 기준을 설명합니다. `pdks docs` 번들에는 포함하지 않습니다. 제품
동작은 안내와 참조 문서에서 설명하고, 여기서는 문서 관리 방법만 다룹니다.

<a id="bilingual-pairs"></a>
## 영어와 한국어를 쌍으로 유지합니다

`docs/` 아래의 마크다운 문서는 영어 파일과 한국어 번역본인 `.ko.md`가 한 쌍입니다. 두 파일을 함께
스테이징하세요. 한국어 어휘는 첫 언급에 번역과 영어 괄호 풀이(`약속(covenant)`)를 쓰고, 음차하지
않습니다. 검사만 통과하려고 내용 없는 한국어 파일을 만들지 말고, 쌍의 한쪽만 공개하지 마세요.

<a id="stable-ids"></a>
## 안정 절 ID

절 ID는 언어 쌍에서 같은 명시적 HTML 앵커입니다.

```md
<a id="section-id"></a>
## Heading
```

ID는 소문자 ASCII kebab-case입니다. `<a id>`는 제목 바로 앞 줄에 단독으로 둡니다. 따로 조회되는
H2/H3마다 안정 ID가 필요합니다. H1은 문서 제목이지 절이 아닙니다. 자동 헤딩 링크는 남겨도 됩니다. 옛
제목을 바꿀 때는 이전 슬러그 또는 명시적 id를 유지하세요.

<a id="catalog"></a>
## 카탈로그, 번들, 리다이렉트

`docs/catalog.json`이 유일한 목록입니다. `docs/` 아래 마크다운은 `documents` 항목입니다.

- `categories`는 문서 분류의 ID와 영·한 이름을 내비게이션 순서로 담습니다. 각 문서의 `category`는 그
  ID 가운데 하나여야 하며, 문서 홈만 `navigation`을 씁니다. 사이트 사이드바와 문서 홈의 절 순서는 이
  배열을 따릅니다. 각 분류에는 `track`(`guide` 또는 `reference`)도 있습니다.
- `documents` 항목은 `id`, `category`, `order`, `bundled`, 그리고 `en`/`ko`의
  `{path,title,summary}`를 가집니다. 제목과 요약은 일반 텍스트로 작성합니다. 백틱 같은 마크다운 서식
  문자는 웹사이트 제목과 탐색 메뉴에 그대로 표시됩니다.
- 선택 필드 `inSidebar: false`는 페이지, 마크다운 원문, `/llms.txt`, `pdks docs`를 유지하면서
  웹사이트 사이드바에서만 제외합니다. 개별 레시피가 사용합니다.
- 선택 필드 `sidebarLabel`의 `{en,ko}`는 짧은 사이드바 이름입니다. 없으면 제목을 사용합니다.
- 선택 필드 `referenceGroup`(`cli`, `hosts`, `sdks`, `advanced`, `maintenance`)은 참조 문서의 하위
  그룹을 지정합니다.
- `bundled: true` 파일은 `pdks docs`를 위해 실행 파일에 내장됩니다. `bundled: false` 파일은 저장소와
  문서 웹사이트에 표시되며 `pdks docs` 검색·조회 대상에서는 제외됩니다. 이 페이지와 설계 설명이
  `bundled: false`입니다.

절차, 예제, 원칙은 가이드 트랙의 장에 배치합니다. 키, 입력, 출력, 계약은 참조에 배치합니다.

`docs/*.md` 파일을 추가할 때는 카탈로그에도 등록하세요.

<a id="website"></a>
## 문서 웹사이트

`packages/documentation`은 `bundled: false`를 포함한 모든 카탈로그 항목으로 웹사이트를 만듭니다. 각
페이지에서 마크다운 원문과 두 언어의 문서 목록인 `/llms.txt`로 이동할 수 있습니다. 주소 끝의
슬래시를 `.md`로 바꾸면 원문이 열립니다. 예를 들어 `/ko/docs/`의 원문은 `/ko/docs.md`입니다. 사이트
빌드는 `docs/`의 변경을 추적합니다. 동기화 스크립트가 `src/content/docs/`,
`src/generated/sidebar.json`, `src/generated/raw-docs.json`을 다시 생성하므로 `docs/`의 원본을
편집하세요.

카탈로그 항목에는 문서에서 서로 이웃한 절의 앵커 이름 목록인 `tabs`를 넣을 수 있습니다. 웹사이트는
이 절들을 제목이 붙은 하나의 탭 그룹으로 표시하고, `pdks docs`와 마크다운 원본은 절로 표시합니다.
`tabs`가 있는 문서는 전체가 MDX로 빌드되므로 코드 밖의 텍스트도 유효한 MDX여야 합니다(예를 들어 HTML
주석, `<https://…>` 자동 링크, 이스케이프하지 않은 `{`는 사용할 수 없습니다).

참조 사이드바의 하위 그룹은 `referenceGroup`으로 정하며 처음에는 접혀 있습니다. 설정처럼
`referenceGroup`이 없는 참조 문서는 직접 연결합니다. 사이트 헤더는 가이드와 참조 트랙으로
연결합니다.

동기화 과정은 문서 제목과 언어 전환 줄을 제거하고 카탈로그 메타데이터를 frontmatter에 넣은 뒤,
마크다운 링크를 사이트 경로로 바꿉니다. 영어 페이지는 `/docs/`, 한국어 페이지는 `/ko/docs/`를
사용합니다. `.ko.md` 링크는 한국어로, `.md` 링크는 영어로 연결됩니다. `docs/` 밖을 가리키는 링크는
GitHub으로 연결하며, 안정 절 ID와 버전 파일명의 점은 유지합니다.

`pnpm -F @polydeukes/documentation build`는 동기화와 Astro 빌드를 실행합니다. Vercel도 이 명령으로
빌드한 `packages/documentation/dist`를 배포합니다. 변환 코드를 바꾼 뒤에는 두 언어의 렌더된 페이지를
확인하세요. 빌드한 뒤 `pnpm -F @polydeukes/documentation test`를 실행하세요.

<a id="examples-and-checks"></a>
## 예제와 검사 명령

복사해 쓸 예제는 독자가 자기 프로젝트에서 실행할 수 있는 경로와 패턴으로 작성합니다. 이 저장소에서
실제 사용하는 설정을 인용할 때는 그 사실을 본문에 밝힙니다.

새 선언은 이 저장소의 보호 파일을 위반하지 말고 격리된 예제 프로젝트에서 실행합니다. 파일 예제는
`git diff HEAD | pdks covenant check --diff`, 세션 쓰기는
[첫 판정 튜토리얼](./tutorials/first-judgment.ko.md)의 훅 프로브를 씁니다.

TypeScript 예제에서는 패키지 계약이 공개하는 심볼만 가져옵니다. 우산은 TypeScript 진입점을 공개하지
않고 `pdks` 실행 파일로만 닿으므로, 그 심볼은 `@polydeukes/sdk-ts`에서 옵니다.

문서 변경을 커밋하기 전에 다음을 실행합니다.

```sh
node scripts/check-docs.mjs
```

검사기는 영어와 한국어 파일이 쌍을 이루고 카탈로그에 등록돼 있는지 확인합니다. 로컬 마크다운 링크는
실제 파일을 가리켜야 하며, 절을 지정한 링크라면 해당 제목의 슬러그나 명시적 ID도 존재해야 합니다.

<a id="recipes"></a>
## 레시피

레시피의 순서는 고정입니다. 제목과 언어 전환, 레시피 목록으로 돌아가는 링크, 약속, 실행 조건, 붙여
넣을 위치와 YAML, 에이전트에게 설정 맡기기, 직접 확인하기, 수정하기, 한계, 같은 목록 링크 순으로
작성합니다. 두 언어에서 절 ID는 `agent-prompt`, `try-it`, `change-it`, `limits`를 사용합니다.

YAML 블록은 목록 키(`disciplines:` 또는 `sessionDisciplines:`)로 시작하는 완전한 설정 파일이며, 블록
끝에 줄바꿈 하나를 더한 텍스트는 `conformance/covenant/recipes/<entry id>/*.json`의 모든 사례에 담긴
설정 텍스트와 한 글자도 다르지 않아야 합니다. `pnpm check`가 블록을 바꾸지 않아야 하므로 포매터의
형식에 맞춰 작성하세요. 보여 주는 모든 출력은 실제 값이어야 하며, 사례가 고정한 문자열이거나 문서
자체의 절차를 실행했을 때 나오는 출력이어야 합니다. 두 언어의 YAML은 동일하게 유지하고, 에이전트
프롬프트에도 그대로 넣습니다.

목록 페이지 `docs/recipes/index.md`와 한국어 페이지는 모든 레시피를 두 언어로 연결합니다. 새
레시피를 추가할 때는 목록에 행을 넣고 `inSidebar: false`를 지정한 카탈로그 항목도 추가하세요. 목록
페이지에 레시피 링크가 없으면 `node scripts/verify-recipes.mjs`가 실패합니다.

<a id="check-commands"></a>
## 실행할 명령

| 명령                                               | 확인하는 것                                            |
| -------------------------------------------------- | ------------------------------------------------------ |
| `node scripts/check-docs.mjs`                      | 쌍, 카탈로그, 로컬 링크와 앵커                         |
| `node scripts/verify-recipes.mjs`                  | 레시피 YAML, 언어 쌍, 프롬프트, 고정된 출력            |
| `pdks docs search <query>` / `pdks docs show <id>` | 실행 파일을 다시 빌드한 뒤의 내장 문서                 |
| `pnpm -F @polydeukes/documentation build`          | 생성 문서, 경로, 정적 웹사이트 빌드                    |
| `pnpm -F @polydeukes/documentation test`           | 기존 빌드를 읽어 메타데이터, robots.txt, 404 링크 확인 |
