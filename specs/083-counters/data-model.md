# Data model

- **Cpu** gains: the scaler count, the queue of counter sequences, the alarms' watch (only
  transfers, no transfer, rupt lock, no rupt, night watchman, a branch just taken), the restart
  count and the RESTART light.
- **Sequence**: PINC, MINC, PCDU, MCDU, DINC, SHINC, SHANC.
- **Alarm**: TcTrap (channel 77 bit 3), RuptLock (bit 4), NightWatchman (bit 5).
