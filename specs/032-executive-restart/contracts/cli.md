# Contract: command line

```
apollosim [dsky] [OPTIONS]

      --apollo11-alarms  Re-live Apollo 11's 1201/1202 alarms: the guidance
                         computer carries the descent workload while the
                         rendezvous radar steals 15% of its time; key a
                         monitor verb (V16 N68) to overload it
```

- The flag takes no value. `--apollo11-alarms=x` is an "unexpected argument", exit 2.
- Given twice, it is an "unexpected argument", exit 2, like the other options.
- It combines with `dsky` and with every display option.
- `Options.apollo11_alarms: bool`. When true, `main` builds `Lgc::apollo11_alarms()`.
