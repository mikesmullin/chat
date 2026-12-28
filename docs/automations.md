# Automations and jobs

An automation starts work by itself. It is a file `teams/<team>/<activity>/automations/<name>.md` below `.factory`, and says when and what:

    ---
    name: Check atlas
    job: atlas-checks               # what it starts, see below
    enabled: true
    triggers:
      - provider: schedule
        event: cron_fired
        schedule: {name: checks, cron: "0 3 * * *"}
      - provider: webhook
        event: received
        filter:
          webhook_ids: [deploys]
          payload: {state: [done]}
    params: {version: "{{version}}"}
    ---
    The prompt, for a cycle or a chat.

| It starts | Because the file has | What follows |
|---|---|---|
| a job | `job`, the name of one, and maybe `params` and `stage` | a run of the job, see below |
| a chat | `project` and `agent` | a chat session of that project group, whose turn waits in the queue |
| a cycle | neither, in the folder of a factory, with `stage` | a cycle that begins at that stage, whose coordinator waits in the queue |

None of them makes a task. With `stage` a job skips the stages before that one.

## When

- A schedule has five parts, such as `*/5 * * * *`, or is `@daily` and the like, or `@every 2m`. Its times are UTC.
- A time that passed while the server was off counts once, and the next one is reckoned from now.
- The file is read again every 10 seconds, and before each start. `automation_state` has the next time, and `automation_runs` a row for each start with what came of it. One that cannot start has the reason there, such as `nothing began: job_missing`.
- An automation that waits for a webhook has to be in the same activity. Such a webhook needs no inbox. In `payload` a value has to be the same, a list is a choice, and `{in, not_in, exists, contains}` is a condition. The event that came in fills the `{{…}}` of `params` and `request`. Without `request` the prompt gets the whole event.
- `POST /api/automations/run` starts one now.

What starts something from `crons/` is not there: the Rust app only kept those files too.

## What a job does

A job is a file `teams/<team>/<activity>/jobs/<name>.yaml`. The server reads them all when it starts, and again with `POST /api/jobs/sync`. A run gets all its stages and steps as rows when it leaves the queue (`run_stages`, `run_steps`), so a change of the file changes only later runs, and a restart loses nothing.

| Step | What happens |
|---|---|
| `agent` | A chat session of its own. Its turn waits in the queue for a slot, like every other one, and the run goes on when it ends |
| `shell`, `pr` | **With `--mock` only pretended**: it takes 1 to 4 seconds, and the log says that nothing ran. Without the mock the step fails and says that the server cannot do it yet |
| `input` | The run is blocked until a person answers, on `/jobs` or with `POST /api/jobs/runs/{id}/answer` |
| `parallel` | Its stages go on at the same time. When one fails, the others go on to their end, and then the run fails |

`server/job_run.blood` moves the runs in the loop of the queue. It works out all that follows from one event, and writes it at once. A pause keeps new runs from beginning. A run that has begun goes on, but its agents wait.

Without `--mock` the loop does not run, so no schedule starts anything and a run stays in the queue.

## The mock

The mock team has one automation of each kind, and they start by their schedule. `.factory/mocks/clock.yaml` names those that the mock also starts before their time, at the rate of the slider. With the slider at 0 no schedule starts anything either. `release-lantern` asks a person, so the mock leaves it alone: start it on `/jobs`.
