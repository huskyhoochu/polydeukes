# Host support

**English** · [한국어](./host-support.ko.md)

This is the only page that says which host supplies which evidence. Other pages link here.

<a id="capabilities"></a>
## Capabilities

<table>
<thead>
<tr>
<th>Capability</th>
<th>Claude Code</th>
<th>Codex</th>
<th>Antigravity</th>
<th>What an entry records without it</th>
</tr>
</thead>
<tbody>
<tr>
<td>
<a id="file-edits"></a>
An edit made with the host's file tools is judged with its before and after content
</td>
<td>
Supported
</td>
<td>
Supported: a file added with <code>apply_patch</code> was judged
</td>
<td>
Supported: <code>write_file</code> and <code>edit_file</code> are judged with before/after content
</td>
<td>
—
</td>
</tr>
<tr>
<td>
<a id="file-deletions"></a>
A file deletion is reported as a file change
</td>
<td>
Not supplied: the host has no file tool that deletes; a deletion is a shell command
</td>
<td>
Supported: a <code>Delete File</code> patch was judged
</td>
<td>
Not supplied: the host has no file tool that deletes; a deletion is a shell command
</td>
<td>
A shell <code>rm &lt;path&gt;</code> leaves no row for an entry scoped to that path.
</td>
</tr>
<tr>
<td>
<a id="shell-commands"></a>
The text of a shell command is judged before it runs
</td>
<td>
Supported
</td>
<td>
Supported
</td>
<td>
Supported: <code>run_command</code> <code>CommandLine</code> is judged before execution
</td>
<td>
—
</td>
</tr>
<tr>
<td>
<a id="earlier-calls"></a>
Earlier tool calls of the session are supplied (<code>session.toolCalls</code>)
</td>
<td>
Supported
</td>
<td>
Supported: three shell calls were recorded
</td>
<td>
Supported: <code>PostToolUse</code> records calls in per-conversation evidence
</td>
<td>
The entry is recorded <code>skipped</code> with <code>supply-pass</code>.
</td>
</tr>
<tr>
<td>
<a id="call-success"></a>
Each earlier call carries whether it succeeded (<code>succeeded</code>)
</td>
<td>
Supported: entries that count only successful calls record <code>passed</code>
</td>
<td>
Partial: <code>apply_patch</code> records <code>succeeded: true</code> from its
<code>Exit code: 0</code> <code>tool_response</code> (the four failed patches measured — two
validation, two write — emitted no <code>PostToolUse</code>); <code>Bash</code>
<code>tool_response</code> carries only command output with no exit status, so successful
<code>cat</code>/<code>true</code> and failing <code>exit 7</code>/<code>false</code> are recorded
without the field
</td>
<td>
Supported: <code>PostToolUse</code> supplies <code>error</code> (empty on success for file and
subagent tools) and <code>run_command</code> supplies the <code>Command exited with code N.</code>
result header
</td>
<td>
An entry that counts only successful earlier calls finds none for tools without the field and breaks
on in-scope calls unless another eligible tool supplies <code>succeeded: true</code>.
When counting the call without a success record as successful would satisfy it, the reason adds <code>an earlier call has no success record from this host; counted as successful, it would satisfy this entry</code> and each object in the row carries <code>"evidence":"success-unknown"</code>.
</td>
</tr>
<tr>
<td>
<a id="normalized-actions"></a>
Normalized action fields (<code>action</code>, <code>command</code>, <code>paths</code>,
<code>role</code>) on <code>session.toolCalls</code>
</td>
<td>
Supported — <code>shell</code> (<code>Bash</code> → <code>command</code>), <code>read</code>
(<code>Read</code> → <code>paths</code>), <code>edit</code> (<code>Edit</code> ·
<code>MultiEdit</code> · <code>Write</code> · <code>NotebookEdit</code> → <code>paths</code>),
<code>spawn</code> (<code>Agent</code> · <code>Task</code> → <code>role</code>); unknown and MCP
tools omit <code>action</code>
</td>
<td>
Partial — <code>shell</code> (<code>Bash</code> → <code>command</code>) and <code>edit</code>
(<code>apply_patch</code> → <code>paths</code>); no dedicated file-read tool (reads run through
<code>shell</code>, such as <code>cat</code>); <code>spawn</code> is not supplied (subagent spawns
have not been measured in session evidence)
</td>
<td>
Supported — <code>shell</code> (<code>run_command</code> → <code>command</code>),
<code>read</code> (<code>read_file</code> → <code>paths</code>), <code>edit</code>
(<code>edit_file</code> · <code>write_file</code> → <code>paths</code>), <code>spawn</code>
(<code>invoke_subagent</code> → <code>role</code>); unknown tools omit <code>action</code>
</td>
<td>
An entry filtering an unsupplied action sees an empty list for that action: <code>precedent</code>
breaks (advising or blocking depending on <code>enforce</code>) unless another path such as
<code>shell</code> satisfies it, and <code>scoped-valve</code> finds no boundary calls.
An unsupplied action gets no such note because it is indistinguishable from a missing call.
</td>
</tr>
<tr>
<td>
<a id="history-scope"></a>
Whose earlier calls an edit is judged against
</td>
<td>
The main session sees the main session's calls and each subagent sees only its own.
Measured: a subagent's <code>cat</code> was absent from the main session's history; a subagent
that ran <code>cat</code> and then edited was judged with that <code>cat</code> in its history.
</td>
<td>
The main session sees the main session's calls and each subagent sees only its own.
Measured: the main session's edit did not see the subagent's <code>cat</code>; a subagent's own
<code>cat</code> was in the history of its own edit.
</td>
<td>
Per conversation (<code>conversationId</code>): each conversation records and reads its own
evidence file across turns; <code>Stop</code> clears only pending advisories because it fires at
turn end rather than conversation deletion.
</td>
<td>
—
</td>
</tr>
<tr>
<td>
<a id="actor"></a>
Which agent makes the call (<code>actor.agentType</code>; <code>{}</code> for the main session)
</td>
<td>
Supported: a subagent's type name was recorded as the witness of an advised row
</td>
<td>
Not supplied
</td>
<td>
Not supplied
</td>
<td>
<code>forbid.actor</code> uses <code>pass</code> and records <code>skipped</code> with
<code>supply-pass</code>. <code>forbid.edit</code> uses <code>empty</code> and still checks the
path. A missing actor cannot match <code>allowActor</code>.
</td>
</tr>
<tr>
<td>
<a id="human-evidence"></a>
Human messages that can open a blocked call with the witness token
</td>
<td>
Supported: a message the person typed was recorded with <code>origin.kind: human</code> and the
retried protected edit was <code>witnessed</code>; a <code>claude -p</code> message was recorded
without an origin, and the token on its first line did not open the valve
</td>
<td>
Not supplied: the token typed as the first line of a message in an interactive session did not
open the valve; the protected edit stayed <code>blocked</code>
</td>
<td>
Supported: <code>transcriptPath</code> records explicit human turns as
<code>source: "USER_EXPLICIT"</code>, <code>type: "USER_INPUT"</code>; witness token opens a
blocked call
</td>
<td>
A blocked call stays blocked; run the command from your own terminal.
</td>
</tr>
<tr>
<td>
<a id="advise-delivery"></a>
An <code>advised</code> verdict's reason reaches the model's context without bypassing permission prompts
</td>
<td>
Supported: <code>PreToolUse</code> emits <code>hookSpecificOutput.additionalContext</code> on
stdout without <code>permissionDecision</code>; the model quoted the advisory token while default
permission checks stayed intact
</td>
<td>
Not supplied: nine non-blocking <code>PreToolUse</code> and <code>PostToolUse</code> output
shapes (<code>additionalContext</code>, <code>systemMessage</code>, <code>permissionDecision: "allow"</code>,
plain stdout/stderr) all fired without reaching the model
</td>
<td>
Supported: <code>PreToolUse</code> returns <code>{}</code> and queues the advisory;
<code>PostInvocation</code> relays it via <code>injectSteps</code> system message without
bypassing permission prompts
</td>
<td>
The advisory is recorded in the configured <code>telemetry.logPath</code> (default
<code>.polydeukes/roi.log</code>) and hook stderr, but is not delivered to the model during the
session.
</td>
</tr>
</tbody>
</table>

<a id="confirmation"></a>
## How each cell was confirmed

Live session: a real session of that host was run and the adapter's output or the judge's records
were read.

Fixture replay (live shapes): adapter normalization was verified by replaying conformance fixtures
built from payloads recorded in a live session of that host version; a live session of the updated
adapter has not yet been re-measured.

The number after the basis is the host version that session ran.

| Capability                                | Claude Code                            | Codex                                  | Antigravity                |
| ----------------------------------------- | -------------------------------------- | -------------------------------------- | -------------------------- |
| [file edits](#file-edits)                 | live session · 2.1.321                 | live session · 0.167.0                 | live session · agy 1.6.2   |
| [file deletions](#file-deletions)         | live session · 2.1.325                 | live session · 0.167.0                 | tool schema · agy 1.6.2    |
| [shell commands](#shell-commands)         | live session · 2.1.321                 | live session · 0.167.0                 | live session · agy 1.6.2   |
| [earlier calls](#earlier-calls)           | live session · 2.1.321                 | live session · 0.167.0                 | live session · agy 1.6.2   |
| [call success](#call-success)             | live session · 2.1.321                 | live session · 0.172.0                 | live session · agy 1.6.2   |
| [normalized actions](#normalized-actions) | fixture replay (live shapes · 2.1.325) | fixture replay (live shapes · 0.172.0) | live session · agy 1.6.2   |
| [history scope](#history-scope)           | live session · 2.1.325                 | live session · 0.167.2                 | fixture replay · agy 1.6.2 |
| [actor](#actor)                           | live session · 2.1.325                 | live session · 0.167.2                 | live payload · agy 1.6.2   |
| [human evidence](#human-evidence)         | live session · 2.1.325                 | live session · 0.167.2                 | fixture replay · agy 1.6.2 |
| [advise delivery](#advise-delivery)       | live session · 2.1.332                 | live session · 0.172.0                 | live session · agy 1.6.2   |

A cell changes only after a live session of that host is measured again.

See the [Claude Code adapter](./packages/adapter-claude-code.md),
[Codex adapter](./packages/adapter-codex.md), and
[connect-surfaces guide](../how-to/connect-surfaces.md).
