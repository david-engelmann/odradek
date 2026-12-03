//! The proof rules, the classification, and the scan document.

use std::collections::HashMap;

use crate::bignum::BigNum;
use crate::errors::{Error, Result};
use crate::pytext::PyStr;
use crate::snapshot::{Entry, IN_FLIGHT, MAX_WHOLE_DIGITS, Snapshot};

/// The proof-rule outcome when the recorded fact meets the rule.
pub const SATISFIED: &str = "satisfied";
/// The proof-rule outcome when the recorded fact goes against the rule.
pub const CONTRADICTED: &str = "contradicted";
/// The proof-rule outcome when the snapshot records nothing the rule
/// can read.
pub const UNKNOWN: &str = "unknown";

/// The classification of an unfinished entry whose last signal is still
/// within one signal interval of the snapshot time.
pub const LIVE: &str = "live";
/// The classification of an unfinished entry that is not live and whose
/// three proof rules are not all satisfied.
pub const SUSPECT: &str = "suspect";
/// The classification of an unfinished entry that is not live and whose
/// three proof rules are all satisfied.
pub const PROVEN: &str = "proven zombie";
/// The classification of an entry whose recorded state is `finished`.
pub const SETTLED: &str = "settled";

/// The signal-age proof threshold is the entry's signal interval
/// multiplied by this value.
pub const PROOF_MULTIPLE: u32 = 3;

/// The line the port prints when a computed count passes the
/// digit limit in print, its own one line standing where the
/// oracle printed a traceback.
pub const COMPUTED_DIGIT_LINE: &str = "odradek: a computed count exceeded the integer digit limit";

/// The digit limit binds the print of a computed count as it
/// binds a conversion (ZH-31). A computed count whose decimal
/// form carries more digits than the limit raises the
/// uncaught family at the print that would carry it.
pub fn check_computed(value: &BigNum) -> Result<()> {
    if value.as_str().len() > MAX_WHOLE_DIGITS {
        return Err(Error::Uncaught(COMPUTED_DIGIT_LINE.to_string()));
    }
    Ok(())
}

/// One proof rule's outcome for one entry, with the recorded
/// fact the outcome rests on.
#[derive(Clone, Debug, PartialEq)]
pub struct RuleVerdict {
    /// One of `SATISFIED`, `CONTRADICTED`, or `UNKNOWN`.
    pub status: &'static str,
    /// The recorded fact the outcome rests on.
    pub fact: String,
}

/// The classification of one entry with its three rule
/// verdicts.
#[derive(Clone, Debug, PartialEq)]
pub struct Verdict<'a> {
    /// The classified entry.
    pub entry: &'a Entry,
    /// One of `LIVE`, `SUSPECT`, `PROVEN`, or `SETTLED`.
    pub classification: &'static str,
    /// The signal-age rule verdict.
    pub signal: RuleVerdict,
    /// The owner rule verdict.
    pub owner: RuleVerdict,
    /// The in-flight rule verdict.
    pub in_flight: RuleVerdict,
}

impl Verdict<'_> {
    /// The three rule verdicts in the order the documents
    /// print them.
    pub fn rules(&self) -> [&RuleVerdict; 3] {
        [&self.signal, &self.owner, &self.in_flight]
    }
}

fn signal_rule(snapshot: &Snapshot, entry: &Entry) -> Result<RuleVerdict> {
    let threshold = entry.signal_interval.mul_small(PROOF_MULTIPLE);
    let Some(last_signal) = &entry.last_signal else {
        return Ok(RuleVerdict {
            status: UNKNOWN,
            fact: "no signal is recorded for this entry".to_string(),
        });
    };
    // The fact string prints the threshold, so the print
    // limit is checked where the oracle's formatting raises,
    // at the classification of this entry (ZH-31). An entry
    // with no recorded signal prints no threshold and the
    // check never runs for it.
    check_computed(&threshold)?;
    let age = snapshot.time.sub(last_signal);
    if age >= threshold {
        Ok(RuleVerdict {
            status: SATISFIED,
            fact: format!(
                "signal age {age} seconds reaches the proof threshold of {threshold} seconds"
            ),
        })
    } else {
        Ok(RuleVerdict {
            status: CONTRADICTED,
            fact: format!(
                "signal age {age} seconds is under the proof threshold of {threshold} seconds"
            ),
        })
    }
}

fn owner_rule(index: &HashMap<&PyStr, &Entry>, entry: &Entry) -> RuleVerdict {
    let Some(owner_id) = &entry.owner else {
        return RuleVerdict {
            status: UNKNOWN,
            fact: "no owner reference is recorded for this entry".to_string(),
        };
    };
    match index.get(owner_id).copied() {
        None => RuleVerdict {
            status: SATISFIED,
            fact: format!("owner {owner_id} is absent from the snapshot"),
        },
        Some(owner) if owner.state == "finished" => RuleVerdict {
            status: SATISFIED,
            fact: format!("owner {owner_id} is recorded finished"),
        },
        Some(_) => RuleVerdict {
            status: CONTRADICTED,
            fact: format!("owner {owner_id} is recorded running"),
        },
    }
}

/// The holds tokens in the printed order, sorted as the
/// oracle's string order sorts them.
pub fn sorted_holds(entry: &Entry) -> Vec<PyStr> {
    let mut holds = entry.holds.clone();
    holds.sort();
    holds
}

/// The holds tokens in their printed joined form.
pub fn holds_text(entry: &Entry) -> String {
    let separator = PyStr::from_str(", ");
    PyStr::join(&sorted_holds(entry), &separator).to_display()
}

fn in_flight_rule(_snapshot: &Snapshot, entry: &Entry) -> RuleVerdict {
    if entry.holds.iter().any(|token| token == &IN_FLIGHT) {
        return RuleVerdict {
            status: CONTRADICTED,
            fact: format!("holds {} including the in-flight marker", holds_text(entry)),
        };
    }
    if entry.holds.is_empty() {
        return RuleVerdict {
            status: SATISFIED,
            fact: "the entry holds nothing and carries no in-flight marker".to_string(),
        };
    }
    RuleVerdict {
        status: SATISFIED,
        fact: format!("holds {} with no in-flight marker", holds_text(entry)),
    }
}

/// Classify one entry under the proof rules and nothing else.
///
/// The one entry form builds the snapshot's entry index for
/// its one classification, on the same terms classify builds
/// it once for the whole snapshot (ZH-58).
pub fn classify_entry<'a>(snapshot: &'a Snapshot, entry: &'a Entry) -> Result<Verdict<'a>> {
    let index = snapshot.entry_index();
    classify_entry_with_index(snapshot, entry, &index)
}

/// Classify one entry with the snapshot's entry index
/// standing built, so a reader classifying many entries, or
/// resolving an owner inside one classification, reads every
/// owner through the one index and never searches the entry
/// list (ZH-58).
pub(crate) fn classify_entry_with_index<'a>(
    snapshot: &'a Snapshot,
    entry: &'a Entry,
    index: &HashMap<&PyStr, &Entry>,
) -> Result<Verdict<'a>> {
    let signal = signal_rule(snapshot, entry)?;
    let owner = owner_rule(index, entry);
    let in_flight = in_flight_rule(snapshot, entry);
    let live = match &entry.last_signal {
        Some(last_signal) => snapshot.time.sub(last_signal) < entry.signal_interval,
        None => false,
    };
    let all_satisfied = [&signal, &owner, &in_flight]
        .iter()
        .all(|rule| rule.status == SATISFIED);
    let classification = if entry.state == "finished" {
        SETTLED
    } else if live {
        LIVE
    } else if all_satisfied {
        PROVEN
    } else {
        SUSPECT
    };
    Ok(Verdict {
        entry,
        classification,
        signal,
        owner,
        in_flight,
    })
}

/// Classify every entry in the snapshot, in recorded order.
///
/// The entry index is built once, before any entry is
/// classified, and lives until every entry stands
/// classified, so the owner rule reads through it and no
/// entry's classification searches the list again (ZH-58).
pub fn classify(snapshot: &Snapshot) -> Result<Vec<Verdict<'_>>> {
    let index = snapshot.entry_index();
    snapshot
        .entries
        .iter()
        .map(|entry| classify_entry_with_index(snapshot, entry, &index))
        .collect()
}

fn label(status: &str) -> &'static str {
    match status {
        SATISFIED => "evidence for",
        CONTRADICTED => "evidence against",
        _ => "missing",
    }
}

/// The three evidence lines of a verdict, one per proof rule.
pub fn evidence_lines(verdict: &Verdict) -> Vec<String> {
    verdict
        .rules()
        .iter()
        .map(|rule| format!("{} {}", label(rule.status), rule.fact))
        .collect()
}

/// Render the scan document as deterministic text.
pub fn format_scan(snapshot: &Snapshot, verdicts: &[Verdict]) -> String {
    let mut counts = [0usize; 4];
    for verdict in verdicts {
        match verdict.classification {
            LIVE => counts[0] += 1,
            SUSPECT => counts[1] += 1,
            PROVEN => counts[2] += 1,
            _ => counts[3] += 1,
        }
    }
    let mut lines = vec![
        format!("snapshot {}", snapshot.time),
        format!(
            "counts live {} suspect {} proven {} settled {}",
            counts[0], counts[1], counts[2], counts[3]
        ),
    ];
    let mut listed: Vec<&Verdict> = verdicts
        .iter()
        .filter(|verdict| verdict.classification == PROVEN || verdict.classification == SUSPECT)
        .collect();
    listed.sort_by(|left, right| {
        let rank = |verdict: &Verdict| {
            if verdict.classification == PROVEN {
                0
            } else {
                1
            }
        };
        rank(left)
            .cmp(&rank(right))
            .then_with(|| left.entry.id.cmp(&right.entry.id))
    });
    for verdict in listed {
        let word = if verdict.classification == PROVEN {
            "zombie"
        } else {
            "suspect"
        };
        lines.push(format!("{word} {}", verdict.entry.id));
        for line in evidence_lines(verdict) {
            lines.push(format!("  {line}"));
        }
    }
    lines.join("\n") + "\n"
}
