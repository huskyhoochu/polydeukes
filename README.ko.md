# [![Polydeukes](./.github/assets/polydeukes.png)](https://polydeukes.dev/ko/)

**한국어** · [English](./README.md) · [문서](./docs/README.ko.md) · [MIT](./LICENSE)

**Polydeukes는 AI 코딩 에이전트가 파일을 편집하거나 셸 명령을 실행하기 전에 요청을 검사합니다.**
Claude Code, Codex CLI, Antigravity를 지원합니다. CI에서 Git diff도 검사할 수 있습니다.

<a id="quick-start"></a> <a id="supported-platforms"></a> <a id="thin-core-and-packages"></a>
<a id="status-and-cli"></a>
## 설치하기

macOS arm64 또는 Linux에서 Homebrew를 쓴다면 아래에서 **하나만** 실행하세요. 어댑터를 설치하면 Rust
판정기 `pdks`도 함께 설치됩니다.

**Claude Code**

```sh
brew install huskyhoochu/polydeukes/pdks-claude-code
```

**Codex CLI**

```sh
brew install huskyhoochu/polydeukes/pdks-codex
```

**Antigravity**

```sh
brew install huskyhoochu/polydeukes/pdks-antigravity
```

**Git / CI**

```sh
brew install huskyhoochu/polydeukes/pdks
```

[Windows 설치](./docs/how-to/install.ko.md#platforms) · [npm](./docs/how-to/install.ko.md#npm) ·
[PyPI](./docs/how-to/install.ko.md#pypi) · [Cargo](./docs/how-to/install.ko.md#cargo) ·
[실행 파일 다운로드](./docs/how-to/install.ko.md#releases)

`pdks --version`으로 설치를 확인하세요. 기존 프로젝트에 연결하려면 루트에서 해당 명령을 실행하세요.
먼저 시험해 보려면 [예제 프로젝트](#try-it)로 건너뛰세요.

| 환경        | 프로젝트 연결           |
| ----------- | ----------------------- |
| Claude Code | `pdks-claude-code init` |
| Codex CLI   | `pdks-codex init`       |
| Antigravity | `pdks-antigravity init` |
| Git         | `pdks init`             |

Codex에서는 `/hooks`로 훅을 승인하세요.

세 에이전트 어댑터에는
[규율 작성 스킬 `discipline-draft`](./docs/how-to/write-disciplines.ko.md#discipline-draft)가 들어
있습니다. 어댑터의 `init`으로 프로젝트에 스킬을 설치한 뒤, 반복되는 실수를 말로 설명하세요. Git용
`pdks init`은 스킬을 설치하지 않습니다.

> 공통 타임아웃을 자꾸 건너뛰고 있어. `src/http/client.ts` 밖에서 `fetch()`를 직접 추가하면 알려 줘.

<a id="try-it"></a>
## Claude Code 예제 프로젝트

Claude Code 어댑터를 설치한 뒤 기존 프로젝트 밖에서 터미널을 여세요.

에이전트가 프로젝트에 새 파일을 쓰는 건 괜찮습니다. 그런데 자기 훅이 등록된 설정 파일을 덮어쓰려고
하면 어떻게 될까요?

| 쓰기 요청                     | 기본 판정           |
| ----------------------------- | ------------------- |
| `Write .claude/settings.json` | **차단** · `exit 2` |
| `Write example.txt`           | **허용** · `exit 0` |

```sh
mkdir pdks-example && cd pdks-example
git init
pdks-claude-code init
```

경로만 다른 모의 `PreToolUse` 이벤트 두 개를 어댑터에 보냅니다. 어댑터는 요청을 판정하기만 하므로 두
파일의 내용은 바뀌지 않습니다.

```sh
check_write() {
  printf '{"hook_event_name":"PreToolUse","tool_name":"Write","tool_input":{"file_path":"%s","content":"{}"}}\n' "$1" |
    pdks-claude-code hook --project-root "$PWD" --pdks "$(command -v pdks)"
  printf 'exit=%s\n' "$?"
}

check_write .claude/settings.json
check_write example.txt
```

차례로 `exit=2`와 `exit=0`이 나옵니다. `.polydeukes/roi.log`의 마지막 두 줄에도 `blocked`와
`passed`가 기록됩니다. 실제 Claude Code 세션에서 훅이 호출되는지는
[첫 판정 따라 하기](./docs/tutorials/first-judgment.ko.md)에서 확인하세요.

<a id="what-it-is"></a>
## 자동 생성된 SQL 파일 보호하기

[AGENTS.md](./docs/how-to/claude-md.ko.md)에 “스키마를 수정하고 마이그레이션을 다시 생성하세요”라고
적었다고 해 보겠습니다. 이렇게 개발자가 AI에게 지키도록 한 작업 관행을 **규율**(discipline)이라고
합니다.

규율에서 끌어내 판정기가 확인할 수 있도록 정한 조건이 **약속**(covenant)입니다. 여기서는
“`migrations/` 아래의 SQL 파일을 직접 편집하지 않는다”입니다.
[규율과 약속의 관계](./docs/concepts/judgment.ko.md#terms)를 살펴보거나 바로 시험해 보세요.
편집기에서 방금 만든 `polydeukes.config.yaml`을 열고 기존 보호 설정은 그대로 둔 채 아래 내용을
추가하세요.

```yaml
disciplines:
  - id: generated-sql
    why: "Regenerate migrations from the source schema."
    enforce: block
    forbid:
      edit:
        files: ['^migrations/.*\.sql$']
        message: "Regenerate {value} from the source schema."
```

`pdks explain`으로 `generated-sql`이 등록됐는지 확인하세요. 같은 터미널에서
`check_write migrations/001.sql`은 차단되고 `check_write schema.sql`은 허용됩니다. 이 규율은 편집
대상 경로를 검사합니다. 스키마 설계가 좋은지는 판단할 수 없습니다.

규율은 기본적으로 위반을 알려 줍니다. 이 예제에서는 `enforce: block`으로 편집을 차단합니다.
[프로젝트의 생성 도구에 맞게 규율을 수정하는 방법](./docs/recipes/migrations-are-generated.ko.md)도
참고하세요.

`check_write` 함수는 Claude Code 전용 훅 입력을 보냅니다. `generated-sql` 규율은 Claude Code, Codex
CLI, Antigravity의 [파일 편집](./docs/reference/host-support.ko.md#file-edits)을 검사합니다.
어댑터가 [호출 주체 정보](./docs/reference/host-support.ko.md#actor)를 제공하지 않아도 경로를
검사합니다.

<a id="documents"></a> <a id="learning-path"></a> <a id="tutorials-and-guides"></a>
<a id="reference-layer"></a> <a id="why-and-the-journal"></a> <a id="design-blueprint"></a>
## 다음 단계

- [규율 작성하기](./docs/how-to/write-disciplines.ko.md) ·
  [레시피 찾아보기](./docs/recipes/index.ko.md)
- [CI에서 Git diff 검사하기](./docs/how-to/connect-surfaces.ko.md#change-set-surface) ·
  [차단 원인 찾기](./docs/troubleshooting.ko.md)
- [`pdks-memory`로 프로젝트 결정 검색하기](./docs/how-to/use-memory.ko.md)
- [TypeScript, Rust, Python에서 판정기 호출하기](./docs/README.ko.md#reference-packages)
- [전체 구조 살펴보기](./docs/README.ko.md#shape-of-the-thing) ·
  [설계 배경 읽기](./docs/why-polydeukes.ko.md)
- [호환성 확인하기](./docs/reference/compatibility.ko.md) · [변경 이력](./CHANGELOG.md)

[문서 목차](./docs/README.ko.md) · [이름에 담긴 이야기](./docs/story.ko.md) ·
[개발자의 소개 글](https://funes-days.com/dev/polydeukes-open-source)

<a id="license"></a>

[MIT](./LICENSE) © Hyung Soo Seung
