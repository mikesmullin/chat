// blood-browser run scripts/e2e.js --allow-private-networks
// Uses the pages the way a person does, and leaves the units, the comments and the levers of the queue as they were.
// It makes one task, and flushes it to Done at the end. Tasks that are in Todo at that time are released or flushed with it.
const at = 'http://127.0.0.1:3041'
const seen = []
let undo = ''
const js = (code) => page.evaluate('(async () => { ' + code + ' })()')
const until = async (what, code, ms = 4000) => {
  const end = Date.now() + ms
  let last
  // A script has 1000 steps and each call is one, so the waits grow. Do not wait inside of the page: it hardly loads meanwhile.
  for (let pause = 40; Date.now() < end; pause = Math.min(400, pause * 1.4)) { last = await js('try { ' + code + ' } catch (e) { return String(e) }'); if (last === true) { seen.push('ok   ' + what); return } await page.wait(Math.round(pause)) }
  if (undo) await js(undo)
  throw new Error('FAIL after ' + seen.length + ' checks: ' + what + '  ' + JSON.stringify(last))
}
const text = (sel) => 'const e = document.querySelector(' + JSON.stringify(sel) + '); const t = e ? e.textContent : "(none)"; '
const there = async (sel) => { for (let i = 0; i < 100; i++) { if (await js('const e = document.querySelector(' + JSON.stringify(sel) + '); return !!e && !e.disabled')) return; await page.wait(20) } throw new Error('there is no ' + sel) }
// A real click on the first match. The browser refuses a selector with more than one.
const tap = async (sel) => {
  await there(sel)
  await js('document.querySelector(' + JSON.stringify(sel) + ').setAttribute("data-tap", "")')
  try { await page.click('[data-tap]') } catch (e) { if (undo) await js(undo); throw new Error('FAIL after ' + seen.length + ' checks: a click on ' + sel + '  ' + e.message) }
  await js('const e = document.querySelector("[data-tap]"); if (e) e.removeAttribute("data-tap")')
}
const fill = async ({ selector, value }) => {
  await there(selector)
  await js('document.querySelector(' + JSON.stringify(selector) + ').setAttribute("data-tap", "")')
  await page.fill({ selector: '[data-tap]', value })
  await js('const e = document.querySelector("[data-tap]"); if (e) e.removeAttribute("data-tap")')
}
const tab = async (name) => {
  const code = 'const e = [...document.querySelectorAll("[role=tab]")].find(e => e.textContent === ' + JSON.stringify(name) + '); if (e) e.click(); return !!e'
  for (let i = 0; i < 100; i++) { if (await js(code)) return; await page.wait(20) }
  throw new Error('there is no tab ' + name)
}
const open = async (path) => {
  await page.goto(at + path)
  await js('window.__clip = ""; window.__same = true; Object.defineProperty(navigator, "clipboard", { configurable: true, value: { writeText: async (t) => { window.__clip = t } } })')
}

// The server sends a browser that is not signed in to the login page.
await page.goto(at + '/login')
await page.wait({ selector: '.gate-name' })
await page.fill({ selector: '.gate-name', value: 'Mike' })
await page.click({ selector: '.gate-form button' })
await page.wait({ selector: '.page' })

// ── / and /board. The queue is paused meanwhile, so that nothing moves by itself.
await open('/')
const levers = await js('const q = await (await fetch("/api/queue")).json(); return { paused: q.paused, throttle: q.throttle, mock_per_minute: q.mock_per_minute }')
const patch = (b) => 'await fetch("/api/queue", { method: "PATCH", headers: { "content-type": "application/json" }, body: ' + JSON.stringify(JSON.stringify(b)) + ' }); '
const line = 'const q = await (await fetch("/api/queue")).json(); '
const card = (name) => 'const c = [...document.querySelectorAll(".kc")].find(e => e.querySelector(".kc-title").textContent === ' + JSON.stringify(name) + '); '
const column = (name) => card(name) + 'return c?.closest(".col").dataset.drop'
const drag = (name, to) => js(card(name) + 'const g = c.querySelector(".kc-grip"), a = g.getBoundingClientRect(), b = document.querySelector("[data-drop=' + to + ']").getBoundingClientRect(); const ev = (t, x, y) => g.dispatchEvent(new PointerEvent(t, { bubbles: true, cancelable: true, pointerId: 1, button: 0, clientX: x, clientY: y })); ev("pointerdown", a.x + 3, a.y + 3); ev("pointermove", a.x + 20, a.y + 20); ev("pointermove", b.x + 40, b.y + 60); await new Promise(r => setTimeout(r, 60)); const ghost = !!document.querySelector(".ghost"), over = document.querySelector(".is-over")?.dataset.drop; ev("pointerup", b.x + 40, b.y + 60); return [ghost, over]')
undo = patch(levers)
await js(patch({ paused: false, mock_per_minute: 0 }))
await until('the overview shows the levers and three lanes', 'return document.querySelectorAll(".lane").length === 3 && document.querySelector(".qc-pause").textContent === "Pause"')
await tap('.qc-pause')
await until('a click pauses the queue', line + 'return q.paused && document.querySelector(".qc-pause").textContent === "Resume" || q')
await js('const e = document.querySelector(".qc input[type=range]"); e.value = 5; e.dispatchEvent(new Event("input", { bubbles: true })); e.dispatchEvent(new Event("change", { bubbles: true }))')
await until('the slider sets how many run at once', line + 'return q.throttle === 6 && document.querySelector(".qc-name b").textContent === "6" || q.throttle')

const mine = 'Try the board ' + Date.now()
const id = await js('const r = await fetch("/api/tasks", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ summary: ' + JSON.stringify(mine) + ' }) }); return (await r.json()).id')
await open('/board')
await until('Backlog is hidden at first', 'return [...document.querySelectorAll(".col")].map(e => e.dataset.drop).join() === "todo,doing,review,done"')
await tap('.bg-quiet')
await until('and it shows on request', column(mine) + ' === "backlog"')
await drag(mine, 'todo')
await until('a task without work to do stays in Backlog, and the board says why', text('.top .bad') + card(mine) + 'return t.includes("no blueprint and no project group") && c.closest(".col").dataset.drop === "backlog" || t')
await js(card(mine) + 'c.querySelector(".kc-body").click()')
await tap('.td-prop-project')
await until('the task offers what could work on it', 'const e = [...document.querySelectorAll(".cp-row")].find(e => e.textContent.includes("Maps")); if (e) e.click(); return !!e || document.querySelector(".cp-list").innerHTML')
await until('it gets a project group', 'return document.querySelector(".td-prop-project").textContent.includes("Maps")')
await tap('.td-close')
await until('the task closes to the board', 'return location.pathname === "/board"')
await tap('.bg-open')
await until('the gate releases it to Todo', column(mine) + ' === "todo"')
await until('and its turn waits in the queue', 'const r = await (await fetch("/api/queue/turns?state=waiting&limit=500")).json(); return r.some(t => t.task_id === ' + JSON.stringify(id) + ')')
await tap('.bg-quiet')
await until('Backlog hides again', 'return document.querySelectorAll(".col").length === 4')
const dragged = await drag(mine, 'review')
if (!dragged[0] || dragged[1] !== 'review') throw new Error('FAIL the drag shows no card or no column: ' + JSON.stringify(dragged))
await until('a drag moves it to Review', column(mine) + ' === "review"')
await until('and takes it out of the queue', 'const r = await (await fetch("/api/queue/turns?state=waiting&limit=500")).json(); return !r.some(t => t.task_id === ' + JSON.stringify(id) + ')')
await js(card(mine) + 'c.querySelector(".kc-body").click()')
await tap('.td-prop-status')
await until('the status palette offers Todo', 'const e = [...document.querySelectorAll(".cp-row")].find(e => e.textContent.includes("Todo")); if (e) e.click(); return !!e || document.querySelector(".cp-list").innerHTML')
await until('a task in Review can try again', 'const r = await (await fetch("/api/tasks/' + id + '")).json(); return r.kanban === "todo" || r')
await open('/')
await tap('.is-end .qc-small')
await tap('.is-end .is-danger:not(.qc-nuke)')
await until('a flush empties Todo', 'const c = await (await fetch("/api/tasks/counts")).json(); return c.todo === 0 || c')
await tap('.qc-nuke')
await until('Nuke asks first, and names what goes', text('.qc-armed') + 'return t.includes("all items, tasks, chat sessions and cycles") && t.includes("no way back") || t')
await tap('.qc-armed .qc-small')
await until('and keeps everything when the answer is no', 'const c = await (await fetch("/api/tasks/counts")).json(); return !document.querySelector(".qc-armed") && c.done > 0 || c')
await until('the route refuses without a clear yes', 'const r = await fetch("/api/queue/nuke", { method: "POST", headers: { "content-type": "application/json" }, body: JSON.stringify({ sure: false }) }); return r.status === 422 || r.status')
await open('/board')
await until('and the task is in Done with the reason', card(mine) + 'return c && c.closest(".col").dataset.drop === "done" && c.querySelector(".kc-error").textContent.startsWith("Flushed by") || c?.textContent')
await js(undo)
undo = ''

// ── /inbox. The example item is gone after a nuke.
await open('/inbox')
await until('the inbox has its lists', 'return document.querySelectorAll(".lists .list").length >= 1 && !!document.querySelector(".find")')
if (await js('return (await fetch("/api/inbox/items/it-scale")).ok')) {
  await fill({ selector: '.find', value: 'scale of the map' })
  await until('a search finds the ticket', 'return [...document.querySelectorAll(".ir-title")].some(e => e.textContent.startsWith("MAP-12 "))')
  await open('/inbox?item=it-scale')
  await until('a ticket looks like a ticket', text('.jt-ticket') + 'return t.includes("MAP-12") && t.includes("To Do") && !document.querySelector(".ic-json") || t')
  await js('[...document.querySelectorAll(".item-head .quiet")][0].click()')
  await until('and shows as it came on request', text('.ic-json pre') + 'return t.includes("\\"eventKind\\": \\"ticket.created\\"") || t')
  if (await js('return !!document.querySelector(".make .main")')) {
    await until('nothing starts before someone chooses what works on it', 'return document.querySelector(".make .main").disabled')
    await tap('.make .dropdown-btn')
    await until('the choices are there', 'const e = [...document.querySelectorAll(".make .dropdown-item")].find(e => e.textContent === "Maps"); if (e) e.click(); return !!e')
    await until('and then it can start', 'return !document.querySelector(".make .main").disabled')
  }
  await tap('.buttons.end .quiet')
  await until('a delete asks first', text('.buttons.end') + 'return t.includes("Delete it for good") || t')
}

// ── /cycles and /chats. The examples are gone after a nuke. The queue is paused, so that a message waits.
await open('/cycles')
await until('the cycles have their states', 'return document.querySelectorAll(".tabs .tab").length === 6 && !!document.querySelector(".rows")')
if (await js('return (await fetch("/api/factory/cycles/4")).ok')) {
  await open('/cycles?cycle=4')
  await until('a cycle says how it went', text('.head') + 'return t.includes("Show the scale of the map") && t.includes("is done") || t')
  await until('and which stages it was in', text('.steps') + 'return t.includes("It was in no stage.") || t')
  await tap('.head a.quiet')
  await until('its coordinator is one click away', text('.one') + 'return location.pathname === "/chats" && t.includes("Coordinates cycle 1") && t.includes("The cycle decides") && !document.querySelector(".one textarea") || t')
  await js('history.back()')
  await until('and the way back', 'return location.pathname === "/cycles" && !!document.querySelector(".steps")')
}
// ── /jobs. The queue is paused, so that the run stays where it is, with the mock and without it.
const held = await js('return (await (await fetch("/api/queue")).json()).paused')
const hold = (on) => 'await fetch("/api/queue", { method: "PATCH", headers: { "content-type": "application/json" }, body: JSON.stringify({ paused: ' + on + ' }) }); '
undo = hold(held)
await js(hold(true))
await open('/jobs')
await until('what starts by itself is listed, and every job', 'const a = (await (await fetch("/api/automations/all")).json()).length, j = (await (await fetch("/api/jobs")).json()).length; const n = [document.querySelectorAll(".ck").length, document.querySelectorAll(".job").length]; return n[0] === a && n[1] === j && j > 0 || n')
await tap('.job button')
await until('a click starts a job, and shows its run', text('.run-panel') + 'return location.search.startsWith("?run=") && t.includes("manual trigger") && t.includes("queued") || t')
await until('the run is in the list', 'return !!document.querySelector(".jr.is-on")')
await tap('.run-panel .danger')
await until('a stop ends one that waits', text('.run-panel') + 'return t.includes("stopped") && t.includes("aborted") && !document.querySelector(".run-panel .danger") || t')
// ── /quality, for the team of the mock. The queue still is paused, so the trials of the benchmark only wait.
const quality = '/api/factory/factories/mock/delivery'
if (await js('return (await fetch("' + quality + '/judges")).ok')) {
  await open('/quality?factory=mock/delivery')
  await until('the judges of a factory are listed', 'const j = await (await fetch("' + quality + '/judges")).json(); const t = document.querySelector(".body").textContent; return j.length > 0 && j.every(x => t.includes(x.name)) || t')
  await js('history.pushState(null, "", "/quality?factory=mock/delivery&judge=clear"); dispatchEvent(new PopStateEvent("popstate"))')
  await until('a judge shows how the runs did', text('.body') + 'return t.includes("Clear answer") && t.includes("Judge trend") || t')
  await tap('.sd-head .sd-btn')
  await until('it counts the runs of the past before it judges them', text('.sd-count') + 'return / of \\d+ runs in scope will be judged/.test(t) || t')
  await js('[...document.querySelectorAll("button")].find(b => b.textContent.trim() === "Cancel").click()')
  await until('and nothing is judged without a yes', 'return !document.querySelector(".sd-count")')
  await js('[...document.querySelectorAll(".sd-tab")].find(b => b.textContent === "Config").click()')
  await until('its settings are those of the file', 'const j = await (await fetch("' + quality + '/judges/clear")).json(); const v = document.querySelector(".sd-form textarea").value; return v === j.rubric || v')
  // The file is written in another layout, so it gets back what it had.
  const rubric = await js('return (await (await fetch("' + quality + '/file?path=judges/clear.md")).json()).content')
  const back = 'await fetch("' + quality + '/file", { method: "PUT", headers: { "content-type": "application/json" }, body: ' + JSON.stringify(JSON.stringify({ path: 'judges/clear.md', content: rubric })) + ' }); '
  undo = back + hold(held)
  await js('[...document.querySelectorAll(".sd-head .sd-btn")].find(b => b.textContent.trim() === "Save").click()')
  await until('a judge can be saved', text('.sd-note') + 'return t.startsWith("Saved to judges/clear.md") || [t, document.querySelector(".bad")?.textContent]')
  await js(back)
  undo = hold(held)
  await open('/quality?factory=mock/delivery&tab=suggestions')
  await until('the suggestions have their buttons', text('.body') + 'return t.includes("Run now") && t.includes("In review") || t')
  await open('/quality?factory=mock/delivery&tab=benchmarks')
  await tap('.bn-new')
  await until('a new benchmark begins with a worker', 'const v = document.querySelector("[aria-label=\\"name of the configuration\\"]"); return !!v && v.value === "Baseline" || !!v')
  await tap('.bf-actions .primary')
  await until('and does not go without a name', text('.bf-error') + 'return t === "A benchmark needs a name." || t')
  await js('[...document.querySelectorAll(".bn-name")].find(b => b.textContent === "Small fixes").click()')
  await until('a benchmark shows its exercises', text('.body') + 'return location.search.includes("benchmark=small-fixes") && t.includes("Off by one") || t')
  await js('[...document.querySelectorAll("button")].find(b => b.textContent.trim() === "Run").click()')
  await until('a run puts every trial into the queue', text('.run') + 'const b = await (await fetch("' + quality + '/benchmarks/small-fixes")).json(); return t.includes("Runs") && t.includes("0 of 18 trials") && b.runs[0].trials.length === 18 && b.runs[0].trials.every(x => x.state === "queued") || t')
  const trial = await js('return (await (await fetch("' + quality + '/benchmarks/small-fixes")).json()).runs[0].trials[0].session_id')
  await tap('.run .quiet')
  await until('and a stop ends them all', text('.run') + 'const b = await (await fetch("' + quality + '/benchmarks/small-fixes")).json(); return t.includes("Stopped") && t.includes("18 of 18") && b.runs[0].trials.every(x => x.state === "cancelled") || t')
  await open('/chats?chat=' + trial)
  await until('a trial is a chat that a person only reads', text('.one') + 'return t.includes("Tries an exercise of small-fixes for mock/delivery") && !document.querySelector(".one textarea") || t')
}
await js(undo)
undo = ''

// ── /metrics
// The page counts once when it opens, and the mock keeps making sessions, so reload it first.
await open('/metrics')
await page.wait({ selector: '.gm-kpis' })
await until('the numbers are those of the database', 'const g = await (await fetch("/api/metrics/global?range=30d")).json(); const t = document.querySelector(".gm-kpis").textContent; return g.sessions > 0 && t.includes("Sessions" + g.sessions.toLocaleString("en-US")) || [g.sessions, t]', 20000)
await js('[...document.querySelectorAll(".mc-pill")].find(b => b.textContent === "7d").click()')
await until('another range counts other days', text('.inner') + 'return t.includes("Last 7 days") || t.slice(0, 200)', 20000)
await fill({ selector: '.gm-input', value: 'no chat has this name' })
await until('a search narrows the sessions', text('.inner') + 'return t.includes("No sessions match this view.") || t.slice(-200)', 20000)

await open('/ask')
await until('a new chat can begin', 'return !!document.querySelector(".start textarea")')
if (await js('return (await fetch("/api/sessions/s-tiles")).ok')) {
  const paused = await js('return (await (await fetch("/api/queue")).json()).paused')
  const pause = (on) => 'await fetch("/api/queue", { method: "PATCH", headers: { "content-type": "application/json" }, body: JSON.stringify({ paused: ' + on + ' }) }); '
  undo = pause(paused)
  await js(pause(true))
  await open('/chats?chat=s-tiles')
  await until('a chat shows what was said and done', text('.history') + 'return t.includes("Each tile is rendered again") && document.querySelectorAll(".history [data-row]").length === 3 || t')
  await fill({ selector: '.one textarea', value: 'A message of the page check' })
  await tap('.one .btn-primary')
  await until('a message waits in the queue', text('.queue-card') + 'return t.includes("A message of the page check") && document.querySelector(".one textarea").value === "" || t')
  await tap('.queue-dequeue')
  await until('and comes back when it is taken back', 'return !document.querySelector(".queue-card") && document.querySelector(".one textarea").value === "A message of the page check"')
  await js(undo)
  undo = ''
  // A long history, made up here: only what is near the view is drawn, and nothing jumps.
  await open('/chats')
  await js('const real = window.fetch; window.fetch = async (u, o) => String(u).includes("/s-tiles/tree") ? new Response(JSON.stringify(String(u).includes("after=0") ? Array.from({ length: 3000 }, (_, i) => ({ id: "x" + i, session_id: "s-tiles", seq: i + 1, kind: i % 2 ? "assistant" : "user", content: "Row " + i + " " + "and more words ".repeat(i * 7 % 40), ts: 1798120907600 })) : [])) : real(u, o); history.pushState(null, "", "/chats?chat=s-tiles"); dispatchEvent(new PopStateEvent("popstate"))')
  await until('a long history opens at its end, with few rows drawn', 'const m = document.querySelector("[data-rows]"), r = m.querySelectorAll(":scope > [data-row]"); return m.dataset.rows === "3000" && r.length < 100 && r[r.length - 1].dataset.row === "2999" && m.scrollHeight - m.scrollTop - m.clientHeight < 2 || [m.dataset.rows, r.length]', 15000)
  await js('document.querySelector("[data-rows]").scrollTop = 0')
  await until('its start is there too', 'const m = document.querySelector("[data-rows]"), r = m.querySelectorAll(":scope > [data-row]"); return r[0].dataset.row === "0" && r.length < 100 && r[0].textContent.includes("Row 0") || r[0].dataset.row')
  await until('and it does not jump while it scrolls', 'const m = document.querySelector("[data-rows]"); m.scrollTop = m.scrollHeight / 2; const f = () => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r))); await f(); await f(); for (let i = 0; i < 15; i++) { const top = m.getBoundingClientRect().top, a = [...m.querySelectorAll(":scope > [data-row]")].find(e => e.getBoundingClientRect().bottom > top + 5), y = a.getBoundingClientRect().top; m.scrollTop -= 200; await f(); const b = [...m.querySelectorAll(":scope > [data-row]")].find(e => e.dataset.row === a.dataset.row); if (!b || Math.abs(b.getBoundingClientRect().top - y - 200) > 3) return "row " + a.dataset.row + " moved" } return true', 15000)
}

// ── /sandboxes, only against scripts/sbox-fake.mjs, because everything here would happen to a real one.
const boxes = 'const l = await (await fetch("/api/sandboxes")).json(); '
if (await js(boxes + 'return l.boxes.some(b => b.id === "sandbox2-fake-1")')) {
  await open('/sandboxes')
  await until('each sandbox has a small picture of its desktop', 'const p = document.querySelectorAll(".sbt img[data-state=live]"); return p.length === 2 && [...p].every(i => i.naturalWidth === 320) || p.length')
  await until('the small pictures keep no connection', 'return document.querySelectorAll("canvas").length === 0 && document.querySelector(".head h1").textContent === "2 sandboxes" || document.querySelector(".head h1").textContent')
  await tap('.make')
  await until('a new desktop starts, and then has a picture', 'return document.querySelectorAll(".sbt img[data-state=live]").length === 3 || document.querySelectorAll(".sbt").length', 9000)
  await until('no page gets the token of a sandbox', boxes + 'return !JSON.stringify(l).includes("secret") || l')
  await tap('.sbt:last-child .sbt-bin')
  await until('the first click on the bin only arms it', boxes + 'return l.boxes.length === 3 && document.querySelector(".sbt:last-child .sbt-bin").textContent === "Destroy?" || l.boxes.length')
  await tap('.sbt:last-child .sbt-bin')
  await until('the second one destroys the sandbox', boxes + 'return l.boxes.length === 2 && document.querySelectorAll(".sbt").length === 2 || l.boxes.length', 9000)
  await tap('.sbt:first-child .sbt-pic')
  await until('a click on the picture opens it in full size', 'const c = document.querySelector("canvas"); return location.search === "?box=sandbox2-fake-1" && c.dataset.state === "live" && c.width === 320 || [location.search, c && c.dataset.state]')
  const colour = 'const c = document.querySelector("canvas"), d = c.getContext("2d").getImageData(9, 9, 1, 1).data; '
  await until('the picture is that of the desktop', colour + 'return d[2] > d[0] || [...d]')
  await js('const c = document.querySelector("canvas"), r = c.getBoundingClientRect(), o = { bubbles: true, cancelable: true, pointerId: 1, button: 0, clientX: r.left + r.width / 2, clientY: r.top + r.height / 4 }; c.setPointerCapture = () => {}; c.dispatchEvent(new PointerEvent("pointerdown", o)); c.dispatchEvent(new PointerEvent("pointerup", o)); for (const k of ["A", "Escape"]) for (const t of ["keydown", "keyup"]) c.dispatchEvent(new KeyboardEvent(t, { bubbles: true, cancelable: true, key: k, code: k })); c.blur()')
  await until('the desktop answers a click', colour + 'return d[0] > d[2] || [...d]')
  await until('the sandbox hears the mouse and the keys in order, and nothing stays down', 'const w = (await (await fetch("/api/sandboxes/sandbox2-fake-1/open", { method: "POST", headers: { "content-type": "application/json" }, body: "{}" })).json()).url; const h = await (await fetch(w.replace("ws", "http").replace(/.s.sandbox.*/, "/heard"))).json(); const t = h.map(m => m.t + (m.key || "")).join(" "); return t === "down up keydownA keyupA keydownEscape keyupEscape release" && h[0].x === 160 && h[0].y === 50 || h')
  await until('Escape goes to the sandbox and not to the page', 'return location.search === "?box=sandbox2-fake-1"')
  await tap('.head a')
  await until('back on the wall nothing stays open', 'return document.querySelectorAll("canvas").length === 0 && document.querySelectorAll(".sbt").length === 2')
}

// ── /storybook
await open('/storybook')
await until('the storybook opens on its collections, and draws no canvas', 'const b = await (await fetch("/_vein/bundle")).json(); const n = b.units.filter(u => u.collection).length, t = document.querySelectorAll(".wall .ct").length; return n > 0 && t === n && !document.querySelector("figure") && !document.querySelector(".vein-broken") || [t, n]')
await until('every component is in a collection', 'return ![...document.querySelectorAll(".wall h3")].some(e => e.textContent === "In no collection yet")')
await fill({ selector: '.find', value: 'a' })
await until('a search with too many answers only narrows the wall', text('.wall .hint') + 'return t.includes("Type more") && !document.querySelector("figure") || t')
await fill({ selector: '.find', value: 'pr-avatar' })
await until('and draws them when they are few', 'const n = [...document.querySelectorAll("article h3")].map(e => e.textContent); return n.length === 1 && n[0] === "pr-avatar" && document.activeElement === document.querySelector(".find") || n')
// `fill` with nothing sends no event in this browser.
await js('const e = document.querySelector(".find"); e.value = ""; e.dispatchEvent(new Event("input", { bubbles: true }))')
await until('an empty search is the wall again', 'return !!document.querySelector(".wall .ct")')
await tap('.wall .ct h3 a')
await until('a tile opens its collection', 'return location.search.startsWith("?collection=") && document.querySelectorAll("figure").length > 0')
await js('history.back()')
await until('and the back button closes it', 'return location.search === "" && !!document.querySelector(".wall .ct")')
// A canvas that was panned takes its place with it when it goes, and does not leave it to the page.
const pan = 'const c = document.querySelector("[data-canvas]"), r = c.getBoundingClientRect(); for (let i = 0; i < 6; i++) c.dispatchEvent(new WheelEvent("wheel", { deltaY: 300, clientX: r.x + 200, clientY: r.y + 200, bubbles: true, cancelable: true })); '
const still = 'const p = document.querySelector("#app").firstElementChild; const y = Math.round(p.getBoundingClientRect().top); '
await open('/storybook?collection=inbox')
await until('a collection is there to pan', 'return document.querySelectorAll("figure").length > 0')
await js(pan)
await until('the wheel pans it', 'return document.querySelector(".board").getBoundingClientRect().top < -1000')
await js('[...document.querySelectorAll(".tree .row")].find(e => e.textContent.startsWith("All collections")).click()')
await until('the way back to the wall leaves the page where it is', still + 'return !!document.querySelector(".wall .ct") && y === 0 && !p.style.transform || [y, p.style.transform]')
await js('history.pushState(null, "", "/storybook?collection=jobs"); dispatchEvent(new PopStateEvent("popstate"))')
await until('and the next collection begins at its start', still + 'const b = document.querySelector(".board"); return !!b && y === 0 && b.getBoundingClientRect().top > 0 || [y, b && b.style.transform]')
await js(pan + 'history.pushState(null, "", "/inbox"); dispatchEvent(new PopStateEvent("popstate"))')
await until('so does the way to another page', still + 'return !!document.querySelector(".lists") && y === 0 && !p.style.transform || [y, p.style.transform]')
await open('/storybook')
await until('no unit breaks the contract', 'const b = await (await fetch("/_vein/bundle")).json(); const x = b.units.flatMap(u => u.issues); return x.length === 0 || x')
// One collection at a time: this browser needs half a minute for all of them at once.
for (const group of await js('const b = await (await fetch("/_vein/bundle")).json(); return b.units.filter(u => u.collection).map(u => u.collection)')) {
  await js('history.pushState(null, "", "/storybook?collection=' + group + '"); dispatchEvent(new PopStateEvent("popstate"))')
  await until(group + ': every state is on the canvas, and nothing is broken', 'const b = await (await fetch("/_vein/bundle")).json(); const c = b.units.find(u => u.collection === ' + JSON.stringify(group) + '); const n = b.units.filter(u => u.component && c.components.includes(u.component)).reduce((a, u) => a + u.states.length, 0); const f = document.querySelectorAll("figure").length; return f === n && !document.querySelector(".vein-broken") || [f, n, document.querySelector(".vein-broken")?.textContent]', 25000)
  await until(group + ': the tree is the DOM, with the same instances below each state', 'const all = [...document.querySelectorAll(".tree .row")]; const rows = all.map(r => parseInt(r.style.paddingLeft)); const tree = []; rows.forEach((p, i) => { if (p === 22) tree.push(0); else if (p > 22 && all[i].querySelector(".note")?.textContent !== "draws nothing") tree[tree.length - 1]++ }); const dom = [...document.querySelectorAll("figure")].map(f => new Set([...f.querySelectorAll(".stage [data-i]")].flatMap(e => e.dataset.i.split(" "))).size).map(n => Math.max(0, n - 1)); const i = tree.findIndex((n, i) => n !== dom[i]); return tree.length === dom.length && i < 0 || [i, tree[i], dom[i], document.querySelectorAll("figure")[i]?.closest("article")?.querySelector("h3")?.textContent]', 15000)
}
await open('/storybook?find=pr-thread')
await until('a link opens one component', 'return !!document.querySelector("figure .pr-thread")')
// Where something is on the canvas: how far its middle is from the middle of the canvas, its scale, and how much of the room it takes.
const spot = (sel) => 'const c = document.querySelector(".canvas").getBoundingClientRect(), b = document.querySelector(".board"), z = b.getBoundingClientRect().width / b.offsetWidth, r = [...document.querySelectorAll(' + JSON.stringify(sel) + ')].map(e => e.getBoundingClientRect()), x = Math.min(...r.map(e => e.left)), y = Math.min(...r.map(e => e.top)), W = Math.max(...r.map(e => e.right)) - x, H = Math.max(...r.map(e => e.bottom)) - y; const off = [x + W / 2 - c.x - c.width / 2, y + H / 2 - c.y - c.height / 2].map(Math.round), room = Math.max(W / (c.width - 80), H / (c.height - 80)), mid = off.every(n => Math.abs(n) < 3); '
const press = (code) => js('document.activeElement.blur(); document.body.dispatchEvent(new KeyboardEvent("keydown", { key: ".", code: ' + JSON.stringify(code) + ', bubbles: true, cancelable: true }))')
await tap('figure .pr-thread .name-tag')
await until('a click selects the innermost component', text('.inspect h4') + 'const w = document.querySelector(".inspect .where").textContent; return t === "name-tag" && w === "pr-thread / Merged / name-tag" || [t, w]')
await until('it is marked on the canvas and in the tree', 'const m = document.querySelectorAll("[data-mark]"); return m.length === 1 && !!m[0].closest(".pr-thread") && document.querySelectorAll(".row.on").length === 1 || m.length')
await tap('.inspect .cite')
await until('cite [1] is in the clipboard', 'return /^\\[1\\] component .name-tag. in units\\/components\\/harness\\/name-tag\\.yaml/.test(window.__clip) || window.__clip')
await until('its selector finds the element', 'const s = window.__clip.match(/selector: (.*)/)[1]; const e = document.querySelector(s); return !!e && !!e.closest(".pr-thread") || s')
await js('window.__len = history.length')
await fill({ selector: '.find', value: 'switch' })
await until('the search leaves what fits', 'return document.querySelectorAll("figure .sw").length >= 4 && !document.querySelector("figure .pr-thread")')
await until('the address has the search, and the back button has no trail of it', 'return location.search === "?find=switch" && history.length === window.__len || [location.search, history.length, window.__len]')
await until('what it found is in the middle, at 1:1', spot('[data-fit]') + 'return Math.abs(z - 1) < .01 && (mid || room > 1 && Math.abs(x - c.x - 40) < 3) || [off, z, room]')
await press('NumpadDecimal')
await until('without a match for the selection, the key does nothing', spot('[data-fit]') + 'return Math.abs(z - 1) < .01 || z')
await tap('figure .sw')
await until('a switch flips, and says so', 'return document.querySelectorAll("figure.on .sw.is-off").length === 1')
await js('window.__moves = 0; new MutationObserver(m => { window.__moves += m.length }).observe(document.querySelector(".board"), { attributes: true, attributeFilter: ["style"] })')
await press('NumpadDecimal')
await until('numpad . fits the selection', spot('figure.on') + 'return mid && z > 1.05 && (Math.abs(room - 1) < .02 || Math.abs(z - 4) < .01) || [off, z, room]')
await js('await new Promise(r => setTimeout(r, 400))')
await until('only the frame has an outline', 'const o = [...document.querySelectorAll("[data-mark]")].map(e => getComputedStyle(e).outlineStyle); return o.length > 0 && o.every(s => s === "none") || o')
await until('it got there in one step', 'return window.__moves === 1 || window.__moves')
await press('NumpadDecimal')
await until('and again it is 1:1, in the middle', spot('figure.on') + 'return mid && Math.abs(z - 1) < .01 || [off, z]')
await tap('.inspect .cite')
await until('cite [2] comes after [1]', 'return window.__clip.includes("[1] component") && /\\[2\\] component .switch/.test(window.__clip) || window.__clip')
await tab('Events')
await until('the event is in the log', text('.inspect .event') + 'return t.includes("switch · On") || t')
await tab('Props')
await fill({ selector: '.inspect input[type=text]', value: 'Changed here' })
await until('a prop changes the canvas', text('figure.on .stage') + 'return t.includes("Changed here") || t')
await tab('Comments')
await fill({ selector: '.box textarea', value: 'from the e2e' })
await tap('.box .add')
await until('a comment is saved beside the unit', 'const c = await (await fetch("/api/studio/comments")).json(); return c.some(x => x.text === "from the e2e" && x.file.endsWith("switch.yaml") && x.at === "states.On") || c')
await until('it shows', text('.box .one p') + 'return t === "from the e2e" || t')
await js('for (const c of await (await fetch("/api/studio/comments")).json()) if (c.text === "from the e2e") await fetch("/api/studio/comments/" + c.id + "?file=" + encodeURIComponent(c.file), { method: "DELETE" })')
await until('another client removes it, and it goes away here', 'return !document.querySelector(".box .one")')
await tab('Source')
await until('the source is there', 'const t = document.querySelector(".editor textarea"); return !!t && t.value.startsWith("component: switch")')
const before = await js('return document.querySelector(".editor textarea").value')
undo = 'await fetch("/api/studio/source", { method: "PUT", headers: { "content-type": "application/json" }, body: JSON.stringify({ file: "units/components/harness/switch.yaml", text: ' + JSON.stringify(before) + ' }) })'
await fill({ selector: '.editor textarea', value: before.replace('Catch up missed runs at startup', 'Hot from the editor') })
await tap('.editor .save')
await until('a saved unit is on the canvas, without a reload', 'return document.querySelector(".canvas").textContent.includes("Hot from the editor") && window.__same === true && document.querySelector(".find").value === "switch"')
await js(undo)
undo = ''
await until('and back', 'return !document.querySelector(".canvas").textContent.includes("Hot from the editor")')
await js('const c = document.querySelector(".canvas"); const r = c.getBoundingClientRect(); window.__t = c.firstElementChild.style.transform || getComputedStyle(c.firstElementChild).transform; c.dispatchEvent(new WheelEvent("wheel", { deltaY: -120, ctrlKey: true, clientX: r.x + 200, clientY: r.y + 200, bubbles: true, cancelable: true }))')
await until('ctrl + wheel zooms the canvas', 'const c = document.querySelector(".canvas"); const t = c.firstElementChild.style.transform || getComputedStyle(c.firstElementChild).transform; return t !== window.__t || t')

// ── /db
await open('/db')
await until('every table is on the diagram, with its references', 'const c = document.querySelectorAll(".card").length, p = document.querySelectorAll(".board path").length; const t = (await (await fetch("/api/db/schema")).json()).tables; const r = t.flatMap(x => x.columns).filter(x => x.ref).length; return c === t.length && p === r && c > 50 || [c, t.length, p, r]', 15000)
await until('the database is what the units say', text('aside.right') + 'return t.includes("The database is what the units say") || t')
await js('[...document.querySelectorAll(".card")].find(c => c.querySelector("b").textContent === "prs").querySelectorAll(".col")[1].click()')
await until('a column shows its contract', text('aside.right h4') + 'return t === "prs.repo_id" && document.querySelector("dl").textContent.includes("repos.id") || t')
await tap('aside.right .cite')
await until('a column can be cited', 'return window.__clip.includes("prs.repo_id") && window.__clip.includes("units/tables/prs.yaml") || window.__clip')
await tab('Rows')
await until('the rows are there', 'return document.querySelectorAll("tbody tr").length >= 5')
await js('[...document.querySelectorAll("th")].find(e => e.textContent === "number").click()')
await until('they sort', 'const v = [...document.querySelectorAll("tbody tr")].map(r => +r.children[2].textContent); return v.length > 0 && v.every((x, i) => !i || v[i - 1] <= x) || v')
await fill({ selector: '.narrow', value: 'zoom' })
await until('they filter', 'return document.querySelectorAll("tbody tr").length === 1')
await tab('SQL')
await tap('.mid .bar .cite')
await until('a query answers', 'return document.querySelectorAll("tbody tr").length >= 5 && document.querySelector("thead").textContent === "numberrepotitlestate" || document.querySelector("thead") && document.querySelector("thead").textContent')
await fill({ selector: '.sql', value: 'DELETE FROM prs' })
await tap('.mid .bar .cite')
await until('a query cannot write', text('.rows .bad') + 'return t.includes("SQLite refuses this") || t')

// ── /api
await open('/api')
await until('every route is there', 'const l = await (await fetch("/api/studio/routes")).json(); const n = document.querySelectorAll(".route").length; return n === l.routes.length && n > 10 || n')
await js('[...document.querySelectorAll(".route")].find(e => e.textContent === "GET/prs").click()')
await until('an enum is a choice', 'const b = [...document.querySelectorAll(".choice button")].find(e => e.textContent === "merged"); if (b) b.click(); return !!b')
await tap('.bar2 .cite')
await until('a route answers, with the input in the address', text('.status') + 'const c = document.querySelector(".two .code pre").textContent; return t === "200 OK" && JSON.parse(c).every(p => p.state === "merged") && document.querySelector(".two").textContent.includes("/api/vcs/prs?state=merged") || t')
await js('[...document.querySelectorAll(".route")].find(e => e.textContent === "POST/prs").click()')
await until('another route has its own inputs', 'return document.querySelectorAll(".two .field").length === 6')
await tap('.bar2 .cite')
await until('a wrong input has an error by name', text('.status') + 'return t === "400 validation_failed" || t')
await tap('.mid .who .cite')
await until('a route can be cited, with the last try', 'return window.__clip.includes("units/api/vcs.yaml, routes.open") && window.__clip.includes("400") || window.__clip')
await js('[...document.querySelectorAll(".route")].find(e => e.textContent === "POST/wh/{team}/{name}").click()')
await until('a route with a raw body has a field for it', 'const f = document.querySelectorAll(".two .field"); return f.length === 6 && f[2].textContent.startsWith("event")')
for (const [i, v] of ['none', 'none', '{"a": 1}'].entries()) { await js('const e = document.querySelectorAll(".two .field")[' + i + '].querySelector("input"); e.value = ' + JSON.stringify(v) + '; e.dispatchEvent(new Event("input", { bubbles: true }))'); await page.wait(60) }
await tap('.bar2 .cite')
await until('a raw body goes out as it is', text('.status') + 'return t === "404 webhook_missing" || t')

return seen.join('\n') + '\n' + seen.length + ' checks passed'
