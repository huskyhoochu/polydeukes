// @ts-check
import sitemap from '@astrojs/sitemap';
import starlight from '@astrojs/starlight';
import { defineConfig, fontProviders } from 'astro/config';
import rawDocs from './src/generated/raw-docs.json' with { type: 'json' };
import sidebar from './src/generated/sidebar.json' with { type: 'json' };

/** The live origin; canonical URLs, the sitemap, and Open Graph tags derive from it. */
const SITE = 'https://polydeukes.dev';

/** The last commit date of each documentation page, by its live URL. */
const lastmod = new Map(rawDocs.map(({ route, updated }) => [`${SITE}/${route}/`, updated]));

// The sidebar is generated from `docs/catalog.json` by `scripts/sync-docs.mjs`, so a
// document added to the catalog reaches the site without editing this file.
export default defineConfig({
  site: SITE,
  fonts: [
    {
      provider: fontProviders.fontsource(),
      name: 'Libre Franklin',
      cssVariable: '--font-display',
      weights: [400, 600, 800],
      styles: ['normal', 'italic'],
      subsets: ['latin'],
      // Hangul has no glyphs in the Latin faces; naming the Korean sans before the system
      // fallbacks keeps the system's own Korean font from taking those characters.
      fallbacks: ['Wanted Sans Variable', 'Arial', 'sans-serif'],
    },
    {
      provider: fontProviders.fontsource(),
      name: 'Atkinson Hyperlegible Next',
      cssVariable: '--font-text',
      weights: [400, 500, 600],
      styles: ['normal'],
      subsets: ['latin'],
      fallbacks: ['Wanted Sans Variable', 'ui-sans-serif', 'system-ui', 'sans-serif'],
    },
    {
      provider: fontProviders.fontsource(),
      name: 'Atkinson Hyperlegible Mono',
      cssVariable: '--font-mono',
      weights: [400, 500],
      styles: ['normal'],
      subsets: ['latin'],
      fallbacks: ['ui-monospace', 'Wanted Sans Variable', 'monospace'],
    },
  ],
  integrations: [
    // Starlight adds its own sitemap without `lastmod` unless one is listed here.
    sitemap({
      i18n: { defaultLocale: 'root', locales: { root: 'en', ko: 'ko' } },
      serialize: (item) => ({ ...item, lastmod: lastmod.get(item.url) ?? undefined }),
    }),
    starlight({
      title: 'Polydeukes',
      description:
        'A development discipline framework for building alongside an AI coding partner.',
      defaultLocale: 'root',
      locales: {
        root: { label: 'English', lang: 'en' },
        ko: { label: '한국어', lang: 'ko' },
      },
      social: [
        {
          icon: 'github',
          label: 'GitHub',
          href: 'https://github.com/huskyhoochu/polydeukes',
        },
      ],
      head: [
        { tag: 'meta', attrs: { property: 'og:image', content: `${SITE}/og.png` } },
        { tag: 'meta', attrs: { property: 'og:image:width', content: '1200' } },
        { tag: 'meta', attrs: { property: 'og:image:height', content: '630' } },
        {
          tag: 'meta',
          attrs: {
            property: 'og:image:alt',
            content:
              'A dark card with the Polydeukes logo, an English headline, and the Gemini constellation figure',
          },
        },
        { tag: 'meta', attrs: { name: 'twitter:card', content: 'summary_large_image' } },
        { tag: 'meta', attrs: { name: 'twitter:image', content: `${SITE}/og.png` } },
      ],
      // `src/pages/404.astro` renders `/404.html`; Starlight's injected 404 route would claim
      // the same path.
      disable404Route: true,
      lastUpdated: true,
      editLink: { baseUrl: 'https://github.com/huskyhoochu/polydeukes/edit/main/docs/' },
      components: {
        Head: './src/components/Head.astro',
        SiteTitle: './src/components/SiteTitle.astro',
        SocialIcons: './src/components/SocialIcons.astro',
      },
      sidebar,
      expressiveCode: { themes: ['github-dark', 'github-light'] },
      customCss: [
        'wanted-sans/fonts/webfonts/variable/split/WantedSansVariable.css',
        './src/styles/tokens.css',
        './src/styles/custom.css',
      ],
    }),
  ],
});
