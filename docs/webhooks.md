# Webhooks

Another system sends an event to `POST /wh/<team>/<name>`. The file `teams/<team>/<activity>/webhooks/<name>.yaml` below `.factory` says what happens with it:

    apiVersion: chat/v1
    kind: Webhook
    metadata: {name: jira, team: mock, activity: delivery}
    spec:
      secretName: JIRA_HOOK        # the sender has to know it: Authorization: Bearer <secret>
      inbox: Tickets               # keeps each event as an item. Inbox and list are made when they are not there
      list: Jira
      column: todo                 # the item becomes a task there. backlog is the other one, and without it a person decides
      factory: mock/delivery       # what works on the task. Without it, it is the factory in the same folder
      titleTemplate: "{{issue.key}} {{issue.title}}"
      promptTemplate: "{{issue.text}}"
      referenceId: "jira:{{issue.key}}"
      events: [ticket.created]     # which kinds begin work. The others are only kept

- `project: Maps` in place of `factory` gives the task a chat session of that project group, and no cycle.
- `chat: true` begins a chat session without a task. It needs no inbox, and has no `column`.
- An automation can wait for a webhook and start a job, a chat or a cycle: see [automations.md](automations.md). Then the webhook needs no inbox either.
- The secret is in `.secrets.yaml` beside `factory.yaml`, or else in the one of `.factory`. Git ignores both. A webhook without `secretName` takes events from everyone who reaches the server.
- The routes below `/api/factory/…/webhooks` write the same file.

## What belongs together

`referenceId` is the key of a ticket, thread or conversation. A second event with the same key makes no second task: its item is linked to the task, the task goes to `column` again, and a new cycle or chat is told what came in. While the task still waits in Todo, the turn that waits is told, and nothing new begins. With `chat: true` the session with that key goes on.

A key counts for all webhooks, so begin it with the name of the system, as in `jira:`. When a field of it is missing, the event has no key.

## The same delivery again

Its id is the header `webhook-id` or `x-github-delivery`, or else the `dedupeKey` of the event, or else the hash of the body. The second one changes nothing, and answers with what came of the first. A delivery is one transaction: after an error nothing of it is there, and the sender can send it again. When the blueprint of a webhook is gone, the item is kept and the log says why nothing began. `webhook_log_entries` has a row for each delivery that was taken in.

## Events that are understood

Those of UB3, by `eventKind`, `subjectType` and `normalized`. They need no templates:

| `subjectType` | Title | Key | Begins work |
|---|---|---|---|
| `slack.message` | who, and the first line | `slack:<channel>:<thread>` | `message.created` |
| `email.message` | the subject | `email:<conversationId>` | `email.created` |
| `jira.issue`, `jira.comment` | the key and the summary | `jira:<key>` | `ticket.created`, `ticket.updated`, `ticket.comment_added` |

Anything else is kept as the object that it is, and always begins work. What Slack, Jira and Outlook send by themselves is not understood yet, so such a webhook needs templates.

## The mock

`.factory/mocks/*.yaml` has events for one webhook each, but for `clock.yaml`, which is about schedules. With `--mock` the server sends them at the rate of `mock_per_minute`, through the same code as an event from outside. One of four is about something that came in before.
