---
name: Look at a new version
job: look-at-deploy
triggers:
  - provider: webhook
    event: received
    filter:
      webhook_ids: [deploys]
      payload: {state: [done]}
params:
  version: "{{version}}"
---
