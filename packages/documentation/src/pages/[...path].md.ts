import { readFile } from 'node:fs/promises';
import type { APIRoute, GetStaticPaths } from 'astro';
import rawDocs from '../generated/raw-docs.json';

/** Serves each documentation source untouched at `<page route>.md`, so agents read what authors wrote. */
export const getStaticPaths = (() =>
  rawDocs.map((doc) => ({
    params: { path: doc.route },
    props: { file: doc.file },
  }))) satisfies GetStaticPaths;

/** Return the source bytes before Starlight rewrites links and headings. */
export const GET: APIRoute = async ({ props }) =>
  new Response(await readFile(props.file), {
    headers: { 'Content-Type': 'text/markdown; charset=utf-8' },
  });
