# `pdks-antigravity`

**English** · [한국어](./README.ko.md)

The Polydeukes host adapter that connects Antigravity (`agy`) lifecycle hooks in
`.agents/hooks.json` to the `pdks` covenant judge.

## Usage

```sh
pdks-antigravity init
```

`init` runs `pdks init`, adds `.agents/hooks.json` to `protectedPaths`, and registers `PreToolUse`,
`PostToolUse`, `PostInvocation`, and `Stop` hooks under the `polydeukes` key in
`.agents/hooks.json`.
