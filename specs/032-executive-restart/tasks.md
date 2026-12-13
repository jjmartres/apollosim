# Tasks: Executive, waitlist and restart behaviour

**Input**: Design documents from `specs/032-executive-restart/`.

**Prerequisites**: plan.md, spec.md, research.md, data-model.md, contracts/.

**Tests**: test-first (constitution IV). Each story writes its failing tests before the code.

## Phase 1: Setup

- [X] T001 Create the module `crates/apollosim-agc/src/simplified/executive.rs` and declare it in
  `crates/apollosim-agc/src/simplified/mod.rs`. The module holds the constants `CORE_SETS`,
  `VAC_AREAS` and `WAITLIST`, and the empty types `Workload`, `CycleSteal`, `Job`, `Task` and
  `Executive`, as in `contracts/agc-api.md`.

## Phase 2: Foundational

- [X] T002 In `crates/apollosim-agc/src/simplified/mod.rs`, give `Lgc` an `executive: Executive`
  field (idle, no steal). Add the accessors `executive()`, `set_workload()` and
  `set_cycle_steal()`. Make `fresh_start` in `pinball.rs` keep the cycle steal and reset the rest
  (data-model.md Executive, transition 5).

## Phase 3: User Story 2 - Executive limits (P1)

**Goal**: jobs, core sets, VAC areas and the waitlist, with their alarms.

**Independent test**: the eighth job raises 1202, the sixth VAC job raises 1201, the tenth task
raises 1203, and priority decides the order.

- [X] T003 [US2] Write the failing tests in `executive.rs`:
  - 1202 on the eighth job;
  - 1201 on the sixth VAC job, with a core set free;
  - 1203 on the tenth task;
  - priority 32 runs before 20, and equal priorities run first in, first out;
  - the budget is `dt` minus the stolen share;
  - an idle P00 holds no job and COMP ACTY is dark.
- [X] T004 [US2] Implement scheduling in `executive.rs`:
  - jobs (data-model.md Job.priority, Job.vac, Job.cost) and tasks (Task.due, Task.kind);
  - the limits (Executive.jobs, Executive.waitlist), returning the alarm code;
  - the per-step run in priority then `seq` order (Executive.seq), with integer `Duration` budgets
    (Executive.steal).
- [X] T005 [US2] Call the executive from `Lgc::step` in `mod.rs`: run the due tasks, then the jobs,
  then set COMP ACTY from whether jobs are waiting. The light test keeps control of COMP ACTY while
  it runs.

## Phase 4: User Story 3 - Alarms and restarts (P1)

**Goal**: BAILOUT records the alarm FAILREG-style, lights PROG and restarts in software. RSET
clears the alarm registers.

**Independent test**: N09 after one, two, three and four alarms; the lamps; guidance kept; RSET.

- [X] T006 [US3] Write the failing tests in `executive.rs` and `pinball.rs`:
  - the FAILREG sequence 1202 / 1201 / 1202 / 41203;
  - PROG lit only by the first alarm, and RESTART dark;
  - a restart keeps the guidance quantities, the program and the clock, increments the restart
    counter, clears the jobs and tasks, re-establishes the descent cycle and stops the monitor;
  - RSET zeroes the alarm registers, which changes the existing test
    `rset_also_clears_prog_and_restart`.
- [X] T007 [US3] Implement `Lgc::bailout(code)` in `executive.rs`: record the code, light PROG, then
  restart (data-model.md transition 3, Executive.restarts, Executive.cycle). Route every scheduling
  failure through it.
- [X] T008 [US3] Make RSET zero `alarms` in `pinball.rs`.

## Phase 5: User Story 1 - Apollo 11 1202 (P1)

**Goal**: the descent workload, the monitor job and the radar steal reproduce the Apollo 11
overload, and a flag turns them on.

**Independent test**: the sandbox with `--apollo11-alarms`, then V16 N68, gives a 1202 within
30 s.

- [X] T009 [US1] Write the failing tests in `executive.rs`:
  - with `Lgc::apollo11_alarms()` and V16 N68 running, a 1202 within 30 s;
  - the monitor stops after the restart and no alarm follows for 10 minutes;
  - re-keying the monitor gives a second 1202;
  - no alarm in 10 minutes without a monitor, or without the steal.
- [X] T010 [US1] Implement the descent cycle task and its three jobs in `executive.rs`, and the
  monitor job scheduled at each refresh in `pinball.rs` `tick`. The monitor must be stopped safely
  if that job raises the alarm. Add `Lgc::apollo11_alarms()` in `mod.rs`.
- [X] T011 [P] [US1] Write the failing CLI tests in `crates/apollosim/src/cli.rs`:
  - `--apollo11-alarms` sets the option, with and without `dsky`;
  - a repeated flag or a flag with a value exits 2;
  - the help lists the flag.
- [X] T012 [US1] Implement `Options.apollo11_alarms` in `crates/apollosim/src/settings.rs`, its
  parsing and usage text in `cli.rs`, and the choice of computer in `crates/apollosim/src/main.rs`.

## Phase 6: Polish

- [X] T013 [P] Documentation:
  - in `docs/roadmap.md`, change the APS-32 acceptance to say a software restart lights PROG, not
    RESTART;
  - `README.md`: the flag and how to re-live the alarm;
  - `crates/apollosim-agc/README.md`: the executive;
  - `CHANGELOG.md`;
  - update the module docs in `simplified/mod.rs`.
- [X] T014 Run the gates:
  - `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`;
  - `cargo test`, then `CI=true cargo test`;
  - `scripts/check-layering.sh`, `cargo deny check`;
  - `scripts/coverage.sh` (above 90%);
  - the screenshot comparison;
  - a tmux check of the quickstart manual steps.

## Dependencies

- T001 comes before T002, which comes before US2 (T003 to T005).
- US2 comes before US3 (T006 to T008), which comes before US1 (T009, T010).
- T011 and T012 depend only on T010's `Lgc::apollo11_alarms()`. T011 can be written in parallel
  with T009.
- Polish comes last.

## Parallel example

- T011 (CLI tests) runs alongside T009 (executive tests).
- T013 (docs) runs alongside T014's first gates.

## Implementation strategy

The MVP is US2 and US3, the mechanism. US1 makes it playable. Everything ships in one PR, as
APS-32.
