# Look up GSAP before editing the parallax file

**English** · [한국어](./gsap-docs-before-parallax.ko.md)

[← Recipe catalog](./index.md)

Require a successful GSAP documentation query in the same session before editing src/Parallax.ts.

Add this entry to `polydeukes.config.yaml`. This example enables blocking.

```yaml title="polydeukes.config.yaml"
disciplines:
  - id: gsap-docs-before-parallax
    enforce: block
    requireBefore:
      files: '^src/Parallax\.ts$'
      require:
        - command: "^ctx7 docs /greensock/gsap "
      message: "Look up the GSAP docs before editing Parallax.ts."
```

<a id="agent-prompt"></a>
## Set it up with your agent

```text
Add this discipline without replacing existing entries. If the ID exists, show the differences first.

disciplines:
  - id: gsap-docs-before-parallax
    enforce: block
    requireBefore:
      files: '^src/Parallax\.ts$'
      require:
        - command: "^ctx7 docs /greensock/gsap "
      message: "Look up the GSAP docs before editing Parallax.ts."
```

<a id="try-it"></a>
## Try it

In a session that reports command success, edit `src/Parallax.ts` before the lookup. The edit is
blocked with this diagnostic.

```text
discipline 'gsap-docs-before-parallax' broken on src/Parallax.ts: Look up the GSAP docs before editing Parallax.ts.
```

Run this [Context7 CLI](https://context7.com/docs/clients/cli) command. Once it succeeds, retry the
edit.

```sh
ctx7 docs /greensock/gsap "ScrollTrigger pin"
```

A failed query or a query for a different library does not qualify.

<a id="change-it"></a>
## Change it

Set `files` to the target path pattern and `command` to the lookup command pattern.

<a id="limits"></a>
## Limits

This applies to every edit of the named file. It checks the command text and success status. It
cannot tell whether the agent understood the result. Missing session history yields `skipped`. To
match each new import to its own query, see
[per-package lookups](./new-imports-follow-a-docs-lookup.md).

[← Recipe catalog](./index.md)
