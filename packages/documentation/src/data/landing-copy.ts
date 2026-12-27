/** Every visible string of the landing page in one language. */
export interface LandingCopy {
  metaTitle: string;
  metaDescription: string;
  ogAlt: string;
  navDocs: string;
  navRecipes: string;
  navLanguage: string;
  navTheme: string;
  navGithub: string;
  heroTitle: string;
  heroLede: string;
  heroHostGroupLabel: string;
  copyLabel: string;
  copiedLabel: string;
  heroDocsLink: string;
  heroSummary: string;
  chartCaption: string;
  chartMore: string;
  nameHeading: string;
  nameTwins: string;
  nameDiscipline: string;
  nameRecord: string;
  /** What the stars and dotted lines of the first-screen chart stand for; shown above the cases. */
  casesLegend: string;
  casesHeading: string;
  /** One sentence per case, in the order the cases are shown. */
  caseCaptions: string[];
  caseExitLabel: string;
  caseRecipeLink: string;
  witnessHeading: string;
  witnessLede: string;
  witnessTablistLabel: string;
  witnessSteps: {
    id: 'blocked' | 'witness' | 'witnessed';
    label: string;
    caption: string;
  }[];
  witnessDocLink: string;
  recipesHeading: string;
  /** Title and one line for each featured recipe, in the order they are shown. */
  recipeCards: { title: string; text: string }[];
  recipesListLink: string;
  recipeEntryLabel: string;
  recipeShowFull: string;
  recipeShowCompact: string;
  /** YAML comment standing in for the lines the collapsed entry omits. */
  recipeSummaryComment: string;
  installHeading: string;
  installHomebrew: string;
  installCargo: string;
  installNpm: string;
  installPypi: string;
  installRecommended: string;
  installGuideLink: string;
  chooseHeading: string;
  chooseText: string;
  chooseAuto: string;
  chooseLink: string;
  furtherHeading: string;
  furtherNaming: string;
  furtherWhy: string;
  furtherDocs: string;
  footer: string;
}

/** The landing page's strings by language; both languages must define every key. */
export const copy: { en: LandingCopy; ko: LandingCopy } = {
  en: {
    metaTitle: 'Polydeukes — Covenants for Claude Code, Codex CLI & Git',
    metaDescription:
      'Deterministic covenants, hooks, and local memory for AI coding agents. Declare development disciplines once for Claude Code, Codex CLI, and Git.',
    ogAlt:
      'A dark card with the Polydeukes logo, an English headline, and the Gemini constellation figure',
    navDocs: 'Documentation',
    navRecipes: 'Browse recipes',
    navLanguage: '한국어',
    navTheme: 'Change color theme',
    navGithub: 'View Polydeukes on GitHub',
    heroTitle: 'Agents keep getting smarter. Your harness should keep up.',
    heroLede:
      "With Polydeukes you declare your harness as disciplines in configuration instead of coding it: one typed vocabulary, validated by a schema. The host's hook judges each call with the same result for the same input, and a discipline is a configuration entry you can copy into another repository.",
    heroHostGroupLabel: 'Choose a host to install and connect',
    copyLabel: 'Copy installation command',
    copiedLabel: 'Command copied',
    heroDocsLink: 'Open documentation',
    heroSummary:
      'Native Rust executables for macOS, Linux, and Windows. Connects to Claude Code, Codex CLI, Antigravity, and Git.',
    chartCaption:
      "Named for Gemini's immortal twin—Castor holds agent calls on the left, Pollux their verdicts on the right.",
    chartMore: 'What this name means for the product',
    nameHeading: 'What the name means',
    nameTwins:
      'The brothers represent two colleagues working together: a human and an AI. The human brings practiced experience; the AI brings its capabilities. They contribute to shared work as partners with different abilities and limits.',
    nameDiscipline:
      'The shared immortality stands for discipline. A person shares practices they already follow—writing tests, verifying before commits, recording decisions—as covenants to keep together. Polydeukes puts that discipline in configuration and judges each call on connected surfaces.',
    nameRecord:
      'Each judgment leaves a record. Code, like Castor, is replaced; the record, like Polydeukes, remains. Carrying it into the next implementation preserves what we learned.',
    casesLegend:
      'In the opening chart, stars on the Castor side hold calls made by the agent; dotted lines connect them to stars on the Pollux side holding the verdicts for those calls.',
    casesHeading: 'Calls and verdicts',
    caseCaptions: [
      'Session history: a linter cannot see earlier tool calls. The agent imports drizzle-orm into src/db/client.ts for the first time without a successful context7 documentation lookup earlier in the session. The edit proceeds, and pdks records advised.',
      'Subagent actor: a linter cannot tell which subagent edited a file. The implementer subagent modifies tests/example.ts instead of satisfying the existing tests. The edit proceeds, and pdks records advised.',
      'Destructive shell command: judged before execution. The agent runs git reset --hard HEAD~1, which would discard uncommitted work. pdks blocks the call and records blocked.',
      'Generated artifact ownership: drizzle-kit owns migration files so manual edits do not desync database history. The agent edits drizzle/0007_add_invoice_status.sql directly. pdks blocks the call and records blocked.',
    ],
    caseExitLabel: 'Exit status',
    caseRecipeLink: 'View this recipe',
    witnessHeading: 'Opening a block with a witness',
    witnessLede:
      'When an intentional change hits an enforce: block discipline, the human opens the valve in the session without turning the discipline off. The record stays in .polydeukes/roi.log.',
    witnessTablistLabel: 'Witness flow steps',
    witnessSteps: [
      {
        id: 'blocked',
        label: '1. blocked',
        caption:
          'The call violates a blocking discipline. pdks stops the call and records blocked.',
      },
      {
        id: 'witness',
        label: '2. witness',
        caption:
          'On a host that supplies human turns, send the configured witness token alone on the first line within its TTL, then retry the call.',
      },
      {
        id: 'witnessed',
        label: '3. witnessed',
        caption:
          'The judge sees the recent human token, opens the block, and records witnessed alongside the original diagnostic.',
      },
    ],
    witnessDocLink: 'Read witness and recovery',
    recipesHeading: 'Declare a discipline',
    recipeCards: [
      {
        title: 'Read the design document first',
        text: 'Checks that the design document was read before source files are edited.',
      },
      {
        title: 'Few test runs per edit',
        text: 'Detects repeated test runs without an edit between them.',
      },
      {
        title: 'Look up packages before dependency edits',
        text: 'Checks that version and documentation lookups precede dependency changes.',
      },
    ],
    recipeEntryLabel: 'The entry behind the third case',
    recipeShowFull: 'Show full declaration',
    recipeShowCompact: 'Show summary',
    recipeSummaryComment: '# extract & relate → expand to view full declaration',
    installHeading: 'Install Polydeukes',
    installHomebrew: 'Homebrew',
    installCargo: 'crates.io',
    installNpm: 'npm',
    installPypi: 'PyPI',
    installRecommended: 'Recommended route',
    installGuideLink: 'Installation instructions',
    chooseHeading: 'Choose your tools',
    chooseText:
      'Choose by the evidence a check needs and when it should run: file contents, command text, or earlier session calls. The guide compares Polydeukes with linters, commit hooks, and host permissions.',
    chooseAuto:
      'Claude Code auto mode uses a model to judge calls and handles approval for you. Polydeukes judges calls from declarations and does not grant approval. You can use them together.',
    chooseLink: 'Compare tools for your checks',
    furtherHeading: 'Understand the design',
    furtherNaming:
      'The industry calls this layer a harness; Polydeukes calls each check a discipline. These practices began as commitments developers kept themselves and apply equally to people and agents on connected surfaces.',
    furtherWhy: 'Read why Polydeukes exists',
    furtherDocs: 'Explore the documentation',
    footer: 'Available under the MIT license.',
  },
  ko: {
    metaTitle: 'Polydeukes — Claude Code·Codex CLI용 개발 규율 프레임워크',
    metaDescription:
      'Claude Code, Codex CLI, Git을 위한 결정론적 개발 규율과 로컬 기억(memory) 프레임워크. 편집과 명령의 약속을 설정에 선언하고 훅으로 판정합니다.',
    ogAlt: '어두운 바탕에 Polydeukes 로고, 한국어 제목, 쌍둥이자리 별자리 도형이 그려진 카드',
    navDocs: '문서 보기',
    navRecipes: '레시피 보기',
    navLanguage: 'English',
    navTheme: '화면 테마 바꾸기',
    navGithub: 'GitHub에서 Polydeukes 보기',
    heroTitle: '에이전트가 똑똑해지는 만큼, 하네스도 함께 진화해야 합니다.',
    heroLede:
      'Polydeukes에서는 하네스를 코드로 작성하지 않고 설정 파일에 규율(discipline)로 선언합니다. 타입이 정해진 공통 어휘로 작성하고 스키마로 검증합니다. 호스트의 훅이 각 호출을 판정하며, 같은 입력에는 같은 결과를 냅니다. 규율을 선언한 설정 항목은 다른 저장소에도 복사해 쓸 수 있습니다.',
    heroHostGroupLabel: '설치하고 연결할 호스트 선택',
    copyLabel: '설치 명령 복사하기',
    copiedLabel: '명령을 복사했습니다',
    heroDocsLink: '문서로 시작하기',
    heroSummary:
      'macOS·Linux·Windows용 네이티브 Rust 실행 파일. Claude Code, Codex CLI, Antigravity, Git에 연결됩니다.',
    chartCaption:
      '쌍둥이자리의 불멸의 형제에서 따온 이름—왼쪽 카스토르에 에이전트 호출, 오른쪽 폴룩스에 판정이 놓입니다.',
    chartMore: '이 이름이 제품에서 뜻하는 것',
    nameHeading: '이 이름에 담긴 뜻',
    nameTwins:
      '형제는 함께 일하는 두 동료, 사람과 AI를 뜻합니다. 사람은 익힌 경험을, AI는 역량을 공동 작업에 보탭니다. 둘은 서로 다른 능력과 한계를 지닌 동료입니다.',
    nameDiscipline:
      '폴리데우케스가 나눈 불멸은 규율을 뜻합니다. 사람은 스스로 지키던 테스트, 커밋 전 검증, 결정의 기록을 함께 지킬 약속으로 나눕니다. Polydeukes는 그 규율을 설정에 적고 연결된 표면의 호출마다 판정합니다.',
    nameRecord:
      '판정마다 기록이 남습니다. 코드는 카스토르처럼 교체되어도 기록은 폴리데우케스처럼 남습니다. 기록을 다음 구현으로 가져가면 배운 것은 사라지지 않습니다.',
    casesLegend:
      '첫 화면의 카스토르 쪽 별에는 에이전트가 호출한 작업이, 점선으로 이어진 폴룩스 쪽 별에는 그 호출의 판정 결과가 놓입니다.',
    casesHeading: '호출과 판정 결과',
    caseCaptions: [
      '세션 이력: 린터는 앞선 도구 호출을 볼 수 없습니다. 에이전트가 세션 안에서 context7 문서 조회 없이 src/db/client.ts에 drizzle-orm을 처음 import했습니다. 편집은 진행되고 판정은 advised로 기록됩니다.',
      '서브에이전트 액터: 린터는 어떤 서브에이전트가 파일을 고쳤는지 알 수 없습니다. implementer 서브에이전트가 기존 테스트를 통과시키는 대신 tests/example.ts를 수정했습니다. 편집은 진행되고 판정은 advised로 기록됩니다.',
      '파괴 명령 차단: 실행 직전에 판정합니다. 에이전트가 커밋되지 않은 작업을 지우는 git reset --hard HEAD~1을 호출했습니다. pdks는 호출을 차단합니다(blocked).',
      '생성물 소유권 보호: 마이그레이션 순서를 지키도록 drizzle-kit이 파일을 소유합니다. 에이전트가 drizzle/0007_add_invoice_status.sql을 직접 고쳤습니다. pdks는 호출을 차단합니다(blocked).',
    ],
    caseExitLabel: '종료 코드',
    caseRecipeLink: '이 레시피 보기',
    witnessHeading: '증인(witness)으로 차단 열기',
    witnessLede:
      '의도적인 변경이 enforce: block 규율에 걸렸을 때, 규율을 끄지 않고 세션에서 사람이 밸브를 열 수 있습니다. 판정 기록은 .polydeukes/roi.log에 그대로 남습니다.',
    witnessTablistLabel: '증인 밸브 단계',
    witnessSteps: [
      {
        id: 'blocked',
        label: '1. blocked',
        caption: '호출이 차단 규율을 어겼습니다. pdks는 호출을 막고 blocked를 기록합니다.',
      },
      {
        id: 'witness',
        label: '2. witness',
        caption:
          '사람 발화를 전달하는 호스트에서 유효 시간 안에 설정된 증인 토큰을 첫 줄에 단독으로 보내고 호출을 다시 시도합니다.',
      },
      {
        id: 'witnessed',
        label: '3. witnessed',
        caption:
          '판정기가 최근 사람 토큰을 확인해 차단을 열고, 원래 진단과 함께 witnessed로 기록합니다.',
      },
    ],
    witnessDocLink: '증인과 복구 안내 보기',
    recipesHeading: '규율 선언하기',
    recipeCards: [
      {
        title: '편집 전에 설계 문서 읽기',
        text: '소스 파일을 편집하기 전에 설계 문서를 읽었는지 확인합니다.',
      },
      {
        title: '편집 없는 테스트 반복 감지',
        text: '사이에 편집 없이 테스트를 되풀이 실행하는 것을 감지합니다.',
      },
      {
        title: '의존성 변경 전 버전·문서 조회',
        text: '패키지 버전이나 의존성을 바꾸기 전에 조회가 앞섰는지 확인합니다.',
      },
    ],
    recipeEntryLabel: '세 번째 사례를 판정한 항목',
    recipeShowFull: '전체 선언 보기',
    recipeShowCompact: '요약 보기',
    recipeSummaryComment: '# extract·relate → 펼치면 전체 선언이 보입니다',
    installHeading: '설치하기',
    installHomebrew: 'Homebrew',
    installCargo: 'crates.io',
    installNpm: 'npm',
    installPypi: 'PyPI',
    installRecommended: '권장 설치 방법',
    installGuideLink: '설치 방법 자세히 보기',
    chooseHeading: '도구 고르기',
    chooseText:
      '파일 내용, 명령 텍스트, 앞선 세션 호출 중 무엇을 언제 검사할지에 따라 도구를 고르세요. 선택 안내에서 Polydeukes를 린터, 커밋 훅, 호스트 권한 설정과 비교합니다.',
    chooseAuto:
      'Claude Code auto mode에서는 모델이 호출을 판정하고 승인을 대신합니다. Polydeukes는 선언으로 호출을 판정하며 승인하지 않습니다. 두 도구를 함께 쓸 수 있습니다.',
    chooseLink: '검사할 대상에 맞는 도구 찾기',
    furtherHeading: '설계 이해하기',
    furtherNaming:
      '업계에서는 이 층을 하네스라고 하며, Polydeukes는 검사 하나하나를 규율(discipline)이라고 부릅니다. 개발자가 스스로 지키던 실천에서 비롯되었고, 연결된 표면에서 사람과 에이전트에게 똑같이 적용되기 때문입니다.',
    furtherWhy: 'Polydeukes의 설계 이유 읽기',
    furtherDocs: '전체 문서 살펴보기',
    footer: 'MIT 라이선스로 배포합니다.',
  },
};
