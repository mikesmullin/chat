// blood-browser run scripts/e2e.js --allow-private-networks
// Uses the three pages the way a person does, and leaves the units and the comments as they were.
const at = 'http://127.0.0.1:3041'
const seen = []
let undo = ''
const js = (code) => page.evaluate('(async () => { ' + code + ' })()')
const until = async (what, code, ms = 4000) => {
  const end = Date.now() + ms
  let last
  while (Date.now() < end) { last = await js('try { ' + code + ' } catch (e) { return String(e) }'); if (last === true) { seen.push('ok   ' + what); return } await page.wait(40) }
  if (undo) await js(undo)
  throw new Error('FAIL after ' + seen.length + ' checks: ' + what + '  ' + JSON.stringify(last))
}
const text = (sel) => 'const e = document.querySelector(' + JSON.stringify(sel) + '); const t = e ? e.textContent : "(none)"; '
const there = async (sel) => { for (let i = 0; i < 100; i++) { if (await js('const e = document.querySelector(' + JSON.stringify(sel) + '); return !!e && !e.disabled')) return; await page.wait(20) } throw new Error('there is no ' + sel) }
// A real click on the first match. The browser refuses a selector with more than one.
const tap = async (sel) => {
  await there(sel)
  await js('document.querySelector(' + JSON.stringify(sel) + ').setAttribute("data-tap", "")')
  await page.click('[data-tap]')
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

// ── /storybook
await open('/storybook?group=Controls')
await until('no unit breaks the contract', 'const b = await (await fetch("/_vein/bundle")).json(); const x = b.units.flatMap(u => u.issues); return x.length === 0 || x')
// One group at a time: this browser needs half a minute for all of them at once.
for (const group of await js('const b = await (await fetch("/_vein/bundle")).json(); return [...new Set(b.units.filter(u => u.component).map(u => u.group))]')) {
  await tab(group)
  await until(group + ': every state is on the canvas, and nothing is broken', 'const b = await (await fetch("/_vein/bundle")).json(); const n = b.units.filter(u => u.component && u.group === ' + JSON.stringify(group) + ').reduce((a, u) => a + u.states.length, 0); const f = document.querySelectorAll("figure").length; return f === n && !document.querySelector(".vein-broken") || [f, n, document.querySelector(".vein-broken")?.textContent]', 25000)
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

return seen.join('\n') + '\n' + seen.length + ' checks passed'
