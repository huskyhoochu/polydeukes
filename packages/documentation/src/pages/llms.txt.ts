import type { APIRoute } from 'astro';
import rawDocs from '../generated/raw-docs.json';

const SECTIONS = [
  { locale: 'en', heading: 'English' },
  { locale: 'ko', heading: '한국어' },
];

/** The llms.txt index: every translation's raw Markdown, grouped by language. */
export const GET: APIRoute = ({ site }) => {
  const sections = SECTIONS.map(({ locale, heading }) => {
    const entries = rawDocs
      .filter((doc) => doc.locale === locale)
      .map((doc) => `- [${doc.title}](${new URL(`/${doc.route}.md`, site)}): ${doc.summary}`);
    return `## ${heading}\n\n${entries.join('\n')}`;
  });
  const body = [
    '# Polydeukes',
    '> A development discipline framework for building alongside an AI coding partner.',
    ...sections,
  ].join('\n\n');
  return new Response(`${body}\n`, { headers: { 'Content-Type': 'text/plain; charset=utf-8' } });
};
