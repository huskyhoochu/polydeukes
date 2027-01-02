# 언제 Polydeukes를 쓰는가?

[English](./when-to-use-polydeukes.md) · **한국어**

Polydeukes는 AI 에이전트가 파일을 고치거나 명령을 실행하거나 커밋하기 전에 개발자가 설정한 약속을
지키는지 확인합니다. 어기면 경고하거나 작업을 막습니다. `CLAUDE.md`나 `AGENTS.md`에 적어 둬도
에이전트가 같은 실수를 반복하고, 완성된 코드만 봐서는 그 실수를 알아보기 어려울 때 쓰세요.

<a id="fits"></a>
## 이럴 때 쓰세요

<a id="fits-needs"></a>
### 에이전트가 자동 생성된 SQL을 직접 고칩니다

스키마 원본을 고치고 SQL을 다시 생성해야 다음에도 수정 내용이 남습니다. Polydeukes는 편집 도구가
파일을 쓰기 전에 [경로를 확인해 직접 수정을 막습니다](./recipes/migrations-are-generated.ko.md). 셸
명령으로 파일을 쓰는 경우에는 이 검사가 적용되지 않습니다.

<a id="fits-approach"></a>
### 에이전트가 기억에 의존해 패키지 버전을 적습니다

버전을 적기 전에 `npm view`로 조회해야 합니다. Polydeukes는 프로젝트 루트의 `package.json`을
편집하려 할 때 [같은 세션에서 조회에 성공한 기록](./recipes/manifest-needs-evidence.ko.md)이 없으면
경고합니다. 어떤 패키지를 조회했는지는 확인하지 않습니다.

<a id="paired-docs"></a>
### 에이전트가 영어 문서만 고치고 번역을 빠뜨립니다

영어 문서와 한국어 번역을 같은 커밋에 넣어야 합니다. Polydeukes는 커밋 직전에
[커밋할 파일 목록을 확인해 한쪽이 빠지면 경고합니다](./recipes/docs-stay-bilingual.ko.md).

<a id="skip-hooks"></a>
### 에이전트가 Git 훅을 건너뜁니다

커밋할 때마다 저장소에 설정한 검사를 실행해야 합니다. Polydeukes는 커밋 명령에서
[훅을 건너뛰는 옵션을 발견하면 실행을 막습니다](./recipes/hooks-stay-armed.ko.md).

<a id="what-it-is-not"></a>

<a id="fits-elsewhere"></a>

<a id="q-claude-code-permissions"></a>

<a id="check-outcomes"></a>

<a id="q-biome"></a>

<a id="q-ast-grep"></a>

<a id="q-semgrep"></a>

<a id="q-commitlint"></a>

<a id="q-codeowners"></a>

<a id="comparison"></a>
## 다른 도구가 더 맞는 경우

| 확인할 일                             | 도구                                 |
| ------------------------------------- | ------------------------------------ |
| 쓰지 않는 변수, 코드 형식             | ESLint, Biome                        |
| 특정 구문이나 데이터 흐름             | ast-grep, Semgrep                    |
| 타입과 실제 동작                      | 타입 검사기, 테스트                  |
| 커밋 메시지 형식과 필수 리뷰          | commitlint, CODEOWNERS와 브랜치 보호 |
| 한 에이전트에서 특정 명령 하나만 금지 | 해당 에이전트의 권한 설정            |

<a id="q-git-hooks"></a>

이미 짧은 Git 훅 스크립트로 필요한 검사를 하고 있다면 그대로 쓰세요.

<a id="choosing-order"></a>

<a id="q-agent-instructions"></a>
## 처음 하나 고르기

리뷰에서 두 번 지적한 실수를 하나 골라 [경고부터 켜세요](./how-to/claude-md.ko.md). 생성된 SQL을
직접 고칠 때는 경고가 뜨고 스키마 원본을 고칠 때는 뜨지 않는지 확인하세요. 예상대로 동작하면
[차단을 켜세요](./how-to/configure-project.ko.md#choose-advise-or-block).
