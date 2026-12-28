---
name: Sum up the hour
project: Maps
agent: planner
triggers:
  - provider: schedule
    event: cron_fired
    schedule: {name: digest, cron: "*/5 * * * *"}
---
Sum up in five sentences what people asked in the last hour.
