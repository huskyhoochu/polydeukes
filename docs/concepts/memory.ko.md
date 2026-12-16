# 프로젝트 기억은 어떻게 작동하는가

[English](./memory.md) · **한국어**

팀원이 로컬 파일을 선택한 이유를 물으면 결정을 기록한 절을 공유하세요. 검색으로 본문에 들어 있는
단어를 찾아 해당 절의 식별자를 알려 주면, 문구가 바뀌어도 팀원이 같은 절을 열 수 있습니다.

<a id="source"></a>
## 질의가 읽는 내용

질의할 때마다 현재 디렉터리를 기준으로 `memory.include`와 `memory.exclude`가 선택한 마크다운을
읽습니다. 편집 내용을 저장하면 커밋 전에도 다음 질의에 반영됩니다. 다른 브랜치에서 작업하는 팀원이
같은 식별자를 열면 다른 내용이 보일 수 있습니다.

[저장 방식 예제](../how-to/use-memory.ko.md#configure)에서 `notes/storage`는 파일을,
`#local-files`는 제목에 직접 붙인 앵커를 가리킵니다. 절 제목을 바꿀 때 앵커를 유지하세요. 파일을
옮기면 문서 식별자가 바뀝니다.

<a id="share"></a>
## Git으로 공유하는 내용

[결정을 기록](../how-to/use-memory.ko.md#write)한 뒤 예제 디렉터리에서 아래 명령을 실행하세요.
이어서 **Local files** 아래 문단에 `offline`을 추가하고 마지막 명령을 다시 실행하세요.

```sh
pdks memory search Markdown
pdks memory show notes/storage#local-files
```

두 번째로 열면 편집한 내용이 보입니다. 팀과 공유하려면 본인 터미널에서 문서와 그 문서를 선택하는
설정을 함께 커밋하세요. 기억 확장을 설치한 팀원은 그 커밋을 받아 프로젝트 루트에서 같은 명령을
실행하면 됩니다. 따로 복사할 검색 색인은 없습니다.

질의 이력은 로컬에 남습니다. 검색과 열람은 `.polydeukes/memory-log.jsonl`에 기록됩니다.
[사용 통계](../reference/cli/memory.ko.md#usage)는 이 이력을 읽으므로 문서가 같은 두 작업 사본에서도
검색 기록이 다를 수 있습니다.
