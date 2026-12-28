---
name: Look for what nobody answered
stage: read
triggers:
  - provider: schedule
    event: cron_fired
    schedule: {name: sweep, cron: "*/3 * * * *"}
---
Go through the messages of the last hour. Say which of them nobody has answered.
