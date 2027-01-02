# 언제 Polydeukes를 쓰는가?

[English](./when-to-use-polydeukes.md) · **한국어**

<a id="what-it-is-not"></a> **완성된 코드만 보고도 문제를 찾을 수 있나요?** 그렇다면 기존 린터부터
쓰세요. 같은 변경이라도 AI가 어떤 순서로 작업했는지에 따라 허용 여부가 달라진다면 Polydeukes를
검토하세요.

<a id="fits"></a>

<a id="fits-approach"></a>
## 같은 변경, 다른 작업 과정

두 에이전트가 `package.json`에 똑같은 버전을 적었습니다. 한쪽은 `npm view`로 레지스트리를 조회했고
다른 쪽은 기억에 의존했습니다. 최종 파일과 Git diff는 같습니다.

[조회 후 편집하기](./recipes/manifest-needs-evidence.ko.md)는 편집 요청이 들어오면 세션에서 앞서
성공한 `npm view` 호출을 찾습니다. 이 예제만으로는 올바른 패키지를 조회했는지, 선택한 버전이
적절한지 알 수 없습니다.

<a id="fits-needs"></a>
## 검사를 언제 실행해야 하나요?

**파일을 쓰기 전.** 생성된 SQL을 직접 고치지 못하게 하려면 어떤 도구가 어느 경로에 쓰려고 하는지
알아야 합니다. 생성기가 쓴 파일과 직접 고친 파일의 내용이 같을 수도 있습니다.
[편집 요청의 경로를 검사](./recipes/migrations-are-generated.ko.md)하면 연결된 편집 도구의 쓰기를
멈출 수 있습니다. 셸에서 같은 파일에 쓰는 경우까지 이 검사 하나로 막을 수는 없습니다.

**변경을 모은 뒤.** 영어 문서를 고치는 순간 한국어 문서도 바뀌어 있어야 한다면 어느 쪽도 먼저 저장할
수 없습니다. [한영 문서가 함께 바뀌었는지](./recipes/docs-stay-bilingual.ko.md)는 스테이징한 변경을
모아서 검사하세요. 두 경로가 모두 있어도 번역이 정확한지는 리뷰가 필요합니다.

**서비스를 실행했을 때.** 마이그레이션을 적용한 뒤 예전 주문을 여전히 불러올 수 있는지는 테스트
데이터로 직접 확인하세요. 호출 순서와 변경 파일 목록으로는 답할 수 없습니다.

<a id="fits-elsewhere"></a>

<a id="q-claude-code-permissions"></a>

<a id="check-outcomes"></a>

<a id="q-biome"></a>

<a id="q-ast-grep"></a>

<a id="q-semgrep"></a>

<a id="q-commitlint"></a>

<a id="q-codeowners"></a>

<a id="comparison"></a>
## 무엇을 확인하려고 하나요?

| 확인할 일                                      | 먼저 쓸 도구                                                           |
| ---------------------------------------------- | ---------------------------------------------------------------------- |
| 미사용 변수, 금지한 import, 코드 형식          | ESLint, Biome                                                          |
| 특정 구문 패턴이나 데이터 흐름                 | ast-grep, Semgrep                                                      |
| 타입과 실제 동작                               | 타입 검사기, 테스트                                                    |
| 커밋 메시지 형식, 필수 리뷰                    | commitlint, CODEOWNERS와 브랜치 보호                                   |
| 한 호스트에서 특정 명령 금지                   | 호스트 권한 설정                                                       |
| 편집 전에 조회했는지, 누가 테스트를 수정했는지 | [호스트가 근거를 제공할 때](./reference/host-support.ko.md) Polydeukes |
| 번역 파일 두 개를 함께 변경했는지              | Git diff 스크립트 또는 Polydeukes의 `requireCompanion`                 |

<a id="q-git-hooks"></a>
## 직접 만든 훅이 있다면?

린터도 훅에서 실행할 수 있습니다. 한 프로젝트에서 짧은 스크립트로 해결한 검사는 그대로 두세요. 여러
호스트의 입력을 변환하고, 권고와 차단을 구분하고, 검사할 수 없던 이유까지 기록하는 코드가 반복된다면
Polydeukes의 어댑터와 판정기를 검토하세요.

Git의 pre-commit 훅은 자신을 건너뛰는 커밋을 검사할 기회가 없습니다.
[명령 실행 전에 검사](./recipes/hooks-stay-armed.ko.md)하고, 다른 터미널에서 만든 변경도 검증하려면
CI에서 테스트를 실행하세요.

<a id="choosing-order"></a>
## 하나만 도입해 본다면

리뷰에서 두 번 지적한 실수를 하나 고르세요. 잘못된 요청과 허용할 요청을 한 쌍으로 적고, 둘을
구별하는 데 필요한 근거를 찾으세요. 예를 들어 생성된 SQL을 고치려는 요청은 막되 스키마 원본 수정은
허용해야 합니다. 두 요청을 직접 시험하고, 둘 다 걸린다면 차단부터 켜지 말고 경로를 좁히세요.

<a id="q-agent-instructions"></a> [AI가 AGENTS.md를 따르지 않을 때](./how-to/claude-md.ko.md) ·
[왜 Polydeukes인가?](./why-polydeukes.ko.md)
