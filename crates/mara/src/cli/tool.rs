//! A document operation called as an MCP tool is: by its tool name, `<group>_<verb>`, with its
//! arguments as one JSON object. `mara mcp` and the browser workspace (`workspace.rs`, in the
//! WebAssembly build) call operations so, and check the arguments as the CLI checks its own.

use std::borrow::Cow;
use std::path::PathBuf;

use mara_engine::facts::Supplied;
use serde_json::{Map, Value};

use super::{
    Args, Context, Failure, Kind, OPERATIONS, Operation, Opt, PROJECT, REJECTED, Response,
};

/// A document operation's function.
pub type Document = fn(&mut Context, &Args) -> Result<Response, Failure>;

/// An operation's tool name: its words joined by `_`.
pub fn name(operation: &Operation) -> String {
    operation.words.join("_")
}

/// The document operation whose tool is named `name`.
pub fn find(name: &str) -> Option<(&'static Operation, Document)> {
    let operation = OPERATIONS
        .iter()
        .find(|operation| self::name(operation) == name)?;
    Some((operation, operation.document()?))
}

/// Node and browser clients hold one project. Check availability before reading arguments.
pub(super) fn bound(
    name: &str,
    given: &Value,
) -> Result<(&'static Operation, Document, Args), Failure> {
    let (operation, run) =
        find(name).ok_or_else(|| rejected(format!("unknown operation `{name}`")))?;
    #[cfg(target_arch = "wasm32")]
    if !operation.served() {
        let words = operation.words.join(" ");
        return Err(Failure::new(
            "unavailable-operation",
            format!(
                "`{words}` cannot run in a browser workspace, which works on the files of an \
                 existing project: run it with the `mara` command line"
            ),
        ));
    }
    let none = Map::new();
    let given = match given {
        Value::Null => &none,
        Value::Object(given) => given,
        _ => return Err(rejected("the arguments are no object".to_owned())),
    };
    if given
        .get(PROJECT.name)
        .is_some_and(|value| !value.is_null())
    {
        let host = if cfg!(target_arch = "wasm32") {
            "a browser workspace, which holds one project"
        } else {
            "a client, which holds the project it was created with"
        };
        return Err(rejected(format!("`project` is no parameter of {host}")));
    }
    let (args, _) = args(operation, given, None)?;
    Ok((operation, run, args))
}

// @mara implements REQ-CLI-MCP-PARITY
/// The operation's arguments and the project of the call, from the tool's arguments, checked
/// as the CLI checks its own. A null stands for a parameter left out, as clients that send
/// every parameter write it.
pub fn args(
    operation: &Operation,
    given: &Map<String, Value>,
    bound: Option<PathBuf>,
) -> Result<(Args, Option<PathBuf>), Failure> {
    let tool = name(operation);
    let mut args = Args::default();
    let mut arguments: Vec<Option<String>> = vec![None; operation.arguments.len()];
    let per_call = bound.is_none();
    let mut project = bound;
    for (name, value) in given.iter().filter(|(_, value)| !value.is_null()) {
        let name = name.as_str();
        if let Some(index) = operation.arguments.iter().position(|a| a.name == name) {
            arguments[index] = Some(string(name, value)?.to_owned());
        } else if let Some(option) = operation
            .options
            .iter()
            .find(|o| o.name == name && o.kind != Kind::Output)
        {
            if option.kind == Kind::Inputs {
                args.supplied = inputs(name, value)?;
                continue;
            }
            let values = match (option.repeatable, value) {
                (true, Value::Array(values)) => values.as_slice(),
                (true, _) => {
                    let kind = match option.kind {
                        Kind::Integer => "integers",
                        _ => "strings",
                    };
                    return Err(rejected(format!("`{name}` is an array of {kind}")));
                }
                (false, value) => std::slice::from_ref(value),
            };
            for value in values {
                let value = scalar(option, value)?;
                (args.push(option, &value))
                    .map_err(|reason| rejected(format!("`{name}`: {reason}")))?;
            }
        } else if name == PROJECT.name && per_call {
            project = Some(PathBuf::from(string(name, value)?));
        } else if name == PROJECT.name {
            return Err(rejected(
                "`project` is no parameter of a server started with `--project`, which serves \
                 that project only"
                    .to_owned(),
            ));
        } else {
            return Err(rejected(format!("unknown parameter `{name}` of `{tool}`")));
        }
    }
    for (value, argument) in arguments.into_iter().zip(operation.arguments) {
        let value = value.ok_or_else(|| rejected(format!("`{tool}` needs `{}`", argument.name)))?;
        args.arguments.push(value);
    }
    // A required option, as the tool's schema lists it, with no value, an empty array included:
    // refused before the operation runs, so before a client sends it to the daemon.
    if let Some(option) = (operation.options.iter()).find(|option| {
        option.required && option.kind != Kind::Inputs && args.value(option.name).is_none()
    }) {
        return Err(rejected(format!("`{tool}` needs `{}`", option.name)));
    }
    Ok((args, project))
}

// @mara implements REQ-NODE-LIBRARY
/// Runs the document operation whose tool is `name` with `given` for a client embedded in another
/// program, the Node addon, as a tool call of `mara mcp` runs: through the daemon of this host's
/// build, or in-process, which then starts one, or always in-process in direct mode: `direct`,
/// `CI` or `MARA_NO_DAEMON=1` ([`super::client::direct_mode`]). The client holds one project:
/// `project`, else the one found upward from `cwd`, the program's working directory when the call
/// was made; so a `project` parameter is refused. `given` is an object, or null for none. The
/// reply is the JSON object that `--format json` prints, and the request's work, or the daemon's
/// for its session, is added to `work`.
///
/// The call never changes the process's state: it reads the umask that a request to the daemon
/// carries from `/proc/self/status` only, and runs in-process where that file does not tell it
/// ([`mara::caller::unchanged_caller`]); in direct mode it reads none, since the process's own
/// umask applies.
#[cfg(not(target_arch = "wasm32"))]
pub fn call(
    name: &str,
    given: &Value,
    project: Option<PathBuf>,
    cwd: PathBuf,
    direct: bool,
    work: &mut mara_engine::work::WorkCounts,
) -> super::Reply {
    let (operation, run, args) = match bound(name, given) {
        Ok(call) => call,
        Err(failure) => return super::Reply::new(Err(failure), true),
    };
    let caller = match super::client::direct_mode(direct) {
        true => None,
        false => mara::caller::unchanged_caller(),
    };
    let mut context = Context {
        work,
        now: std::time::SystemTime::now(),
        project,
        cwd: Ok(cwd),
        direct: caller.is_none(),
        // Read only by a request to the daemon, which direct mode never sends.
        caller: caller.unwrap_or_else(|| mara::caller::Caller {
            umask: 0,
            temp_dir: std::env::temp_dir(),
        }),
        session: None,
    };
    super::client::request(operation, run, &mut context, &args, true)
}

/// A string parameter's value.
fn string<'v>(name: &str, value: &'v Value) -> Result<&'v str, Failure> {
    match value {
        Value::String(text) => Ok(text),
        _ => Err(rejected(format!("`{name}` is a string"))),
    }
}

/// One value of `option`, as the CLI would have read it.
fn scalar<'v>(option: &Opt, value: &'v Value) -> Result<Cow<'v, str>, Failure> {
    match (option.kind, value) {
        (Kind::Integer, Value::Number(number)) if number.is_i64() || number.is_u64() => {
            Ok(number.to_string().into())
        }
        (Kind::Integer, _) => Err(rejected(format!("`{}` is a whole number", option.name))),
        (_, value) => string(option.name, value).map(Cow::Borrowed),
    }
}

/// The inputs that the parameter `name` passes: an object from each input's name to one value as a
/// string, or to a list of rows. A string is always one value: MCP passes rows, not files. The
/// rows, or the values of an input of one column, are checked with the request's other inputs.
fn inputs(name: &str, value: &Value) -> Result<Vec<(String, Supplied)>, Failure> {
    let refuse = || {
        rejected(format!(
            "`{name}` is an object from each input's name to a string or to a list of rows"
        ))
    };
    let Value::Object(map) = value else {
        return Err(refuse());
    };
    let mut supplied = Vec::with_capacity(map.len());
    for (input, value) in map {
        let value = match value {
            Value::String(text) => Supplied::Inline(text.clone()),
            Value::Array(_) => Supplied::Rows(value.clone()),
            _ => return Err(refuse()),
        };
        supplied.push((input.clone(), value));
    }
    Ok(supplied)
}

/// Rejected arguments: nothing ran.
pub(super) fn rejected(message: String) -> Failure {
    Failure {
        status: REJECTED,
        ..Failure::new("invalid-argument", message)
    }
}
