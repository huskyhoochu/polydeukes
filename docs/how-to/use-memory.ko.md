# Polydeukes Memory 설치와 첫 검색

[English](./use-memory.md) · **한국어**

Polydeukes Memory는 프로젝트의 마크다운 파일을 그대로 쓰는 가벼운 로컬 기억 저장소입니다. “왜 로컬
파일을 선택했지?”라는 질문에 결정의 근거를 적어 둔 절을 찾아 팀원이나 에이전트와 공유하세요.
판정기나 에이전트 훅을 설정하지 않고도 사용할 수 있습니다.

<a id="install"></a>
## 설치하기

`pdks-memory`는 선택 설치입니다. 다음 중 하나만 실행하세요.

| 설치 경로           | 명령                                              |
| ------------------- | ------------------------------------------------- |
| Homebrew            | `brew install huskyhoochu/polydeukes/pdks-memory` |
| PyPI                | `uv tool install polydeukes-memory`               |
| Cargo               | `cargo install --locked pdks-memory`              |
| npm (프로젝트 전용) | `npm install --save-dev @polydeukes/memory`       |

`pdks-memory --version`으로 확인하세요. Homebrew는 `pdks`도 설치합니다. `pdks-memory`가 PATH에
있으면 `pdks memory`로도 같은 명령을 실행할 수 있습니다. npm으로 설치했다면 해당 프로젝트에서 아래
명령의 `pdks-memory`를 `npx --no-install pdks-memory`로 바꾸세요.
[지원 환경과 실행 파일 다운로드](./install.ko.md#platforms)를 확인하세요.

<a id="configure"></a>
## 문서 모음 설정

새 예제 디렉터리에서 실행합니다. 기존 프로젝트에서는 디렉터리 생성 단계를 건너뛰고 현재 설정에
`memory`만 합치세요. 아래 셸 예제는 자신의 터미널에서 실행하세요. 세션에서 설정 파일에 쓰는 셸
명령은 `shell-mod`가 차단합니다.


```sh
mkdir pdks-memory-example
cd pdks-memory-example
mkdir notes
cat > polydeukes.config.yaml <<'YAML'
memory:
  include: ["notes/**/*.md"]
YAML
```

<a id="write"></a>
## 결정 기록

제목과 H2 절은 검색 결과의 위치가 됩니다. 안정적인 절 식별자를 두면 나중에도 같은 근거를 열 수
있습니다.

```sh
cat > notes/storage.md <<'MARKDOWN'
---
title: Storage decision
type: adr
---
# Storage decision

## Local files {#local-files}

We store project decisions in Markdown so they can be reviewed with code.
MARKDOWN
```

<a id="retrieve"></a>
## 찾고 원문 읽기

`search` 결과에서 `notes/storage#local-files`를 찾고 `show`로 원문을 엽니다. 검색은 답을 생성하지
않습니다.

```sh
pdks-memory search Markdown
pdks-memory show notes/storage#local-files
pdks-memory stats
pdks-memory lint
```

<a id="maintain"></a>
## 작업 과정에서 사용하기

작업 전에는 검색 결과를 열어 이전 결정의 전제를 확인합니다. 작업 후에는 바뀐 결정과 실행한 검증을
마크다운에 기록하고 관련 문서를 상대 링크로 연결합니다. `lint`가 exit 1이면 출력의 문서 식별자와
링크를 고칩니다. 검색 결과가 없으면 `memory.include`가 파일에 맞는지, 질의의 낱말이 본문에 있는지
확인하세요.

문서의 `type`, `status`, 출처와 검증 정보는 결과 해석을 돕습니다. `unverified`는 사람의 검증 정보가
없다는 뜻이며 내용의 거짓을 뜻하지 않습니다. 교체된 결정은 `supersession`으로 추적하고, 프로젝트가
정한 미완료 항목은 `obligations` 추출 설정으로 조회합니다. 두 기능의 설정은
[설정
참조](../reference/configuration/index.ko.md#memory)에
있습니다.

`search`, `show`, `obligations` 사용은 `.polydeukes/memory-log.jsonl`에 남습니다.
`pdks-memory usage`로 자주 찾은 문서와 검색 실패 후보를 확인하세요. 문서는 Git으로 공유할 수 있지만
이 로컬 사용 이력은 문서에서 복구할 수 없으므로 필요한 경우 별도로 보관합니다.

[명령과 종료 코드](../reference/cli/memory.ko.md) ·
[검색 아키텍처와 동작 원리](../concepts/memory.ko.md) ·
[벤치마크](../concepts/memory-benchmarks.ko.md)

<a id="claude-code-memory"></a>
## Claude Code 메모리와의 차이

Claude Code는 대화에서 배운 내용을 자동으로 저장할 수 있습니다. `pdks-memory`는 프로젝트에서 지정한
파일만 읽습니다. 대화에서 결정한 사항을 팀과 공유하려면 근거를 마크다운에 적고 Git에 커밋하세요.
