# `polydeukes-sdk`

[English](./README.md) · **한국어**

세 블로킹 Rust 동사가 단일 실행 파일 `pdks`를 실행하고 결과를 값으로 돌려줍니다. 약속(covenant)
판정, 설정, 텔레메트리, 기억(memory) 검색은 CLI가 맡습니다.

```sh
cargo add polydeukes-sdk
```

[설치 안내](../../docs/how-to/install.ko.md#releases)에 따라 macOS arm64, Linux x64, Linux arm64,
Windows x64 또는 Windows arm64용 `pdks`를 설치합니다. Release에서 내려받았다면 먼저 `.tar.gz` 압축을
풀고, 추출한 실행 파일을 `executable`이나 `PATH`의 절대 디렉터리로 선택합니다. crate는 그 파일을
직접 실행하므로 Node나 npm 설치가 필요하지 않습니다.

<a id="overview"></a>
## 개요

- `check_covenant(CheckCovenantSpec)`은 생성한 `CovenantInput`을 UTF-8 JSON으로 보냅니다.
- `check_change_set(CheckChangeSetSpec)`은 unified diff를 그대로 보냅니다.
- 둘 다 `CheckCovenantVerdict`인 `Upheld`, `Blocked`, `Unjudged`를 반환합니다.
- `memory_search(MemorySearchSpec)`은 `MemorySearchOutcome`인 순위가 있는 `Found`, `Empty`,
  `Unavailable`을 반환합니다.
- 세 동사는 `executable`, `timeout`, `spawn`을 받고 `SpawnSpec`, `SpawnOutcome`의 stdin, stdout,
  stderr에 `Vec<u8>`을 씁니다.

루트와 명시한 실행 파일은 호출자의 cwd 기준이며 실행 파일의 symlink 경로 표기를 보존합니다.
미지정이면 `PATH`의 절대 디렉터리에서 실행할 수 있는 파일 `pdks`(Windows에서는 `pdks.exe`)를 처음
선택하고 빈 항목과 상대 항목은 건너뜁니다. 선택한 파일이 실패해도 다른 후보를 재시도하지 않습니다.
`timeout: Option<Duration>`은 자식 종료 뒤 후손이 잡은 파이프를 포함해 스폰 뒤 통신에 적용됩니다.
`None`이면 기한이 없고 0은 스폰 뒤 만료됩니다. 만료 시 직접 자식을 종료·회수하고 호출자의 파이프
수집 대기를 끝냅니다. 분리된 읽기 스레드는 파이프가 닫히면 끝나며 후손은 종료하지 않습니다.

<a id="examples"></a>
## 예시

예제는 설정이 있는 프로젝트 루트에서 실행합니다. 새 예제 프로젝트라면 먼저 `pdks init`을 실행하세요.
기억 예제를 실행하려면 [기억 사용 안내](../../docs/how-to/use-memory.ko.md)에 따라 확장과 문서
모음도 준비합니다. 판정 불가나 검색 불가를 성공으로 처리하지 마세요.

```rust
use polydeukes_sdk::{
    CheckCovenantSpec, CheckCovenantVerdict, CovenantInput, FileChange, ToolCall, Tools,
    check_covenant,
};
use std::{path::Path, time::Duration};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let call: ToolCall = ToolCall::builder()
        .name("writeFile")
        .file_change(FileChange::Create {
            path: "src/index.ts".into(),
            post: "export const answer = 42;\n".into(),
        })
        .try_into()?;
    let tools: Tools = Tools::builder()
        .mutating(vec!["writeFile".into()])
        .shell(vec!["exec".into()])
        .command_args(vec!["command".into()])
        .try_into()?;
    let input: CovenantInput = CovenantInput::builder()
        .tool_calls(vec![call])
        .subagent_spawns(vec![])
        .user_messages(vec![])
        .tools(tools)
        .try_into()?;

    let verdict = check_covenant(CheckCovenantSpec {
        repo_root: Path::new("."),
        input: &input,
        enforce: None,
        config_layer: None,
        telemetry_path: None,
        executable: Some(Path::new("/opt/tools/pdks")),
        timeout: Some(Duration::from_secs(30)),
        spawn: None,
    });
    match verdict {
        CheckCovenantVerdict::Upheld { advisories } => println!("upheld: {advisories}"),
        CheckCovenantVerdict::Blocked { reason } => println!("blocked: {reason}"),
        CheckCovenantVerdict::Unjudged { reason } => println!("unjudged: {reason}"),
    }
    Ok(())
}
```

스키마로 생성한 타입에는 `#[non_exhaustive]`가 붙습니다. `try_into()?`를 호출하기 전에 typify
빌더에서 필수 필드를 모두 지정하세요. 빈 벡터도 `vec![]`로 명시해야 합니다. `FileChange`,
`SessionToolCallAction`, `MemorySearchResultMatchPath`, `MemorySearchResultTrust`를 `match`로 처리할
때는 `_` 분기를 포함하세요.

작업은 `Upheld`일 때만 실행합니다. status `0`은 `Upheld`, `2`는 `Blocked`, 나머지 상태, 시그널, 실행
실패는 `Unjudged`입니다. 강제 수준 기본값은 `Enforce::Block`입니다. `check_change_set`은 `input`
대신 `diff`를 받고 `a/`, `b/` 뒤의 경로는 `repo_root` 기준입니다. API는 블로킹이며 비동기 호스트는
블로킹 작업에서 실행합니다.

기억 검색은 `pdks memory ...`를 통해 SDK 프로세스의 `PATH`에 있는 `pdks-memory`를 실행합니다.
[설치 안내](../../docs/how-to/install.ko.md)에 따라 확장을 설치하고, 로컬 npm 설치라면 SDK를
실행하기 전에 프로젝트의 `node_modules/.bin` 절대 경로를 `PATH`에 추가하세요. 실행 파일이 없으면
`pdks`가 출력한 이유와 함께 `Unavailable`을 반환합니다.

기억 spec은 `root`를 받고 검색에는 `query`, 선택 `limit: NonZeroU32`를 더합니다. 유효한 빈 검색
응답만 `Empty`입니다. 기억 기능 부재, 잘못된 응답, 실행 실패는 `Unavailable`이며 검색 결과는 CLI
순위를 보존합니다.

전환 시 npm 탐색 의존을 단일 실행 파일로 바꿉니다. 사용자 spawn은 세 스트림 모두 문자열 대신
`Vec<u8>`을 쓰고, 검색을 엄격히 해석할 수 있도록 stdout 바이트를 보존하며, 받은 timeout을 집행해
만료 시 `io::ErrorKind::TimedOut`을 반환합니다.

<a id="see-also"></a>
## 함께 보기

- [전체 API, 증거, 전환](../../docs/reference/packages/sdk-rust.ko.md)
- [TypeScript SDK](../../docs/reference/packages/sdk-ts.ko.md)

[전체 설치 안내](../../docs/how-to/install.ko.md) · [기억 사용](../../docs/how-to/use-memory.ko.md)
·
[이행
안내](../../docs/how-to/migrate-to-rust.ko.md)
