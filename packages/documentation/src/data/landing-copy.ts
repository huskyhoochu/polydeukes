import type { Recipe } from './landing';

/** Every visible string of the landing page in one language. */
interface LandingCopy {
  metaTitle: string;
  metaDescription: string;
  ogAlt: string;
  navDocs: string;
  navRecipes: string;
  navLanguage: string;
  navTheme: string;
  navInstall: string;
  gridLabel: string;
  selectCase: string;
  showConfig: string;
  viewRecipe: string;
  verdict: Record<'blocked' | 'advised', string>;
  caseText: Record<Recipe, { label: string; title: string; reason: string }>;
  heroLede: string;
  heroHostGroupLabel: string;
  copyLabel: string;
  copiedLabel: string;
  heroDocsLink: string;
  heroSummary: string;
  nameHeading: string;
  storyLink: string;
  nameTwins: string;
  nameDiscipline: string;
  nameRecord: string;
  /** What the stars and dotted lines of the first-screen chart stand for; shown above the cases. */
  casesLegend: string;
  casesHeading: string;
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
  recipeCards: Record<
    'document-read-before-edit' | 'few-test-runs-per-edit' | 'dependency-edits-follow-lookups',
    { title: string; text: string }
  >;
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
    navDocs: 'Docs',
    navInstall: 'Install ↗',
    navRecipes: 'Browse recipes',
    navLanguage: '한국어',
    navTheme: 'Change color theme',
    gridLabel: '32 × 32 plate grid',
    selectCase: 'Choose an example',
    showConfig: 'View discipline',
    viewRecipe: 'Recipe ↗',
    verdict: { blocked: 'Blocked', advised: 'Advisory' },
    caseText: {
      'new-imports-follow-a-docs-lookup': {
        label: 'GSAP docs',
        title: 'What if AI skips the GSAP docs?',
        reason:
          'Before importing GSAP for a parallax effect, the agent must look up its docs in this session.',
      },
      'comments-stay-short': {
        label: 'Comments',
        title: 'What if AI buries the code in comments?',
        reason:
          'Adding four or more consecutive // lines in one edit prompts a suggestion to trim them. Existing comments stay untouched.',
      },
      'packages-meet-at-the-entry-point': {
        label: 'DB access',
        title: 'What if AI connects the orders UI directly to the DB?',
        reason:
          'In src/screens, import orders from @/api/orders. Direct imports from @/db or its subpaths are blocked.',
      },
      'migrations-are-generated': {
        label: 'DB schema',
        title: 'What if AI edits a generated schema?',
        reason:
          'A rebuild could erase the edit. The agent can change the source schema, but the generated snapshot is off limits.',
      },
    },
    heroLede:
      'AI writes the code. You set the standards. Polydeukes checks each edit and command before it runs.',
    heroHostGroupLabel: 'Choose a host to install and connect',
    copyLabel: 'Copy installation command',
    copiedLabel: 'Command copied',
    heroDocsLink: 'Open documentation',
    heroSummary:
      'Native Rust executables for macOS, Linux, and Windows. Connects to Claude Code, Codex CLI, Antigravity, and Git.',
    nameHeading: 'What the name means',
    storyLink: 'Read the story of Polydeukes',
    nameTwins:
      'In the story of Gemini, Polydeukes shares his immortality with his brother Castor. That choice to pass on something precious gave this project its name.',
    nameDiscipline:
      'Developers learn through mistakes why it matters to write tests first, verify results before a commit and record decisions. Discipline is the gift we can pass on to an AI partner.',
    nameRecord:
      'Each judgment leaves a record. Code, like Castor, is replaced; the record, like Polydeukes, remains. Carrying it into the next implementation preserves what we learned.',
    casesLegend:
      'In the opening chart, stars on the Castor side hold calls made by the agent; dotted lines connect them to stars on the Pollux side holding the verdicts for those calls.',
    casesHeading: 'Calls and verdicts',
    caseExitLabel: 'Exit code',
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
    recipeCards: {
      'document-read-before-edit': {
        title: 'Read the design document first',
        text: 'Checks that the design document was read before source files are edited.',
      },
      'few-test-runs-per-edit': {
        title: 'Few test runs per edit',
        text: 'Detects repeated test runs without an edit between them.',
      },
      'dependency-edits-follow-lookups': {
        title: 'Look up packages before dependency edits',
        text: 'Checks that version and documentation lookups precede dependency changes.',
      },
    },
    recipeEntryLabel: 'The discipline that protects uncommitted work',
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
      'Host permissions determine which tools an agent may use. Polydeukes checks each observed call against your declarations. It cannot grant permission.',
    chooseLink: 'Compare tools for your checks',
    furtherHeading: 'Understand the design',
    furtherNaming:
      'A developer decides which practices to pass on and when a warning should become a block. The record shows how those decisions applied to each observed call.',
    furtherWhy: 'Read why Polydeukes exists',
    furtherDocs: 'Explore the documentation',
    footer: 'Available under the MIT license.',
  },
  ko: {
    metaTitle: 'Polydeukes — Claude Code·Codex CLI용 개발 규율 프레임워크',
    metaDescription:
      'Claude Code, Codex CLI, Git을 위한 결정론적 개발 규율과 로컬 기억(memory) 프레임워크. 편집과 명령의 약속을 설정에 선언하고 훅으로 판정합니다.',
    ogAlt: '어두운 바탕에 Polydeukes 로고, 한국어 제목, 쌍둥이자리 별자리 도형이 그려진 카드',
    navDocs: '문서',
    navInstall: '설치하기 ↗',
    navRecipes: '레시피 보기',
    navLanguage: 'English',
    navTheme: '화면 테마 바꾸기',
    gridLabel: '32 × 32 건판 격자',
    selectCase: '사례 선택',
    showConfig: '규율 보기',
    viewRecipe: '레시피 ↗',
    verdict: { blocked: '차단', advised: '권고' },
    caseText: {
      'new-imports-follow-a-docs-lookup': {
        label: 'GSAP 문서',
        title: 'AI가 문서 확인 없이 GSAP을 쓴다면?',
        reason:
          '패럴랙스 효과를 위해 GSAP을 처음 추가합니다. 같은 세션에서 GSAP 문서를 조회한 기록이 있어야 편집할 수 있습니다.',
      },
      'comments-stay-short': {
        label: '주석',
        title: 'AI가 코드마다 긴 주석을 붙인다면?',
        reason:
          '한 번에 // 주석을 네 줄 이상 연달아 추가하면 줄이도록 권고합니다. 기존 주석은 그대로 둡니다.',
      },
      'packages-meet-at-the-entry-point': {
        label: '화면과 DB',
        title: 'AI가 주문 화면에서 DB에 바로 연결한다면?',
        reason:
          '주문 화면은 API로만 데이터를 받습니다. src/screens 안에서 @/db나 그 하위 경로를 새로 불러오면 차단합니다. @/api/orders는 허용합니다.',
      },
      'migrations-are-generated': {
        label: 'DB 스키마',
        title: 'AI가 생성된 DB 스키마를 직접 고친다면?',
        reason:
          '다시 생성할 때 수정 내용이 사라질 수 있습니다. 스키마 원본은 편집할 수 있지만 자동 생성된 스냅샷의 직접 편집은 차단합니다.',
      },
    },
    heroLede:
      '코드는 AI에 맡겨도 기준은 개발자가 정합니다. 저장소에 규율을 적어 두면 Polydeukes가 편집과 명령을 실행 전에 확인합니다.',
    heroHostGroupLabel: '설치하고 연결할 호스트 선택',
    copyLabel: '설치 명령 복사하기',
    copiedLabel: '명령을 복사했습니다',
    heroDocsLink: '문서로 시작하기',
    heroSummary:
      'macOS·Linux·Windows용 네이티브 Rust 실행 파일. Claude Code, Codex CLI, Antigravity, Git에 연결됩니다.',
    nameHeading: '이 이름에 담긴 뜻',
    storyLink: 'Polydeukes의 이야기 읽기',
    nameTwins:
      '쌍둥이자리 신화에서 폴리데우케스는 형제 카스토르에게 자신의 불멸을 나누어 줍니다. 소중한 것을 기꺼이 건네는 그 선택에서 이름을 따왔습니다.',
    nameDiscipline:
      '테스트를 먼저 쓰는 이유도, 커밋 전에 결과를 확인하는 습관도 수많은 시행착오에서 얻었습니다. 그렇게 익힌 규율이 우리가 AI 동료에게 건넬 선물입니다.',
    nameRecord:
      '판정마다 기록이 남습니다. 코드는 카스토르처럼 교체되어도 기록은 폴리데우케스처럼 남습니다. 기록을 다음 구현으로 가져가면 배운 것은 사라지지 않습니다.',
    casesLegend:
      '첫 화면의 카스토르 쪽 별에는 에이전트가 호출한 작업이, 점선으로 이어진 폴룩스 쪽 별에는 그 호출의 판정 결과가 놓입니다.',
    casesHeading: '호출과 판정 결과',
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
    recipeCards: {
      'document-read-before-edit': {
        title: '편집 전에 설계 문서 읽기',
        text: '소스 파일을 편집하기 전에 설계 문서를 읽었는지 확인합니다.',
      },
      'few-test-runs-per-edit': {
        title: '편집 없는 테스트 반복 감지',
        text: '사이에 편집 없이 테스트를 되풀이 실행하는 것을 감지합니다.',
      },
      'dependency-edits-follow-lookups': {
        title: '의존성 변경 전 버전·문서 조회',
        text: '패키지 버전이나 의존성을 바꾸기 전에 조회가 앞섰는지 확인합니다.',
      },
    },
    recipeEntryLabel: '커밋 전 작업을 보호하는 규율',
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
      '호스트의 권한 설정은 AI가 쓸 수 있는 도구를 정합니다. Polydeukes는 관측한 호출을 규율에 따라 판정합니다. 도구를 사용할 권한을 부여하지는 않습니다.',
    chooseLink: '검사할 대상에 맞는 도구 찾기',
    furtherHeading: '설계 이해하기',
    furtherNaming:
      '어떤 규율을 AI에게 전하고 언제 권고를 차단으로 바꿀지는 개발자가 정합니다. 판정 기록을 보면 그 선택이 각 호출에 어떻게 적용됐는지 알 수 있습니다.',
    furtherWhy: 'Polydeukes의 설계 이유 읽기',
    furtherDocs: '전체 문서 살펴보기',
    footer: 'MIT 라이선스로 배포합니다.',
  },
};
