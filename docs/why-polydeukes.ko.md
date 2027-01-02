# 왜 Polydeukes인가?

[English](./why-polydeukes.md) · **한국어**

`CLAUDE.md`나 `AGENTS.md`에 “다른 패키지의 공개 함수만 쓰세요”라고 적어도 AI 에이전트는 내부 함수를
직접 가져올 수 있습니다. 지시를 적어 두는 것만으로는 에이전트가 파일을 고칠 때 그 지시를 지켰는지
확인할 수 없습니다. Polydeukes는 개발자가 매번 편집을 지켜보지 않아도 파일을 쓰기 전에 변경 내용을
검사해 경고하거나 편집을 막습니다.

<a id="함께-지키는-약속"></a>
## 같은 실수를 리뷰 때마다 지적하지 않으려면

주문 화면에서 `@acme/orders/internal/query`를 직접 가져와도 지금은 테스트가 통과할 수 있습니다.
그런데 주문 패키지에서 내부 파일을 옮기면 화면 코드까지 고쳐야 합니다. 그래서 팀은
`@acme/orders`에서 공개한 함수만 쓰기로 했습니다.

이런 작업 방식을 Polydeukes에서는 **규율**이라고 합니다. 그중 도구가 확인할 수 있도록 구체적으로
적은 조건을 **약속**이라고 합니다. 예를 들어
[패키지 내부 경로를 가져오는 코드를 추가하면 편집을 막도록 설정](./recipes/packages-meet-at-the-entry-point.ko.md)할
수 있습니다. 이제 리뷰에서는 공개 함수 중 어떤 함수가 이 화면에 적합한지에 집중할 수 있습니다.

<a id="decisions-the-measurements-forced"></a>
## 어디까지 자동으로 검사할까요?

“주석은 꼭 필요할 때만 쓰세요”라는 지시에서 주석이 꼭 필요한지는 코드에 따라 달라집니다.
[이번 편집에서 `//` 주석을 네 줄 이상 연달아 추가했을 때](./recipes/comments-stay-short.ko.md)만
다시 읽어 보라고 알릴 수 있습니다. 기존 주석은 그대로 두고, 복잡한 계산을 설명하는 데 필요한 주석도
남길 수 있습니다.

개발자가 [경고할지 차단할지](./how-to/configure-project.ko.md#choose-advise-or-block) 정하고,
에이전트가 조건을 바꾸지 못하도록 [규율을 잠글 수 있습니다](./how-to/write-disciplines.ko.md).
검사에 필요한 정보가 부족하면
[기록에 `skipped`가 남습니다](./troubleshooting.ko.md#reading-verdict). 이렇게 검사하지 못한 작업을
통과한 작업과 구별할 수 있습니다.

<a id="reading-the-log"></a>
## 경고가 도움이 됐는지 어떻게 알 수 있나요?

[기록](./concepts/judgment.ko.md#terms)에서 경고를 받은 요청과 다음 요청을 비교하면 에이전트가
무엇을 바꿨는지 알 수 있습니다. 같은 경고가 반복되면 정상적인 수정에도 경고가 뜨는지 살펴보세요.

이 프로젝트에서 v0.5.0으로 기록한 경고 735건 중 73건(9.9%)은 같은 세션에서 같은 대상에 대한 후속
요청이 통과했습니다. 이 수치만으로는 경고 덕분에 실수를 고친 비율을 알 수 없습니다.

<a id="local-memory-and-further-reading"></a>
[언제 Polydeukes를 쓰는가?](./when-to-use-polydeukes.ko.md) · [이름에 담긴 이야기](./story.ko.md)
