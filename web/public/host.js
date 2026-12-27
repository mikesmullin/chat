// The only JavaScript of the app. The engine is wasm, and wasm cannot touch the DOM, so this applies what it says.
// It holds no state and knows no component.
const enc = new TextEncoder(), dec = new TextDecoder(), root = document.getElementById('app'), nodes = [root]
const { instance: { exports: w } } = await WebAssembly.instantiateStreaming(fetch('/vein.wasm'))
w.__wasm_call_ctors?.()
const app = w.vein_open(), sheet = document.head.appendChild(document.createElement('style'))
let queued = false, page = ''

/** Calls an export. A string goes over as its bytes. */
function call(name, ...args) {
  const held = [], flat = []
  for (const a of args) {
    if (typeof a !== 'string') { flat.push(a); continue }
    const b = enc.encode(a), p = w.blood_alloc(b.length || 1, 16) >>> 0
    new Uint8Array(w.memory.buffer).set(b, p); held.push([p, b.length || 1]); flat.push(p, b.length)
  }
  try { return w[name](app, ...flat) } finally { for (const [p, n] of held) w.blood_free(p, n) }
}

function read(n) {
  const p = w.blood_alloc(n, 16) >>> 0
  w.vein_read(app, p, n)
  const out = new Uint8Array(w.memory.buffer).slice(p, p + n)
  w.blood_free(p, n)
  return out
}

const draw = () => { if (!queued) { queued = true; requestAnimationFrame(() => { queued = false; const n = call('vein_draw', Date.now()); if (n) apply(read(n)) }) } }

/** The patch: see OP_* in vein/frame.blood. */
function apply(b) {
  const v = new DataView(b.buffer), todo = [], late = []
  let i = 0
  const num = () => { i += 4; return v.getUint32(i - 4, true) }, text = () => { const n = num(); i += n; return dec.decode(b.subarray(i - n, i)) }
  const put = (id, el) => { el.vein = id; nodes[id] = el }
  while (i < b.length) {
    const op = b[i++]
    if (op === 9) { todo.push(JSON.parse(text())); continue }
    const id = num(), el = nodes[id]
    if (op === 1) { const svg = b[i++], tag = text(); put(id, svg ? document.createElementNS('http://www.w3.org/2000/svg', tag) : document.createElement(tag)) }
    else if (op === 2) put(id, document.createTextNode(text()))
    else if (op === 3) el.data = text()
    else if (op === 4) { const k = text(), x = text(); if (k !== 'autofocus') el.setAttribute(k, x); if (k === 'value' && el.value !== x) el.value = x; if (k === 'checked') el.checked = true; if (k === 'autofocus' || k === 'data-view') late.push([k, el]) }
    else if (op === 5) { const k = text(); el.removeAttribute(k); if (k === 'value') el.value = ''; if (k === 'checked') el.checked = false }
    else if (op === 6) { const kid = nodes[num()], before = num(); el.insertBefore(kid, before ? nodes[before] : null) }
    else if (op === 7) el.remove()
    else if (op === 8) { const k = text(); el?.style.setProperty(k, text()) }
  }
  for (const el of root.querySelectorAll('[data-grow]')) grow(el)
  for (const el of root.querySelectorAll('[data-stick]')) if (!el.away) el.scrollTop = el.scrollHeight
  // On a canvas many components are open at once, and none of them may take the focus. `data-view` keeps a row of a list in sight.
  for (const [k, el] of late) if (!el.closest('[data-canvas]')) { if (k === 'data-view') el.scrollIntoView({ block: 'nearest' }); else { el.focus({ preventScroll: true }); if (el.dataset.select !== undefined) el.select?.() } }
  for (const t of todo) act[t.do](t)
}
/** A `data-grow` text area is as high as its text. Where CSS can do it, theme.css does. */
const grows = CSS.supports('field-sizing', 'content')
function grow(el) { if (grows) return; el.style.height = 'auto'; el.style.height = el.scrollHeight + el.offsetHeight - el.clientHeight + 'px' }
/** A `data-stick` list stays at its end, until the reader scrolls up. */
root.addEventListener('scroll', e => { const el = e.target; if (el.dataset?.stick !== undefined) el.away = el.scrollHeight - el.scrollTop - el.clientHeight > 40 }, true)

/** What a page can ask for, and nothing else. */
const act = {
  async call(t) {
    let status = 0, body = 'null'
    try { const r = await fetch(t.url, { method: t.method, body: t.body, headers: t.body ? { 'content-type': 'application/json' } : {} }); status = r.status; body = await r.text() || 'null' } catch (e) { body = JSON.stringify({ detail: String(e) }) }
    call('vein_answer', t.into, status, body); draw()
  },
  // Over plain http on a LAN address there is no navigator.clipboard.
  copy(t) { navigator.clipboard?.writeText(t.text).catch(() => old(t.text)) ?? old(t.text) },
  go(t) { history.pushState(null, '', t.to); route() },
  reveal(t) { requestAnimationFrame(() => {
    const el = document.querySelector(`[data-i~="${CSS.escape(t.id)}"]`), c = el?.closest('[data-canvas]')
    if (!c) return
    const e = el.getBoundingClientRect(), r = c.getBoundingClientRect(), [x, y, z] = [0, 1, 2].map(k => w.vein_canvas_get(app, c.vein, k))
    const k = Math.min(1.5, Math.max(.35, Math.min(r.width * .7 / (e.width / z), r.height * .6 / (e.height / z), Math.max(z, 1)))) , at = (a, b, s, o, p) => b / 2 - ((a + s / 2 - p) - o) / z * k
    w.vein_canvas(app, c.vein, 2, k, 0, at(e.left, r.width, e.width, x, r.left), at(e.top, r.height, e.height, y, r.top)); draw()
  }) },
}
function old(s) { const t = document.body.appendChild(document.createElement('textarea')); t.value = s; t.select(); document.execCommand('copy'); t.remove() }

const own = el => { while (el && el.vein === undefined) el = el.parentNode; return el }
const tell = (el, e, kind, more) => call('vein_event', el.vein, kind, JSON.stringify({ value: e.target.value ?? null, checked: !!e.target.checked, key: e.key ?? null, ctrl: e.ctrlKey || e.metaKey, shift: e.shiftKey, inst: e.target.closest?.('[data-i]')?.dataset.i.split(' ').pop() ?? null, ...more }))
for (const kind of ['click', 'dblclick', 'input', 'change', 'keydown', 'submit', 'focusin', 'focusout']) root.addEventListener(kind, e => {
  const el = own(e.target); if (!el) return
  if (kind === 'submit') e.preventDefault()
  // On a canvas a click is also a `pick`, even if a component takes the click. A link there goes nowhere.
  const stage = kind === 'click' && e.target.closest?.('[data-canvas]')
  if (stage) { if (tell(el, e, 'pick')) draw(); if (e.target.closest('a[href]')) { e.preventDefault(); return } }
  const link = kind === 'click' && !e.ctrlKey && !e.metaKey && !e.shiftKey && e.target.closest?.('a[href^="/"]')
  if (link && !link.target) { e.preventDefault(); act.go({ to: link.getAttribute('href') }); return }
  // `data-keys` names the keys that the component takes over, such as Enter in a composer. With shift, Enter is a new line.
  if (kind === 'keydown' && !e.isComposing && !(e.key === 'Enter' && e.shiftKey) && e.target.closest('[data-keys]')?.dataset.keys.split(' ').includes(e.key)) e.preventDefault()
  const heard = tell(el, e, kind)
  if (heard) { if (kind === 'keydown' && (e.key === 'Enter' || e.key === 's') && (e.ctrlKey || e.metaKey)) e.preventDefault(); draw() }
})

// A key that no field takes goes to the page, if it has a handler `key`. So Escape works without a focus.
addEventListener('keydown', e => {
  if (e.defaultPrevented || e.isComposing || e.target.closest?.('input,textarea,select,[contenteditable]')) return
  call('vein_tell', 'key', JSON.stringify({ key: e.key, ctrl: e.ctrlKey || e.metaKey, shift: e.shiftKey })); draw()
})

// The pointer, for elements that ask for it. The place is in the pixels of the element, also on a canvas with a scale.
const asks = (e, kind) => e.target.closest?.(`[data-on~="${kind}"]`)
const spot = (el, e) => { const r = el.getBoundingClientRect(), k = el.offsetWidth ? r.width / el.offsetWidth || 1 : 1; return { x: (e.clientX - r.left) / k, y: (e.clientY - r.top) / k, w: r.width / k, h: r.height / k } }
const point = (el, e, kind, more) => { if (el.isConnected && tell(el, e, kind, { ...spot(el, e), ...more })) draw() }
let over = [], held = null
root.addEventListener('pointerover', e => {
  const now = []
  for (let el = e.target; el && el !== root; el = el.parentElement) if (/enter|leave/.test(el.dataset?.on)) now.push(el)
  const was = over; over = now
  for (const el of was) if (!now.includes(el) && el.dataset.on.includes('leave')) point(el, e, 'leave')
  for (const el of now) if (!was.includes(el) && el.dataset.on.includes('enter')) point(el, e, 'enter')
})
root.addEventListener('pointerleave', e => { for (const el of over) if (el.dataset.on.includes('leave')) point(el, e, 'leave'); over = [] })
root.addEventListener('pointerdown', e => { const el = e.button === 0 && !e.altKey && asks(e, 'drag'); if (el) { held = { el, x: e.clientX, y: e.clientY, id: e.pointerId }; point(el, e, 'drag', { phase: 'start', dx: 0, dy: 0 }) } })
addEventListener('pointermove', e => {
  if (held?.id === e.pointerId) { e.preventDefault(); point(held.el, e, 'drag', { phase: 'move', dx: e.clientX - held.x, dy: e.clientY - held.y }); return }
  const el = asks(e, 'move'); if (el) point(el, e, 'move')
})
for (const k of ['pointerup', 'pointercancel']) addEventListener(k, e => { if (held?.id === e.pointerId) { point(held.el, e, 'drag', { phase: 'end', dx: e.clientX - held.x, dy: e.clientY - held.y }); held = null } })

// The canvas: a wheel pans, with ctrl it zooms, and one or two pointers drag and pinch.
const touch = new Map(), field = e => e.target.closest?.('[data-canvas]'), move = (c, ...a) => { w.vein_canvas(app, c.vein, ...a); draw() }
root.addEventListener('wheel', e => {
  const el = asks(e, 'wheel'); if (el && !(e.ctrlKey && field(e))) { e.preventDefault(); point(el, e, 'wheel', { dy: e.deltaY * (e.deltaMode ? 16 : 1) }); return }
  const c = field(e); if (!c) return
  e.preventDefault()
  const r = c.getBoundingClientRect(), k = e.deltaMode ? 16 : 1
  if (e.ctrlKey || e.metaKey) move(c, 1, Math.exp(-e.deltaY * k * .0022), 0, e.clientX - r.left, e.clientY - r.top)
  else move(c, 0, -(e.shiftKey ? e.deltaY : e.deltaX) * k, -(e.shiftKey ? 0 : e.deltaY) * k, 0, 0)
}, { passive: false })
root.addEventListener('pointerdown', e => {
  const c = field(e); if (!c || (e.button !== 1 && e.pointerType === 'mouse' && e.target.closest('[data-c]')?.closest('[data-canvas]') === c && !e.altKey) || e.target.closest('input,textarea,select')) return
  touch.set(e.pointerId, { c, x: e.clientX, y: e.clientY })
})
addEventListener('pointermove', e => {
  const p = touch.get(e.pointerId); if (!p) return
  const r = p.c.getBoundingClientRect(), all = [...touch.values()]
  if (all.length === 2) {
    const o = all[0] === p ? all[1] : all[0], far = (a, b) => Math.hypot(a.x - b.x, a.y - b.y) || 1
    move(p.c, 1, far({ x: e.clientX, y: e.clientY }, o) / far(p, o), 0, (e.clientX + o.x) / 2 - r.left, (e.clientY + o.y) / 2 - r.top)
  } else move(p.c, 0, e.clientX - p.x, e.clientY - p.y, 0, 0)
  p.x = e.clientX; p.y = e.clientY
})
for (const k of ['pointerup', 'pointercancel']) addEventListener(k, e => touch.delete(e.pointerId))

function route() {
  page = location.pathname.split('/')[1] || 'storybook'
  document.title = page
  call('vein_page', page, JSON.stringify({ path: location.pathname, query: Object.fromEntries(new URLSearchParams(location.search)) })); draw()
}
async function load() {
  if (!call('vein_load', await (await fetch('/_vein/bundle')).text())) return
  const n = w.vein_css(app); if (n) sheet.textContent = dec.decode(read(n))
  draw()
}
addEventListener('popstate', route)
// The server may be starting again at this moment.
let up = false
while (!up) { try { await load(); up = true } catch { await new Promise(r => setTimeout(r, 300)) } }
route()

let met = false
const live = new EventSource('/_vein/live')
live.addEventListener('hello', () => { if (met) load().then(() => { call('vein_tell', 'live', '{"topic":"all"}'); draw() }); met = true })
live.addEventListener('units', load)
live.addEventListener('page', () => location.reload())
live.addEventListener('data', e => { call('vein_tell', 'live', e.data); draw() })
setInterval(() => { if (w.vein_tick(app)) draw() }, 1000)
