# 패럴랙스 파일을 편집하기 전에 GSAP 문서 조회하기

[English](./gsap-docs-before-parallax.md) · **한국어**

[← 레시피 카탈로그](./index.ko.md)

같은 세션에서 GSAP 문서 조회 명령이 성공해야 src/Parallax.ts를 편집할 수 있습니다.

프로젝트의 `polydeukes.config.yaml`에 다음 항목을 추가하세요. 이 예시는 차단을 켭니다.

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
## 에이전트에게 설정 맡기기

```text
기존 항목을 유지하면서 아래 규율을 추가하세요. 같은 ID가 있으면 먼저 차이를 알려 주세요.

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
## 직접 확인하기

이전 명령의 성공 여부를 제공하는 세션에서 문서 조회 없이 `src/Parallax.ts`를 편집해 보세요. 다음
진단과 함께 편집을 차단합니다.

```text
discipline 'gsap-docs-before-parallax' broken on src/Parallax.ts: Look up the GSAP docs before editing Parallax.ts.
```

[Context7 CLI](https://context7.com/docs/clients/cli)로 다음 명령을 실행하고 성공 후 다시
편집하세요.

```sh
ctx7 docs /greensock/gsap "ScrollTrigger pin"
```

실패한 명령이나 다른 라이브러리 조회는 인정하지 않습니다.

<a id="change-it"></a>
## 적용 범위 바꾸기

`files`에 대상 파일의 경로 패턴을, `command`에 조회 명령의 패턴을 지정하세요.

<a id="limits"></a>
## 한계

이 규율은 지정한 파일의 모든 편집에 적용합니다. 명령 문자열과 성공 기록을 확인하며, 문서 내용을
이해했는지까지 판정하지는 않습니다. 세션 이력이 없으면 `skipped`로 기록합니다. 패키지마다 새
import와 조회를 대조하려면 [패키지별 조회 확인](./new-imports-follow-a-docs-lookup.ko.md)을
참고하세요.

[← 레시피 카탈로그](./index.ko.md)
