// Generated from schema/covenant-input.schema.json by typify. Do not edit;
// run `POLYDEUKES_REGEN_IR=1 cargo test --test ir_generated` to regenerate.

///Who made the observation. `agentType` is the subagent kind when the call comes from one; the empty object is the main session.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Actor {
    #[serde(
        rename = "agentType",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub agent_type: ::std::option::Option<::std::string::String>,
}
impl Actor {
    pub fn builder() -> builder::Actor {
        Default::default()
    }
}
///Evidence channel texts by kind. `sidecar` is the spawn-record list as JSON text: `'[]'` says the channel observed no spawn, an absent key says there is no channel.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug, Default)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Channels {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub sidecar: ::std::option::Option<::std::string::String>,
}
impl Channels {
    pub fn builder() -> builder::Channels {
        Default::default()
    }
}
///The input a host sends to `pdks covenant check` on stdin. Any document this schema accepts, the command reads without refusing; `world` is absent because the command fills that axis itself.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct CovenantInput {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub actor: ::std::option::Option<Actor>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub session: ::std::option::Option<Session>,
    ///The subagents the observed turn spawned.
    #[serde(rename = "subagentSpawns")]
    pub subagent_spawns: ::std::vec::Vec<SubagentSpawn>,
    ///The judged tool calls, each carrying its own file-change evidence when the adapter has it.
    #[serde(rename = "toolCalls")]
    pub tool_calls: ::std::vec::Vec<ToolCall>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub tools: ::std::option::Option<Tools>,
    ///The user messages the observed turn carries.
    #[serde(rename = "userMessages")]
    pub user_messages: ::std::vec::Vec<UserMessage>,
}
impl CovenantInput {
    pub fn builder() -> builder::CovenantInput {
        Default::default()
    }
}
///One file's mutation evidence around the judged call, discriminated by `kind`. `delete.pre` is the text baseline when one exists, absent for a binary blob.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(tag = "kind", deny_unknown_fields)]
#[non_exhaustive]
pub enum FileChange {
    #[serde(rename = "create")]
    Create { path: ::std::string::String, post: ::std::string::String },
    #[serde(rename = "modify")]
    Modify {
        path: ::std::string::String,
        post: ::std::string::String,
        pre: ::std::string::String,
    },
    #[serde(rename = "delete")]
    Delete {
        path: ::std::string::String,
        #[serde(skip_serializing_if = "::std::option::Option::is_none")]
        pre: ::std::option::Option<::std::string::String>,
    },
}
///The evidence a live agent session carries that the repository's disk does not. A session whose lists are empty is a host that named its evidence and could not deliver it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Session {
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub channels: ::std::option::Option<Channels>,
    ///Where the session evidence was read from.
    #[serde(
        rename = "evidencePath",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub evidence_path: ::std::option::Option<::std::string::String>,
    #[serde(rename = "toolCalls")]
    pub tool_calls: ::std::vec::Vec<SessionToolCall>,
    #[serde(rename = "userMessages")]
    pub user_messages: ::std::vec::Vec<SessionUserMessage>,
}
impl Session {
    pub fn builder() -> builder::Session {
        Default::default()
    }
}
///One session tool call, with its outcome when the session proves it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct SessionToolCall {
    ///Host-neutral action kind filled by the adapter for known tools.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub action: ::std::option::Option<SessionToolCallAction>,
    #[serde(default, skip_serializing_if = "::serde_json::Map::is_empty")]
    pub args: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    ///Command line executed when action is 'shell'.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub command: ::std::option::Option<::std::string::String>,
    pub name: ::std::string::String,
    ///File paths read or edited when action is 'read' or 'edit', in host spelling.
    #[serde(default, skip_serializing_if = "::std::vec::Vec::is_empty")]
    pub paths: ::std::vec::Vec<::std::string::String>,
    ///Subagent role spawned when action is 'spawn'.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub role: ::std::option::Option<::std::string::String>,
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub succeeded: ::std::option::Option<bool>,
}
impl SessionToolCall {
    pub fn builder() -> builder::SessionToolCall {
        Default::default()
    }
}
///Host-neutral action kind filled by the adapter for known tools.
#[derive(
    ::serde::Deserialize,
    ::serde::Serialize,
    Clone,
    Copy,
    Debug,
    Eq,
    Hash,
    Ord,
    PartialEq,
    PartialOrd
)]
#[non_exhaustive]
pub enum SessionToolCallAction {
    #[serde(rename = "shell")]
    Shell,
    #[serde(rename = "read")]
    Read,
    #[serde(rename = "edit")]
    Edit,
    #[serde(rename = "spawn")]
    Spawn,
}
impl ::std::fmt::Display for SessionToolCallAction {
    fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
        match *self {
            Self::Shell => f.write_str("shell"),
            Self::Read => f.write_str("read"),
            Self::Edit => f.write_str("edit"),
            Self::Spawn => f.write_str("spawn"),
        }
    }
}
impl ::std::str::FromStr for SessionToolCallAction {
    type Err = self::error::ConversionError;
    fn from_str(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        match value {
            "shell" => Ok(Self::Shell),
            "read" => Ok(Self::Read),
            "edit" => Ok(Self::Edit),
            "spawn" => Ok(Self::Spawn),
            _ => Err("invalid value".into()),
        }
    }
}
impl ::std::convert::TryFrom<&str> for SessionToolCallAction {
    type Error = self::error::ConversionError;
    fn try_from(
        value: &str,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
impl ::std::convert::TryFrom<::std::string::String> for SessionToolCallAction {
    type Error = self::error::ConversionError;
    fn try_from(
        value: ::std::string::String,
    ) -> ::std::result::Result<Self, self::error::ConversionError> {
        value.parse()
    }
}
///One session user message, with the time it was sent when the session proves it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct SessionUserMessage {
    pub text: ::std::string::String,
    ///Milliseconds since the Unix epoch.
    #[serde(
        rename = "timestampMs",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub timestamp_ms: ::std::option::Option<f64>,
}
impl SessionUserMessage {
    pub fn builder() -> builder::SessionUserMessage {
        Default::default()
    }
}
///One subagent spawn; `kind` is the subagent name the adapter fills in.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct SubagentSpawn {
    pub kind: ::std::string::String,
}
impl SubagentSpawn {
    pub fn builder() -> builder::SubagentSpawn {
        Default::default()
    }
}
///One tool call; an absent `fileChange` means the call is unproven, and no sibling call's evidence stands in for it.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct ToolCall {
    ///The call's arguments as the host passed them.
    #[serde(default, skip_serializing_if = "::serde_json::Map::is_empty")]
    pub args: ::serde_json::Map<::std::string::String, ::serde_json::Value>,
    ///Project-relative shell working directory; absence means the project root.
    #[serde(skip_serializing_if = "::std::option::Option::is_none")]
    pub cwd: ::std::option::Option<::std::string::String>,
    #[serde(
        rename = "fileChange",
        skip_serializing_if = "::std::option::Option::is_none"
    )]
    pub file_change: ::std::option::Option<FileChange>,
    ///The tool name the host reports.
    pub name: ::std::string::String,
}
impl ToolCall {
    pub fn builder() -> builder::ToolCall {
        Default::default()
    }
}
///The host's tool roster: `mutating` names the tools whose calls change a file, `shell` the ones carrying a command line, and `commandArgs` the argument keys that command line travels in. A non-empty `shell` needs a non-empty `commandArgs`, since a shell call's command line is read from those keys.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct Tools {
    #[serde(rename = "commandArgs")]
    pub command_args: ::std::vec::Vec<::std::string::String>,
    pub mutating: ::std::vec::Vec<::std::string::String>,
    pub shell: ::std::vec::Vec<::std::string::String>,
}
impl Tools {
    pub fn builder() -> builder::Tools {
        Default::default()
    }
}
///One user message's text.
#[derive(::serde::Deserialize, ::serde::Serialize, Clone, Debug)]
#[serde(deny_unknown_fields)]
#[non_exhaustive]
pub struct UserMessage {
    pub text: ::std::string::String,
}
impl UserMessage {
    pub fn builder() -> builder::UserMessage {
        Default::default()
    }
}
/// Types for composing complex structures.
pub mod builder {
    #[derive(Clone, Debug)]
    pub struct Actor {
        agent_type: ::std::result::Result<
            ::std::option::Option<::std::string::String>,
            ::std::string::String,
        >,
    }
    impl ::std::default::Default for Actor {
        fn default() -> Self {
            Self {
                agent_type: Ok(Default::default()),
            }
        }
    }
    impl Actor {
        pub fn agent_type<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
            T::Error: ::std::fmt::Display,
        {
            self.agent_type = value
                .try_into()
                .map_err(|e| {
                    format!("error converting supplied value for agent_type: {e}")
                });
            self
        }
    }
    impl ::std::convert::TryFrom<Actor> for super::Actor {
        type Error = super::error::ConversionError;
        fn try_from(
            value: Actor,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                agent_type: value.agent_type?,
            })
        }
    }
    impl ::std::convert::From<super::Actor> for Actor {
        fn from(value: super::Actor) -> Self {
            Self {
                agent_type: Ok(value.agent_type),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct Channels {
        sidecar: ::std::result::Result<
            ::std::option::Option<::std::string::String>,
            ::std::string::String,
        >,
    }
    impl ::std::default::Default for Channels {
        fn default() -> Self {
            Self {
                sidecar: Ok(Default::default()),
            }
        }
    }
    impl Channels {
        pub fn sidecar<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
            T::Error: ::std::fmt::Display,
        {
            self.sidecar = value
                .try_into()
                .map_err(|e| {
                    format!("error converting supplied value for sidecar: {e}")
                });
            self
        }
    }
    impl ::std::convert::TryFrom<Channels> for super::Channels {
        type Error = super::error::ConversionError;
        fn try_from(
            value: Channels,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self { sidecar: value.sidecar? })
        }
    }
    impl ::std::convert::From<super::Channels> for Channels {
        fn from(value: super::Channels) -> Self {
            Self { sidecar: Ok(value.sidecar) }
        }
    }
    #[derive(Clone, Debug)]
    pub struct CovenantInput {
        actor: ::std::result::Result<
            ::std::option::Option<super::Actor>,
            ::std::string::String,
        >,
        session: ::std::result::Result<
            ::std::option::Option<super::Session>,
            ::std::string::String,
        >,
        subagent_spawns: ::std::result::Result<
            ::std::vec::Vec<super::SubagentSpawn>,
            ::std::string::String,
        >,
        tool_calls: ::std::result::Result<
            ::std::vec::Vec<super::ToolCall>,
            ::std::string::String,
        >,
        tools: ::std::result::Result<
            ::std::option::Option<super::Tools>,
            ::std::string::String,
        >,
        user_messages: ::std::result::Result<
            ::std::vec::Vec<super::UserMessage>,
            ::std::string::String,
        >,
    }
    impl ::std::default::Default for CovenantInput {
        fn default() -> Self {
            Self {
                actor: Ok(Default::default()),
                session: Ok(Default::default()),
                subagent_spawns: Err(
                    "no value supplied for subagent_spawns".to_string(),
                ),
                tool_calls: Err("no value supplied for tool_calls".to_string()),
                tools: Ok(Default::default()),
                user_messages: Err("no value supplied for user_messages".to_string()),
            }
        }
    }
    impl CovenantInput {
        pub fn actor<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<super::Actor>>,
            T::Error: ::std::fmt::Display,
        {
            self.actor = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for actor: {e}"));
            self
        }
        pub fn session<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<super::Session>>,
            T::Error: ::std::fmt::Display,
        {
            self.session = value
                .try_into()
                .map_err(|e| {
                    format!("error converting supplied value for session: {e}")
                });
            self
        }
        pub fn subagent_spawns<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::vec::Vec<super::SubagentSpawn>>,
            T::Error: ::std::fmt::Display,
        {
            self.subagent_spawns = value
                .try_into()
                .map_err(|e| {
                    format!("error converting supplied value for subagent_spawns: {e}")
                });
            self
        }
        pub fn tool_calls<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::vec::Vec<super::ToolCall>>,
            T::Error: ::std::fmt::Display,
        {
            self.tool_calls = value
                .try_into()
                .map_err(|e| {
                    format!("error converting supplied value for tool_calls: {e}")
                });
            self
        }
        pub fn tools<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<super::Tools>>,
            T::Error: ::std::fmt::Display,
        {
            self.tools = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for tools: {e}"));
            self
        }
        pub fn user_messages<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::vec::Vec<super::UserMessage>>,
            T::Error: ::std::fmt::Display,
        {
            self.user_messages = value
                .try_into()
                .map_err(|e| {
                    format!("error converting supplied value for user_messages: {e}")
                });
            self
        }
    }
    impl ::std::convert::TryFrom<CovenantInput> for super::CovenantInput {
        type Error = super::error::ConversionError;
        fn try_from(
            value: CovenantInput,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                actor: value.actor?,
                session: value.session?,
                subagent_spawns: value.subagent_spawns?,
                tool_calls: value.tool_calls?,
                tools: value.tools?,
                user_messages: value.user_messages?,
            })
        }
    }
    impl ::std::convert::From<super::CovenantInput> for CovenantInput {
        fn from(value: super::CovenantInput) -> Self {
            Self {
                actor: Ok(value.actor),
                session: Ok(value.session),
                subagent_spawns: Ok(value.subagent_spawns),
                tool_calls: Ok(value.tool_calls),
                tools: Ok(value.tools),
                user_messages: Ok(value.user_messages),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct Session {
        channels: ::std::result::Result<
            ::std::option::Option<super::Channels>,
            ::std::string::String,
        >,
        evidence_path: ::std::result::Result<
            ::std::option::Option<::std::string::String>,
            ::std::string::String,
        >,
        tool_calls: ::std::result::Result<
            ::std::vec::Vec<super::SessionToolCall>,
            ::std::string::String,
        >,
        user_messages: ::std::result::Result<
            ::std::vec::Vec<super::SessionUserMessage>,
            ::std::string::String,
        >,
    }
    impl ::std::default::Default for Session {
        fn default() -> Self {
            Self {
                channels: Ok(Default::default()),
                evidence_path: Ok(Default::default()),
                tool_calls: Err("no value supplied for tool_calls".to_string()),
                user_messages: Err("no value supplied for user_messages".to_string()),
            }
        }
    }
    impl Session {
        pub fn channels<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<super::Channels>>,
            T::Error: ::std::fmt::Display,
        {
            self.channels = value
                .try_into()
                .map_err(|e| {
                    format!("error converting supplied value for channels: {e}")
                });
            self
        }
        pub fn evidence_path<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
            T::Error: ::std::fmt::Display,
        {
            self.evidence_path = value
                .try_into()
                .map_err(|e| {
                    format!("error converting supplied value for evidence_path: {e}")
                });
            self
        }
        pub fn tool_calls<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::vec::Vec<super::SessionToolCall>>,
            T::Error: ::std::fmt::Display,
        {
            self.tool_calls = value
                .try_into()
                .map_err(|e| {
                    format!("error converting supplied value for tool_calls: {e}")
                });
            self
        }
        pub fn user_messages<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::vec::Vec<super::SessionUserMessage>>,
            T::Error: ::std::fmt::Display,
        {
            self.user_messages = value
                .try_into()
                .map_err(|e| {
                    format!("error converting supplied value for user_messages: {e}")
                });
            self
        }
    }
    impl ::std::convert::TryFrom<Session> for super::Session {
        type Error = super::error::ConversionError;
        fn try_from(
            value: Session,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                channels: value.channels?,
                evidence_path: value.evidence_path?,
                tool_calls: value.tool_calls?,
                user_messages: value.user_messages?,
            })
        }
    }
    impl ::std::convert::From<super::Session> for Session {
        fn from(value: super::Session) -> Self {
            Self {
                channels: Ok(value.channels),
                evidence_path: Ok(value.evidence_path),
                tool_calls: Ok(value.tool_calls),
                user_messages: Ok(value.user_messages),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct SessionToolCall {
        action: ::std::result::Result<
            ::std::option::Option<super::SessionToolCallAction>,
            ::std::string::String,
        >,
        args: ::std::result::Result<
            ::serde_json::Map<::std::string::String, ::serde_json::Value>,
            ::std::string::String,
        >,
        command: ::std::result::Result<
            ::std::option::Option<::std::string::String>,
            ::std::string::String,
        >,
        name: ::std::result::Result<::std::string::String, ::std::string::String>,
        paths: ::std::result::Result<
            ::std::vec::Vec<::std::string::String>,
            ::std::string::String,
        >,
        role: ::std::result::Result<
            ::std::option::Option<::std::string::String>,
            ::std::string::String,
        >,
        succeeded: ::std::result::Result<
            ::std::option::Option<bool>,
            ::std::string::String,
        >,
    }
    impl ::std::default::Default for SessionToolCall {
        fn default() -> Self {
            Self {
                action: Ok(Default::default()),
                args: Ok(Default::default()),
                command: Ok(Default::default()),
                name: Err("no value supplied for name".to_string()),
                paths: Ok(Default::default()),
                role: Ok(Default::default()),
                succeeded: Ok(Default::default()),
            }
        }
    }
    impl SessionToolCall {
        pub fn action<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<
                ::std::option::Option<super::SessionToolCallAction>,
            >,
            T::Error: ::std::fmt::Display,
        {
            self.action = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for action: {e}"));
            self
        }
        pub fn args<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<
                ::serde_json::Map<::std::string::String, ::serde_json::Value>,
            >,
            T::Error: ::std::fmt::Display,
        {
            self.args = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for args: {e}"));
            self
        }
        pub fn command<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
            T::Error: ::std::fmt::Display,
        {
            self.command = value
                .try_into()
                .map_err(|e| {
                    format!("error converting supplied value for command: {e}")
                });
            self
        }
        pub fn name<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::string::String>,
            T::Error: ::std::fmt::Display,
        {
            self.name = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for name: {e}"));
            self
        }
        pub fn paths<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
            T::Error: ::std::fmt::Display,
        {
            self.paths = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for paths: {e}"));
            self
        }
        pub fn role<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
            T::Error: ::std::fmt::Display,
        {
            self.role = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for role: {e}"));
            self
        }
        pub fn succeeded<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<bool>>,
            T::Error: ::std::fmt::Display,
        {
            self.succeeded = value
                .try_into()
                .map_err(|e| {
                    format!("error converting supplied value for succeeded: {e}")
                });
            self
        }
    }
    impl ::std::convert::TryFrom<SessionToolCall> for super::SessionToolCall {
        type Error = super::error::ConversionError;
        fn try_from(
            value: SessionToolCall,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                action: value.action?,
                args: value.args?,
                command: value.command?,
                name: value.name?,
                paths: value.paths?,
                role: value.role?,
                succeeded: value.succeeded?,
            })
        }
    }
    impl ::std::convert::From<super::SessionToolCall> for SessionToolCall {
        fn from(value: super::SessionToolCall) -> Self {
            Self {
                action: Ok(value.action),
                args: Ok(value.args),
                command: Ok(value.command),
                name: Ok(value.name),
                paths: Ok(value.paths),
                role: Ok(value.role),
                succeeded: Ok(value.succeeded),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct SessionUserMessage {
        text: ::std::result::Result<::std::string::String, ::std::string::String>,
        timestamp_ms: ::std::result::Result<
            ::std::option::Option<f64>,
            ::std::string::String,
        >,
    }
    impl ::std::default::Default for SessionUserMessage {
        fn default() -> Self {
            Self {
                text: Err("no value supplied for text".to_string()),
                timestamp_ms: Ok(Default::default()),
            }
        }
    }
    impl SessionUserMessage {
        pub fn text<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::string::String>,
            T::Error: ::std::fmt::Display,
        {
            self.text = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for text: {e}"));
            self
        }
        pub fn timestamp_ms<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<f64>>,
            T::Error: ::std::fmt::Display,
        {
            self.timestamp_ms = value
                .try_into()
                .map_err(|e| {
                    format!("error converting supplied value for timestamp_ms: {e}")
                });
            self
        }
    }
    impl ::std::convert::TryFrom<SessionUserMessage> for super::SessionUserMessage {
        type Error = super::error::ConversionError;
        fn try_from(
            value: SessionUserMessage,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                text: value.text?,
                timestamp_ms: value.timestamp_ms?,
            })
        }
    }
    impl ::std::convert::From<super::SessionUserMessage> for SessionUserMessage {
        fn from(value: super::SessionUserMessage) -> Self {
            Self {
                text: Ok(value.text),
                timestamp_ms: Ok(value.timestamp_ms),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct SubagentSpawn {
        kind: ::std::result::Result<::std::string::String, ::std::string::String>,
    }
    impl ::std::default::Default for SubagentSpawn {
        fn default() -> Self {
            Self {
                kind: Err("no value supplied for kind".to_string()),
            }
        }
    }
    impl SubagentSpawn {
        pub fn kind<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::string::String>,
            T::Error: ::std::fmt::Display,
        {
            self.kind = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for kind: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<SubagentSpawn> for super::SubagentSpawn {
        type Error = super::error::ConversionError;
        fn try_from(
            value: SubagentSpawn,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self { kind: value.kind? })
        }
    }
    impl ::std::convert::From<super::SubagentSpawn> for SubagentSpawn {
        fn from(value: super::SubagentSpawn) -> Self {
            Self { kind: Ok(value.kind) }
        }
    }
    #[derive(Clone, Debug)]
    pub struct ToolCall {
        args: ::std::result::Result<
            ::serde_json::Map<::std::string::String, ::serde_json::Value>,
            ::std::string::String,
        >,
        cwd: ::std::result::Result<
            ::std::option::Option<::std::string::String>,
            ::std::string::String,
        >,
        file_change: ::std::result::Result<
            ::std::option::Option<super::FileChange>,
            ::std::string::String,
        >,
        name: ::std::result::Result<::std::string::String, ::std::string::String>,
    }
    impl ::std::default::Default for ToolCall {
        fn default() -> Self {
            Self {
                args: Ok(Default::default()),
                cwd: Ok(Default::default()),
                file_change: Ok(Default::default()),
                name: Err("no value supplied for name".to_string()),
            }
        }
    }
    impl ToolCall {
        pub fn args<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<
                ::serde_json::Map<::std::string::String, ::serde_json::Value>,
            >,
            T::Error: ::std::fmt::Display,
        {
            self.args = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for args: {e}"));
            self
        }
        pub fn cwd<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<::std::string::String>>,
            T::Error: ::std::fmt::Display,
        {
            self.cwd = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for cwd: {e}"));
            self
        }
        pub fn file_change<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::option::Option<super::FileChange>>,
            T::Error: ::std::fmt::Display,
        {
            self.file_change = value
                .try_into()
                .map_err(|e| {
                    format!("error converting supplied value for file_change: {e}")
                });
            self
        }
        pub fn name<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::string::String>,
            T::Error: ::std::fmt::Display,
        {
            self.name = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for name: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<ToolCall> for super::ToolCall {
        type Error = super::error::ConversionError;
        fn try_from(
            value: ToolCall,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                args: value.args?,
                cwd: value.cwd?,
                file_change: value.file_change?,
                name: value.name?,
            })
        }
    }
    impl ::std::convert::From<super::ToolCall> for ToolCall {
        fn from(value: super::ToolCall) -> Self {
            Self {
                args: Ok(value.args),
                cwd: Ok(value.cwd),
                file_change: Ok(value.file_change),
                name: Ok(value.name),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct Tools {
        command_args: ::std::result::Result<
            ::std::vec::Vec<::std::string::String>,
            ::std::string::String,
        >,
        mutating: ::std::result::Result<
            ::std::vec::Vec<::std::string::String>,
            ::std::string::String,
        >,
        shell: ::std::result::Result<
            ::std::vec::Vec<::std::string::String>,
            ::std::string::String,
        >,
    }
    impl ::std::default::Default for Tools {
        fn default() -> Self {
            Self {
                command_args: Err("no value supplied for command_args".to_string()),
                mutating: Err("no value supplied for mutating".to_string()),
                shell: Err("no value supplied for shell".to_string()),
            }
        }
    }
    impl Tools {
        pub fn command_args<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
            T::Error: ::std::fmt::Display,
        {
            self.command_args = value
                .try_into()
                .map_err(|e| {
                    format!("error converting supplied value for command_args: {e}")
                });
            self
        }
        pub fn mutating<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
            T::Error: ::std::fmt::Display,
        {
            self.mutating = value
                .try_into()
                .map_err(|e| {
                    format!("error converting supplied value for mutating: {e}")
                });
            self
        }
        pub fn shell<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::vec::Vec<::std::string::String>>,
            T::Error: ::std::fmt::Display,
        {
            self.shell = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for shell: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<Tools> for super::Tools {
        type Error = super::error::ConversionError;
        fn try_from(
            value: Tools,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self {
                command_args: value.command_args?,
                mutating: value.mutating?,
                shell: value.shell?,
            })
        }
    }
    impl ::std::convert::From<super::Tools> for Tools {
        fn from(value: super::Tools) -> Self {
            Self {
                command_args: Ok(value.command_args),
                mutating: Ok(value.mutating),
                shell: Ok(value.shell),
            }
        }
    }
    #[derive(Clone, Debug)]
    pub struct UserMessage {
        text: ::std::result::Result<::std::string::String, ::std::string::String>,
    }
    impl ::std::default::Default for UserMessage {
        fn default() -> Self {
            Self {
                text: Err("no value supplied for text".to_string()),
            }
        }
    }
    impl UserMessage {
        pub fn text<T>(mut self, value: T) -> Self
        where
            T: ::std::convert::TryInto<::std::string::String>,
            T::Error: ::std::fmt::Display,
        {
            self.text = value
                .try_into()
                .map_err(|e| format!("error converting supplied value for text: {e}"));
            self
        }
    }
    impl ::std::convert::TryFrom<UserMessage> for super::UserMessage {
        type Error = super::error::ConversionError;
        fn try_from(
            value: UserMessage,
        ) -> ::std::result::Result<Self, super::error::ConversionError> {
            Ok(Self { text: value.text? })
        }
    }
    impl ::std::convert::From<super::UserMessage> for UserMessage {
        fn from(value: super::UserMessage) -> Self {
            Self { text: Ok(value.text) }
        }
    }
}
/// Error types.
pub mod error {
    /// Error from a `TryFrom` or `FromStr` implementation.
    pub struct ConversionError(::std::borrow::Cow<'static, str>);
    impl ::std::error::Error for ConversionError {}
    impl ::std::fmt::Display for ConversionError {
        fn fmt(
            &self,
            f: &mut ::std::fmt::Formatter<'_>,
        ) -> Result<(), ::std::fmt::Error> {
            ::std::fmt::Display::fmt(&self.0, f)
        }
    }
    impl ::std::fmt::Debug for ConversionError {
        fn fmt(
            &self,
            f: &mut ::std::fmt::Formatter<'_>,
        ) -> Result<(), ::std::fmt::Error> {
            ::std::fmt::Debug::fmt(&self.0, f)
        }
    }
    impl From<&'static str> for ConversionError {
        fn from(value: &'static str) -> Self {
            Self(value.into())
        }
    }
    impl From<String> for ConversionError {
        fn from(value: String) -> Self {
            Self(value.into())
        }
    }
}
