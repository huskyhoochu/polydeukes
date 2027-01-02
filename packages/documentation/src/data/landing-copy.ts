import type { Recipe } from './landing';

/** Every visible string of the landing page in one language. */
interface LandingCopy {
  metaTitle: string;
  metaDescription: string;
  ogHeadline: string[];
  ogAlt: string;
  navDocs: string;
  navRecipes: string;
  navLanguage: string;
  navTheme: string;
  navInstall: string;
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
  installHeading: string;
  installHomebrew: string;
  installCargo: string;
  installNpm: string;
  installPypi: string;
  installRecommended: string;
  installGuideLink: string;
  chooseHeading: string;
  questions: { question: string; answer: string }[];
  chooseLink: string;
  furtherHeading: string;
  furtherNaming: string;
  furtherWhy: string;
  furtherDocs: string;
}

/** The landing page's strings by language; both languages must define every key. */
export const copy: { en: LandingCopy; ko: LandingCopy } = {
  en: {
    metaTitle: 'Polydeukes (pdks) — Check AI Coding Agents (Claude Code, Codex CLI)',
    metaDescription:
      'Polydeukes (pdks) can block edits and commands before they run in Claude Code, Codex CLI, and Antigravity. It checks Git diffs and searches local memory.',
    ogHeadline: ['Your standards', 'for AI code.'],
    ogAlt: 'Polydeukes — Your standards for AI code. Gemini against the Milky Way.',
    navDocs: 'Docs',
    navInstall: 'Install ↗',
    navRecipes: 'Browse recipes',
    navLanguage: '한국어',
    navTheme: 'Change color theme',
    selectCase: 'Choose an example',
    showConfig: 'View discipline',
    viewRecipe: 'Recipe ↗',
    verdict: { blocked: 'Blocked', advised: 'Advisory' },
    caseText: {
      'gsap-docs-before-parallax': {
        label: 'GSAP docs',
        title: 'What if AI skips the GSAP docs?',
        reason:
          'Editing src/Parallax.ts requires a successful GSAP docs query with the Context7 CLI in this session.',
      },
      'comments-stay-short': {
        label: 'Comments',
        title: 'What if AI buries the code in comments?',
        reason:
          'Adding four or more consecutive // lines in one edit prompts a suggestion to trim them. Existing comments stay untouched.',
      },
      'packages-meet-at-the-entry-point': {
        label: 'DB access',
        title: 'What if AI queries the DB from the UI?',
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
      'Polydeukes checks AI code edits and commands against your project’s standards before they run.',
    heroHostGroupLabel: 'Choose a host to install and connect',
    copyLabel: 'Copy',
    copiedLabel: 'Copied',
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
      'Code, like Castor, can disappear. The judgment record, like Polydeukes, can live on. Carrying it into the next implementation preserves what we learned.',
    casesHeading: 'From an edit to a judgment',
    casesLegend:
      'Regenerating migrations from the schema is a discipline. “Never edit generated snapshots directly” is the covenant Polydeukes can check. Choose a case to see the edit, verdict and YAML.',
    caseExitLabel: 'Exit code',
    caseRecipeLink: 'View this recipe',
    witnessHeading: 'Opening a block with a witness',
    witnessLede:
      'You can use a witness token only in sessions where the host supplies evidence of human messages. By default, pdks writes tab-separated records to .polydeukes/roi.log.',
    witnessTablistLabel: 'Witness flow steps',
    witnessSteps: [
      {
        id: 'blocked',
        label: '1. blocked',
        caption:
          'The call breaks the covenant. With blocking enabled, pdks stops the call and records blocked.',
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
    installHeading: 'Install Polydeukes',
    installHomebrew: 'Homebrew',
    installCargo: 'crates.io',
    installNpm: 'npm',
    installPypi: 'PyPI',
    installRecommended: 'Recommended route',
    installGuideLink: 'Installation instructions',
    chooseHeading: 'Before you install',
    questions: [
      {
        question: 'What does Polydeukes check?',
        answer:
          'It checks the commands, edits and history a connected host reports against the disciplines you declare. A passing judgment covers those checks only.',
      },
      {
        question: 'Can I start without blocking edits?',
        answer:
          'Yes. Disciplines advise by default. To block violations, set enforce: block on the discipline. All three adapters pass --enforce block automatically. When running pdks covenant check directly on JSON input or a Git diff in a hook or CI, pass --enforce block yourself.',
      },
      {
        question: 'Do I still need a linter?',
        answer:
          'Keep the linter for code style and static analysis. Polydeukes can also check whether the agent looked up documentation before editing a file.',
      },
    ],
    chooseLink: 'Compare tools for your checks',
    furtherHeading: 'Try your first judgment',
    furtherNaming:
      'Start with one edit in a sample project. Check which discipline fired and where the judgment was recorded.',
    furtherWhy: 'Read why Polydeukes exists',
    furtherDocs: 'Follow the first judgment tutorial',
  },
  ko: {
    metaTitle: 'Polydeukes (pdks) — Claude Code·Codex CLI 등 AI 코딩 에이전트 규율 검사',
    metaDescription:
      'Polydeukes (pdks)는 Claude Code, Codex CLI, Antigravity 등 AI 코딩 에이전트의 편집과 명령을 실행 전에 검사·차단하고, Git 변경 검사와 로컬 기억 검색을 지원합니다.',
    ogHeadline: ['AI가 쓴 코드에', '개발자의 기준을.'],
    ogAlt: 'Polydeukes — AI가 쓴 코드에 개발자의 기준을. 은하수를 배경으로 그린 쌍둥이자리.',
    navDocs: '문서',
    navInstall: '설치하기 ↗',
    navRecipes: '레시피 보기',
    navLanguage: 'English',
    navTheme: '화면 테마 바꾸기',
    selectCase: '사례 선택',
    showConfig: '규율 보기',
    viewRecipe: '레시피 ↗',
    verdict: { blocked: '차단', advised: '권고' },
    caseText: {
      'gsap-docs-before-parallax': {
        label: 'GSAP 문서',
        title: 'AI가 문서 확인 없이 GSAP을 쓴다면?',
        reason:
          '같은 세션에서 Context7 CLI로 GSAP 문서를 조회한 기록이 있어야 src/Parallax.ts를 편집할 수 있습니다.',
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
      'Polydeukes는 AI의 코드 편집과 명령을 실행 전에 검사합니다. 어떤 변경을 막을지는 개발자가 저장소에 규율로 정합니다.',
    heroHostGroupLabel: '설치하고 연결할 호스트 선택',
    copyLabel: '복사',
    copiedLabel: '복사했습니다',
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
      '코드는 카스토르처럼 사라져도 판정 기록은 폴리데우케스처럼 남을 수 있습니다. 기록을 다음 구현으로 가져가면 배운 것은 사라지지 않습니다.',
    casesHeading: '편집에서 판정까지',
    casesLegend:
      '스키마에서 마이그레이션을 다시 생성하는 관행이 규율(discipline)입니다. “생성된 스냅샷을 직접 편집하지 않는다”는 이 규율에서 끌어낸 약속(covenant)입니다. 사례를 골라 편집과 판정 결과, YAML을 확인하세요.',
    caseExitLabel: '종료 코드',
    caseRecipeLink: '이 레시피 보기',
    witnessHeading: '증인으로 차단 열기',
    witnessLede:
      '사람이 보낸 메시지의 증거를 제공하는 호스트에서만 규율을 끄지 않고 증인으로 차단을 열 수 있습니다. 기본적으로 pdks는 판정 결과를 탭으로 구분해 .polydeukes/roi.log에 기록합니다.',
    witnessTablistLabel: '증인 밸브 단계',
    witnessSteps: [
      {
        id: 'blocked',
        label: '1. blocked',
        caption: '호출이 약속을 어겼습니다. pdks는 설정에 따라 호출을 막고 blocked를 기록합니다.',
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
    installHeading: '설치하기',
    installHomebrew: 'Homebrew',
    installCargo: 'crates.io',
    installNpm: 'npm',
    installPypi: 'PyPI',
    installRecommended: '권장 설치 방법',
    installGuideLink: '설치 방법 자세히 보기',
    chooseHeading: '설치 전 궁금한 점',
    questions: [
      {
        question: 'Polydeukes는 어디까지 확인하나요?',
        answer:
          '연결한 도구가 전달한 명령, 편집, 세션 이력을 선언한 규율과 대조합니다. 판정을 통과해도 코드의 정확성이나 설계 품질까지 보장하지는 않습니다.',
      },
      {
        question: '처음에는 경고만 받을 수 있나요?',
        answer:
          '네. 규율은 기본적으로 위반을 알려 줍니다. 위반을 차단하려면 규율에 enforce: block을 지정하세요. 세 어댑터는 --enforce block을 자동으로 전달합니다. JSON 입력을 직접 검사하거나 Git 훅이나 CI에서 변경 내용을 검사할 때는 pdks covenant check에 --enforce block을 추가하세요.',
      },
      {
        question: '린터와 함께 써도 되나요?',
        answer:
          '네. 코드 스타일과 정적 분석은 린터에 맡기고, 편집 전에 AI가 문서를 조회했는지처럼 작업 순서가 중요한 검사는 Polydeukes로 확인할 수 있습니다.',
      },
    ],
    chooseLink: '검사할 대상에 맞는 도구 찾기',
    furtherHeading: '첫 판정 실행하기',
    furtherNaming:
      '예제 프로젝트에서 파일 하나를 바꿔 보세요. 어떤 규율이 적용됐고 판정이 어디에 기록됐는지 확인할 수 있습니다.',
    furtherWhy: 'Polydeukes의 설계 이유 읽기',
    furtherDocs: '첫 판정 따라 하기',
  },
};
