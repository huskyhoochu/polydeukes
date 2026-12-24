/**
 * Serves prebuilt Markdown variants when a client negotiates `Accept: text/markdown`.
 *
 * All documentation pages are already emitted as raw `.md` files alongside their HTML routes,
 * and `/llms.txt` is a Markdown index of the site, so content negotiation requires no runtime
 * HTML-to-Markdown conversion.
 */

function markdownPathFor(pathname) {
  const clean = pathname.replace(/\/index\.html$/, '').replace(/\/+$/, '') || '/';
  if (clean === '/') return '/llms.txt';
  if (clean === '/ko') return '/ko/docs.md';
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

  const url = new URL(request.url);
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
