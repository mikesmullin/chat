---
name: Check atlas
job: atlas-checks
triggers:
  - provider: schedule
    event: cron_fired
    schedule: {name: checks, cron: "@every 2m"}
---
