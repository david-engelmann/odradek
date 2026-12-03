# How odradek works

Odradek answers one question about a recorded compute cluster. Which entries are proven dead, which are only suspected, and what is the reversible first step for each proven one. It reads the snapshot files it is handed, applies three mechanical proof rules to every entry, and prints documents. It executes nothing against any cluster.

[CONTRACT.md](../CONTRACT.md) is the specification. This page is a reader's guide to it, and where the two differ the contract wins.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="media/odradek-plan-half-1-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="media/odradek-plan-half-1-light.svg">
    <img alt="odradek plan refusal for half-1 in examples/snapshot.txt, captured from the first run" src="media/odradek-plan-half-1-light.svg" width="976">
  </picture>
</p>

## In this tree

| Document | What it covers |
|---|---|
| This page | The snapshot format, the three proof rules and the four classifications, the scan, plan, and observation documents, the kill call fixtures, and the exit codes |
| [../examples/README.md](../examples/README.md) | The committed snapshots and fixtures, and the output each command prints for them |
| [media/odradek-plan-half-1-light.svg](media/odradek-plan-half-1-light.svg) | Captured output of `./target/debug/odradek plan examples/snapshot.txt half-1`, the first run |
| [../CONTRACT.md](../CONTRACT.md) | The specification every behaviour is held to |

## The snapshot

A snapshot records one cluster at one moment on one clock. It opens with a header line giving the snapshot time in whole seconds, followed by entry blocks in any order.

```
snapshot <time>
entry <identifier>
kind process | run
starter <token>
state running | finished
signal-interval <seconds>
last-signal <time> | none
holds <token>,<token>,... | none
owner <identifier> | none
```

Every entry block carries each field exactly once, in any order after its opening line. Every line is read with the whitespace around it stripped, and a line that is then empty or starts with `#` is ignored. The token `in-flight` inside a holds list is the in-flight marker. Every time is a whole number of seconds on the snapshot clock, so every age is an integer subtraction and no date parsing stands between the recording and the verdict.

A snapshot that breaks the format is refused with one error line naming the source and the defect. That covers a missing or duplicated header, an entry before the header, an unknown or duplicated or missing field, a duplicated identifier, a signal interval that is not positive, a last signal later than the snapshot time, and an unknown kind or state.

The committed [example snapshot](../examples/snapshot.txt) carries eight entries.

## The three proof rules

Each rule returns satisfied, contradicted, or unknown for each running entry.

| Rule | Satisfied | Contradicted | Unknown |
|---|---|---|---|
| signal | the last signal is at least three signal intervals old | a signal is recorded and is younger than that | no signal is recorded |
| owner | the owner is recorded finished, or no entry carries the owner identifier | the owner is recorded running | no owner is recorded |
| in-flight | the holds list carries no in-flight marker | the holds list carries the in-flight marker | never, because holds is always recorded |

## The four classifications

- An entry recorded finished is settled, whatever its rules report.
- A running entry whose last signal is younger than one signal interval is live.
- A running entry that satisfies all three rules is a proven zombie.
- Every other running entry is a suspect, and a suspect is never reported as a zombie.

## The scan

`odradek scan <snapshot>` prints the snapshot line, a counts line with the live, suspect, proven, and settled counts, and one block for every proven zombie and every suspect. Proven zombies come first, then suspects, each group sorted by identifier. Every block carries exactly three evidence lines, one per rule. A satisfied rule prints as `evidence for`, a contradicted rule as `evidence against`, and an unknown rule as `missing`, and each line names the recorded fact behind it. Holds tokens print sorted, so the output does not depend on the order the recording wrote them in.

The committed [scan output](../examples/scan.txt) is what the scan prints for the example snapshot.

## The plan

`odradek plan <snapshot> <entry>` prints a quarantine plan for one proven zombie. The plan restates the three evidence lines of the proof, lists its steps with every step marked reversible, states an observation window of ten signal intervals, states the escalation condition, and closes by stating that the tool executes nothing. The escalation condition only says that a kill proposal may be drafted in a later round, and the plan never escalates itself.

A plan for an entry that is live, suspect, or settled, or that the snapshot does not carry, is refused with one error line naming the entry and the reason.

```console
$ ./target/debug/odradek plan examples/snapshot.txt live-1
error: a plan for live-1 is refused, the entry is classified live, and a plan is written only for a proven zombie
```

With no entry named, `odradek plan <snapshot>` prints an estate plan, one plan block for every proven zombie in scan order between an opening and a closing line.

### Kill call fixtures

With `--fixtures <directory>`, the plan asks an offline kill call about the proven zombie it names. The kill call is answered only from recorded judgment fixtures in that directory, one JSON file per judgment, each pairing a request built from the entry's proof with a response. A response is either a choice of quarantine, watch, or spare with a confidence and probabilities, or an abstention.

An answer is trusted only when it is well formed and its confidence is at least 0.6. A trusted answer adds two verdict lines to the plan before the closing line. A quarantine verdict marks the plan ready for an operator to approve, and any other verdict leaves the plan unadvanced. An abstention, an answer under the threshold, and no matching fixture all leave the plan exactly as it is written without fixtures. A malformed fixture is different: a fixture file outside the recorded shape, such as a choice response with no confidence, is refused while the directory loads, even when it does not match the entry, and the command prints no plan and exits with status 2. A malformed answer handed back by any other judgment source the library is given leaves the plan exactly as it is written. A verdict never approves or performs any part of the plan.

```sh
./target/debug/odradek plan examples/snapshot.txt stale-2 --fixtures fixtures
```

The last three lines of that plan read as follows.

```text
kill call verdict watch with confidence 0.8
verdict leaves this plan unadvanced, no action follows from this answer, and the plan stands as written for an operator to read
executes nothing, this plan is a document and the tool performs no part of it
```

## The observation report

`odradek observe <earlier> <later> <entry>` reads the outcome of the watch a plan set. The earlier snapshot is the one the plan was written from, and the entry must be a proven zombie there. The later snapshot must be recorded after it.

The report names both snapshot times, the elapsed seconds, and the observation window, which is ten signal intervals as the earlier entry records them. While the elapsed time is short of the window the outcome is `watch still running` and no verdict is given. Once the window is reached the report gives exactly one verdict.

- `quarantine broken` when the later snapshot records a last signal later than the earlier one, or records the owner running.
- `quarantine held` otherwise, including when the entry is absent from the later snapshot.

The verdict reads the later snapshot's recorded facts alone and never its classification. The committed [observation output](../examples/observation.txt) is the report for stale-1 across the two example snapshots.

## Exit codes

| Status | Meaning |
|---|---|
| 0 | the document printed |
| 2 | a refusal, an input that cannot be read or breaks the format, or a malformed invocation |
| 1 | a reader ceiling or the digit limit was reached, an argument arrived as a list where a single path or entry identifier was expected (as in `odradek plan -- examples/snapshot.txt --` or `odradek observe -- examples/snapshot.txt -- stale-1`, after the snapshot named before it is read), or a document of 8192 bytes or more could not finish printing |
| 120 | a line could not be printed because its output stream was already gone |

Documents print to the standard output and error lines to the standard error. Every command reads only the files it is handed and writes to no file.
