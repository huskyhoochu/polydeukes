import assert from 'node:assert/strict';
import { existsSync, globSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';

const dist = fileURLToPath(new URL('../dist/', import.meta.url));
const origin = 'https://polydeukes.dev';
const landingUrl = `${origin}/`;

const read = (rel) => readFileSync(join(dist, rel), 'utf8');

// Attribute order and self-closing vary in the built HTML, so each tag is
// matched whole and its attributes are read individually.
// A quoted attribute value may hold `>` (a regex inside a copy button's code), so the tag ends outside quotes.
const tags = (html, name) => html.match(new RegExp(`<${name}\\b(?:[^>"]|"[^"]*")*>`, 'g')) ?? [];
const attr = (tag, name) => tag.match(new RegExp(`\\s${name}="([^"]*)"`))?.[1];

const alternates = (html) =>
  tags(html, 'link')
    .filter((t) => attr(t, 'rel') === 'alternate' && attr(t, 'hreflang') !== undefined)
    .map((t) => ({ hreflang: attr(t, 'hreflang'), href: attr(t, 'href') }));

const distFileForUrl = (href) => {
  const path = new URL(href).pathname;
  return path.endsWith('/') ? `${path.slice(1)}index.html` : path.slice(1);
};

it('ships every local stylesheet referenced by the built pages', () => {
  for (const file of globSync('**/*.html', { cwd: dist })) {
    for (const tag of tags(read(file), 'link')) {
      const href = attr(tag, 'href');
      if (attr(tag, 'rel') === 'stylesheet' && href?.startsWith('/_astro/')) {
        assert.ok(existsSync(join(dist, href)), `${file} references missing ${href}`);
      }
    }
  }
});

describe('landing page', () => {
  const html = read('index.html');

  it('declares Rust as the programming language of the source code node', () => {
    // Catches a stale structured-data language that contradicts the shipped executable.
    const block = html.match(/<script type="application\/ld\+json">([\s\S]*?)<\/script>/);
    assert.ok(block, 'landing has a JSON-LD script');
    const node = JSON.parse(block[1])['@graph'].find((n) => n['@type'] === 'SoftwareSourceCode');
    assert.ok(node, 'graph has a SoftwareSourceCode node');
    assert.equal(node.programmingLanguage, 'Rust');
    assert.ok(node.keywords.includes('Antigravity'));
  });

  it('only annotates alternates that annotate the landing page back', () => {
    // Catches one-way hreflang: a target page that does not point back makes search engines ignore the pair.
    for (const { href } of alternates(html)) {
      const targetFile = distFileForUrl(href);
      assert.ok(existsSync(join(dist, targetFile)), `${targetFile} exists`);
      const back = alternates(read(targetFile)).map((a) => a.href);
      assert.ok(
        back.includes(landingUrl),
        `${href} has an hreflang annotation pointing at ${landingUrl}`,
      );
    }
  });
});

describe('robots.txt', () => {
  it('allows all agents and names a sitemap that exists in the build', () => {
    // Catches a missing robots.txt, or a Sitemap line that points at a file the build does not emit.
    assert.ok(existsSync(join(dist, 'robots.txt')), 'robots.txt exists');
    const lines = read('robots.txt')
      .split(/\r?\n/)
      .map((l) => l.trim());
    assert.ok(lines.includes('User-agent: *'));
    assert.ok(lines.includes('Allow: /'));
    const sitemap = `${origin}/sitemap-index.xml`;
    assert.ok(lines.includes(`Sitemap: ${sitemap}`));
    assert.ok(existsSync(join(dist, new URL(sitemap).pathname.slice(1))), 'sitemap file exists');
  });
});

describe('404 page', () => {
  it('links to the English and Korean documentation roots', () => {
    // Catches a dead-end 404 that gives a lost visitor no way into either language's docs.
    const hrefs = tags(read('404.html'), 'a').map((t) => attr(t, 'href'));
    assert.ok(hrefs.includes('/docs/'), 'links to /docs/');
    assert.ok(hrefs.includes('/ko/docs/'), 'links to /ko/docs/');
  });
});

// Expressive Code stores a block's copy text in `data-code`, with HTML entities for markup
// characters and U+007F in place of each newline.
const decodeCode = (value) =>
  value
    .replace(/&#x([0-9a-f]+);/gi, (_, hex) => String.fromCodePoint(Number.parseInt(hex, 16)))
    .replace(/&#(\d+);/g, (_, dec) => String.fromCodePoint(Number(dec)))
    .replace(/&quot;/g, '"')
    .replace(/&lt;/g, '<')
    .replace(/&gt;/g, '>')
    .replace(/&amp;/g, '&')
    .replaceAll('\u007f', '\n');

describe('recipe pages', () => {
  const docsRoot = fileURLToPath(new URL('../../../docs/', import.meta.url));
  const listed = JSON.parse(readFileSync(join(docsRoot, 'catalog.json'), 'utf8')).documents.filter(
    (d) => d.category === 'recipes',
  );
  const recipes = listed.filter((d) => d.id !== 'recipes');
  const pageOf = (doc, lang) =>
    `${lang === 'ko' ? 'ko/docs/' : 'docs/'}${doc[lang].path.replace(/(\.ko)?\.md$/, '').replace(/(^|\/)index$/, '')}`;

  for (const lang of ['en', 'ko']) {
    it(`the list page [${lang}] links every recipe page`, () => {
      // Catches a recipe that was published without a row on the list page, or a link the build rewrote wrongly.
      const list = listed.find((d) => d.id === 'recipes');
      assert.ok(list, 'the catalog has the list page');
      const html = read(`${pageOf(list, lang)}/index.html`);
      const hrefs = tags(html, 'a').map((t) => attr(t, 'href') ?? '');
      for (const recipe of recipes) {
        const target = `/${pageOf(recipe, lang)}/`;
        assert.ok(hrefs.includes(target), `no link to ${target}`);
      }
    });
  }

  it('the catalog lists at least one recipe', () => {
    // Without this the loop below would define no test and the suite would pass over nothing.
    assert.ok(recipes.length > 0);
  });

  for (const recipe of recipes) {
    for (const lang of ['en', 'ko']) {
      const source = recipe[lang].path;
      const page = `${pageOf(recipe, lang)}/index.html`;
      it(`${recipe.id} [${lang}] carries copy buttons and copies its YAML verbatim from the first code block`, () => {
        // Catches a page that drops the copy buttons, or a build that alters the YAML a reader pastes into the config.
        const yaml = readFileSync(join(docsRoot, source), 'utf8').match(
          /^```yaml[^\n]*\n([\s\S]*?)\n```$/m,
        )?.[1];
        assert.ok(yaml, 'the source document has a yaml block');
        assert.ok(existsSync(join(dist, page)), `${page} exists`);
        const buttons = tags(read(page), 'button').filter(
          (t) => attr(t, 'data-copied') !== undefined,
        );
        assert.ok(buttons.length >= 2, `${buttons.length} copy buttons, expected at least 2`);
        assert.equal(decodeCode(attr(buttons[0], 'data-code') ?? ''), yaml);
      });
    }
  }
});

describe('localized pages', () => {
  const pages = globSync('**/index.html', { cwd: dist }).map((file) => {
    const path = `/${file.slice(0, -'index.html'.length)}`;
    const en = path.replace(/^\/ko\//, '/');
    const ko = `/ko${en}`;
    const lang = path === en ? 'en' : 'ko';
    return { path, lang, en, ko, html: read(file) };
  });

  it('pairs self-canonical pages with reciprocal alternates and a crawlable language link', () => {
    for (const { path, lang, en, ko, html } of pages) {
      const links = tags(html, 'link').filter((t) => attr(t, 'rel') === 'canonical');
      assert.deepEqual(
        links.map((t) => attr(t, 'href')),
        [origin + path],
        path,
      );
      assert.deepEqual(
        Object.fromEntries(alternates(html).map((a) => [a.hreflang, a.href])),
        { en: origin + en, ko: origin + ko, 'x-default': origin + en },
        path,
      );
      if (path.includes('/docs/')) {
        const label = lang === 'en' ? '한국어' : 'English';
        assert.match(html, new RegExp(`<a [^>]*hreflang="[^"]+"[^>]*>\\s*${label}\\s*</a>`), path);
      }
      const other = lang === 'en' ? ko : en;
      assert.ok(existsSync(join(dist, other, 'index.html')), other);
      assert.ok(
        tags(html, 'a').some(
          (t) => attr(t, 'hreflang') === (lang === 'en' ? 'ko' : 'en') && attr(t, 'href') === other,
        ),
        path,
      );
    }
  });

  it('shares a single preview image in the page language', () => {
    for (const { path, lang, html } of pages) {
      for (const key of ['og:image', 'twitter:image']) {
        const images = tags(html, 'meta').filter(
          (t) => (attr(t, 'property') ?? attr(t, 'name')) === key,
        );
        assert.deepEqual(
          images.map((t) => new URL(attr(t, 'content')).pathname),
          [lang === 'ko' ? '/ko/og.png' : '/og.png'],
          path,
        );
      }
    }
  });
});

describe('tabbed pages', () => {
  const docsRoot = fileURLToPath(new URL('../../../docs/', import.meta.url));
  const tabbed = JSON.parse(readFileSync(join(docsRoot, 'catalog.json'), 'utf8')).documents.filter(
    (d) => d.tabs,
  );

  // The text of the section that starts at `<a id="name"></a>`, up to the next anchor.
  const section = (markdown, name) => {
    const start = markdown.indexOf(`<a id="${name}"></a>`);
    assert.notEqual(start, -1, `source has an anchor named ${name}`);
    const rest = markdown.slice(start + 1);
    const next = rest.indexOf('<a id="');
    return next === -1 ? rest : rest.slice(0, next);
  };
  const heading = (markdown, name) =>
    section(markdown, name)
      .match(/^### (.+)$/m)?.[1]
      .trim();
  const firstFence = (markdown) => markdown.match(/^```[^\n]*\n([\s\S]*?)\n```$/m)?.[1];

  // Each panel is a div with role="tabpanel"; its HTML runs to the next panel or the end of the group.
  const panels = (html) => {
    const group = html.slice(html.indexOf('<starlight-tabs'), html.indexOf('</starlight-tabs>'));
    const starts = [...group.matchAll(/<div\b[^>]*role="tabpanel"[^>]*>/g)].map((m) => m.index);
    return starts.map((s, i) => group.slice(s, starts[i + 1] ?? group.length));
  };
  const tabLabels = (html) =>
    (html.match(/<a\b[^>]*role="tab"[^>]*>[\s\S]*?<\/a>/g) ?? []).map((t) =>
      t
        .replace(/<[^>]*>/g, '')
        .replace(/\s+/g, ' ')
        .trim(),
    );

  it('the catalog lists the tabs of each tabbed document in order', () => {
    // Every check below derives its expectation from these lists, so a tab dropped from one would go unnoticed.
    assert.deepEqual(Object.fromEntries(tabbed.map((d) => [d.id, d.tabs])), {
      'git-hooks': ['plain-hook', 'lefthook', 'husky', 'pre-commit'],
      install: ['homebrew', 'cargo', 'npm', 'pypi'],
    });
  });

  for (const [doc, lang, prefix] of tabbed.flatMap((d) => [
    [d, 'en', 'docs/'],
    [d, 'ko', 'ko/docs/'],
  ])) {
    const english = readFileSync(join(docsRoot, doc.en.path), 'utf8');
    const source = readFileSync(join(docsRoot, doc[lang].path), 'utf8');
    const page = `${prefix}${doc[lang].path.replace(/(\.ko)?\.md$/, '')}/index.html`;
    // The first anchor after the last tab section names the section that must stay outside the group.
    const following = english
      .slice(english.indexOf(`<a id="${doc.tabs.at(-1)}"></a>`) + 1)
      .match(/<a id="([^"]+)"><\/a>/)?.[1];
    const name = `${doc.id} [${lang}]`;

    it(`${name} renders one tab group whose labels are the section headings in catalog order`, () => {
      // Catches a page with no tab group, a reordered or dropped tab, or a label that is not the source heading.
      const html = read(page);
      assert.equal(html.match(/<starlight-tabs\b(?!-)/g)?.length, 1, 'exactly one tab group');
      assert.equal(
        html.match(/data-sync-key="([^"]*)"/)?.[1],
        doc.id,
        'group syncs on the document id',
      );
      const expected = doc.tabs.map((name) => heading(source, name));
      assert.ok(expected.every(Boolean), 'every tab section has a heading in the source');
      assert.deepEqual(tabLabels(html), expected);
    });

    it(`${name} keeps headings out of the panels and the following section out of the group`, () => {
      // Catches a tab that repeats its label as a heading, or a group that swallows the rest of the page.
      const html = read(page);
      const found = panels(html);
      assert.equal(found.length, doc.tabs.length, 'one panel per tab');
      for (const panel of found) assert.ok(!/<h3\b/.test(panel), 'no section heading in a panel');
      const end = html.indexOf('</starlight-tabs>');
      assert.ok(following, 'the source has a section after the tab sections');
      assert.ok(
        html.indexOf(`id="${following}"`) > end,
        `the ${following} section follows the group`,
      );
    });

    it(`${name} keeps each tab section's anchor ahead of the group`, () => {
      // Catches a link to a route's fragment landing at the top of the page because its id went with the heading.
      const html = read(page);
      const group = html.indexOf('<starlight-tabs');
      for (const name of doc.tabs) {
        const at = html.indexOf(`id="${name}"`);
        assert.ok(at !== -1 && at < group, `id="${name}" precedes the tab group`);
      }
    });

    it(`${name} copies the first code block of each section verbatim from the English source`, () => {
      // Catches a tab whose panel holds another section's code, or code altered by the conversion.
      const found = panels(read(page));
      assert.equal(found.length, doc.tabs.length, 'one panel per tab');
      doc.tabs.forEach((name, i) => {
        const expected = firstFence(section(english, name));
        assert.ok(expected, `${name} has a code block in the English source`);
        const button = tags(found[i], 'button').find((t) => attr(t, 'data-copied') !== undefined);
        assert.ok(button, `panel ${name} has a copy button`);
        assert.equal(decodeCode(attr(button, 'data-code') ?? ''), expected);
      });
    });
  }
});

describe('sidebar', () => {
  const root = fileURLToPath(new URL('../../../', import.meta.url));
  const catalog = JSON.parse(readFileSync(join(root, 'docs/catalog.json'), 'utf8'));
  const sidebar = JSON.parse(
    readFileSync(join(root, 'packages/documentation/src/generated/sidebar.json'), 'utf8'),
  );
  const categories = catalog.categories ?? [];

  // Mirrors the English route of a source path.
  const linkOf = (path) => {
    const slug = path.replace(/\.md$/, '').replace(/(^|\/)index$/, '');
    return slug === 'README' ? '/docs/' : `/docs/${slug}/`;
  };
  const links = (items) => items.flatMap((i) => (i.items ? links(i.items) : [i.link]));
  const idsIn = (category) =>
    catalog.documents
      .filter((d) => d.category === category)
      .sort((a, b) => a.order - b.order)
      .map((d) => d.id);

  it('has one top-level group per catalog category, in order, with the Korean label', () => {
    // Catches a sidebar that keeps hardcoded labels or order instead of reading the catalog.
    assert.ok(categories.length > 0, 'the catalog has categories');
    assert.deepEqual(
      sidebar.map((g) => g.label),
      categories.map((c) => c.en),
    );
    assert.deepEqual(
      sidebar.map((g) => g.translations?.ko),
      categories.map((c) => c.ko),
    );
  });

  it('lists the visible catalog documents of each category sorted by order', () => {
    // Catches a document placed in the wrong group, a group ordered other than by `order`, or a hidden document listed.
    assert.ok(categories.length > 0, 'the catalog has categories');
    for (const [i, category] of categories.entries()) {
      const expected = catalog.documents
        .filter((d) => d.category === category.id && d.inSidebar !== false)
        .sort((a, b) => a.order - b.order)
        .map((d) => linkOf(d.en.path));
      assert.deepEqual(links(sidebar[i]?.items ?? []), expected, category.id);
    }
  });

  it('places the task-oriented documents in the named categories', () => {
    // Catches a catalog edited wrongly, which would make the comparison above agree with itself.
    assert.deepEqual(
      categories.map((c) => c.id),
      ['start', 'guides', 'recipes', 'memory', 'concepts', 'reference'],
    );
    assert.deepEqual(
      categories.map((c) => c.en),
      ['Get started', 'Guides', 'Recipes', 'Polydeukes Memory', 'Concepts', 'Reference'],
    );
    assert.deepEqual(
      categories.map((c) => c.ko),
      ['시작', '가이드', '레시피', 'Polydeukes Memory', '핵심 개념', '참조'],
    );
    assert.deepEqual(
      categories.map((c) => c.track),
      ['guide', 'guide', 'guide', 'guide', 'guide', 'reference'],
    );
    assert.deepEqual(idsIn('start'), [
      'install',
      'first-judgment',
      'configure-project',
      'when-to-use',
    ]);
    assert.deepEqual(idsIn('guides'), [
      'claude-md',
      'write-disciplines',
      'connect-surfaces',
      'git-hooks',
      'troubleshooting',
    ]);
    assert.deepEqual(idsIn('memory'), ['use-memory', 'project-memory', 'memory-benchmarks']);
    assert.deepEqual(idsIn('concepts'), ['concepts', 'why-polydeukes', 'story']);
  });

  it('lists only the catalog page under Recipes, with its short label', () => {
    // Catches a recipe added without `inSidebar: false`, or a label taken from the long page title.
    assert.deepEqual(sidebar[categories.findIndex((c) => c.id === 'recipes')].items, [
      {
        label: 'Recipe catalog',
        translations: { ko: '레시피 카탈로그' },
        link: '/docs/recipes/',
      },
    ]);
  });

  it('groups every reference page by task, including configuration', () => {
    // Catches a subgroup that starts open, a document filed in the wrong subgroup, or one left outside.
    const groups = sidebar.at(-1).items;
    assert.deepEqual(
      groups[0].items.map((item) => item.link),
      [
        '/docs/reference/configuration/',
        '/docs/reference/declaration-language/',
        '/docs/reference/packages/core/',
      ],
    );
    assert.deepEqual(
      groups.map((g) => [g.label, g.translations.ko, g.collapsed, g.items.length]),
      [
        ['Configuration & schemas', '설정과 스키마', true, 3],
        ['CLI commands', 'CLI 명령어', true, 6],
        ['Hosts & adapters', '호스트와 어댑터', true, 3],
        ['SDKs & binaries', 'SDK와 실행 파일', true, 5],
        ['Policy & maintenance', '정책과 유지보수', true, 2],
      ],
    );
  });

  it('still builds and indexes both languages of the recipes hidden from the sidebar', () => {
    // Catches `inSidebar: false` dropping a page or its raw Markdown entry instead of only its sidebar row.
    const hidden = catalog.documents.filter((d) => d.inSidebar === false);
    assert.equal(hidden.length, 22);
    // `pdks docs` ships only bundled documents, so a hidden recipe must stay readable offline.
    assert.deepEqual(
      hidden.filter((d) => d.bundled !== true).map((d) => d.id),
      [],
    );
    const rawDocs = JSON.parse(
      readFileSync(join(root, 'packages/documentation/src/generated/raw-docs.json'), 'utf8'),
    );
    for (const doc of hidden) {
      const slug = doc.en.path.match(/^recipes\/(.+)\.md$/)?.[1];
      assert.ok(slug, `${doc.id} is a recipe`);
      for (const [locale, route, catalogHref] of [
        ['en', `docs/recipes/${slug}`, '/docs/recipes/'],
        ['ko', `ko/docs/recipes/${slug}`, '/ko/docs/recipes/'],
      ]) {
        assert.ok(existsSync(join(dist, route, 'index.html')), `${route} is built`);
        assert.ok(
          rawDocs.some((entry) => entry.locale === locale && entry.route === route),
          `raw-docs.json lists ${route}`,
        );
        // The sidebar links the catalog too, so only the page body counts.
        const main = read(`${route}/index.html`).match(/<main\b[\s\S]*?<\/main>/)?.[0] ?? '';
        const back = tags(main, 'a').filter((t) => attr(t, 'href') === catalogHref);
        assert.equal(back.length, 2, `${route} links the recipe catalog at its top and bottom`);
      }
    }
  });

  it('links the Guide and Reference tracks in the header and marks the current one, if any', () => {
    // Catches a track link missing in one language, pointing at the other language, or marked on the wrong pages,
    // such as Guide marked on the documentation home or the 404 page, which belong to neither track.
    for (const [prefix, guide, reference] of [
      ['', 'Guide', 'Reference'],
      ['ko/', '가이드', '참조'],
    ]) {
      const expected = (track) => [
        [`/${prefix}docs/how-to/install/`, track === 'guide' ? 'true' : undefined, guide],
        [
          `/${prefix}docs/reference/configuration/`,
          track === 'reference' ? 'true' : undefined,
          reference,
        ],
      ];
      for (const [file, track] of [
        ['docs/how-to/install/index.html', 'guide'],
        ['docs/recipes/pnpm-only/index.html', 'guide'],
        ['docs/reference/cli/init/index.html', 'reference'],
        ['docs/reference/compatibility/index.html', 'reference'],
        ['docs/index.html', undefined],
        ...(prefix ? [] : [['404.html', undefined]]),
      ]) {
        const page = `${prefix}${file}`;
        const nav = read(page)
          .match(/<header\b[\s\S]*?<\/header>/)?.[0]
          .match(/<nav\b[^>]*class="tracks[\s\S]*?<\/nav>/)?.[0];
        assert.ok(nav, `${page} has track links in its header`);
        assert.deepEqual(
          [...nav.matchAll(/(<a\b[^>]*>)([^<]*)<\/a>/g)].map(([, tag, label]) => [
            attr(tag, 'href'),
            attr(tag, 'aria-current'),
            label.trim(),
          ]),
          expected(track),
          page,
        );
      }
    }
  });

  it('the documentation home sections are the catalog categories, in order, in both languages', () => {
    // Catches a category renamed or reordered in the catalog while the home page keeps its old sections.
    for (const [file, lang] of [
      ['docs/README.md', 'en'],
      ['docs/README.ko.md', 'ko'],
    ]) {
      const sections = readFileSync(join(root, file), 'utf8')
        .split('\n')
        .filter((line) => line.startsWith('## '))
        .map((line) => line.slice(3).trim());
      assert.deepEqual(
        sections,
        categories.map((c) => c[lang]),
        file,
      );
    }
  });

  for (const prefix of ['', 'ko/']) {
    it(`renders task cards and the setup sequence on /${prefix}docs/`, () => {
      const html = read(`${prefix}docs/index.html`);
      const grid = html.match(/<div class="card-grid[^"]*"[^>]*>([\s\S]*?)<\/div>\s*<\/div>/)?.[1];
      assert.ok(grid);
      assert.deepEqual(
        tags(grid, 'a').map((a) => attr(a, 'href')),
        [`/${prefix}docs/how-to/install/`, '#help', '#reference-cli'],
      );
      assert.match(html, /<ol[^>]*class="[^"]*sl-steps/);
      assert.match(
        read(`${prefix}docs/tutorials/first-judgment/index.html`),
        /<aside[^>]*starlight-aside/,
      );
    });
  }

  it('renders the Korean category names as sidebar group labels, in order', () => {
    // Catches a rendered sidebar that kept old labels even though sidebar.json is correct.
    const html = read('ko/docs/how-to/install/index.html');
    const labels = [
      ...html.matchAll(
        /<summary\b[^>]*><span class="group-label[^"]*"[^>]*><span class="large[^"]*"[^>]*>([^<]*)<\/span>/g,
      ),
    ].map((m) => m[1]);
    const expected = categories.map((c) => c.ko);
    assert.equal(expected.length, 6);
    assert.deepEqual(
      labels.filter((l) => expected.includes(l)),
      expected,
    );
  });
});

describe('Korean pages', () => {
  const docsRoot = fileURLToPath(new URL('../../../docs/', import.meta.url));
  const translated = JSON.parse(
    readFileSync(join(docsRoot, 'catalog.json'), 'utf8'),
  ).documents.filter((d) => d.ko);

  it('links directly to the Korean landing without a redirect', () => {
    for (const file of globSync('ko/docs/**/index.html', { cwd: dist })) {
      const links = tags(read(file), 'a').map((tag) => attr(tag, 'href'));
      assert.ok(links.includes('/ko/'), file);
      assert.ok(!links.includes('/ko'), file);
    }
  });

  it('keep the Markdown language switch out of the rendered article', () => {
    // Catches a switch line in a form the converter does not strip, which leaves an English link beside the site's own picker.
    assert.ok(translated.length > 0);
    const kept = translated
      .map((d) => d.ko.path.replace(/\.ko\.md$/, '').replace(/(^|\/)(README|index)$/, ''))
      .map((slug) => (slug ? `ko/docs/${slug}/index.html` : 'ko/docs/index.html'))
      .filter((page) => {
        const main = read(page).match(/<main\b[\s\S]*?<\/main>/)?.[0];
        assert.ok(main, page);
        return main.includes('>English</a>');
      });
    assert.deepEqual(kept, []);
  });
});

describe('rebuilt landing pages', () => {
  const root = fileURLToPath(new URL('../../../', import.meta.url));
  const landings = [
    {
      lang: 'en',
      file: 'index.html',
      url: `${origin}/`,
      other: '/ko/',
      otherLang: 'ko',
      prefix: '',
    },
    {
      lang: 'ko',
      file: 'ko/index.html',
      url: `${origin}/ko/`,
      other: '/',
      otherLang: 'en',
      prefix: '/ko',
    },
  ];
  const sectionIds = ['hero', 'cases', 'witness', 'name', 'install', 'choose', 'further'];

  // Reads a built page, failing with a message instead of a thrown ENOENT when it is missing.
  const page = (rel) => {
    assert.ok(existsSync(join(dist, rel)), `dist/${rel} exists`);
    return read(rel);
  };
  const text = (html) =>
    decodeCode(html.replace(/<(script|style)\b[\s\S]*?<\/\1>/g, '').replace(/<[^>]*>/g, ''))
      .replace(/\s+/g, ' ')
      .trim();
  const mainOf = (html) => {
    const main = html.match(/<main\b[\s\S]*?<\/main>/)?.[0];
    assert.ok(main, 'page has a <main> element');
    return main;
  };
  // Each section runs from its own tag to the next section's tag (or the end of <main>).
  const sections = (html) => {
    const main = mainOf(html);
    const starts = [...main.matchAll(/<section\b(?:[^>"]|"[^"]*")*>/g)].map((m) => ({
      id: attr(m[0], 'id'),
      at: m.index,
    }));
    return starts.map((s, i) => ({ id: s.id, html: main.slice(s.at, starts[i + 1]?.at) }));
  };
  const sectionHtml = (html, id) => {
    const found = sections(html).find((s) => s.id === id);
    assert.ok(found, `page has a <section id="${id}">`);
    return found.html;
  };
  const headerOf = (html) => {
    const header = html.match(/<header\b[\s\S]*?<\/header>/)?.[0];
    assert.ok(header, 'page has a <header> element');
    return header;
  };

  for (const { lang, file, url, other, otherLang, prefix } of landings) {
    it(`[${lang}] leaves no visible text after the footer`, () => {
      const html = page(file);
      assert.equal(text(html.slice(html.lastIndexOf('</footer>'))), '');
    });

    it(`[${lang}] sets its own html lang, canonical and the shared hreflang alternates`, () => {
      // Catches a Korean landing that reuses the English canonical or lang, or alternates that differ between the pair.
      const html = page(file);
      assert.equal(
        html.match(/<html\b[^>]*>/)?.[0] && attr(html.match(/<html\b[^>]*>/)[0], 'lang'),
        lang,
      );
      const canonical = tags(html, 'link').find((t) => attr(t, 'rel') === 'canonical');
      assert.ok(canonical, 'has a canonical link');
      assert.equal(attr(canonical, 'href'), url);
      const byLang = Object.fromEntries(alternates(html).map((a) => [a.hreflang, a.href]));
      assert.deepEqual(byLang, {
        en: `${origin}/`,
        ko: `${origin}/ko/`,
        'x-default': `${origin}/`,
      });
      assert.equal(alternates(html).length, 3);
    });

    it(`[${lang}] has the seven sections in order inside main`, () => {
      // Catches a missing, renamed or reordered section, which breaks in-page navigation.
      assert.deepEqual(
        sections(page(file)).map((s) => s.id),
        sectionIds,
      );
    });

    it(`[${lang}] links to the other language with its hreflang`, () => {
      // Catches a language switch without hreflang or pointing at the wrong page.
      const link = tags(page(file), 'a').find(
        (t) => attr(t, 'href') === other && attr(t, 'hreflang') === otherLang,
      );
      assert.ok(link, `an <a href="${other}" hreflang="${otherLang}"> exists`);
    });

    const articles = sectionHtml(page(file), 'cases').match(/<article\b[\s\S]*?<\/article>/g) ?? [];
    const pairs = tags(page(file), 'g').filter((t) =>
      attr(t, 'class')?.split(/\s+/).includes('pair'),
    );
    const example = (recipe) => `packages/documentation/src/data/examples/${recipe}.json`;
    const conformance = (recipe, name) => `conformance/covenant/recipes/${recipe}/${name}.json`;
    const examples = [
      [
        'migrations-are-generated',
        conformance('migrations-are-generated', 'snapshot-edit-blocked'),
        'ηγ',
      ],
      ['gsap-docs-before-parallax', conformance('gsap-docs-before-parallax', 'missing'), 'τδ'],
      [
        'comments-stay-short',
        conformance('comments-stay-short', 'narrating-comment-run-advised'),
        'εζ',
      ],
      ['packages-meet-at-the-entry-point', example('packages-meet-at-the-entry-point'), 'νξ'],
    ];
    const initial = examples[0][0];
    const expectOf = (fixture) => JSON.parse(readFileSync(join(root, fixture), 'utf8')).expect;
    const recipeLink = (html, recipe) =>
      tags(html, 'a').some((t) => attr(t, 'href') === `${prefix}/docs/recipes/${recipe}/`);

    it(`[${lang}] highlights edits, judge output, declarations and shell commands`, () => {
      const html = page(file);
      const highlighted = (block) => {
        assert.match(block, /--shiki-light:/);
        assert.match(block, /--shiki-dark:/);
      };
      for (const block of html.match(/<pre\b[\s\S]*?<\/pre>/g) ?? []) highlighted(block);
      for (const edit of html.match(/<code data-case=[\s\S]*?<\/code>/g) ?? []) highlighted(edit);
      for (const id of ['install', 'further']) {
        const section = sectionHtml(html, id);
        for (const block of section.match(/<code\b[\s\S]*?<\/code>/g) ?? []) {
          highlighted(block);
          assert.ok(
            tags(section, 'button').some(
              (button) => decodeCode(attr(button, 'data-copy') ?? '') === text(block),
            ),
            'highlighted command matches the clipboard value',
          );
        }
      }
    });

    it(`[${lang}] opens the localized story from the name section`, () => {
      const name = sectionHtml(page(file), 'name');
      assert.ok(tags(name, 'a').some((a) => attr(a, 'href') === `${prefix}/docs/story/`));
      assert.ok(existsSync(join(dist, prefix, 'docs/story/index.html')));
    });

    it(`[${lang}] reuses the hero sky and figure below without repeating case controls`, () => {
      const hero = sectionHtml(page(file), 'hero');
      for (const id of ['name', 'further']) {
        const section = sectionHtml(page(file), id);
        for (const layer of ['gemini-sky', 'gemini-figure']) {
          assert.ok(hero.includes(`id="${layer}"`));
          assert.ok(section.includes(`href="#${layer}"`), id);
        }
        assert.ok(!section.includes('data-recipe='));
      }
    });

    it(`[${lang}] magnifies the original sky, grid and selectable figure`, () => {
      const hero = sectionHtml(page(file), 'hero');
      const lens = hero.match(/<svg\b[^>]*class="lens\b[^>]*>[\s\S]*?<\/svg>/)?.[0] ?? '';
      assert.equal(attr(lens, 'aria-hidden'), 'true');
      const layers = tags(lens, 'use').map((tag) => attr(tag, 'href'));
      for (const id of ['gemini-sky', 'gemini-grid', 'gemini-foreground']) {
        assert.ok(layers.includes(`#${id}`) && hero.includes(`id="${id}"`), id);
      }
    });

    it(`[${lang}] shows one article per recipe and one chart, in the hero, with a pair per recipe`, () => {
      // Catches a second chart for another screen size, a pair outside the hero, or a dropped case.
      const recipes = examples.map(([recipe]) => recipe).sort();
      for (const list of [articles, pairs])
        assert.deepEqual(list.map((t) => attr(t, 'data-recipe')).sort(), recipes);
      const hero = sectionHtml(page(file), 'hero');
      const charts = (hero.match(/<svg\b[\s\S]*?<\/svg>/g) ?? []).filter((svg) =>
        tags(svg, 'g').some((t) => pairs.includes(t)),
      );
      assert.equal(charts.length, 1, 'one chart holds the pairs');
      assert.equal(tags(charts[0], 'g').filter((t) => pairs.includes(t)).length, examples.length);
    });

    it(`[${lang}] gives each recipe a star button and a text button, with the first case pressed`, () => {
      // Catches a case that only one control can select, or a page that opens on another case.
      const buttons = tags(sectionHtml(page(file), 'hero'), 'button').filter(
        (t) => attr(t, 'data-recipe') !== undefined,
      );
      assert.equal(buttons.length, examples.length * 2);
      const options = tags(
        sectionHtml(page(file), 'hero').match(/<div[^>]+role="group"[^>]*>[\s\S]*?<\/div>/)?.[0] ??
          '',
        'button',
      );
      assert.deepEqual(
        options.map((tag) => attr(tag, 'data-recipe')).sort(),
        examples.map(([id]) => id).sort(),
      );
      for (const [recipe] of examples) {
        assert.deepEqual(
          buttons
            .filter((t) => attr(t, 'data-recipe') === recipe)
            .map((t) => attr(t, 'aria-pressed')),
          Array(2).fill(String(recipe === initial)),
          recipe,
        );
      }
    });

    it(`[${lang}] connects the discipline button to one preview without duplicating YAML`, () => {
      const hero = sectionHtml(page(file), 'hero');
      const previews = tags(hero, 'div').filter((t) => attr(t, 'popover') === 'auto');
      assert.equal(previews.length, 1);
      const target = attr(previews[0], 'id');
      assert.ok(
        target &&
          tags(hero, 'button').some(
            (t) => attr(t, 'popovertarget') === target && !attr(t, 'popovertargetaction'),
          ),
      );
      assert.equal(tags(hero, 'pre').length, 0, 'YAML is published once in the matching article');
    });

    it(`[${lang}] writes the hero title and explanation in the page language`, () => {
      // Catches an untranslated hero. The wording itself is free to change.
      const hero = sectionHtml(page(file), 'hero');
      const title = text(hero.match(/<h1\b[\s\S]*?<\/h1>/)?.[0] ?? '');
      const paragraphs = (hero.match(/<p\b[\s\S]*?<\/p>/g) ?? []).map(text);
      assert.equal(tags(page(file), 'h1').length, 1);
      assert.match(title, /Polydeukes/);
      assert.equal(tags(page(file), 'main').length, 1);
      assert.ok(paragraphs.some(Boolean), 'hero has an explanation');
      if (lang === 'ko') {
        assert.match(title, /[가-힣]/);
        assert.ok(paragraphs.some((p) => /[가-힣]/.test(p)));
      } else {
        assert.doesNotMatch([title, ...paragraphs].join(' '), /[가-힣]/);
      }
    });

    it(`[${lang}] links the install section once from the header`, () => {
      // Catches a header with no way to the install section, or with competing ones.
      const links = tags(headerOf(page(file)), 'a').filter((t) => attr(t, 'href') === '#install');
      assert.equal(links.length, 1);
    });

    for (const [recipe, fixture, stars] of examples) {
      it(`[${lang}] connects ${recipe} to its own output, explanation and stars`, () => {
        const { stderr, rows } = expectOf(fixture);
        const byRecipe = (html) => attr(html, 'data-recipe') === recipe;
        const pair = pairs.find(byRecipe);
        const article = articles.find(byRecipe);
        assert.ok(pair && article, `missing ${recipe}`);
        assert.equal(attr(pair, 'data-code') + attr(pair, 'data-record'), stars);
        for (const item of [pair, article]) assert.equal(attr(item, 'data-verdict'), rows[0][0]);

        const greek = [...article.matchAll(/<(?:span|text)\b[^>]*\bgreek\b[^>]*>([^<]+)</g)];
        assert.equal(greek.map((m) => m[1].trim()).join(''), stars);
        const hero = sectionHtml(page(file), 'hero');
        const results = tags(hero, 'div').filter((tag) => attr(tag, 'data-verdict'));
        assert.equal(results.length, 1);
        if (recipe === initial) {
          assert.equal(attr(results[0], 'data-verdict'), rows[0][0]);
          assert.ok(hero.includes(`<code data-case="${recipe}"`));
        } else {
          assert.ok(hero.includes(`<template data-case="${recipe}"`));
        }
        const heading = text(article.match(/<h3\b[\s\S]*?<\/h3>/)?.[0] ?? '');
        assert.ok(heading && heading !== rows[0][0]);
        if (recipe === initial) {
          assert.ok(text(hero).includes(heading));
          assert.ok(recipeLink(hero, recipe));
        }
        assert.ok(recipeLink(article, recipe), 'article links the recipe');

        const shown = text(article);
        assert.ok(shown.includes(rows[0][0]));
        if (lang === 'ko') assert.match(shown, /[가-힣]/);
        assert.ok(stderr.length > 0);
        for (const line of stderr)
          assert.ok(shown.includes(line.replace(/\s+/g, ' ').trim()), line);
      });
    }

    it(`[${lang}] renders host selector tabs in the install section with install and connect commands`, () => {
      // Catches an install section that falls back to a bare brew command without host wiring tabs.
      const install = sectionHtml(page(file), 'install');
      const tabs = tags(install, 'button').filter((t) => attr(t, 'role') === 'tab');
      assert.equal(tabs.length, 3, 'three host tabs');
      const copies = tags(install, 'button')
        .filter((t) => attr(t, 'data-copy') !== undefined)
        .map((t) => decodeCode(attr(t, 'data-copy') ?? ''));
      assert.ok(
        copies.some((c) => c.includes('pdks-claude-code init')),
        'has Claude Code init command',
      );
      assert.ok(
        copies.some((c) => c.includes('pdks-codex init')),
        'has Codex init command',
      );
      assert.ok(
        copies.some((c) => c.includes('pdks covenant check --diff')),
        'has Git diff command',
      );
    });

    it(`[${lang}] renders the three-step witness flow from the real conformance fixture`, () => {
      // Catches a witness flow that drops a step or drifts from the conformance fixture output.
      const casesHtml = sectionHtml(page(file), 'witness');
      const witnessTabs = tags(casesHtml, 'button').filter((t) => attr(t, 'role') === 'tab');
      assert.equal(witnessTabs.length, 3, 'three witness steps');
      const fixture = JSON.parse(
        readFileSync(
          join(root, 'conformance/covenant/witness/opens-discipline-block.json'),
          'utf8',
        ),
      );
      const shown = text(casesHtml);
      assert.ok(
        shown.includes(fixture.tree['polydeukes.config.yaml'].witness.token),
        'shows configured witness token',
      );
      for (const line of fixture.expect.stderr) {
        assert.ok(shown.includes(line), `witness flow lacks stderr: ${line}`);
      }
      assert.ok(shown.includes('witnessed'), 'shows witnessed verdict');

      const blocked = JSON.parse(
        readFileSync(
          join(root, 'conformance/covenant/witness/blocks-discipline-before-witness.json'),
          'utf8',
        ),
      ).expect;
      const stepOne = casesHtml.match(
        /id="witness-panel-blocked"[\s\S]*?(?=id="witness-panel-witness")/,
      )?.[0];
      assert.ok(stepOne, 'has a blocked step panel');
      assert.equal(blocked.stderr.length, 2, 'the discipline line and the witness hint line');
      for (const line of blocked.stderr) {
        assert.ok(text(stepOne).includes(line), `blocked step lacks stderr: ${line}`);
      }
      assert.ok(text(stepOne).includes(`exit ${blocked.exit} `), 'shows the blocked exit status');
    });

    it(`[${lang}] binds every selectable case to its complete copyable discipline`, () => {
      const html = sectionHtml(page(file), 'cases');
      const buttons = tags(html, 'button').filter((t) => attr(t, 'data-recipe'));
      assert.deepEqual(
        buttons.map((t) => attr(t, 'data-recipe')),
        examples.map(([id]) => id),
      );
      for (const [recipe, fixture] of examples) {
        const article = articles.find((t) => attr(t, 'data-recipe') === recipe);
        assert.equal(
          attr(tags(article, 'article')[0], 'aria-hidden'),
          recipe === initial ? undefined : 'true',
        );
        assert.match(article, /<button[^>]+data-copy-yaml/);
        const expected = JSON.parse(readFileSync(join(root, fixture), 'utf8')).tree[
          'polydeukes.config.yaml'
        ].trimEnd();
        assert.doesNotMatch(expected, /\bdeclare:/);
        assert.doesNotMatch(article, /data-copy="/);
        const yaml = article.match(/<figure\b[\s\S]*?<pre\b[^>]*>([\s\S]*?)<\/pre>/)?.[1] ?? '';
        assert.equal(decodeCode(yaml.replace(/<[^>]*>/g, '')), expected);
      }
      assert.ok(tags(html, 'a').some((t) => attr(t, 'href') === `${prefix}/docs/recipes/`));
    });

    it(`[${lang}] gives both selectors the same labels and their own result region`, () => {
      const labels = (section, target) => {
        const html = sectionHtml(page(file), section);
        const group = html.match(/<div[^>]+role="group"[^>]*>[\s\S]*?<\/div>/)?.[0] ?? '';
        const options = (group.match(/<button\b[^>]*>[\s\S]*?<\/button>/g) ?? []).filter(
          (button) => attr(button, 'aria-controls') === target && attr(button, 'data-recipe'),
        );
        assert.ok(html.includes(`id="${target}"`));
        return options.map((button) => [attr(button, 'data-recipe'), text(button)]);
      };
      const hero = labels('hero', 'result');
      assert.equal(hero.length, examples.length);
      assert.deepEqual(labels('cases', 'evidence'), hero);
      assert.ok(hero.every(([, label]) => label.length > 0));
    });

    it(`[${lang}] links installation from the header, hero and closing section`, () => {
      for (const [id, count] of [
        ['hero', 2],
        ['further', 1],
      ]) {
        assert.equal(
          tags(sectionHtml(page(file), id), 'a').filter((a) => attr(a, 'href') === '#install')
            .length,
          count,
        );
      }
      const questions = sectionHtml(page(file), 'choose').match(/<dt\b[^>]*>[\s\S]*?<\/dt>/g) ?? [];
      assert.ok(questions.length);
      for (const q of questions)
        assert.ok(read(lang === 'ko' ? 'ko/index.md' : 'index.md').includes(text(q)));
    });

    it(`[${lang}] shows the first brew install line of the install guide as code`, () => {
      // Catches an install command that drifted from the install guide.
      const command = readFileSync(join(root, 'docs/how-to/install.md'), 'utf8')
        .split('\n')
        .find((l) => l.startsWith('brew install '));
      assert.ok(command, 'the install guide has a brew install line');
      const codes = (
        sectionHtml(page(file), 'install').match(/<code\b[^>]*>[\s\S]*?<\/code>/g) ?? []
      ).map(text);
      assert.ok(codes.includes(command.trim()), `no <code> reads exactly: ${command}`);
    });

    it(`[${lang}] resolves every internal link to a built file`, () => {
      // Catches a landing link to a page the build does not emit.
      const missing = tags(page(file), 'a')
        .map((t) => attr(t, 'href'))
        .filter((h) => h?.startsWith('/') && !h.startsWith('//'))
        .map((h) => h.replace(/[#?].*$/, ''))
        .map((p) => (p.endsWith('/') ? `${p.slice(1)}index.html` : p.slice(1)))
        .filter((p) => !existsSync(join(dist, p)));
      assert.deepEqual(missing, []);
    });
  }

  describe('logo', () => {
    const paths = (svg) => [...svg.matchAll(/<path\b[^>]*\sd="([^"]*)"/g)].map((m) => m[1]);
    const logo = paths(
      readFileSync(join(root, 'packages/documentation/src/assets/logo.svg'), 'utf8'),
    );

    for (const file of ['index.html', 'ko/index.html', 'docs/how-to/install/index.html']) {
      it(`draws the logo paths in the first header of ${file}`, () => {
        // Catches a header still showing an old mark.
        const header = headerOf(page(file));
        assert.ok(logo.length > 0, 'the logo source has paths');
        for (const d of logo) assert.ok(header.includes(d), 'header lacks a logo path');
      });
    }

    it('the favicon consists of exactly the logo paths', () => {
      // Catches a favicon that still draws the old mark or only half of the new one.
      const favicon = paths(
        readFileSync(join(root, 'packages/documentation/public/favicon.svg'), 'utf8'),
      );
      assert.ok(logo.length > 0, 'the logo source has paths');
      assert.deepEqual([...favicon].sort(), [...logo].sort());
    });
  });
});

describe('raw Markdown and llms.txt', () => {
  const docsRoot = fileURLToPath(new URL('../../../docs/', import.meta.url));
  const documents = JSON.parse(readFileSync(join(docsRoot, 'catalog.json'), 'utf8')).documents;
  // `docs/how-to/install` for a page served at /docs/how-to/install/; the home page is `docs`.
  const routeOf = (doc, lang) => {
    const slug = doc[lang].path.replace(/(\.ko)?\.md$/, '').replace(/(^|\/)(README|index)$/, '');
    return `${lang === 'ko' ? 'ko/docs' : 'docs'}${slug ? `/${slug}` : ''}`;
  };
  const pages = documents.flatMap((doc) =>
    ['en', 'ko'].map((lang) => ({ doc, lang, route: routeOf(doc, lang) })),
  );
  for (const prefix of ['', 'ko/']) {
    it(`serves the documented Homebrew command in /${prefix}index.md`, () => {
      const guide = read(`${prefix}docs/how-to/install.md`);
      const command = guide.match(/^brew install .+$/m)?.[0];
      assert.ok(command);
      assert.equal(read(`${prefix}index.md`).match(/^```bash\n(.+)\n```$/m)?.[1], command);
    });
  }

  it('gives agents a working install command and leads each language with setup and comparison', () => {
    const index = read('llms.txt');
    const command = read('docs/how-to/install.md').match(/^brew install .+$/m)?.[0];
    assert.ok(command && index.includes(command));
    for (const prefix of ['', 'ko/']) {
      const links = index.split('\n').filter((line) => line.includes(`(${origin}/${prefix}docs/`));
      assert.ok(links[0].includes('/how-to/install.md)'));
      assert.ok(links[1].includes('/when-to-use-polydeukes.md)'));
    }
  });

  it('the catalog lists documents in both languages', () => {
    // Without this the loops below would define no test and the suite would pass over nothing.
    assert.ok(documents.length > 0);
    assert.ok(documents.every((d) => d.en && d.ko));
  });

  for (const { doc, lang, route } of pages) {
    it(`${doc.id} [${lang}] serves /${route}.md byte-for-byte equal to its source`, () => {
      // Catches a raw copy that was reformatted, truncated, or left out of the build.
      assert.ok(existsSync(join(dist, `${route}.md`)), `dist/${route}.md exists`);
      const built = readFileSync(join(dist, `${route}.md`));
      assert.ok(built.equals(readFileSync(join(docsRoot, doc[lang].path))), 'bytes differ');
    });

    it(`${doc.id} [${lang}] HTML links its own raw Markdown and /llms.txt`, () => {
      // Catches a page that links another page's raw file, or none, so an agent cannot find the source.
      const hrefs = tags(read(`${route}/index.html`), 'a').map((tag) => attr(tag, 'href'));
      for (const target of [`/${route}.md`, '/llms.txt'])
        assert.ok(
          hrefs.some((h) => h === target || h === `${origin}${target}`),
          `no link to ${target}`,
        );
    });
  }

  it('lists each translation exactly once with its title, absolute URL and summary', () => {
    const entries = read('llms.txt')
      .split('\n')
      .filter((line) => line.startsWith('- '));
    const expected = pages.map(
      ({ doc, lang, route }) =>
        `- [${doc[lang].title}](${origin}/${route}.md): ${doc[lang].summary}`,
    );
    assert.deepEqual(entries.sort(), expected.sort());
  });
});

it('gives every documentation page in the sitemap its last commit date', () => {
  // Catches a page whose sitemap URL no longer matches its route, and a shallow deploy checkout,
  // where every page reports the date of the newest commit.
  const entries = [...read('sitemap-0.xml').matchAll(/<url><loc>([^<]+)<\/loc>(.*?)<\/url>/g)];
  const docs = entries.filter(([, url]) => new URL(url).pathname.includes('/docs/'));
  const dates = docs.map(([, url, rest]) => {
    const date = rest.match(/<lastmod>([^<]+)<\/lastmod>/)?.[1];
    assert.ok(date, `${url} has a lastmod`);
    return date;
  });
  assert.ok(new Set(dates).size > 1, 'pages carry their own dates');
});

it('keeps documentation titles whole and unique across languages', () => {
  const catalog = JSON.parse(
    readFileSync(new URL('../../../docs/catalog.json', import.meta.url), 'utf8'),
  );
  const decode = (html) =>
    html
      .replace(/&#39;/g, "'")
      .replace(/&quot;/g, '"')
      .replace(/&amp;/g, '&');
  const titles = globSync('{docs,ko/docs}/**/index.html', { cwd: dist }).map((file) =>
    decode(read(file).match(/<title>([^<]*)<\/title>/)?.[1] ?? ''),
  );
  assert.deepEqual(
    titles.filter((title, i) => titles.indexOf(title) !== i),
    [],
  );
  for (const doc of catalog.documents) {
    const { title } = doc.en;
    assert.ok(
      titles.some((t) => t.startsWith(title)),
      `a page is titled "${title}"`,
    );
  }
});

it('renders strong emphasis in both languages without leaking Markdown delimiters', () => {
  const leaks = [];
  for (const file of globSync('**/index.html', { cwd: dist })) {
    const prose = read(file)
      .replace(/<(pre|code|script|style|svg|textarea)\b[^>]*>[\s\S]*?<\/\1>/g, '')
      .replace(/<(?:[^>"]|"[^"]*")*>/g, '');
    if (prose.includes('**')) leaks.push(file);
  }
  assert.deepEqual(leaks, []);
});
