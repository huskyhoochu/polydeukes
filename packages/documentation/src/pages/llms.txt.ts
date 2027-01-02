import type { APIRoute } from 'astro';
import { install } from '../data/landing';
import rawDocs from '../generated/raw-docs.json';

function priority(route: string) {
  if (route.endsWith('/how-to/install')) return 0;
  if (route.endsWith('/when-to-use-polydeukes')) return 1;
  return 2;
}

const SECTIONS = [
  { locale: 'en', heading: 'English' },
  { locale: 'ko', heading: '한국어' },
];

/** The llms.txt index: every translation's raw Markdown, grouped by language. */
export const GET: APIRoute = ({ site }) => {
  const sections = SECTIONS.map(({ locale, heading }) => {
    const entries = rawDocs
      .filter((doc) => doc.locale === locale)
      .sort((a, b) => priority(a.route) - priority(b.route))
      .map((doc) => `- [${doc.title}](${new URL(`/${doc.route}.md`, site)}): ${doc.summary}`);
    return `## ${heading}\n\n${entries.join('\n')}`;
  });
  const body = [
    '# Polydeukes (pdks)',
    '> Polydeukes (pdks) checks AI coding agent edits and shell commands before they run in Claude Code, Codex CLI and Antigravity. It also checks Git diffs in commit hooks or CI.',
    'Declare a discipline in polydeukes.config.yaml to advise or block. Install the judge with Homebrew, then connect your host adapter. Local project memory is optional.',
    ['```sh', install[0].command, '```'].join('\n'),
    ...sections,
  ].join('\n\n');
  return new Response(`${body}\n`, { headers: { 'Content-Type': 'text/plain; charset=utf-8' } });
};
