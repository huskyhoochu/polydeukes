# `@polydeukes/sdk-ts`

[English](./README.md) · **한국어**

TypeScript SDK의 세 함수는 호출자가 제공한 입력을 `pdks`에 전달하고 실행 결과를 값으로 반환합니다.
약속(covenant) 판정, 설정, 텔레메트리, 기억(memory) 검색은 CLI가 맡습니다.

```sh
pnpm add @polydeukes/sdk-ts
```

SDK 호스트에는 Node >=24가 필요합니다. [설치 안내](../../docs/how-to/install.ko.md#releases)에 따라
macOS arm64, Linux x64, Linux arm64, Windows x64 또는 Windows arm64용 `pdks`를 설치합니다.
Release에서 내려받았다면 먼저 `.tar.gz` 압축을 풀고, 실행 파일 경로를 `executable`에 지정하거나 실행
파일이 있는 디렉터리의 절대 경로를 `PATH`에 추가합니다. SDK는 그 파일을 직접 실행합니다.
`@polydeukes/core`와 `polydeukes`에 대한 런타임·peer 의존성이 없으며 전송 타입은 SDK에 포함됩니다.

<a id="overview"></a>
## 개요

- `checkCovenant(CheckCovenantSpec)`은 `CovenantInput`을 UTF-8 JSON으로 보냅니다.
- `checkChangeSet(CheckChangeSetSpec)`은 unified diff를 그대로 보냅니다.
- 두 함수 모두 `enforce?: Enforce`(`'advise' | 'block'`)를 받습니다. 반환값은
  `CheckCovenantVerdict`이며 판정은 `upheld`, `blocked`, `unjudged` 중 하나입니다.
- `memorySearch(MemorySearchSpec)`는 `MemorySearchOutcome`을 반환합니다. `found`에는 검색 순위에
  따라 정렬한 `MemorySearchResult` 목록이 담깁니다. 결과가 없으면 `empty`, 검색할 수 없으면
  `unavailable`입니다. `MemorySearchOutput`은 `pdks memory search --json`이 출력하는 JSON의
  타입입니다.
- 세 동사는 `executable`, `timeoutMs`, `spawn: Spawn`을 받고 `SpawnSpec`, `SpawnOutcome`으로
  바이트를 전송합니다.

명시한 실행 파일과 루트는 호출자의 cwd 기준이며 symlink 경로 표기를 보존합니다. 미지정이면 `PATH`의
절대 디렉터리에서 실행할 수 있는 파일 `pdks`(Windows에서는 `pdks.exe`)를 처음 선택하고 실패해도 다른
후보를 재시도하지 않습니다. `timeoutMs`는 유한한 0 이상 밀리초이고 미지정이면 기한이 없으며 0은 스폰
뒤 만료됩니다. 기한은 후손이 잡은 파이프를 포함한 통신에 적용됩니다. 만료 시 직접 자식을
종료·회수하고 파이프를 닫으며 후손은 종료하지 않습니다.

<a id="examples"></a>
## 예제

예제는 설정이 있는 프로젝트 루트에서 실행합니다. 새 예제 프로젝트라면 먼저 `pdks init`을 실행하세요.
기억 예제를 실행하려면 [기억 사용 안내](../../docs/how-to/use-memory.ko.md)에 따라 확장과 문서
모음도 준비합니다. 판정 불가나 검색 불가를 성공으로 처리하지 마세요.

```ts
import { checkCovenant, type CovenantInput } from '@polydeukes/sdk-ts';

const input: CovenantInput = {
  toolCalls: [
    {
      name: 'writeFile',
      fileChange: { kind: 'create', path: 'src/index.ts', post: 'export const answer = 42;\n' },
    },
  ],
  subagentSpawns: [],
  userMessages: [],
  tools: { mutating: ['writeFile'], shell: [], commandArgs: [] },
};
const verdict = await checkCovenant({
  repoRoot: process.cwd(),
  input,
  executable: '/opt/tools/pdks',
  timeoutMs: 2000,
});
if (verdict.verdict !== 'upheld') throw new Error(verdict.reason);
// 이곳에서 제안한 작업을 실행합니다.
```

작업은 `upheld`일 때만 실행합니다. status `0`은 `upheld`, `2`는 `blocked`, 나머지 상태, 시그널, 실행
실패는 `unjudged`입니다. 강제 수준 기본값은 `block`입니다. `checkChangeSet`은 `input` 대신 `diff`를
받고, `a/`, `b/` 뒤의 경로는 `repoRoot` 기준입니다.

기억 검색은 `pdks memory ...`를 통해 SDK 프로세스의 `PATH`에 있는 `pdks-memory`를 실행합니다.
[설치 안내](../../docs/how-to/install.ko.md)에 따라 확장을 설치하고, 로컬 npm 설치라면 SDK를
실행하기 전에 프로젝트의 `node_modules/.bin` 절대 경로를 `PATH`에 추가하세요. 실행 파일이 없으면
`pdks`가 출력한 이유와 함께 `unavailable`을 반환합니다.

기억 spec은 `root`를 받고 검색에는 `query`와 선택 양의 안전 정수 `limit`을 더합니다. 유효한 빈 검색
응답만 `empty`입니다. 기억 기능 부재, 잘못된 응답, 실행 실패는 `unavailable`입니다.

전환 시 입력 타입을 core 대신 이 SDK에서 import합니다. 사용자 프로세스 구현은 기존 `SpawnSpec`을
쓰고 stdin, stdout, stderr를 `Uint8Array`로 전달하며 `timeoutMs`를 직접 집행합니다. 검색을 엄격히
해석할 수 있도록 stdout 바이트를 보존합니다.

<a id="see-also"></a>
## 같이 보기

- [전체 API, 기억 예제, 전환](../../docs/reference/packages/sdk-ts.ko.md)
- [Rust SDK](../../docs/reference/packages/sdk-rust.ko.md)

[전체 설치 안내](../../docs/how-to/install.ko.md) · [기억 사용](../../docs/how-to/use-memory.ko.md)
·
[이행
안내](../../docs/how-to/migrate-to-rust.ko.md)
