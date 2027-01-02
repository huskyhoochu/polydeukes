# pdks

[English](./polydeukes.md) · **한국어**

<a id="polydeukes-entry-points"></a>
## 실행 파일

Rust `pdks`는 약속(covenant) 판정기입니다. Homebrew·crates.io·npm·PyPI는 같은 실행 파일을
배포합니다. npm의 패키지 이름은 `polydeukes`이며 소비자는 `pdks` 명령을 실행합니다.
[설치 안내](../../how-to/install.ko.md)를 참고하세요.

<a id="polydeukes-bin"></a>
## 명령

| 명령                              | 용도                         |
| --------------------------------- | ---------------------------- |
| `pdks init`                       | 프로젝트 설정 초기화         |
| `pdks explain`                    | 조립된 규율 확인             |
| `pdks compile`                    | 컴파일한 설정 저장           |
| `pdks covenant check`             | 표준 입력으로 IR 판정        |
| `pdks covenant check --diff`      | 표준 입력으로 통합 diff 판정 |
| `pdks covenant validate --staged` | 스테이징한 설정 검증         |
| `pdks covenant compare`           | Git에서 규율 변경 비교       |
| `pdks covenant test`              | 사례로 규율 하나 검증        |
| `pdks gain`                       | 텔레메트리 요약              |
| `pdks docs`                       | 내장 문서 조회               |
| `pdks --version`                  | 실행 파일 버전 확인          |

각 명령의 [참조](../../README.ko.md#reference-cli)에서 인자·종료 코드를 확인합니다.

<a id="surface-from-input-mode"></a>
## 입력과 표면

IR 입력은 세션에서 관측한 호출과 이력을 전달합니다. `--diff` 입력은 변경 집합을 전달합니다.
`disciplines`에 등록한 각 규율이 어느 입력에서 작동하는지는 필요한 근거에 따라 결정됩니다.
[판정 시점과 관측 범위](../../concepts/judgment.ko.md#surfaces)를 확인하세요.

<a id="extensions"></a>
## 확장 실행

`pdks <name> [args...]`는 PATH에서 `pdks-<name>`을 찾아 인자를 전달하고 표준 입출력·오류를
상속합니다. 이름은 ASCII 문자·숫자·밑줄·하이픈으로 구성하며 하이픈으로 시작하지 않습니다. 내장
명령은 확장으로 대체하지 않습니다. `pdks memory search ...`, `pdks claude-code init`,
`pdks codex init`을 사용할 수 있습니다. 확장이 없으면 설치 안내와 오류를 반환합니다.

<a id="covenant-module"></a>
## 판정과 관측 범위

판정은 선언과 제공된 증거를 비교합니다. 파일 경로 보호, 셸의 보호 경로 언급, 대화 기록 보호는
세션에서 차단할 수 있습니다. 셸의 읽기 전용 명령이라도 보호 경로를 언급하면 차단될 수 있습니다. 내용
증거를 제공하지 못한 셸 쓰기는 내용 규율에서 no-observation으로 건너뜁니다. 완료된 변경은 diff로
다시 검사하세요.

<a id="ownership"></a>
## 조립과 기록

명령의 조립 단계는 설정과 선언이 이름 붙인 파일을 읽고 판정기에 증거를 공급합니다. 텔레메트리는
`.polydeukes/roi.log`에 기록합니다. 조립 오류, 위반, 건너뛴 관측은 서로 다릅니다.
[문제 해결](../../troubleshooting.ko.md#reading-verdict)에서 결과를 해석하세요.

<a id="schema-export"></a>
## 스키마와 프로그램 연동

저장소의 `schema/`에 설정·선언·입력 IR·기억 검색 스키마가 있습니다. TypeScript·Rust·Python SDK는
프로세스 호출과 결과 처리를 제공합니다.
[입력
계약](./core.ko.md)에서
시작하세요.
