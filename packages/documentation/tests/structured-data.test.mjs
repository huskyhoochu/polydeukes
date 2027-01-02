import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';

const dist = fileURLToPath(new URL('../dist/', import.meta.url));
const origin = 'https://polydeukes.dev';

const read = (rel) => readFileSync(join(dist, rel), 'utf8');

/** Extract the first JSON-LD @graph from the page, or null if none. */
const ldGraph = (html) => {
  const matches = html.match(/<script type="application\/ld\+json"[^>]*>([\s\S]*?)<\/script>/g);
  if (!matches) return null;
  for (const tag of matches) {
    const inner = tag.replace(/^<script[^>]*>/, '').replace(/<\/script>$/, '');
    const parsed = JSON.parse(inner);
    if (parsed['@graph']) return parsed['@graph'];
  }
  return null;
};

/** Convert a fully-qualified page URL to its dist-relative file path. */
const urlToFile = (href) => {
  const path = new URL(href).pathname;
  return path.endsWith('/') ? `${path.slice(1)}index.html` : path.slice(1);
};

describe('docs structured data', () => {
  for (const [file, url, expectedLang, expectedCrumbs] of [
    [
      'docs/how-to/install/index.html',
      `${origin}/docs/how-to/install/`,
      'en',
      [
        { position: 1, item: `${origin}/` },
        { position: 2, item: `${origin}/docs/` },
        { position: 3, item: `${origin}/docs/how-to/install/` },
      ],
    ],
    [
      'ko/docs/how-to/install/index.html',
      `${origin}/ko/docs/how-to/install/`,
      'ko',
      [
        { position: 1, item: `${origin}/ko/` },
        { position: 2, item: `${origin}/ko/docs/` },
        { position: 3, item: `${origin}/ko/docs/how-to/install/` },
      ],
    ],
    [
      'docs/index.html',
      `${origin}/docs/`,
      'en',
      [
        { position: 1, item: `${origin}/` },
        { position: 2, item: `${origin}/docs/` },
      ],
    ],
  ]) {
    it(`${file} has BreadcrumbList with real ancestors and TechArticle`, () => {
      // Catches a docs page that omits structured data, or one with a breadcrumb pointing at a missing page.
      const html = read(file);
      const graph = ldGraph(html);
      assert.ok(graph, `${file} has a JSON-LD @graph`);

      const breadcrumb = graph.find((n) => n['@type'] === 'BreadcrumbList');
      assert.ok(breadcrumb, 'graph has BreadcrumbList');
      const items = breadcrumb.itemListElement;
      assert.equal(items.length, expectedCrumbs.length);
      for (const { position, item } of expectedCrumbs) {
        const found = items.find((i) => i.position === position);
        assert.ok(found, `breadcrumb position ${position} exists`);
        assert.equal(found.item, item);
        assert.ok(existsSync(join(dist, urlToFile(item))), `breadcrumb target exists: ${item}`);
      }

      const article = graph.find((n) => n['@type'] === 'TechArticle');
      assert.ok(article, 'graph has TechArticle');
      assert.ok(article.headline, 'TechArticle has a headline');
      assert.equal(article.inLanguage, expectedLang);
      assert.equal(article.url, url);
    });
  }

  it('landing page does not have TechArticle or BreadcrumbList', () => {
    // The landing page has its own SoftwareSourceCode JSON-LD; docs structured data must not appear there.
    const graph = ldGraph(read('index.html'));
    assert.ok(graph, 'landing has a JSON-LD @graph');
    assert.ok(!graph.some((n) => n['@type'] === 'TechArticle'), 'no TechArticle on landing');
    assert.ok(!graph.some((n) => n['@type'] === 'BreadcrumbList'), 'no BreadcrumbList on landing');
  });
});
