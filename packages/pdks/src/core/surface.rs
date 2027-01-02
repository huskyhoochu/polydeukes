//! The human surface: five keywords that each stand for one `declare` block. An entry is lowered
//! to that block before it is compiled, so the judge sees declarations only.

use regress::Regex;
use serde_json::{Map, Value, json};

use super::declaration::group_count;
use super::validation::{normalize_relative, reject_unknown_keys};

/// The keys that say what an entry judges; an entry carries exactly one.
pub const KEYWORDS: [&str; 6] = [
    "forbid",
    "requireBefore",
    "keepLines",
    "requireCompanion",
    "matchJson",
    "declare",
];

const FORBID_TARGETS: [&str; 5] = ["command", "added", "path", "actor", "edit"];

/// A trimmed line that opens or continues a comment does not match.
const NOT_A_COMMENT: &str = r"^(?!\s*(?://|/\*|\*))";

/// The entry with its surface keyword replaced in place by the `declare` block it stands for.
/// An entry that already carries `declare` is returned as it is.
pub fn lower(entry: &Map<String, Value>, location: &str) -> Result<Map<String, Value>, String> {
    let keyword = exactly_one(entry, &KEYWORDS, location)?;
    if keyword == "declare" {
        return Ok(entry.clone());
    }
    let block = Block::new(entry, keyword, location)?;
    let declaration = match keyword {
        "forbid" => forbid(&block),
        "requireBefore" => require_before(&block),
        "keepLines" => keep_lines(&block),
        "requireCompanion" => require_companion(&block),
        _ => match_json(&block),
    }?;
    Ok(entry
        .iter()
        .map(|(key, value)| {
            if key == keyword {
                ("declare".to_string(), declaration.clone())
            } else {
                (key.clone(), value.clone())
            }
        })
        .collect())
}

fn exactly_one<'a>(
    map: &Map<String, Value>,
    choices: &[&'a str],
    location: &str,
) -> Result<&'a str, String> {
    let found: Vec<&str> = choices
        .iter()
        .copied()
        .filter(|choice| map.contains_key(*choice))
        .collect();
    match found.as_slice() {
        [only] => Ok(only),
        _ => Err(format!(
            "{location} needs exactly one of {} (found {})",
            choices.join(", "),
            if found.is_empty() {
                "none".to_string()
            } else {
                found.join(", ")
            }
        )),
    }
}

/// One surface mapping and where it stands, for its error messages.
struct Block<'a> {
    fields: &'a Map<String, Value>,
    location: String,
}

impl<'a> Block<'a> {
    fn new(parent: &'a Map<String, Value>, key: &str, location: &str) -> Result<Self, String> {
        let location = format!("{location} {key}");
        match parent.get(key).and_then(Value::as_object) {
            Some(fields) => Ok(Self { fields, location }),
            None => Err(format!("{location} must be an object")),
        }
    }

    fn child(&self, key: &str) -> Result<Block<'a>, String> {
        Block::new(self.fields, key, &self.location)
    }

    fn only(&self, allowed: &[&str]) -> Result<(), String> {
        reject_unknown_keys(self.fields, allowed, &self.location)
    }

    fn one_of<'b>(&self, choices: &[&'b str]) -> Result<&'b str, String> {
        exactly_one(self.fields, choices, &self.location)
    }

    fn has(&self, key: &str) -> bool {
        self.fields.contains_key(key)
    }

    fn text(&self, key: &str) -> Result<&'a str, String> {
        self.fields
            .get(key)
            .and_then(Value::as_str)
            .filter(|text| !text.is_empty())
            .ok_or_else(|| format!("{}.{key} must be a non-empty string", self.location))
    }

    /// A string stands for a list of one. An empty list is refused, because an empty `include`
    /// admits every path.
    fn texts(&self, key: &str) -> Result<Vec<&'a str>, String> {
        let listed = match self.fields.get(key) {
            Some(Value::String(only)) => Some(vec![only.as_str()]),
            Some(Value::Array(items)) => items.iter().map(Value::as_str).collect(),
            _ => None,
        };
        listed
            .filter(|texts| !texts.is_empty() && texts.iter().all(|text| !text.is_empty()))
            .ok_or_else(|| {
                format!(
                    "{}.{key} must be a non-empty string or a non-empty array of them",
                    self.location
                )
            })
    }

    fn flag(&self, key: &str) -> Result<bool, String> {
        match self.fields.get(key) {
            None => Ok(false),
            Some(Value::Bool(flag)) => Ok(*flag),
            Some(_) => Err(format!("{}.{key} must be a boolean", self.location)),
        }
    }

    fn regex(&self, key: &str, source: &str) -> Result<(), String> {
        Regex::new(source).map(|_| ()).map_err(|error| {
            format!(
                "{}.{key} cannot compile the expression '{source}': {error}",
                self.location
            )
        })
    }

    /// The expression with a capture group for `keyByPattern` to key by: the whole match when the
    /// expression has none. It is compiled first, since the added parentheses could complete an
    /// unbalanced one.
    fn keyed(&self, key: &str, source: &str) -> Result<String, String> {
        self.regex(key, source)?;
        Ok(if group_count(source) == 0 {
            format!("({source})")
        } else {
            source.to_string()
        })
    }

    fn path_scope(&self) -> Result<Value, String> {
        let mut scope = json!({ "source": "target.path", "include": self.texts("files")? });
        if self.has("exclude") {
            insert(&mut scope, "exclude", json!(self.texts("exclude")?));
        }
        Ok(scope)
    }

    fn path_or_command_scope(&self) -> Result<Value, String> {
        if self.one_of(&["files", "onCommand"])? == "files" {
            self.path_scope()
        } else {
            Ok(json!({ "source": "command", "include": self.texts("onCommand")? }))
        }
    }
}

fn insert(object: &mut Value, key: &str, value: Value) {
    if let Some(fields) = object.as_object_mut() {
        fields.insert(key.to_string(), value);
    }
}

/// The name for the entry at `index`: `base`, `base2`, `base3`.
fn numbered(base: &str, index: usize) -> String {
    if index == 0 {
        base.to_string()
    } else {
        format!("{base}{}", index + 1)
    }
}

fn relate(id: &str, relation: &Value, message: &str) -> Value {
    json!({ "id": id, "relation": relation, "message": message })
}

fn forbid(block: &Block) -> Result<Value, String> {
    block.only(&FORBID_TARGETS)?;
    let target = block.one_of(&FORBID_TARGETS)?;
    let block = block.child(target)?;
    match target {
        "command" => forbid_command(&block),
        "added" => forbid_added(&block),
        "path" => forbid_path(&block),
        "actor" => forbid_actor(&block),
        _ => forbid_edit(&block),
    }
}

/// Each pattern keeps its own extraction and relate entry: joined with `|`, a pattern's capture
/// groups and back-references would be renumbered.
fn forbid_command(block: &Block) -> Result<Value, String> {
    block.only(&["pattern", "message"])?;
    let message = block.text("message")?;
    let mut extract = Map::new();
    let mut related = Vec::new();
    for (index, pattern) in block.texts("pattern")?.into_iter().enumerate() {
        let hits = numbered("hits", index);
        related.push(relate(
            &numbered("command-absent", index),
            &json!({ "op": "empty", "of": hits }),
            message,
        ));
        extract.insert(
            hits,
            json!([
                { "op": "source", "of": "command" },
                { "op": "lines" },
                { "op": "matches", "re": pattern },
            ]),
        );
    }
    Ok(json!({
        "mechanism": "forbidden-command",
        "scope": { "source": "command" },
        "extract": extract,
        "relate": related,
    }))
}

fn forbid_added(block: &Block) -> Result<Value, String> {
    block.only(&[
        "files",
        "exclude",
        "pattern",
        "patterns",
        "multiline",
        "ignoreComments",
        "message",
    ])?;
    let message = block.text("message")?;
    let key = block.one_of(&["pattern", "patterns"])?;
    let (multiline, ignore_comments) = (block.flag("multiline")?, block.flag("ignoreComments")?);
    if multiline && ignore_comments {
        return Err(format!(
            "{} takes multiline or ignoreComments, not both: comments are recognized line by line",
            block.location
        ));
    }
    let mut extract = Map::new();
    let mut related = Vec::new();
    for (index, pattern) in block.texts(key)?.into_iter().enumerate() {
        let steps = if multiline {
            vec![json!({ "op": "allMatches", "re": pattern })]
        } else if ignore_comments {
            vec![
                json!({ "op": "lines" }),
                json!({ "op": "matches", "re": NOT_A_COMMENT }),
                json!({ "op": "allMatches", "re": pattern }),
            ]
        } else {
            vec![
                json!({ "op": "lines" }),
                json!({ "op": "keyByPattern", "re": block.keyed(key, pattern)? }),
            ]
        };
        let [before, after, added] = ["before", "after", "added"].map(|base| numbered(base, index));
        related.push(relate(
            &numbered("nothing-added", index),
            &json!({ "op": "empty", "of": added }),
            message,
        ));
        let difference = json!([{ "op": "onlyIn", "of": after, "notIn": before, "count": true }]);
        extract.insert(before, pipeline("pre", &steps));
        extract.insert(after, pipeline("post", &steps));
        extract.insert(added, difference);
    }
    Ok(json!({
        "mechanism": "added-only",
        "scope": block.path_scope()?,
        "supply": { "pre": "empty", "post": "empty" },
        "extract": extract,
        "relate": related,
    }))
}

fn pipeline(source: &str, steps: &[Value]) -> Value {
    let mut all = vec![json!({ "op": "source", "of": source })];
    all.extend_from_slice(steps);
    Value::Array(all)
}

fn forbid_path(block: &Block) -> Result<Value, String> {
    block.only(&["files", "exclude", "pattern", "message"])?;
    Ok(json!({
        "mechanism": "naming",
        "scope": block.path_scope()?,
        "extract": {
            "forbidden": [
                { "op": "source", "of": "target.path" },
                { "op": "matches", "re": block.text("pattern")? },
            ],
        },
        "relate": [relate(
            "path-allowed",
            &json!({ "op": "empty", "of": "forbidden" }),
            block.text("message")?,
        )],
    }))
}

fn agent_type(pattern: &str) -> Value {
    json!([
        { "op": "source", "of": "actor" },
        { "op": "select", "path": "agentType" },
        { "op": "matches", "re": pattern },
    ])
}

fn forbid_actor(block: &Block) -> Result<Value, String> {
    block.only(&["files", "onCommand", "actor", "message"])?;
    let pattern = match block.text("actor")? {
        "*" => ".",
        pattern => pattern,
    };
    Ok(json!({
        "mechanism": if block.has("files") { "producer-owned" } else { "actor-scope" },
        "scope": block.path_or_command_scope()?,
        "supply": { "actor": "pass" },
        "extract": { "forbidden": agent_type(pattern) },
        "relate": [relate(
            "actor-allowed",
            &json!({ "op": "empty", "of": "forbidden" }),
            block.text("message")?,
        )],
    }))
}

fn forbid_edit(block: &Block) -> Result<Value, String> {
    block.only(&["files", "exclude", "allowActor", "message"])?;
    // `(?!)` matches nothing, so without `allowActor` no actor is allowed.
    let allowed = if block.has("allowActor") {
        block.text("allowActor")?
    } else {
        "(?!)"
    };
    Ok(json!({
        "mechanism": "scoped-valve",
        "scope": block.path_scope()?,
        "supply": { "actor": "empty" },
        "extract": {
            "edited": [{ "op": "source", "of": "target.path" }],
            "allowed": agent_type(allowed),
        },
        "relate": [relate(
            "not-edited",
            &json!({ "op": "implies", "of": "edited", "requires": "allowed" }),
            block.text("message")?,
        )],
        // `scoped-valve` needs a witness block; on a break this one is closed.
        "witness": {
            "relate": [relate(
                "allowed-actor",
                &json!({ "op": "nonEmpty", "of": "allowed" }),
                "the actor is not the allowed one",
            )],
        },
    }))
}

/// Every item of `require` must precede the call; the alternatives of `anyOf` count as one item.
fn require_before(block: &Block) -> Result<Value, String> {
    block.only(&["files", "onCommand", "require", "message"])?;
    if block.has("message") {
        block.text("message")?;
    }
    let mut extract = Map::new();
    let mut related = Vec::new();
    for (index, item) in items(block, "require")?.iter().enumerate() {
        item.only(&["command", "read", "tool", "anyOf", "message"])?;
        let name = numbered("evidence", index);
        let found = if item.one_of(&["command", "read", "tool", "anyOf"])? == "anyOf" {
            let mut joined: Option<String> = None;
            for (at, alternative) in items(item, "anyOf")?.iter().enumerate() {
                alternative.only(&["command", "read", "tool"])?;
                let next = evidence(alternative, format!("{name}Any{}", at + 1), &mut extract)?;
                joined = Some(match joined {
                    None => next,
                    Some(earlier) => {
                        let union = format!("{name}Through{}", at + 1);
                        let steps = json!([{ "op": "union", "of": [earlier, next] }]);
                        extract.insert(union.clone(), steps);
                        union
                    }
                });
            }
            joined.unwrap_or_default()
        } else {
            evidence(item, name, &mut extract)?
        };
        related.push(relate(
            &numbered("precedes", index),
            &json!({ "op": "nonEmpty", "of": found }),
            if item.has("message") {
                item.text("message")?
            } else {
                block.text("message")?
            },
        ));
    }
    Ok(json!({
        "mechanism": "precedent",
        "scope": block.path_or_command_scope()?,
        "sources": { "session": { "transcript": true } },
        "supply": { "session": "pass" },
        "extract": extract,
        "relate": related,
    }))
}

fn items<'a>(block: &Block<'a>, key: &str) -> Result<Vec<Block<'a>>, String> {
    let location = format!("{}.{key}", block.location);
    block
        .fields
        .get(key)
        .and_then(Value::as_array)
        .filter(|items| !items.is_empty())
        .ok_or_else(|| format!("{location} must be a non-empty array"))?
        .iter()
        .enumerate()
        .map(|(index, item)| {
            let location = format!("{location}[{index}]");
            match item.as_object() {
                Some(fields) => Ok(Block { fields, location }),
                None => Err(format!("{location} must be an object")),
            }
        })
        .collect()
}

/// Adds the extraction of one kind of earlier successful call and answers its name.
fn evidence(
    item: &Block,
    name: String,
    extract: &mut Map<String, Value>,
) -> Result<String, String> {
    let succeeded = |uses: Value, field: Value, pattern: &str| {
        json!([
            { "op": "source", "of": "session" },
            uses,
            { "op": "filter", "when": [{ "field": "succeeded", "eq": true }] },
            field,
            { "op": "matches", "re": pattern },
        ])
    };
    let shell = |pattern: &str| {
        succeeded(
            json!({ "op": "toolUses", "actions": ["shell"] }),
            json!({ "op": "select", "path": "command" }),
            pattern,
        )
    };
    let kind = item.one_of(&["command", "read", "tool"])?;
    let pattern = item.text(kind)?;
    let steps = match kind {
        "command" => shell(pattern),
        "tool" => succeeded(
            json!({ "op": "toolUses" }),
            json!({ "op": "field", "name": "name" }),
            pattern,
        ),
        _ => {
            item.regex(kind, pattern)?;
            if pattern.starts_with('^') || (pattern.ends_with('$') && !pattern.ends_with(r"\$")) {
                return Err(format!(
                    "{}.read is matched against the end of a path: remove the ^ and $ anchors",
                    item.location
                ));
            }
            let (by_shell, by_tool) = (format!("{name}Shell"), format!("{name}File"));
            let union = json!([{ "op": "union", "of": [by_shell, by_tool] }]);
            extract.insert(
                by_shell,
                shell(&format!(
                    r"(?:^|[;&|\n]\s*)cat\s+(?:\S*/)?(?:{pattern})(?:[\s;&|]|$)"
                )),
            );
            extract.insert(
                by_tool,
                succeeded(
                    json!({ "op": "toolUses", "actions": ["read"] }),
                    json!({ "op": "select", "path": "paths" }),
                    &format!("(?:^|/)(?:{pattern})$"),
                ),
            );
            union
        }
    };
    extract.insert(name.clone(), steps);
    Ok(name)
}

fn keep_lines(block: &Block) -> Result<Value, String> {
    block.only(&["files", "exclude", "pattern", "message"])?;
    let steps = [
        json!({ "op": "lines" }),
        json!({ "op": "keyByPattern", "re": block.keyed("pattern", block.text("pattern")?)? }),
    ];
    Ok(json!({
        "mechanism": "one-way-marker",
        "scope": block.path_scope()?,
        "supply": { "pre": "empty", "post": "empty" },
        "extract": { "before": pipeline("pre", &steps), "after": pipeline("post", &steps) },
        "relate": [relate(
            "lines-kept",
            &json!({ "op": "subset", "of": "before", "in": "after" }),
            block.text("message")?,
        )],
    }))
}

/// The first capture group of each side names the pair, so the two expressions capture the same
/// text for the two files of one pair.
fn require_companion(block: &Block) -> Result<Value, String> {
    block.only(&["files", "exclude", "pair", "message"])?;
    let pair = block.child("pair")?;
    pair.only(&["left", "right"])?;
    let (left, right) = (pair.text("left")?, pair.text("right")?);
    let (for_left, for_right) = match block.fields.get("message") {
        None => {
            let message = "{value} changed without its companion";
            (message, message)
        }
        Some(Value::Object(_)) => {
            let by_side = block.child("message")?;
            by_side.only(&["left", "right"])?;
            (by_side.text("left")?, by_side.text("right")?)
        }
        Some(_) => (block.text("message")?, block.text("message")?),
    };
    let changed = |pattern: &str| {
        pipeline(
            "changes",
            &[
                json!({ "op": "items" }),
                json!({ "op": "keyByPattern", "re": pattern }),
            ],
        )
    };
    let target = |pattern: &str| {
        pipeline(
            "target.path",
            &[json!({ "op": "keyByPattern", "re": pattern })],
        )
    };
    Ok(json!({
        "mechanism": "companion",
        "scope": block.path_scope()?,
        "extract": {
            "left": target(left),
            "right": target(right),
            "leftChanged": changed(left),
            "rightChanged": changed(right),
        },
        "relate": [
            relate(
                "right-follows",
                &json!({ "op": "implies", "of": "left", "requires": "rightChanged" }),
                for_left,
            ),
            relate(
                "left-follows",
                &json!({ "op": "implies", "of": "right", "requires": "leftChanged" }),
                for_right,
            ),
        ],
    }))
}

/// Without `files` the entry judges a change to either of the two files.
fn match_json(block: &Block) -> Result<Value, String> {
    block.only(&["files", "left", "right", "message"])?;
    let side = |key: &str| {
        let side = block.child(key)?;
        side.only(&["file", "path"])?;
        Ok::<_, String>((side.text("file")?, side.text("path")?))
    };
    let ((left, left_path), (right, right_path)) = (side("left")?, side("right")?);
    let scope = if block.has("files") {
        block.path_scope()?
    } else {
        json!({ "source": "target.path", "include": [exact_path(left), exact_path(right)] })
    };
    let values = |source: &str, path: &str| {
        pipeline(
            source,
            &[
                json!({ "op": "json" }),
                json!({ "op": "select", "path": path }),
            ],
        )
    };
    Ok(json!({
        "mechanism": "pairing",
        "scope": scope,
        "sources": { "left": { "file": left }, "right": { "file": right } },
        "extract": {
            "leftValues": values("left", left_path),
            "rightValues": values("right", right_path),
        },
        "relate": [relate(
            "values-agree",
            &json!({ "op": "equal", "of": ["leftValues", "rightValues"] }),
            block.text("message")?,
        )],
    }))
}

fn exact_path(file: &str) -> String {
    let mut pattern = String::from("^");
    for character in normalize_relative(file).chars() {
        if r"\^$.|?*+()[]{}".contains(character) {
            pattern.push('\\');
        }
        pattern.push(character);
    }
    pattern.push('$');
    pattern
}
