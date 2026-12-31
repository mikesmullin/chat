// blood-browser run scripts/e2e.js --allow-private-networks
// The v4 pages, used the way a person does, against the dev server on 3041 (mock brain, mock/delivery space).
// It creates its own task, notice, chat and blueprint run through the API, and answers a notice by hand.
const at = 'http://127.0.0.1:3041'
const seen = []
const js = (code) => page.evaluate('(async () => { ' + code + ' })()')
const until = async (what, code, ms = 8000) => {
  const end = Date.now() + ms
  let last
  for (let pause = 40; Date.now() < end; pause = Math.min(400, pause * 1.4)) { last = await js('try { ' + code + ' } catch (e) { return String(e) }'); if (last === true) { seen.push('ok   ' + what); return } await page.wait(Math.round(pause)) }
  throw new Error('FAIL after ' + seen.length + ' checks: ' + what + '  ' + JSON.stringify(last))
}
const text = (sel) => 'const e = document.querySelector(' + JSON.stringify(sel) + '); const t = e ? e.textContent : "(none)"; '
const there = async (sel) => { for (let i = 0; i < 100; i++) { if (await js('const e = document.querySelector(' + JSON.stringify(sel) + '); return !!e && !e.disabled')) return; await page.wait(20) } throw new Error('there is no ' + sel) }
const tap = async (sel) => {
  await there(sel)
  await js('document.querySelector(' + JSON.stringify(sel) + ').setAttribute("data-tap", "")')
  try { await page.click('[data-tap]') } catch (e) { throw new Error('FAIL after ' + seen.length + ' checks: a click on ' + sel + '  ' + e.message) }
  await js('const e = document.querySelector("[data-tap]"); if (e) e.removeAttribute("data-tap")')
}
const fill = async ({ selector, value }) => {
  await there(selector)
  await js('document.querySelector(' + JSON.stringify(selector) + ').setAttribute("data-tap", "")')
  await page.fill({ selector: '[data-tap]', value })
  await js('const e = document.querySelector("[data-tap]"); if (e) e.removeAttribute("data-tap")')
}
const open = async (path) => {
  await page.goto(at + path)
  await js('window.__clip = ""; Object.defineProperty(navigator, "clipboard", { configurable: true, value: { writeText: async (t) => { window.__clip = t } } })')
}
const api = (method, path, body) => js('const r = await fetch(' + JSON.stringify(path) + ', { method: ' + JSON.stringify(method) + ', headers: { "content-type": "application/json" }' + (body ? ', body: JSON.stringify(' + JSON.stringify(body) + ')' : '') + ' }); const j = await r.json().catch(() => ({})); return { status: r.status, data: j }')

// Sign in as a derived user (Mike is admin of mock/delivery in the dev data folder).
await page.goto(at + '/login')
await until('the login form is there', 'return !!document.querySelector(".gate-name")')
await page.fill({ selector: '.gate-name', value: 'Mike' })
await page.click({ selector: '.gate-form button' })
await until('signed in', 'return !!document.querySelector(".page")')
seen.push('ok   sign in as Mike')

// Overview: the queue levers pause and resume.
await open('/overview')
await until('the overview shows the queue levers', 'return !!document.querySelector(".qc-pause")')
await tap('.qc-pause')
await until('a click pauses the queue', 'const q = await (await fetch("/api/queue")).json(); return q.paused === true || q')
await until('and the button says Resume', 'return document.querySelector(".qc-pause").textContent.includes("Resume")')
await tap('.qc-pause')
await until('and resumes it', 'const q = await (await fetch("/api/queue")).json(); return q.paused === false || q')

// Board + task: a task created over the API shows on the board, opens, and moves.
const mine = 'E2E task ' + Date.now()
const created = await api('POST', '/api/tasks', { space: 'mock/delivery', list: 'inbox', summary: mine, kanban: 'doing' })
if (created.status !== 201) throw new Error('FAIL: create task -> ' + created.status + ' ' + JSON.stringify(created.data))
const taskId = created.data.id
await open('/board')
await until('the board shows the new card in Doing', 'const c = [...document.querySelectorAll(".kc")].find(e => e.querySelector(".kc-title").textContent.includes(' + JSON.stringify(mine) + ')); if (!c) return document.querySelectorAll(".kc-title").length + " cards"; const row = c.closest(".lane-row"); const cell = c.closest(".cell"); const idx = [...row.querySelectorAll(".cell")].indexOf(cell); const names = [...document.querySelectorAll(".head-row .col-head h2")].map(h => h.textContent); return names[idx] === "Doing" || [names, idx]')
await js('document.querySelectorAll(".kc").forEach(c => { if (c.querySelector(".kc-title").textContent.includes(' + JSON.stringify(mine) + ')) c.querySelector(".kc-body").click() })')
await until('the task page loads', 'return !!document.querySelector(".td")')
await until('the task page moves it to Review', 'return location.pathname === "/task/" + '+taskId+' && document.querySelector(".td h1").textContent.includes(' + JSON.stringify(mine) + ')')
await tap('.td-acts .td-btn')
await until('and the move is recorded', 'const t = await (await fetch("/api/tasks/' + taskId + '")).json(); const r = await (await fetch("/api/tasks/' + taskId + '/revisions")).json(); return (t.kanban === "review" && r.some(x => x.changes && x.changes.includes("review"))) || [t.kanban, r]', 10000)

// Inbox: a notice can be answered by hand; a hook delivery became a task with a receipt.
const notice = await api('POST', '/api/notices', { space: 'mock/delivery', kind: 'question', title: 'E2E notice ' + Date.now(), body: 'Please answer me.' })
if (notice.status !== 201) throw new Error('FAIL: create notice -> ' + notice.status)
await open('/inbox')
await until('the notice waits in Needs you', text('.nrow') + 'return t.includes("E2E notice") || t')
await tap('.nrow .quiet')
await fill({ selector: '.nrow-form textarea', value: 'Here is the answer.' })
await tap('.nrow-form .quiet')
await until('and the answer lands', 'const n = await (await fetch("/api/notices")).json(); const mine2 = n.find(x => x.title && x.title.startsWith("E2E notice")); return mine2 && mine2.status === "answered" || JSON.stringify(n).slice(0, 200)', 10000)
const thread = 'e2e-' + Date.now()
await api('POST', '/wh/mock/delivery/slack', { normalized: { text: 'e2e slack item', user: 'ann', channelName: '#maps', threadTs: thread } })
await until('the delivery became a task with its receipt linked', 'const ts = await (await fetch("/api/tasks?limit=50")).json(); const t = ts.find(x => x.external_key === ' + JSON.stringify(thread) + '); return t && t.hooks_received_id > 0 || ts.map(x => x.external_key)', 10000)
const hookTask = (await api('GET', '/api/tasks?limit=50')).data.find(t => t.external_key === thread)
await open('/task/' + hookTask.id)
await until('the receipt toggle is there', 'return !!document.querySelector(".td-work-btn")', 15000)
await tap('.td-work-btn')
await until('and the receipt renders the slack body', text('.hr') + 'return t.includes("e2e slack item") || t.slice(0, 200)')

// Chats: invite the planner, ask, and the mock answers.
const chat = await api('POST', '/api/chats', { space: 'mock/delivery', title: 'E2E chat ' + Date.now() })
if (chat.status !== 201) throw new Error('FAIL: create chat -> ' + chat.status)
const chatId = (Array.isArray(chat.data) ? chat.data[0] : chat.data).id
await api('POST', '/api/chats/' + chatId + '/invite', { agent: 'planner', seat: 1 })
await open('/chats/' + chatId)
await until('the composer is there', 'return !!document.querySelector("footer textarea")', 25000)
await fill({ selector: 'footer textarea', value: 'Hello planner, e2e here.' })
await until('the send button is ready', 'const b = document.querySelector("footer .btn-primary"); return !!b && !b.disabled')
await tap('footer .btn-primary')
await until('the mock answers in the chat', text('.history') + 'return t.includes("This is the mock") || t.slice(0, 300)', 20000)

// Workflows: start the hello blueprint and watch it succeed.
await api('POST', '/api/blueprints', { name: 'e2e-hello', space: 'mock/delivery', doc: { worker: 'planner', stages: [{ name: 'only', prompt: 'Say hi', to: [{ stage: 'end' }] }] } })
const started = await api('POST', '/api/workflows', { space: 'mock/delivery', workflow: 'e2e-hello', prompt: 'hi' })
if (started.status !== 201) throw new Error('FAIL: start workflow -> ' + started.status + ' ' + JSON.stringify(started.data))
const runId = (Array.isArray(started.data) ? started.data[0] : started.data).id
await until('the run succeeds', 'const r = await (await fetch("/api/workflows/" + ' + runId + ')).json(); const run = Array.isArray(r) ? r[0] : r; return run.state === "success" || run.state', 30000)
await open('/workflows/' + runId)
await until('the run page shows its stage', text('.stage') + 'return t.includes("only") || t.slice(0, 200)')

// Quality, org, metrics: the pages read their v4 data.
await open('/quality/judges')
await until('the judges tab loads', 'return !!document.querySelector(".body")')
await open('/org')
await until('the org chart shows the space tile', text('.tile') + 'return t.includes("mock/delivery") || t.slice(0, 200)')
await open('/metrics')
await until('the metrics count the chats', 'const g = await (await fetch("/api/metrics/global?range=30d&limit=5")).json(); const t = document.body.textContent; return g.sessions > 0 && t.includes("Sessions") || [g.sessions, t.slice(0, 100)]', 15000)

console.log(seen.join('\n'))
console.log(seen.length + ' checks passed')
