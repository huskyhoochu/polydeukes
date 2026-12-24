import type { APIRoute } from 'astro';
import { renderLandingMarkdown } from '../index.md';

export const GET: APIRoute = ({ site }) =>
  new Response(renderLandingMarkdown('ko', site as URL), {
    headers: { 'Content-Type': 'text/markdown; charset=utf-8' },
  });
