# `pdks-antigravity`

[English](./README.md) · **한국어**

Antigravity(`agy`)의 `.agents/hooks.json` 라이프사이클 훅을 `pdks` 약속(covenant) 판정기와 연결하는
호스트 어댑터입니다.

## 사용법

```sh
pdks-antigravity init
```

`init`은 `pdks init`을 실행하고 `.agents/hooks.json`을 `protectedPaths`에 추가한 뒤,
`.agents/hooks.json`의 `polydeukes` 키 아래에 `PreToolUse`, `PostToolUse`, `PostInvocation`, `Stop`
훅을 등록합니다.
