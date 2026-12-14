//! The outcome of a gate for the items a request names.

use std::collections::{HashMap, HashSet};

use crate::config::{Consumer, Entry, Named};
use crate::facts::Value;
use crate::snapshot::Snapshot;

use super::Rows;

/// The outcome of a gate, or of one item it judges.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Passed,
    Failed,
    Unavailable,
    /// No subject row: the gate cannot judge the item. Never the outcome of a whole gate.
    NotApplicable,
}

impl Outcome {
    /// Its name in a result.
    pub fn name(self) -> &'static str {
        match self {
            Outcome::Passed => "passed",
            Outcome::Failed => "failed",
            Outcome::Unavailable => "unavailable",
            Outcome::NotApplicable => "not-applicable",
        }
    }
}

/// What a relation of a gate says of an item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Subject,
    Condition,
    Unavailable,
}

impl Role {
    /// Its name in a result.
    pub fn name(self) -> &'static str {
        match self {
            Role::Subject => "subject",
            Role::Condition => "condition",
            Role::Unavailable => "unavailable",
        }
    }
}

/// A row of one of the gate's relations about an item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GateRow {
    pub relation: String,
    pub role: Role,
    pub values: Vec<Value>,
}

/// The outcome of one named item, with the rows that caused it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ItemOutcome {
    /// The item's index in the snapshot.
    pub item: usize,
    pub outcome: Outcome,
    pub rows: Vec<GateRow>,
}

/// The outcome of a gate request.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GateOutcome {
    /// Passed when every item passed; failed when one failed or is not applicable; unavailable
    /// otherwise.
    pub outcome: Outcome,
    /// In the order the request names them.
    pub items: Vec<ItemOutcome>,
}

// @mara implements ADR-MARA-COMPUTES-GATE-OUTCOME
// @mara implements REQ-NEAR-LINEAR-SCALING
// @mara implements REQ-PROGRAM-FAULTS-REPORTED
// @mara implements REQ-UNAVAILABLE-NOT-PARTIAL
/// Judges each of `items` by the rows of the gate `entry`'s relations whose first column is the
/// item's MID: none in a subject relation, not applicable; any in a condition relation, failed;
/// otherwise any in an unavailable relation, unavailable; otherwise passed. Each item lists the
/// rows that caused its outcome: none, the condition rows, the unavailable rows or the subject
/// rows. `rows` is `None` when the evaluation has no rows, a fault: then the gate and every item
/// are unavailable, never passed (REQ-PROGRAM-FAULTS-REPORTED). Not a gate: every item
/// unavailable.
pub fn judge(
    entry: &Entry,
    rows: Option<&Rows>,
    items: &[usize],
    snapshot: &Snapshot,
) -> GateOutcome {
    let mut judged: Vec<_> = items
        .iter()
        .map(|&item| ItemOutcome {
            item,
            outcome: Outcome::Unavailable,
            rows: Vec::new(),
        })
        .collect();
    if let (
        Some(rows),
        Consumer::Gate {
            subjects,
            conditions,
            unavailable,
        },
    ) = (rows, &entry.consumer)
    {
        let mids: HashSet<_> = items
            .iter()
            .map(|&item| snapshot.item(item).mid.as_str())
            .collect();
        let about = |relations: &[Named]| {
            let mut found: HashMap<&str, Vec<(usize, &Vec<Value>)>> = HashMap::new();
            for (index, relation) in relations.iter().enumerate() {
                let Some(all) = rows.relations.get(&relation.name) else {
                    continue;
                };
                for row in all {
                    if let Some(Value::Symbol(mid)) = row.first()
                        && mids.contains(mid.as_str())
                    {
                        found.entry(mid).or_default().push((index, row));
                    }
                }
            }
            for own in found.values_mut() {
                own.sort_by(|(i, a), (j, b)| i.cmp(j).then_with(|| super::compare_rows(a, b)));
            }
            found
        };
        let subject = about(subjects);
        let condition = about(conditions);
        let missing = about(unavailable);
        for item in &mut judged {
            let mid = snapshot.item(item.item).mid.as_str();
            let Some(subject) = subject.get(mid) else {
                item.outcome = Outcome::NotApplicable;
                continue;
            };
            let (outcome, role, relations, own) = if let Some(rows) = condition.get(mid) {
                (Outcome::Failed, Role::Condition, conditions, rows)
            } else if let Some(rows) = missing.get(mid) {
                (Outcome::Unavailable, Role::Unavailable, unavailable, rows)
            } else {
                (Outcome::Passed, Role::Subject, subjects, subject)
            };
            item.outcome = outcome;
            item.rows = own
                .iter()
                .map(|&(index, values)| GateRow {
                    relation: relations[index].name.clone(),
                    role,
                    values: values.clone(),
                })
                .collect();
        }
    }
    let items = judged;
    let outcome = if items.iter().all(|item| item.outcome == Outcome::Passed) {
        Outcome::Passed
    } else if items
        .iter()
        .any(|item| matches!(item.outcome, Outcome::Failed | Outcome::NotApplicable))
    {
        Outcome::Failed
    } else {
        Outcome::Unavailable
    };
    GateOutcome { outcome, items }
}
