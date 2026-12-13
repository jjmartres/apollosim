# Data Model: Executive, waitlist and restart behaviour

## Job

| Field | Type | Rule |
| --- | --- | --- |
| `name` | `&'static str` | For tests and debugging (SERVICER, LR READ, DESCENT DISPLAY, MONITOR). |
| `priority` | `u8` | A higher value runs first. |
| `vac` | `bool` | Needs a VAC area (FINDVAC) or not (NOVAC). |
| `cost` | `Duration` | Computer time to finish. Must be non-zero. |

A job is waiting while it holds a core set and has time left. It ends when its time left reaches
zero, which frees its core set and its VAC area.

## Task

| Field | Type | Rule |
| --- | --- | --- |
| `due` | `Duration` | Mission time (the LGC clock). |
| `kind` | enum | `DescentCycle`. |

When due, a task is removed and runs: `DescentCycle` schedules the three descent jobs and the next
cycle at `due + 2 s`.

## Executive

| Field | Rule |
| --- | --- |
| `jobs` | At most 7 (`CORE_SETS`). |
| VAC areas in use | The count of jobs with `vac`, at most 5 (`VAC_AREAS`). |
| `waitlist` | At most 9 tasks (`WAITLIST`). |
| `workload` | `Idle` or `Descent`. |
| `steal` | `None` (0%) or `RendezvousRadar` (15%). |
| `restarts` | Counts software restarts. |
| `cycle` | The next descent-cycle due time: the restart-protected phase. |
| `seq` | A scheduling counter, which orders equal priorities. |

### Transitions

1. **Schedule a job**:
   - VAC needed and none free: 1201.
   - Otherwise, no core set free: 1202.
   - Otherwise, the job is added.
2. **Schedule a task**: with 9 tasks held, 1203. Otherwise the task is added.
3. **Alarm**:
   1. Record the code in the alarm registers (FAILREG rules, `Lgc.alarms`).
   2. Light PROG if it was the first alarm.
   3. Restart: clear the jobs and the waitlist, `restarts += 1`, re-add the descent cycle task at
      `cycle` if the workload is Descent, and stop the pinball monitor.
4. **Step**:
   1. Run the due tasks.
   2. Spend the budget on the jobs, by priority then `seq`.
   3. Set COMP ACTY to "jobs are waiting".
5. **Fresh start (V36)**: an idle executive, with the steal kept and the restarts reset.
6. **RSET**: zero the alarm registers and turn PROG, OPR ERR and RESTART off.
