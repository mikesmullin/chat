# Judges, suggestions and benchmarks

Everything that measures the work asks in a chat session of its own. Its turn waits in the queue like every other one, and it counts against the throttle. What it says is written together with the end of its turn, so a restart loses nothing and judges nothing twice. `measures` says what such a session works on, and `turns.purpose` what a turn is for. `/quality` shows all of it, and `/chats` has the sessions below Quality.

## Judges

A judge is a file `judges/<name>.md` in the folder of a factory:

    ---
    name: Clear answer
    scopeMode: task              # every session of a cycle. Or `workers: [reviewer]`, or `stages: [test]`
    labels:
      - {value: clear, score: 1, description: someone else can go on from here}
      - {value: unclear, score: 0, description: nobody knows what happened}
    passingScore: 0.6
    samplingRate: 20             # of a hundred
    selfImprovement: true        # what does not pass is a reason for suggestions
    ---
    Could someone who was not there go on from what the agent says?

- When the session of a worker or of a coordinator ends, each judge that covers it takes its chance once. A stage that failed is judged too.
- It reads the last 8 events of the session, 2,000 letters of each. It answers with one of its labels. The label decides the score, and the score whether the run is good enough.
- `POST …/judges/{judge}/judge` judges one session, also again: the new judgement takes the place of the old one. `POST …/judges/{judge}/past` does it for the runs of some days, at most 500 at once, and `preview: true` only counts them.
- A cycle does not wait for its judges.

## Suggestions

`PUT …/improvement` chooses the agent of a factory that looks for improvements, and `POST …/improvement/run` starts it. Nothing starts it by itself. It reads the last 20 runs that did not pass a judge with `selfImprovement: true`, and files each suggestion with `chat__si_suggest`. A person approves it, rejects it, or starts a cycle with it.

## Benchmarks

`benchmarks/<name>.yaml` names what is compared, and `exercises/<name>.yaml` has a prompt:

    apiVersion: chat/v1
    kind: Benchmark
    metadata: {name: Small fixes, description: Compares who finds small mistakes best.}
    spec:
      blueprint: {worker: builder}
      benchmarks:
        - {name: Builder, workers: [{worker: builder}]}
        - {name: Bigger, workers: [{worker: builder, model: another-model}]}
      exercises: [off-by-one]
      judges: [clear]
      trials: 3

Each worker does each exercise as often as `trials` says. That is one session for each trial, at most 500. When it has answered, the judges of the benchmark score it, whatever their sampling rate. Those scores belong to the trial and are no judgements. A run is over when its last trial is, and it failed when one of them did. A stop ends all that waits or runs, and keeps the scores.

## With the mock

- The label of a judge is a random one, and so is the advice of a suggestion. How many runs did not pass is counted for real.
- Nobody counts tokens, so each answer has one for every four letters. What the session had before the prompt counts as cached.
- Judges, benchmarks and the other files of a factory are written without a commit. Without `--mock` each change is a commit in the repository of the factory.

## Metrics

`/metrics` and `GET /api/metrics/global` count what is in `nodes`: each answer leaves an event `gen_info` with its tokens and its times. Nothing has a price yet, so the cost is empty. Every question walks through all events of those days. With 45,000 of them that takes 0.8 s, so the page asks when somebody looks and not after every event. `metrics-page`, the five tabs of one factory, has no page yet: most of it is about pull requests, and the mock makes none.
