# Research: Executive, waitlist and restart behaviour

All entries cite SRC-01 (Luminary099) unless stated otherwise.

## R1. Executive limits

- **Decision**: 7 core sets and 5 VAC areas. FINDVAC checks for a VAC area first and fails with
  1201. It then checks for a core set and fails with 1202. NOVAC only checks for a core set.
- **Rationale**: `EXECUTIVE.agc`: `NO.CORES DEC 7` ("SEVEN SETS OF ELEVEN REGISTERS EACH"),
  VAC1USE to VAC5USE, `OCT 1201 # NO VAC AREAS`, `OCT 1202` after NEXTCORE runs out.
- **Alternatives**: a single "memory" pool was rejected, because it could not tell 1201 from 1202.

## R2. Scheduling order

- **Decision**: the highest priority runs first. Equal priorities run in the order they were
  scheduled.
- **Rationale**: the executive switches to a new job only if its priority is strictly higher
  (`SETLOC ... BZMF ENDFIND`). An equal priority does not pre-empt. The core-set scan order makes
  ties effectively first-come.
- **Alternatives**: round-robin was rejected, because the AGC had no time slicing.

## R3. Waitlist

- **Decision**: at most 9 tasks. A tenth raises 1203.
- **Rationale**: `WAITLIST.agc`: "9 TASKS MAXIMUM" and "OCT 1203 (WAITLIST OVERFLOW -- TOO MANY
  TASKS)".

## R4. Alarm recording and lamps

- **Decision**: CHKFAIL1 to MULTFAIL. The first alarm goes in FAILREG and turns PROG on. The second
  goes in FAILREG+1. Later alarms go in FAILREG+2, with BIT15 (octal 40000) added when FAILREG+2 was
  already non-zero.
- **Rationale**: `ALARM_AND_ABORT.agc`: "TURN ALARM LIGHT ON FOR FIRST ALARM", and
  `MULTFAIL CA L / AD BIT15 / TS FAILREG +2`.
- **RSET**: the PINBALL `ERROR` routine zeroes FAILREG, FAILREG+1 and FAILREG+2, and turns PROG
  off.

## R5. Software restart and the RESTART lamp

- **Decision**: BAILOUT records the alarm, then goes through WHIMPER to ENEMA (GOPROG2). That
  restarts the protected groups and leaves the RESTART lamp dark.
- **Rationale**:
  - BAILOUT1 reaches `BOTHABRT` and `CHKFAIL1`, then returns to `OCT40400` and `WHIMPER`, which
    ends in `CADR ENEMA`.
  - `GOPROG` (the hardware restart, location 4000) is the path that counts REDOCTR and keeps
    "PROG ALARM, GIMBAL LOCK, NO ATT LAMPS INTACT".
  - The DSKY RESTART lamp is set by the hardware restart (GOJAM). The PINBALL ERROR comment says
    that the 'TEST ALARM' out bit "TURNS OFF STBY, RESTART".
  - A memo on the Apollo 11 alarms (Cherry, Apollo 11 exegesis) describes the executive turning on
    the PROG light, storing the code and going to BAILOUT.
- **Restart counter**: the simplified computer counts every software restart. The flight software
  counted only hardware restarts in REDOCTR. Ours is a test and debug view, documented as such.
- **Alternatives**: lighting RESTART as the roadmap first wrote was rejected, because it is not in
  the source. The roadmap is corrected.

## R6. What a restart keeps and loses

- **Decision**:
  - **Kept**: the guidance quantities, the program, the clock and the DSKY contents.
  - **Re-established**: the descent cycle, at its next due time.
  - **Lost**: the crew's monitor verb.
- **Rationale**: restart groups re-establish protected activity from their phase tables
  (`GOPROG3`, PHASE1 to PHASE6). A crew monitor (MONDO, a NOVAC job) is not in a restart group. On
  Apollo 11, the crew re-keyed the V16 N68 monitor after each alarm (SRC-06).

## R7. Time budget and workloads (simplification)

- **Decision**:
  - **Time budget**: the budget per step is `dt × (100 − steal) / 100`, in integer `Duration`
    arithmetic. The stolen share is 0%, or 15% with the rendezvous-radar option.
  - **Descent cycle** (every 2 s):

    | Job | Priority | VAC area | Cost | Share of the 2 s |
    | --- | --- | --- | --- | --- |
    | SERVICER | 20 | yes | 1.56 s | 78% |
    | LR READ | 32 | no | 0.02 s | 1% |
    | DESCENT DISPLAY | 10 | no | 0.08 s | 4% |

  - **Monitor**: each refresh (1 s) adds a MONITOR job, priority 10, no VAC area, 0.05 s (5%).
- **Rationale**:
  - Without the radar, the load is 83%, or 88% with a monitor. Both fit.
  - With the radar, 85% is available. That covers 83% but not 88%. The deficit falls on the
    priority-10 jobs, which pile up at about one every 2 s until the 7 core sets are taken.
    That gives a 1202, which takes about 12 s to come in theory and is checked under 30 s.
  - After the restart, the monitor is gone and the load fits again, as on Apollo 11.
  - The priorities 20 (SERVICER, FINDVAC) and 32 (LR read, NOVAC) are from `SERVICER.agc`. The
    priority 10 of the display jobs and all the costs are tuned, not sourced.
- **Alternatives**: cycle-accurate costs were rejected, because they belong to the emulator
  (APS-80).

## R8. Command-line flag

- **Decision**: `--apollo11-alarms`, for the cockpit and the sandbox. It builds
  `Lgc::apollo11_alarms()` (descent workload and radar stealing).
- **Rationale**: no scenario system exists before APS-70. A flag is the smallest user-facing
  option, and it is easy to replace by the Apollo 11 scenario (APS-72).
