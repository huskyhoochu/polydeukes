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

<a id="q-agent-instructions"></a>

<a id="choosing-order"></a> [AI가 AGENTS.md를 따르지 않을 때](./how-to/claude-md.ko.md) ·
[왜 Polydeukes인가?](./why-polydeukes.ko.md)
