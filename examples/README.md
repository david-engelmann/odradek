# Examples

Every file here is synthetic and written for this repo. The output files are what the commands print for the inputs beside them, and the test suite checks that they still match byte for byte.

## Inputs

| File | What it is |
|---|---|
| [snapshot.txt](snapshot.txt) | A recorded cluster at snapshot time 100000 with eight entries. Two are live, three are suspects, two are proven zombies, and one is settled |
| [later-snapshot.txt](later-snapshot.txt) | The same cluster recorded again at 101500, with every entry unchanged, used to read the outcome of a watch |

The kill call fixtures live in [fixtures/](../fixtures). The stale-1 fixture answers quarantine and the stale-2 fixture answers watch, and the other three fixtures cover an abstention, an answer below the trust threshold, and a spare answer for entries the example snapshot does not carry.

## Outputs

| File | Command that prints it |
|---|---|
| [scan.txt](scan.txt) | `./target/debug/odradek scan examples/snapshot.txt` |
| [plan.txt](plan.txt) | `./target/debug/odradek plan examples/snapshot.txt stale-1` |
| [observation.txt](observation.txt) | `./target/debug/odradek observe examples/snapshot.txt examples/later-snapshot.txt stale-1` |

Run them from the repository root after `cargo build`. To check one against its committed output, compare the two.

```sh
./target/debug/odradek scan examples/snapshot.txt | diff - examples/scan.txt
```

The diff prints nothing when they match.

A captured picture of the refused plan for half-1, the first run on the README, lives in [../docs/media/odradek-plan-half-1-light.svg](../docs/media/odradek-plan-half-1-light.svg), with a dark partner beside it.
