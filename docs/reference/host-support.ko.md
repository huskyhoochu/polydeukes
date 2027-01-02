# 호스트 지원

[English](./host-support.md) · **한국어**

어느 호스트가 어떤 증거를 제공하는지는 이 페이지에만 적습니다. 다른 페이지는 여기를 링크합니다.

<a id="capabilities"></a>
## 기능

<table>
<thead>
<tr>
<th>기능</th>
<th>Claude Code</th>
<th>Codex</th>
<th>Antigravity</th>
<th>증거가 없을 때 항목이 기록하는 결과</th>
</tr>
</thead>
<tbody>
<tr>
<td>
<a id="file-edits"></a>
호스트의 파일 도구로 한 편집을 변경 전후 내용으로 판정
</td>
<td>
지원
</td>
<td>
지원: <code>apply_patch</code>로 추가한 파일을 판정함
</td>
<td>
지원: <code>write_file</code>과 <code>edit_file</code>을 변경 전후 내용으로 판정함
</td>
<td>
—
</td>
</tr>
<tr>
<td>
<a id="file-deletions"></a>
파일 삭제를 파일 변경으로 보고
</td>
<td>
제공하지 않음: 호스트에 삭제용 파일 도구가 없으며 삭제는 셸 명령임
</td>
<td>
지원: <code>Delete File</code> 패치를 판정함
</td>
<td>
제공하지 않음: 호스트에 삭제용 파일 도구가 없으며 삭제는 셸 명령임
</td>
<td>
셸 <code>rm &lt;path&gt;</code>는 해당 경로를 범위로 삼는 항목의 행을 남기지 않습니다.
</td>
</tr>
<tr>
<td>
<a id="shell-commands"></a>
셸 명령을 실행하기 전에 명령 텍스트를 판정
</td>
<td>
지원
</td>
<td>
지원
</td>
<td>
지원: <code>run_command</code>의 <code>CommandLine</code>을 실행 전에 판정함
</td>
<td>
—
</td>
</tr>
<tr>
<td>
<a id="earlier-calls"></a>
세션의 이전 도구 호출 제공 (<code>session.toolCalls</code>)
</td>
<td>
지원
</td>
<td>
지원: 셸 호출 세 개를 기록함
</td>
<td>
지원: <code>PostToolUse</code>가 대화별 증거 파일에 호출을 기록함
</td>
<td>
항목에 <code>skipped</code>와 <code>supply-pass</code>를 기록합니다.
</td>
</tr>
<tr>
<td>
<a id="call-success"></a>
각 이전 호출의 성공 여부 제공 (<code>succeeded</code>)
</td>
<td>
지원: 성공한 호출만 세는 항목이 <code>passed</code>를 기록함
</td>
<td>
부분 지원: <code>apply_patch</code>는 <code>tool_response</code>의 <code>Exit code: 0</code>
헤더에서 <code>succeeded: true</code>를 기록함(측정한 실패 패치 네 건 — 검증 실패 둘, 쓰기 실패
둘 — 에는 <code>PostToolUse</code>가 오지 않음). <code>Bash</code>의 <code>tool_response</code>는
종료 코드 없이 명령 출력만 전달하므로, 성공한 <code>cat</code> · <code>true</code>와 실패한
<code>exit 7</code> · <code>false</code> 모두 이 필드 없이 기록됨
</td>
<td>
지원: <code>PostToolUse</code>가 <code>error</code> 필드(파일·서브에이전트 도구 성공 시 빈
문자열)와 <code>run_command</code>의 <code>Command exited with code N.</code> 결과 헤더를 제공함
</td>
<td>
성공한 이전 호출만 세는 항목은 이 필드가 없는 도구에서 해당 호출을 찾지 못하며, 다른 허용 도구가
<code>succeeded: true</code>를 공급하지 않는 한 범위 안의 호출에서 위반합니다.
성공 여부가 기록되지 않은 호출을 성공으로 세면 항목을 충족하는 경우 이유에 <code>an earlier call has no success record from this host; counted as successful, it would satisfy this entry</code>를 덧붙이고 기록 행의 각 객체에 <code>"evidence":"success-unknown"</code>을 붙입니다.
</td>
</tr>
<tr>
<td>
<a id="normalized-actions"></a>
<code>session.toolCalls</code>의 정규화 액션 필드 (<code>action</code>, <code>command</code>,
<code>paths</code>, <code>role</code>)
</td>
<td>
지원 — <code>shell</code>(<code>Bash</code> → <code>command</code>), <code>read</code>(<code>Read</code>
→ <code>paths</code>), <code>edit</code>(<code>Edit</code> · <code>MultiEdit</code> ·
<code>Write</code> · <code>NotebookEdit</code> → <code>paths</code>), <code>spawn</code>(<code>Agent</code>
· <code>Task</code> → <code>role</code>); 알 수 없는 도구와 MCP 도구는 <code>action</code>을 생략함
</td>
<td>
부분 지원 — <code>shell</code>(<code>Bash</code> → <code>command</code>)과 <code>edit</code>(<code>apply_patch</code>
→ <code>paths</code>); 전용 파일 읽기 도구 없음(읽기는 <code>cat</code> 같은 <code>shell</code> 호출로
수행함); <code>spawn</code>은 제공하지 않음(서브에이전트 스폰은 세션 증거에서 측정되지 않음)
</td>
<td>
지원 — <code>shell</code>(<code>run_command</code> → <code>command</code>),
<code>read</code>(<code>read_file</code> → <code>paths</code>), <code>edit</code>(<code>edit_file</code>
· <code>write_file</code> → <code>paths</code>), <code>spawn</code>(<code>invoke_subagent</code> →
<code>role</code>); 알 수 없는 도구는 <code>action</code>을 생략함
</td>
<td>
제공되지 않는 액션을 거르는 항목은 그 액션에 대해 빈 목록을 봅니다. <code>precedent</code>는
<code>shell</code> 같은 다른 경로가 조건을 채우지 않는 한 위반하며(강제 수준에 따라 권고 또는 차단),
<code>scoped-valve</code>는 경계 호출을 찾지 못합니다.
공급되지 않은 액션은 호출이 없는 경우와 구분할 수 없어 이 설명이 붙지 않습니다.
</td>
</tr>
<tr>
<td>
<a id="history-scope"></a>
편집을 판정할 때 사용하는 이전 호출의 주체
</td>
<td>
주 세션에는 주 세션의 호출만 보이며 각 서브에이전트에는 자신의 호출만 보임.
실제 측정: 서브에이전트의 <code>cat</code>은 주 세션의 이력에 없었으며, <code>cat</code>을 실행한
뒤 편집한 서브에이전트는 해당 <code>cat</code>이 포함된 이력으로 판정받았음.
</td>
<td>
주 세션에는 주 세션의 호출만 보이며 각 서브에이전트에는 자신의 호출만 보임.
실제 측정: 주 세션의 편집에는 서브에이전트의 <code>cat</code>이 보이지 않았으며, 서브에이전트
자신의 <code>cat</code>은 자신의 편집을 판정할 때 사용하는 이력에 포함되었음.
</td>
<td>
대화 단위(<code>conversationId</code>): 각 대화가 여러 턴에 걸쳐 자신의 증거 파일을
기록·조회하며, <code>Stop</code>은 턴 종료 시점에 발화하므로 미전달 권고 큐만 정리함.
</td>
<td>
—
</td>
</tr>
<tr>
<td>
<a id="actor"></a>
호출하는 에이전트 (<code>actor.agentType</code>; 주 세션은 <code>{}</code>)
</td>
<td>
지원: 서브에이전트 유형 이름을 권고 행의 증거로 기록함
</td>
<td>
제공하지 않음
</td>
<td>
제공하지 않음
</td>
<td>
<code>forbid.actor</code>는 <code>pass</code>를 적용해 <code>supply-pass</code> 사유로
<code>skipped</code>를 기록합니다. <code>forbid.edit</code>는 <code>empty</code>를 적용해 경로를
계속 검사합니다. 호출 주체 정보가 없으면 <code>allowActor</code> 조건을 충족할 수 없습니다.
</td>
</tr>
<tr>
<td>
<a id="human-evidence"></a>
증인 토큰으로 차단된 호출을 열 수 있는 사람의 메시지
</td>
<td>
지원: 사람이 입력한 메시지가 <code>origin.kind: human</code>으로 기록되었고 재시도한 보호 대상
편집은 <code>witnessed</code>였음; <code>claude -p</code> 메시지는 origin 없이 기록되었으며
그 첫 줄의 토큰으로 증인 밸브가 열리지 않았음
</td>
<td>
제공하지 않음: 대화형 세션에서 메시지 첫 줄에 입력한 토큰으로 증인 밸브가 열리지 않았으며
보호 대상 편집은 <code>blocked</code>로 남았음
</td>
<td>
지원: <code>transcriptPath</code>가 사람의 명시적 발화를 <code>source: "USER_EXPLICIT"</code>,
<code>type: "USER_INPUT"</code>으로 기록하며 증인 토큰으로 차단 호출을 열 수 있음
</td>
<td>
차단된 호출은 차단된 채로 남습니다. 자신의 터미널에서 명령을 실행하세요.
</td>
</tr>
<tr>
<td>
<a id="advise-delivery"></a>
권한 프롬프트를 우회하지 않고 권고(<code>advised</code>) 사유를 모델 컨텍스트에 전달
</td>
<td>
지원: <code>PreToolUse</code>가 <code>permissionDecision</code> 없이 stdout으로
<code>hookSpecificOutput.additionalContext</code>를 출력하며, 기본 권한 검사를 유지한 채 모델이
권고 사유를 인용함
</td>
<td>
제공하지 않음: <code>PreToolUse</code> · <code>PostToolUse</code> 비차단 출력 9종
(<code>additionalContext</code>, <code>systemMessage</code>, <code>permissionDecision: "allow"</code>,
일반 stdout/stderr) 모두 발화했으나 모델에 도달하지 않음
</td>
<td>
지원: <code>PreToolUse</code>가 <code>{}</code>를 반환하고 권고를 큐잉하며,
<code>PostInvocation</code>이 권한 프롬프트를 우회하지 않고 <code>injectSteps</code> 시스템 메시지로
전달함
</td>
<td>
권고는 설정된 <code>telemetry.logPath</code>(기본값 <code>.polydeukes/roi.log</code>)와 훅
stderr에 기록되지만 세션 중 모델 컨텍스트에 전달되지 않습니다.
</td>
</tr>
</tbody>
</table>

<a id="confirmation"></a>
## 각 셀의 확인 근거

실제 세션: 해당 호스트의 실제 세션을 실행하고 어댑터 출력이나 판정기의 기록을 읽었습니다.

적합성 재현 (실제 세션 형상): 해당 호스트 버전의 실제 세션에서 기록한 페이로드로 만든 적합성 사례를
재생해 어댑터 정규화를 검증했으며, 갱신된 어댑터의 실제 세션은 아직 다시 측정하지 않았습니다.

근거 뒤의 숫자는 해당 세션을 실행한 호스트의 버전입니다.

| 기능                               | Claude Code                            | Codex                                  | Antigravity               |
| ---------------------------------- | -------------------------------------- | -------------------------------------- | ------------------------- |
| [파일 편집](#file-edits)           | 실제 세션 · 2.1.321                    | 실제 세션 · 0.167.0                    | 실제 세션 · agy 1.6.2     |
| [파일 삭제](#file-deletions)       | 실제 세션 · 2.1.325                    | 실제 세션 · 0.167.0                    | 도구 스키마 · agy 1.6.2   |
| [셸 명령](#shell-commands)         | 실제 세션 · 2.1.321                    | 실제 세션 · 0.167.0                    | 실제 세션 · agy 1.6.2     |
| [이전 호출](#earlier-calls)        | 실제 세션 · 2.1.321                    | 실제 세션 · 0.167.0                    | 실제 세션 · agy 1.6.2     |
| [호출 성공 여부](#call-success)    | 실제 세션 · 2.1.321                    | 실제 세션 · 0.172.0                    | 실제 세션 · agy 1.6.2     |
| [정규화 액션](#normalized-actions) | 적합성 재현 (실제 세션 형상 · 2.1.325) | 적합성 재현 (실제 세션 형상 · 0.172.0) | 실제 세션 · agy 1.6.2     |
| [이력 범위](#history-scope)        | 실제 세션 · 2.1.325                    | 실제 세션 · 0.167.2                    | 적합성 재현 · agy 1.6.2   |
| [행위자](#actor)                   | 실제 세션 · 2.1.325                    | 실제 세션 · 0.167.2                    | 실제 페이로드 · agy 1.6.2 |
| [사람 증거](#human-evidence)       | 실제 세션 · 2.1.325                    | 실제 세션 · 0.167.2                    | 적합성 재현 · agy 1.6.2   |
| [권고 전달](#advise-delivery)      | 실제 세션 · 2.1.332                    | 실제 세션 · 0.172.0                    | 실제 세션 · agy 1.6.2     |

셀은 해당 호스트의 실제 세션을 다시 측정한 뒤에만 바뀝니다.

[Claude Code 어댑터](./packages/adapter-claude-code.ko.md),
[Codex 어댑터](./packages/adapter-codex.ko.md), [표면 연결 안내](../how-to/connect-surfaces.ko.md)
를 참고하세요.
