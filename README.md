# odradek

Hunter agents stalk a compute cluster for zombie workloads, idle services, forgotten namespaces, and load balancers serving nobody. Nothing is deleted on suspicion; every target is proven dead first.

Odradek is a command line tool that works from recorded cluster snapshots and nothing else. It reads one snapshot file it is handed, classifies every entry by three mechanical proof rules over its recorded signal, owner, and in-flight evidence, and prints a scan listing every suspect and proven zombie with the evidence behind its classification. It also prints a reversible quarantine plan for one proven zombie or an estate plan covering every proven zombie in a snapshot, and an observation report that reads the outcome of a plan watch from a later snapshot. It executes nothing against any cluster, and the first action any plan describes is a reversible quarantine.

[![CI](https://github.com/david-engelmann/odradek/actions/workflows/ci.yml/badge.svg)](https://github.com/david-engelmann/odradek/actions/workflows/ci.yml) [![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

```console
$ ./target/debug/odradek scan examples/snapshot.txt
snapshot 100000
counts live 2 suspect 3 proven 2 settled 1
zombie stale-1
  evidence for signal age 3600 seconds reaches the proof threshold of 360 seconds
  evidence for owner done-run is recorded finished
  evidence for holds cache with no in-flight marker
zombie stale-2
  evidence for signal age 1000 seconds reaches the proof threshold of 180 seconds
  evidence for owner ghost-7 is absent from the snapshot
  evidence for the entry holds nothing and carries no in-flight marker
suspect busy-1
  evidence against signal age 150 seconds is under the proof threshold of 180 seconds
  evidence against owner boss-run is recorded running
  evidence against holds cache, in-flight including the in-flight marker
suspect half-1
  evidence for signal age 5000 seconds reaches the proof threshold of 900 seconds
  missing no owner reference is recorded for this entry
  evidence for holds reports with no in-flight marker
suspect quiet-1
  missing no signal is recorded for this entry
  missing no owner reference is recorded for this entry
  evidence for the entry holds nothing and carries no in-flight marker
```

## Run it

Clone the repository, build it, and ask for a quarantine plan for half-1, an entry in the committed example snapshot that has gone quiet but records no owner. One of its three proof rules has nothing to read, so it stays a suspect, and the plan is refused.

```sh
git clone https://github.com/david-engelmann/odradek.git
cd odradek
cargo build --quiet
./target/debug/odradek plan examples/snapshot.txt half-1
```

```text
error: a plan for half-1 is refused, the entry is classified suspect, and a plan is written only for a proven zombie
```

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/media/odradek-plan-half-1-dark.svg">
    <source media="(prefers-color-scheme: light)" srcset="docs/media/odradek-plan-half-1-light.svg">
    <img alt="odradek plan refusal for half-1 in examples/snapshot.txt, captured from the command above" src="docs/media/odradek-plan-half-1-light.svg" width="976">
  </picture>
</p>

The refusal goes to the standard error and the exit status is 2. Asked for stale-1 instead, `./target/debug/odradek plan examples/snapshot.txt stale-1` prints the quarantine plan the quickstart below shows.

## Scope and boundaries

| odradek does | odradek does not |
|---|---|
| Read the snapshot files and the fixtures directory it is handed | Connect to a live cluster or read any other file |
| Classify every entry as live, suspect, proven zombie, or settled by three proof rules | List an entry as a zombie when any of its three rules is unmet |
| Print three evidence lines for every listed entry, one per proof rule | List an entry without the recorded fact behind each verdict |
| Print a quarantine plan whose every step is reversible, for a proven zombie only | Write a plan for an entry that is live, suspect, settled, or absent |
| Record a trusted kill call verdict from a recorded fixture on the plan | Approve a plan, escalate it, or treat an advanced plan as approved |
| Read the outcome of a watch from a later snapshot | Lift, extend, or carry out a quarantine |
| Refuse a malformed or unreadable input with one error line | Write to any file or print a partial document from a refused input |

## Related repos

These tools sit beside odradek in the same fleet operations group. Each one reads recorded files and works on its own.

- [thirdshift](https://github.com/david-engelmann/thirdshift) runs a stocked backlog of agent tasks through a usage window and writes a morning brief of the run.
- [cuesheet](https://github.com/david-engelmann/cuesheet) lists the actions an agent harness can take at one recorded decision point, with the evidence for each.
- [forkdrift](https://github.com/david-engelmann/forkdrift) tells whether two recorded artifacts that state the same interface diverge, and reconciles the divergences over recorded branch states.
- [muda](https://github.com/david-engelmann/muda) charges reverted diffs, redone tasks, and fix-forwards to the instruction that caused them.
- [paceghost](https://github.com/david-engelmann/paceghost) reads recorded task runs and field days and prints reports over them.
- [deadheat](https://github.com/david-engelmann/deadheat) races two attempts at the same task and decides the winner from the recorded results.

## Docs

- [How odradek works](docs/README.md) covers the snapshot format, the three proof rules and the four classifications, the scan, plan, and observation documents, the kill call fixtures, and the exit codes.
- [examples/](examples/README.md) lists the committed snapshots and fixtures and the output each command prints for them.
- [docs/media/](docs/media/odradek-plan-half-1-light.svg) holds a captured run of the plan command shown above.
- [CONTRACT.md](CONTRACT.md) is the specification every behaviour is held to.

## Install

Odradek is a Rust crate that builds from source with cargo.

```sh
git clone https://github.com/david-engelmann/odradek.git
cd odradek
cargo build
```

The binary lands at target/debug/odradek, and the test suite runs with `cargo test`. The build needs a Unix environment such as Linux, macOS, or WSL on Windows.

## Quickstart

The smallest complete run prints a quarantine plan for one proven zombie in the committed example snapshot.

```console
$ ./target/debug/odradek plan examples/snapshot.txt stale-1
quarantine plan for stale-1
classification proven zombie
proof
  evidence for signal age 3600 seconds reaches the proof threshold of 360 seconds
  evidence for owner done-run is recorded finished
  evidence for holds cache with no in-flight marker
step 1 reversible, detach stale-1 from scheduler-1 so no new work reaches it
step 2 reversible, fence the recorded holds, cache, so nothing else claims them while the entry is watched
step 3 reversible, hold the quarantine for the observation window and watch for any signal from stale-1
observation window 1200 seconds
escalation, if stale-1 shows no signal for the whole observation window and no owner comes forward, a kill proposal may be drafted in a later round, and this plan never escalates itself
executes nothing, this plan is a document and the tool performs no part of it
```

## Usage

### scan

`odradek scan <snapshot>` classifies every entry in the snapshot and prints the snapshot line, the counts line, and one block for every suspect and every proven zombie, as the block at the top of this page shows. Each block carries exactly three evidence lines, one for each proof rule, naming the recorded fact the classification rests on. Entries classified live or settled are counted and never listed, and a snapshot with no suspects and no proven zombies prints the snapshot line and the counts line alone.

### plan

`odradek plan <snapshot> <entry>` prints a quarantine plan for one proven zombie, as the quickstart shows. Every step in the plan is marked reversible, and the plan states its observation window and its escalation condition and closes by stating that the tool executes nothing. Asked for an entry the snapshot does not carry, the plan refuses with one error line naming the absence, and asked for an entry classified live, suspect, or settled, it refuses with one error line naming the entry and its classification. With no entry named, `odradek plan <snapshot>` prints an estate plan holding one plan block for every proven zombie in the snapshot, in the order the scan lists them, and a snapshot with no proven zombies prints the estate framing alone.

With `--fixtures <directory>` the plan also asks the offline kill call about the proven zombie it names, reading recorded judgment fixtures from the directory it is handed. A trusted answer records its verdict on the plan and can advance the plan for operator approval, and it changes nothing else in the document, and advancing a plan performs no part of it and approves nothing by itself.

```console
$ ./target/debug/odradek plan examples/snapshot.txt stale-1 --fixtures fixtures
quarantine plan for stale-1
classification proven zombie
proof
  evidence for signal age 3600 seconds reaches the proof threshold of 360 seconds
  evidence for owner done-run is recorded finished
  evidence for holds cache with no in-flight marker
step 1 reversible, detach stale-1 from scheduler-1 so no new work reaches it
step 2 reversible, fence the recorded holds, cache, so nothing else claims them while the entry is watched
step 3 reversible, hold the quarantine for the observation window and watch for any signal from stale-1
observation window 1200 seconds
escalation, if stale-1 shows no signal for the whole observation window and no owner comes forward, a kill proposal may be drafted in a later round, and this plan never escalates itself
kill call verdict quarantine with confidence 0.9
verdict advances this plan, the plan is ready for an operator to approve, and the approval itself stays an operator decision the tool never takes
executes nothing, this plan is a document and the tool performs no part of it
```

### observe

`odradek observe <earlier> <later> <entry>` reads the outcome of the watch a plan set, from the snapshot the plan was written from and a second snapshot recorded later. Inside the observation window the report gives the outcome watch still running and no verdict, and once the elapsed seconds reach the window it gives exactly one verdict, quarantine held or quarantine broken, read from the later snapshot's recorded signal and owner facts alone.

```console
$ ./target/debug/odradek observe examples/snapshot.txt examples/later-snapshot.txt stale-1
observation report for stale-1
planned from snapshot 100000
observed at snapshot 101500
elapsed 1500 seconds
observation window 1200 seconds
outcome quarantine held
  evidence for the later snapshot records last signal 96400 for the entry, the same last signal the earlier snapshot recorded
  evidence for owner done-run is recorded finished
executes nothing, this report is a document and the tool performs no part of it
```

Every command reads only the files it is handed and writes nothing to any file. Documents print to the standard output and error lines to the standard error. A file that cannot be read or an input that breaks the recorded format refuses with one error line and exit status 2, and a malformed invocation exits with status 2. A line that cannot be printed because its stream is already gone answers with status 120 instead, and a document of 8192 bytes or more that cannot finish printing answers with status 1, and the reader ceilings and the digit limit answer with status 1, as ZH-28 and ZH-30 state.

## Status

The tool is complete at the surface its contract describes, with no stubbed or held back part, and the full CI gate runs on every change. Round 11 landed in PR 25, indexing the by identifier lookups in the scan and the observe so each operation builds one index and reads its resolutions through it. Round 12 landed in PR 27, pinning the argument scanner's branches by direct unit tests so the walk's answers stand guarded at the branch level. Round 13 landed in PR 29, firing the observe command behind its states in the corpus with nine new cases over the branches the census found unfired. Round 14 landed in PR 31, firing the snapshot reader's refusal families behind the scan and plan commands in the committed corpus. Round 15 landed in PR 33, firing the judgment fixture player's load and validation families behind the plan command in twenty-five committed corpus cases. Round 16 landed in PR 35, firing the proof rule walk and the missing response kind behind the plan command in seven committed corpus cases. Round 17 landed in PR 37, firing the observation report's sibling shapes behind the observe command in six committed corpus cases. Round 18 landed in PR 39, firing the scan document's listing rules and signal boundaries behind the scan command in six committed corpus cases. Round 19 landed in PR 41, firing the snapshot reader's value semantics behind the scan command in six committed corpus cases. Round 20 landed in PR 43, firing the estate plan behind the plan command in six committed corpus cases. Round 21 landed in PR 45, firing the snapshot reader forms behind the scan command in six committed corpus cases. Round 22 landed in PR 47, firing the listing and holds orders behind the scan and plan commands in six committed corpus cases. Round 23 landed in PR 49, firing the digit limits behind the scan, plan, and observe commands in six committed corpus cases. Round 24 landed in PR 51, firing the observation verdict pairings behind the observe command in six committed corpus cases. Round 25 landed in PR 53, firing the scan classification combinations behind the scan command in six committed corpus cases. Round 26 landed in PR 55, firing the estate plan ordering behind the plan command in six committed corpus cases. Round 27 landed in PR 57, firing the snapshot reader check order behind the scan command in six committed corpus cases. Round 28 landed in PR 59, firing the snapshot field value order behind the scan command in six committed corpus cases. Round 29 landed in PR 61, firing the snapshot reader walk order behind the scan command in six committed corpus cases. Round 30 landed in PR 63, firing the classification order behind the scan command in six committed corpus cases. Round 31 landed in PR 65, firing the observe command read order behind the observe command in six committed corpus cases. Round 32 landed in PR 67, pinning the plan command judgment order behind the plan command in six committed corpus cases. Round 33 landed in PR 71, pinning the observe command dispatch order behind the observe command in six committed corpus cases. Round 35 landed in PR 79, pinning the plan build pairings that remained in seven committed corpus cases. Round 36 landed in PR 83, pinning the plan fixture census in six committed corpus cases. Round 37 landed in PR 87, pinning the fixture player match key in six committed corpus cases. Round 38 landed in PR 90. Round 39 landed in PR 94. Round 40 landed in PR 98. Round 41 landed in PR 102. Round 42 landed in PR 106. Round 43 landed in PR 110. Round 44 landed in PR 114. Round 45 landed in PR 119. Round 46 landed in PR 123. Round 47 landed in PR 127. Round 48 landed in PR 131. Round 49 landed in PR 135. Round 50 landed in PR 139. Round 51 landed in PR 141. Round 52 landed in PR 146. Round 53 landed in PR 149. Round 54 landed in PR 151. Round 55 landed in PR 155. Round 56 landed in PR 157. Round 57 landed in PR 161. Round 58 landed in PR 164. Round 71 landed in PR 216. Closed rounds 71 of 100.

## License

MIT. See [LICENSE](LICENSE).
