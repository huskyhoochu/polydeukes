import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { describe, it } from 'node:test';
import { fileURLToPath } from 'node:url';
import { onRequest } from '../functions/_middleware.js';

const origin = 'https://polydeukes.dev';

function makeContext({ pathname, accept, assetExists = true, method = 'GET' } = {}) {
  const url = new URL(pathname, origin);
  const request = new Request(url.href, {
    method,
    headers: accept ? { accept } : {},
  });
  const env = {
    ASSETS: {
      fetch: async () =>
        new Response('# markdown', {
          status: assetExists ? 200 : 404,
          headers: { 'Content-Type': 'text/markdown; charset=utf-8' },
        }),
    },
  };
  const next = async () =>
    new Response(method === 'HEAD' ? null : '<html></html>', {
      status: assetExists ? 200 : 404,
      headers: { 'Content-Type': 'text/html' },
    });
  return { request, env, next };
}

function canonicalFrom(headers) {
  const link = headers.get('link') ?? '';
  for (const part of link.split(',').map((s) => s.trim())) {
    if (part.includes('rel="canonical"')) return part.match(/<([^>]+)>/)?.[1] ?? null;
  }
  return null;
}

describe('fix 6: canonical Link header for negotiated Markdown', () => {
  it('English doc page carries absolute canonical for its HTML URL', async () => {
    const res = await onRequest(
      makeContext({ pathname: '/docs/how-to/install', accept: 'text/markdown' }),
    );
    assert.equal(res.status, 200);
    assert.equal(canonicalFrom(res.headers), `${origin}/docs/how-to/install/`);
  });

  it('Korean doc page carries absolute canonical for its HTML URL', async () => {
    const res = await onRequest(
      makeContext({ pathname: '/ko/docs/how-to/install', accept: 'text/markdown' }),
    );
    assert.equal(canonicalFrom(res.headers), `${origin}/ko/docs/how-to/install/`);
  });

  it('English root carries canonical for /', async () => {
    const res = await onRequest(makeContext({ pathname: '/', accept: 'text/markdown' }));
    assert.equal(canonicalFrom(res.headers), `${origin}/`);
  });

  it('Korean root carries canonical for /ko/', async () => {
    const res = await onRequest(makeContext({ pathname: '/ko', accept: 'text/markdown' }));
    assert.equal(canonicalFrom(res.headers), `${origin}/ko/`);
  });

  it('docs index carries canonical for /docs/', async () => {
    const res = await onRequest(makeContext({ pathname: '/docs', accept: 'text/markdown' }));
    assert.equal(canonicalFrom(res.headers), `${origin}/docs/`);
  });

  it('Korean docs index carries canonical for /ko/docs/', async () => {
    const res = await onRequest(makeContext({ pathname: '/ko/docs', accept: 'text/markdown' }));
    assert.equal(canonicalFrom(res.headers), `${origin}/ko/docs/`);
  });

  it('Link header preserves describedby and sitemap entries', async () => {
    const res = await onRequest(
      makeContext({ pathname: '/docs/how-to/install', accept: 'text/markdown' }),
    );
    const link = res.headers.get('link') ?? '';
    assert.ok(link.includes('rel="describedby"'), 'has describedby');
    assert.ok(link.includes('rel="sitemap"'), 'has sitemap');
  });

  it('HEAD request carries canonical Link header', async () => {
    const res = await onRequest(
      makeContext({ pathname: '/docs/how-to/install', accept: 'text/markdown', method: 'HEAD' }),
    );
    assert.equal(canonicalFrom(res.headers), `${origin}/docs/how-to/install/`);
  });
});

describe('fix 6: canonical Link header for direct .md requests', () => {
  it('English .md path carries absolute canonical', async () => {
    const res = await onRequest(makeContext({ pathname: '/docs/how-to/install.md' }));
    assert.equal(canonicalFrom(res.headers), `${origin}/docs/how-to/install/`);
  });

  it('Korean .md path carries absolute canonical', async () => {
    const res = await onRequest(makeContext({ pathname: '/ko/docs/how-to/install.md' }));
    assert.equal(canonicalFrom(res.headers), `${origin}/ko/docs/how-to/install/`);
  });

  it('/index.md carries canonical for root', async () => {
    const res = await onRequest(makeContext({ pathname: '/index.md' }));
    assert.equal(canonicalFrom(res.headers), `${origin}/`);
  });

  it('/ko/index.md carries canonical for /ko/', async () => {
    const res = await onRequest(makeContext({ pathname: '/ko/index.md' }));
    assert.equal(canonicalFrom(res.headers), `${origin}/ko/`);
  });

  it('/docs.md carries canonical for /docs/', async () => {
    const res = await onRequest(makeContext({ pathname: '/docs.md' }));
    assert.equal(canonicalFrom(res.headers), `${origin}/docs/`);
  });

  it('/ko/docs.md carries canonical for /ko/docs/', async () => {
    const res = await onRequest(makeContext({ pathname: '/ko/docs.md' }));
    assert.equal(canonicalFrom(res.headers), `${origin}/ko/docs/`);
  });

  it('does not add canonical when the .md asset is not found', async () => {
    const res = await onRequest(makeContext({ pathname: '/docs/missing.md', assetExists: false }));
    assert.equal(canonicalFrom(res.headers), null);
  });

  it('does not add canonical to a plain HTML page pass-through', async () => {
    const res = await onRequest(makeContext({ pathname: '/docs/how-to/install' }));
    assert.equal(canonicalFrom(res.headers), null);
  });
});

describe('fix 7: _routes.json excludes known static assets', () => {
  const routes = JSON.parse(
    readFileSync(fileURLToPath(new URL('../public/_routes.json', import.meta.url)), 'utf8'),
  );

  it('has version 1 and includes all routes', () => {
    assert.equal(routes.version, 1);
    assert.deepEqual(routes.include, ['/*']);
  });

  it('excludes /_astro/* compiled assets', () => {
    assert.ok(routes.exclude.includes('/_astro/*'));
  });

  it('excludes /pagefind/* search index', () => {
    assert.ok(routes.exclude.includes('/pagefind/*'));
  });

  it('keeps .md paths in scope (not excluded)', () => {
    assert.ok(!routes.exclude.some((p) => p.endsWith('.md') || p.includes('*.md')));
  });
});
