//! Reporter profiles (ADR-REPORTER-PROFILES in `docs/results.mara.md`): `reporters.toml` says
//! where a report holds each value, and a profile reads the cases of a report with it.

use roxmltree::{Document, Node};
use toml::de::{DeTable, DeValue};

/// The profiles this build ships.
const REPORTERS: &str = include_str!("reporters.toml");

/// What one attempt of a case came to. Of several results that did not pass, the first one here is
/// the worst.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Outcome {
    Pass,
    Fail,
    Error,
    Skipped,
}

impl Outcome {
    const ALL: [Outcome; 4] = [
        Outcome::Pass,
        Outcome::Fail,
        Outcome::Error,
        Outcome::Skipped,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Outcome::Pass => "pass",
            Outcome::Fail => "fail",
            Outcome::Error => "error",
            Outcome::Skipped => "skipped",
        }
    }
}

/// A case of a report, with an outcome for each attempt, the first execution first. `binary`,
/// `class`, `file` and `line` are empty when the profile has no path for them, and the last three
/// also when the report has no value.
#[derive(Debug, PartialEq, Eq)]
pub struct Case<'d> {
    pub run: &'d str,
    pub test: &'d str,
    pub binary: &'d str,
    pub class: &'d str,
    pub file: &'d str,
    pub line: &'d str,
    pub attempts: Vec<Outcome>,
}

/// Where a value stands, from a `testcase` element: the XPath forms that the profiles use.
enum ValuePath {
    /// `@<attribute>`
    Own { attribute: String },
    /// `ancestor::<element>[1]/@<attribute>`
    Ancestor { element: String, attribute: String },
}

impl ValuePath {
    fn parse(text: &str) -> Option<ValuePath> {
        if let Some(attribute) = text.strip_prefix('@') {
            let attribute = attribute.to_owned();
            return Some(ValuePath::Own { attribute });
        }
        let (element, attribute) = text.strip_prefix("ancestor::")?.split_once("[1]/@")?;
        Some(ValuePath::Ancestor {
            element: element.to_owned(),
            attribute: attribute.to_owned(),
        })
    }

    /// The value for `case`, or what is missing: an empty value names nothing, so it is missing
    /// too.
    fn read<'d>(&self, case: Node<'d, '_>) -> Result<&'d str, String> {
        let (holder, attribute) = match self {
            ValuePath::Own { attribute } => (Some(case), attribute),
            ValuePath::Ancestor { element, attribute } => {
                let mut ancestors = case.ancestors().skip(1);
                let holder = ancestors.find(|node| node.has_tag_name(element.as_str()));
                (holder, attribute)
            }
        };
        holder
            .and_then(|node| node.attribute(attribute.as_str()))
            .filter(|value| !value.is_empty())
            .ok_or_else(|| match self {
                ValuePath::Own { attribute } => format!("has no `{attribute}`"),
                ValuePath::Ancestor { element, attribute } => {
                    format!("is in no `{element}` with a `{attribute}`")
                }
            })
    }
}

/// The outcome that each child element of a `testcase` stands for, by its name.
struct Outcomes(Vec<(String, Outcome)>);

impl Outcomes {
    fn of(&self, element: Node) -> Option<Outcome> {
        let found = self
            .0
            .iter()
            .find(|(name, _)| element.has_tag_name(&**name));
        found.map(|(_, outcome)| *outcome)
    }
}

/// How to read the reports of one runner.
pub struct Profile {
    root: String,
    run: ValuePath,
    test: ValuePath,
    binary: Option<ValuePath>,
    class: Option<ValuePath>,
    file: Option<ValuePath>,
    line: Option<ValuePath>,
    result: Outcomes,
    earlier: Outcomes,
    later: Outcomes,
}

impl Profile {
    /// The profile that `--reporter <name>` names.
    pub fn named(name: &str) -> Result<Profile, String> {
        let reporters = DeTable::parse(REPORTERS).expect("the shipped profiles are TOML");
        let reporters = reporters.get_ref();
        Profile::load(reporters, name).ok_or_else(|| {
            let known: Vec<String> = (reporters.keys())
                .filter(|name| Profile::load(reporters, name.get_ref()).is_some())
                .map(|name| format!("`{}`", name.get_ref()))
                .collect();
            format!(
                "`{name}` is no reporter that Mara reads: {}",
                known.join(", ")
            )
        })
    }

    /// The profile `name`, unless it is unknown or only a base for others.
    fn load(reporters: &DeTable, name: &str) -> Option<Profile> {
        let text = |key| match value(reporters, name, key)? {
            DeValue::String(text) => Some(text.as_ref()),
            _ => None,
        };
        let path = |key| ValuePath::parse(text(key)?);
        let outcomes = |key| {
            let Some(DeValue::Table(children)) = value(reporters, name, key) else {
                return Some(Outcomes(Vec::new()));
            };
            let outcome = |value: &DeValue| {
                let named = |outcome: &Outcome| value.as_str() == Some(outcome.name());
                Outcome::ALL.into_iter().find(named)
            };
            let children = children.iter().map(|(child, value)| {
                Some((child.get_ref().to_string(), outcome(value.get_ref())?))
            });
            Some(Outcomes(children.collect::<Option<_>>()?))
        };
        Some(Profile {
            root: text("root")?.to_owned(),
            run: path("run")?,
            test: path("test")?,
            binary: path("binary"),
            class: path("class"),
            file: path("file"),
            line: path("line"),
            result: outcomes("result")?,
            earlier: outcomes("earlier")?,
            later: outcomes("later")?,
        })
    }

    /// Every case of `report`, in its order, or the line and the reason why it is no report of
    /// this runner.
    pub fn cases<'d>(&self, report: &'d Document) -> Result<Vec<Case<'d>>, String> {
        let line = |node: Node| report.text_pos_at(node.range().start).row;
        let root = report.root_element();
        if !root.has_tag_name(self.root.as_str()) {
            return Err(format!(
                "line {}: the root element is `{}`, not `{}`",
                line(root),
                root.tag_name().name(),
                self.root
            ));
        }
        (root.descendants())
            .filter(|node| node.has_tag_name("testcase"))
            .map(|node| {
                let read = |path: &ValuePath| {
                    path.read(node)
                        .map_err(|why| format!("line {}: the `testcase` {why}", line(node)))
                };
                let optional = |path: &Option<ValuePath>| {
                    let value = path.as_ref().and_then(|path| path.read(node).ok());
                    value.unwrap_or_default()
                };
                Ok(Case {
                    run: read(&self.run)?,
                    test: read(&self.test)?,
                    binary: self.binary.as_ref().map_or(Ok(""), read)?,
                    class: optional(&self.class),
                    file: optional(&self.file),
                    line: optional(&self.line),
                    attempts: self.attempts(node),
                })
            })
            .collect()
    }

    fn attempts(&self, case: Node) -> Vec<Outcome> {
        let all = |outcomes: &Outcomes| -> Vec<Outcome> {
            let children = case.children().filter_map(|child| outcomes.of(child));
            children.collect()
        };
        let own = all(&self.result).into_iter().min();
        let mut attempts = all(&self.earlier);
        attempts.push(own.unwrap_or(Outcome::Pass));
        attempts.extend(all(&self.later));
        attempts
    }
}

/// The value of `key` in the profile `name`, or else in the one it extends.
fn value<'t, 'i>(reporters: &'t DeTable<'i>, name: &str, key: &str) -> Option<&'t DeValue<'i>> {
    let profile = reporters.get(name)?.get_ref().as_table()?;
    if let Some(value) = profile.get(key) {
        return Some(value.get_ref());
    }
    let base = profile.get("extends")?.get_ref().as_str()?;
    value(reporters, base, key)
}
