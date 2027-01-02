import { createHighlighterCore } from 'shiki/core';
import { createJavaScriptRegexEngine } from 'shiki/engine/javascript';
import json from 'shiki/langs/json.mjs';
import shell from 'shiki/langs/shellscript.mjs';
import typescript from 'shiki/langs/typescript.mjs';
import yaml from 'shiki/langs/yaml.mjs';
import dark from 'shiki/themes/github-dark.mjs';
import light from 'shiki/themes/github-light.mjs';

// Judge diagnostics and witness transcripts mix prose, file paths and terminal prompts.
const transcript = {
  name: 'pdks',
  scopeName: 'text.pdks',
  repository: {},
  patterns: [
    {
      match: '^discipline|^# exit|^[$>]|— why:|\\b(blocked|witnessed|advised)\\b',
      name: 'keyword',
    },
    { match: "'[^']+'|\\x60[^\\x60]+\\x60", name: 'string' },
    { match: '[^\\s:]+/[^\\s:]+|polydeukes\\.config\\.yaml', name: 'entity.name.function' },
    { match: '\\b[0-9]+\\b', name: 'constant.numeric' },
    { match: '^\\s*//.*', name: 'comment' },
  ],
};

const highlighter = await createHighlighterCore({
  langs: [yaml, typescript, json, shell, transcript],
  themes: [light, dark],
  engine: createJavaScriptRegexEngine(),
});

/** Render escaped inline tokens at build time, preserving literal newlines for copying. */
export function highlight(
  code: string,
  lang: 'yaml' | 'typescript' | 'json' | 'shellscript' | 'pdks',
) {
  return highlighter
    .codeToHtml(code, {
      lang,
      structure: 'inline',
      themes: { light: 'github-light', dark: 'github-dark' },
      defaultColor: false,
      colorReplacements: {
        'github-dark': { '#6a737d': '#a5b1bf' },
        'github-light': { '#6a737d': '#526070' },
      },
    })
    .replaceAll('<br>', '\n');
}
