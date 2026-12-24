/**
 * Cloudflare Pages middleware for agent-friendly Markdown delivery:
 *
 * 1. Redirects broken repository-relative Markdown links (e.g. `/docs/how-to/install.ko.md`
 *    or `/docs/README.ko.md`) to their live `.md` URLs while keeping raw `.md` files
 *    byte-for-byte identical to `docs/`.
 * 2. Serves prebuilt Markdown variants when a client negotiates `Accept: text/markdown`.
 */

function redirectBrokenMarkdownPath(pathname) {
  if (!pathname.endsWith('.md')) return null;

  // Language-switch links to README.ko.md / README.md
  if (/^\/docs\/README\.ko\.md$/.test(pathname) || /^\/README\.ko\.md$/.test(pathname)) {
    return '/ko/docs.md';
  }
  if (/^\/ko\/(?:docs\/)?README\.md$/.test(pathname) || /^\/docs\/README\.md$/.test(pathname)) {
    return '/docs.md';
  }

  // index.ko.md / index.md links (e.g. /docs/recipes/index.ko.md or /docs/index.ko.md)
  if (pathname === '/docs/index.ko.md' || pathname === '/docs/recipes/index.ko.md') {
    return '/ko/docs/recipes.md';
  }
  if (pathname === '/ko/docs/index.md' || pathname === '/ko/docs/recipes/index.md') {
    return '/docs/recipes.md';
  }
  if (pathname === '/docs/recipes/index.md') {
    return '/docs/recipes.md';
  }
  if (pathname === '/ko/docs/recipes/index.ko.md') {
    return '/ko/docs/recipes.md';
  }

  // /docs/<path>.ko.md -> /ko/docs/<path>.md
  const enToKo = pathname.match(/^\/docs\/(.+)\.ko\.md$/);
  if (enToKo) {
    return `/ko/docs/${enToKo[1]}.md`;
  }

  // /ko/docs/<path>.ko.md -> /ko/docs/<path>.md (self-relative Korean links inside docs.md)
  const koDup = pathname.match(/^\/ko\/docs\/(.+)\.ko\.md$/);
  if (koDup) {
    return `/ko/docs/${koDup[1]}.md`;
  }

  // /ko/<subpath>.md without /docs/ prefix (relative links resolved from /ko/docs.md)
  const koNoDocs = pathname.match(/^\/ko\/(?!docs(?:\/|\.md$)|index\.md$)(.+?)(?:\.ko)?\.md$/);
  if (koNoDocs) {
    return `/ko/docs/${koNoDocs[1]}.md`;
  }

  return null;
}

function markdownPathFor(pathname) {
  const clean = pathname.replace(/\/index\.html$/, '').replace(/\/+$/, '') || '/';
  if (clean === '/') return '/index.md';
  if (clean === '/ko') return '/ko/index.md';
  if (clean === '/docs' || clean.startsWith('/docs/')) {
    return clean.endsWith('.md') ? clean : `${clean}.md`;
  }
  if (clean === '/ko/docs' || clean.startsWith('/ko/docs/')) {
    return clean.endsWith('.md') ? clean : `${clean}.md`;
  }
  return null;
}

export async function onRequest(context) {
  const { request, env, next } = context;
  if (request.method !== 'GET' && request.method !== 'HEAD') {
    return next();
  }

  const url = new URL(request.url);
  const redirectTarget = redirectBrokenMarkdownPath(url.pathname);
  if (redirectTarget && redirectTarget !== url.pathname) {
    return Response.redirect(new URL(redirectTarget, url.origin).href, 301);
  }

  const accept = request.headers.get('accept') || '';
  if (!accept.toLowerCase().includes('text/markdown')) {
    const response = await next();
    const headers = new Headers(response.headers);
    headers.append('Vary', 'Accept');
    return new Response(response.body, {
      status: response.status,
      statusText: response.statusText,
      headers,
    });
  }

  const mdPath = markdownPathFor(url.pathname);
  if (!mdPath) {
    return next();
  }

  const assetUrl = new URL(mdPath, url.origin);
  const mdResponse = await env.ASSETS.fetch(new Request(assetUrl, { method: request.method }));
  if (!mdResponse.ok) {
    return next();
  }

  const headers = new Headers(mdResponse.headers);
  headers.set('Content-Type', 'text/markdown; charset=utf-8');
  headers.append('Vary', 'Accept');
  headers.set(
    'Link',
    '</llms.txt>; rel="describedby"; type="text/plain", </sitemap-index.xml>; rel="sitemap"; type="application/xml"',
  );

  return new Response(mdResponse.body, {
    status: mdResponse.status,
    statusText: mdResponse.statusText,
    headers,
  });
}
