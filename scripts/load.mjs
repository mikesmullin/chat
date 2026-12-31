// Puts many chats and workflow runs into a server with --mock at once, and watches them until they are done.
//   node scripts/load.mjs http://127.0.0.1:3050 [chats] [runs] [seconds]
// Needs a space with an agent file (planner) and a blueprint file (hello) in the server's data folder.
const [base, chatCount = 20, runCount = 20, most = 300] = process.argv.slice(2).map((x, i) => i ? Number(x) : x)
const call = async (path, method = 'GET', body) => {
  const t = performance.now()
  const r = await fetch(base + path, { method, headers: { 'content-type': 'application/json' }, body: body && JSON.stringify(body) })
  const text = await r.text()
  if (!r.ok) throw new Error(method + ' ' + path + ': ' + r.status + ' ' + text)
  return { data: JSON.parse(text), ms: performance.now() - t }
}
const one = (d) => (Array.isArray(d) ? d[0] : d)
const from = Date.now()
await call('/api/queue', 'PATCH', { max_concurrent: 50, mock_per_minute: 0 })
const started = []
for (let i = 0; i < chatCount; i++) {
  const c = one((await call('/api/chats', 'POST', { space: 'mock/delivery', title: 'load chat ' + i })).data)
  await call('/api/chats/' + c.id + '/invite', 'POST', { agent: 'planner', seat: 1 })
  await call('/api/chats/' + c.id + '/messages', 'POST', { text: 'load message ' + i })
  started.push(c.id)
}
for (let i = 0; i < runCount; i++) {
  const r = one((await call('/api/workflows', 'POST', { space: 'mock/delivery', workflow: 'hello', prompt: 'load run ' + i })).data)
  started.push('run' + r.id)
}
console.log('sent ' + JSON.stringify({ chats: chatCount, runs: runCount }) + ' in ' + Math.round(Date.now() - from) + ' ms')
let worst = 0
while (true) {
  await new Promise(r => setTimeout(r, 1000))
  const s = Math.round((Date.now() - from) / 1000)
  try {
    const t0 = performance.now()
    const chats = await call('/api/chats?limit=500')
    const runs = await call('/api/workflows?limit=500')
    worst = Math.max(worst, performance.now() - t0)
    const mine = chats.data.filter(c => started.includes(c.id))
    const myruns = runs.data.filter(r => started.includes('run' + r.id))
    const running = mine.filter(c => c.state === 'running').length + myruns.filter(r => r.state === 'queued' || r.state === 'running' || r.state === 'blocked').length
    const done = mine.filter(c => c.state === 'success').length + myruns.filter(r => r.state === 'success').length
    const failed = mine.filter(c => c.state === 'failure').length + myruns.filter(r => r.state === 'failure').length
    if (s % 10 === 0) console.log(s + ' s: ' + running + ' go on, ' + done + ' done, ' + failed + ' failed | slowest read ' + Math.round(worst) + ' ms')
    if (running === 0) break
  } catch (e) { if (!/fetch failed/.test(String(e))) throw e }
  if (s > most) { console.log('gave up after ' + s + ' s'); process.exitCode = 1; break }
}
console.log('done, slowest read ' + Math.round(worst) + ' ms, ' + Math.round((Date.now() - from) / 1000) + ' s in all')
