import type { APIRoute } from 'astro';
import { defaultRecipe, install } from '../data/landing';
import { copy } from '../data/landing-copy';

/** Renders the landing page summary in Markdown for `Accept: text/markdown` clients. */
export function renderLandingMarkdown(lang: 'en' | 'ko', site: URL): string {
  const t = copy[lang];
  const prefix = lang === 'ko' ? '/ko' : '';
  const url = (path: string) => new URL(path, site).href;
  const docsUrl = url(`${prefix}/docs.md`);
  const recipesUrl = url(`${prefix}/docs/recipes.md`);
  const installUrl = url(`${prefix}/docs/how-to/install.md`);
  const llmsUrl = url('/llms.txt');
  const otherLang = lang === 'en' ? `[한국어](${url('/ko/')})` : `[English](${url('/')})`;

  const lines = [
    `# ${t.metaTitle}`,
    '',
    `> ${t.metaDescription}`,
    '',
    otherLang,
    '',
    `## ${t.caseText[defaultRecipe].title}`,
    '',
    t.heroLede,
    '',
    `## ${t.installHeading}`,
    '',
    '```bash',
    install.homebrew,
    '```',
    '',
    `- ${t.installGuideLink}: ${installUrl}`,
    '',
    `## ${t.nameHeading}`,
    '',
    t.nameTwins,
    '',
    t.nameDiscipline,
    '',
    t.nameRecord,
    '',
    `## ${t.recipesHeading}`,
    '',
    ...Object.values(t.recipeCards).map((c) => `- **${c.title}**: ${c.text}`),
    '',
    `- ${t.navRecipes}: ${recipesUrl}`,
    '',
    `## ${t.furtherHeading}`,
    '',
    `- ${t.heroDocsLink}: ${docsUrl}`,
    `- Full documentation index (llms.txt): ${llmsUrl}`,
    `- GitHub: https://github.com/huskyhoochu/polydeukes`,
    '',
  ];
  return lines.join('\n');
}

export const GET: APIRoute = ({ site }) =>
  new Response(renderLandingMarkdown('en', site as URL), {
    headers: { 'Content-Type': 'text/markdown; charset=utf-8' },
  });
