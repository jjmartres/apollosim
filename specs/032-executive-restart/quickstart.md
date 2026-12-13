# Quickstart: Executive, waitlist and restart behaviour

## Automated

```sh
cargo test -p apollosim-agc executive
cargo test -p apollosim cli
scripts/coverage.sh
```

What the tests check:

- 1201, 1202 and 1203 each come from their own cause.
- The FAILREG rules, PROG lit and RESTART dark.
- What a restart keeps.
- RSET clears the alarm registers.
- The Apollo 11 load overflows to 1202 within 30 s with a monitor running, and never in 10 minutes
  without one, or without the radar.

## Manual

1. Run `cargo run -- dsky --apollo11-alarms`.
2. Watch COMP ACTY: it flickers with the descent workload, and no alarm occurs.
3. Key `V16 N68 ENTR`. Within about 10 s, PROG lights and the monitor stops refreshing.
4. Key `V05 N09 ENTR`. R1 reads `01202`.
5. Key `V16 N68 ENTR` again. A second 1202 follows, and N09 now reads 1202 in R1 and R2.
6. Press RSET. PROG goes dark. `V05 N09 ENTR` reads zeros.
7. Run `cargo run -- dsky` without the flag. COMP ACTY stays dark at rest, blinks briefly with each
   monitor refresh, and a monitor never raises an alarm.
