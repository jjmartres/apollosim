# Feature Specification: Executive, waitlist and restart behaviour

**Feature Branch**: `aps-32-executive-restart`

**Created**: 2026-12-13

**Status**: Draft

**Input**: Roadmap story APS-32 (epic APS-30, depends on APS-31): "As a player, I want program
alarms to occur for the right reasons, so that the 1201/1202 alarms of Apollo 11 can be re-lived."

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Re-live the Apollo 11 1202 alarm (Priority: P1)

The player starts apollosim with the Apollo 11 alarm option (`--apollo11-alarms`). The computer
then carries the descent workload, and the rendezvous radar steals part of its time, as on
Apollo 11.

The descent workload fits as long as the crew only looks at displays. When the player keys a
monitor verb (for example V16 N68, as Buzz Aldrin did), the extra display work no longer fits.
Within seconds:

- the computer runs out of core sets;
- it raises program alarm 1202 and lights PROG;
- it restarts.

The restart stops the monitor, the load fits again and the descent goes on. The player keys
V05 N09 and reads 1202 in R1.

**Why this priority**: this is the story.

**Independent Test**: in the DSKY sandbox with the option, key V16 N68 ENTR, wait about 10 seconds,
see PROG, key V05 N09 ENTR, read `01202`.

**Acceptance Scenarios**:

1. **Given** the option, **When** no monitor verb runs, **Then** no alarm occurs over 10 minutes of
   mission time.
2. **Given** the option, **When** the player starts V16 N68, **Then** a 1202 alarm occurs within
   30 seconds, PROG lights and the monitor stops.
3. **Given** that alarm, **When** the player keys V05 N09, **Then** R1 shows `01202`.
4. **Given** the same load without the radar stealing time, **When** a monitor runs, **Then** no
   alarm occurs over 10 minutes.
5. **Given** the restart, **When** the player keys the monitor again, **Then** the alarm comes back.
   This is how Apollo 11 got its second 1202.

---

### User Story 2 - An executive with the flight computer's limits (Priority: P1)

The computer runs its work as jobs and timed tasks, with the limits of Luminary099:

- **Jobs**: each job has a priority. The highest priority runs first; equal priorities run in the
  order they were scheduled.
- **Core sets**: a job holds one of 7 core sets until it ends.
- **VAC areas**: a job may also need one of 5 VAC areas.
- **Waitlist**: the timed task list holds at most 9 tasks.

When there is no room left, the computer raises an alarm:

| Alarm | Cause |
| --- | --- |
| 1201 | No VAC area is free. This is checked first, for a job that needs one. |
| 1202 | No core set is free. |
| 1203 | The waitlist is full. |

**Why this priority**: the alarms must come from these limits, not from a script.

**Independent Test**: schedule jobs without running them and check which alarm the eighth job, the
sixth VAC job and the tenth task raise.

**Acceptance Scenarios**:

1. **Given** 7 jobs waiting, **When** an eighth job is scheduled, **Then** alarm 1202 is raised.
2. **Given** 5 jobs holding VAC areas, **When** a sixth job needing a VAC area is scheduled,
   **Then** alarm 1201 is raised, even if a core set is free.
3. **Given** 9 timed tasks waiting, **When** a tenth is scheduled, **Then** alarm 1203 is raised.
4. **Given** jobs of priorities 20 and 32 waiting, **When** the computer has time for only one,
   **Then** the priority-32 job runs first.
5. **Given** the computer idling in P00, **Then** it holds no job and COMP ACTY is dark.

---

### User Story 3 - Alarms and restarts as in the flight software (Priority: P1)

An alarm raised this way (BAILOUT) is recorded in the three alarm registers that N09 shows:

- the first alarm goes in R1 and lights PROG;
- the second goes in R2;
- any later alarm goes in R3. If R3 already held one, bit 15 (octal 40000) is added to show that
  several alarms occurred.

The computer then restarts in software:

- **Cleared**: every job, VAC area and timed task.
- **Counted**: the restart counter advances.
- **Kept**: the guidance quantities, the program, the clock and the DSKY contents.
- **Re-established**: restart-protected activity, here the descent's 2-second cycle, at its usual
  cadence.
- **Not restored**: the crew's monitor verb is not restart-protected, so it stops.

A software restart does not light RESTART. Only a hardware restart lights that lamp. RSET turns off
PROG and also zeroes the three alarm registers, as the ERROR routine does.

**Why this priority**: what the crew sees after an alarm is what makes it real.

**Independent Test**: raise two alarms, then a third and a fourth. Read N09 after each. Check the
lamps and that the guidance values are unchanged. Press RSET and read N09 again.

**Acceptance Scenarios**:

1. **Given** no alarm recorded, **When** 1202 is raised, **Then** N09 reads 1202, 0, 0 and PROG is
   lit, RESTART is dark.
2. **Given** 1202 recorded, **When** 1201 is raised, **Then** N09 reads 1202, 1201, 0.
3. **Given** R1 and R2 used, **When** 1202 then 1203 are raised, **Then** R3 reads 1202, then
   41203.
4. **Given** guidance values, a program number and a clock, **When** a restart occurs, **Then** they
   are unchanged and the restart counter has advanced by one.
5. **Given** recorded alarms, **When** the player presses RSET, **Then** PROG goes dark and N09
   reads 0, 0, 0.

---

### Edge Cases

- **Alarm during a restart**: an alarm while re-establishing the protected activity is recorded and
  restarts again. Re-establishing never needs more than one job and one task, so it cannot loop.
- **V36 fresh start**: it clears jobs, tasks, alarms and the restart counter, and returns to the
  idle workload. The option's radar stealing stays on.
- **Pause**: while the clock is paused, no job runs and no alarm can occur.
- **Light test (V35)**: COMP ACTY is driven by the light test while it runs.
- **Without the option**: the computer idles in P00 with no recurring job. Alarms 1201 to 1203
  cannot occur through play until the landing programs arrive (APS-34).
- **Stolen time**: the option is on or off. The computer has no other source of stolen time yet,
  so no other share can be set.

## Requirements *(mandatory)*

### Functional Requirements

- **FR-001**: The simplified computer MUST run its work as jobs with priorities, in at most 7 core
  sets and 5 VAC areas. The highest priority runs first, and equal priorities run first in, first
  out.
- **FR-002**: Scheduling a job that needs a VAC area when none is free MUST raise 1201. Otherwise,
  scheduling a job when no core set is free MUST raise 1202.
- **FR-003**: The computer MUST hold at most 9 timed tasks. Scheduling a tenth MUST raise 1203.
- **FR-004**: Each step MUST give the jobs the step's duration of computer time, minus the share
  stolen by counter interrupts. Jobs use it in priority order, and a job ends once it has used its
  cost.
- **FR-005**: An alarm raised by the executive MUST be recorded as FAILREG records it (R1, R2, then
  R3 with octal 40000 added on repeat), light PROG on the first alarm, and trigger a software
  restart.
- **FR-006**: A software restart MUST:
  - clear the jobs, VAC areas and tasks;
  - advance the restart counter;
  - keep the guidance quantities, the program, the clock and the display;
  - stop the crew's monitor verb;
  - re-establish the restart-protected activity at its cadence;
  - leave RESTART dark.
- **FR-007**: RSET MUST also zero the three alarm registers.
- **FR-008**: COMP ACTY MUST be lit while the executive has a job to run, and dark otherwise.
- **FR-009**: The computer MUST offer two workloads:
  - **idle**: no recurring work, the P00 default;
  - **descent**: every 2 seconds, the guidance job (priority 20, with a VAC area), the landing
    radar read (priority 32) and a low-priority display job.
- **FR-010**: A running monitor verb MUST add a low-priority display job at each refresh.
- **FR-011**: A rendezvous-radar option MUST steal 15% of the computer's time.
  - With the descent workload, a monitor running and the option on, the load MUST overflow to
    1202 within 30 seconds.
  - Without a monitor, or without the option, the same workload MUST NOT overflow.
- **FR-012**: The `--apollo11-alarms` command-line flag MUST turn on the descent workload and the
  rendezvous-radar option. It applies in the cockpit and in the DSKY sandbox, and appears in the
  help.
- **FR-013**: The executive state MUST be readable from the computer: core sets and VAC areas in
  use, timed tasks, restart count and stolen share.
- **FR-014**: The roadmap's APS-32 acceptance MUST be corrected: a software restart lights PROG,
  not RESTART.

### Key Entities

- **Job**: work with a priority, a cost in computer time, and whether it needs a VAC area. It holds
  a core set while waiting or running.
- **Task**: work due at a mission time, held in the waitlist. When due, it schedules jobs.
- **Workload**: the recurring work the program in progress asks for (idle or descent).
- **Alarm registers**: the three N09 words (FAILREG).
- **Restart counter**: how many software restarts occurred.

## Success Criteria *(mandatory)*

### Measurable Outcomes

- **SC-001**: With the option, starting a monitor verb gives a 1202 alarm within 30 seconds, in
  100% of runs. The computer is deterministic, so every run behaves the same.
- **SC-002**: Without a monitor, or without the option, 10 minutes of descent workload give no
  alarm.
- **SC-003**: After a restart, every guidance quantity, the program and the clock are unchanged.
- **SC-004**: Each of the three alarms (1201, 1202, 1203) is reachable from its own cause and from
  no other.
- **SC-005**: The workspace stays above 90% test coverage and every quality gate passes.

## Assumptions

- **Workload model**: the descent workload is simplified and stands in for P63 to P66 until those
  programs exist (APS-34 to APS-36). Its costs are tuned to give a sensible margin. Without the
  radar, the computer is about 83% busy, or about 88% with a monitor running. With the radar, it
  has 85% available. They are not measured from Luminary.
- **Priorities**: the guidance job's 20 and the radar read's 32 come from Luminary099 `SERVICER.agc`
  (PRIO20 FINDVAC, PRIO32 NOVAC). The display jobs get a lower priority so that they starve first.
  That is what made Apollo 11 run out of core sets rather than VAC areas.
- **Stolen share**: the 15% is the commonly cited figure for the rendezvous-radar CDU interrupts on
  Apollo 11.
- **Monitor display**: the monitor verb still refreshes its display immediately. Only its cost goes
  through the executive.
- **No RESTART lamp**: BAILOUT reaches PROGLARM and then ENEMA. Only GOJAM, the hardware restart,
  lights RESTART. Hardware restarts are out of scope.
- **Later stories**: the landing programs will select the descent workload themselves. The flag
  then only turns on the radar option, at the latest with the Apollo 11 scenario (APS-72).
