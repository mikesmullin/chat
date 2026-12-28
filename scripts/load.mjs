// Puts many chats, cycles and runs of jobs into the queue of a server with --mock at once, and watches them until they are done.
//   node scripts/load.mjs http://127.0.0.1:3050 [chats] [cycles] [throttle] [seconds] [jobs]
const [base, chats = 1000, cycles = 1000, throttle = 2000, most = 900, jobs = 0] = process.argv.slice(2).map((x, i) => i ? Number(x) : x)
const call = async (path, method = 'GET', body) => {
  const t = performance.now()
  const r = await fetch(base + path, { method, headers: { 'content-type': 'application/json' }, body: body && JSON.stringify(body) })
  const text = await r.text()
  if (!r.ok) throw new Error(method + ' ' + path + ': ' + r.status + ' ' + text)
  return { data: JSON.parse(text), ms: performance.now() - t }
}
const count = async sql => (await call('/api/db/query', 'POST', { sql })).data.rows[0]
const from = Date.now()
await call('/api/queue', 'PATCH', { throttle, mock_per_minute: 0 })
const sent = await call('/api/queue/burst', 'POST', { chats, cycles, jobs })
console.log('sent ' + JSON.stringify(sent.data) + ' in ' + Math.round(sent.ms) + ' ms')
let worst = 0, peak = 0, down = 0
while (true) {
  await new Promise(r => setTimeout(r, 1000))
  const s = Math.round((Date.now() - from) / 1000)
  try {
    const q = await call('/api/queue'), t = await call('/api/tasks/counts')
    const left = (await count("SELECT count(*) AS n FROM runs WHERE kind = 'job' AND state IN ('queued', 'running')"))[0]
    worst = Math.max(worst, q.ms, t.ms); peak = Math.max(peak, q.data.running)
    if (s % 10 === 0) console.log(s + ' s: ' + q.data.waiting + ' wait, ' + q.data.running + ' run, ' + q.data.done + ' done, ' + q.data.failed + ' failed, ' + left + ' jobs go on | ' + JSON.stringify(t.data) + ' | ' + Math.round(q.ms) + ' ms')
    if (q.data.waiting + q.data.held + q.data.running + left === 0) break
  } catch (e) { if (!/fetch failed/.test(String(e))) throw e; down++ }
  if (s > most) { console.log('gave up after ' + s + ' s'); process.exitCode = 1; break }
}
console.log('peak ' + peak + ' at once, slowest answer ' + Math.round(worst) + ' ms, ' + down + ' s without a server, ' + Math.round((Date.now() - from) / 1000) + ' s in all')
