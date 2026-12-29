// Stands in for sbox-b, so that the checks of the pages need no containers: node scripts/sbox-fake.mjs 3048 [how many sandboxes]
// It has the routes that server/boxes.blood asks for. Its desktops are one colour, and another one after a click. GET /heard says what came from the mouse and the keyboard.
import { createServer } from 'node:http'
import { createHash, randomBytes } from 'node:crypto'

const [port, count] = [+(process.argv[2] ?? 3048), +(process.argv[3] ?? 2)]
const pictures = ['/9j/4AAQSkZJRgABAgAAAQABAAD//gAQTGF2YzYyLjI4LjEwMwD/2wBDAAgYGBwYHCEhISEhISckJygoKCcnJycoKCgrKyszMzMrKysoKCsrMDAzMzc5NzQ0MzQ5OTw8PEhIRUVUVFdnZ3z/xABMAAEBAAAAAAAAAAAAAAAAAAAABwEBAQAAAAAAAAAAAAAAAAAAAAUQAQAAAAAAAAAAAAAAAAAAAAARAQAAAAAAAAAAAAAAAAAAAAD/wAARCADIAUADASIAAhEAAxEA/9oADAMBAAIRAxEAPwCeAKaaAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA//2Q==', '/9j/4AAQSkZJRgABAgAAAQABAAD//gAQTGF2YzYyLjI4LjEwMwD/2wBDAAgYGBwYHCEhISEhISckJygoKCcnJycoKCgrKyszMzMrKysoKCsrMDAzMzc5NzQ0MzQ5OTw8PEhIRUVUVFdnZ3z/xABNAAEBAAAAAAAAAAAAAAAAAAAABwEBAQEAAAAAAAAAAAAAAAAAAAMFEAEAAAAAAAAAAAAAAAAAAAAAEQEAAAAAAAAAAAAAAAAAAAAA/8AAEQgAyAFAAwEiAAIRAAMRAP/aAAwDAQACEQMRAD8AnACjbAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAf/9k='].map(p => Buffer.from(p, 'base64'))
const boxes = Array.from({ length: count }, (_, i) => ({ id: 'sandbox2-fake-' + (i + 1), kind: 'headed', at: Date.now(), clicks: 0 }))
const heard = [], tickets = new Map(), image = kind => kind === 'headed' ? 'sbox-desktop:latest' : 'sbox-headless:latest'
let made = 0
// A new one takes a moment, as a real one does.
const ready = b => Date.now() - b.at > 300 || b.id.includes('fake')
const picture = b => pictures[b.clicks % 2]

const server = createServer(async (q, r) => {
  let text = ''; for await (const part of q) text += part
  const url = new URL(q.url, 'http://x'), [, , area, id, what] = url.pathname.split('/'), say = (status, body) => { r.writeHead(status, { 'content-type': 'application/json' }); r.end(JSON.stringify(body)) }
  const b = boxes.find(b => b.id === id), route = q.method + ' ' + area + (what ? '/' + what : id && area !== 'orchestration' ? '/id' : '')
  if (url.pathname === '/heard') { r.setHeader('access-control-allow-origin', '*'); return say(200, heard) }
  if (area === 'orchestration') {
    const it = boxes.find(b => b.id === what)
    if (q.method === 'GET') return say(200, { sandboxes: boxes.map(b => ({ id: b.id, kind: b.kind, image: image(b.kind), state: ready(b) ? 'ready' : 'creating', error: null, createdAt: new Date(b.at).toISOString() })) })
    if (q.method === 'POST') { const b = { id: 'made-' + ++made, kind: JSON.parse(text || '{}').image ? 'headless' : 'headed', at: Date.now(), clicks: 0 }; boxes.push(b); return say(202, { id: b.id, state: 'creating', token: 'secret' }) }
    if (!it) return say(404, { error: { code: 'not_found' } })
    boxes.splice(boxes.indexOf(it), 1); return say(200, { id: it.id, state: 'deleted' })
  }
  if (route === 'GET containers') return say(200, { containers: boxes.filter(ready).map(b => ({ id: b.id, image: image(b.kind), state: 'running', ready: true, kind: b.kind })) })
  if (!b || b.kind !== 'headed') return say(404, { error: 'unknown sandbox' })
  if (route === 'GET containers/screen') {
    const tag = '"' + b.clicks % 2 + '"', same = q.headers['if-none-match'] === tag
    r.writeHead(same ? 304 : 200, { 'content-type': 'image/jpeg', etag: tag }); return r.end(same ? undefined : picture(b))
  }
  if (route === 'POST containers/screen') { const t = randomBytes(8).toString('hex'); tickets.set(t, b); return say(201, { url: 'ws://127.0.0.1:' + port + '/s/' + b.id + '/screen?ticket=' + t }) }
  say(404, { error: 'no such route' })
})

// Just enough of a WebSocket: whole pictures go out, and short texts come in.
server.on('upgrade', (q, s) => {
  const t = new URL(q.url, 'http://x').searchParams.get('ticket'), b = tickets.get(t)
  if (!b) return s.end('HTTP/1.1 403 Forbidden\r\n\r\n')
  tickets.delete(t)
  s.write('HTTP/1.1 101 Switching Protocols\r\nupgrade: websocket\r\nconnection: Upgrade\r\nsec-websocket-accept: ' + createHash('sha1').update(q.headers['sec-websocket-key'] + '258EAFA5-E914-47DA-95CA-C5AB0DC85B11').digest('base64') + '\r\n\r\n')
  const show = () => { const p = picture(b), head = Buffer.from([0x82, 126, p.length >> 8, p.length & 255]); s.write(Buffer.concat([head, p])) }
  let got = Buffer.alloc(0)
  s.on('data', d => {
    got = Buffer.concat([got, d])
    while (got.length >= 6) {
      const long = (got[1] & 127) === 126, at = long ? 4 : 2; if (got.length < at + 4) return
      const n = long ? got.readUInt16BE(2) : got[1] & 127; if (got.length < at + 4 + n) return
      const mask = got.subarray(at, at + 4), text = Buffer.from(got.subarray(at + 4, at + 4 + n).map((c, i) => c ^ mask[i % 4])).toString(), op = got[0] & 15
      got = got.subarray(at + 4 + n)
      if (op === 8) return s.end()
      if (op !== 1) continue
      const m = JSON.parse(text); if (m.t === 'ok') continue
      heard.push(m); if (m.t === 'down') { b.clicks++; show() }
    }
  })
  s.on('error', () => {})
  show()
})
server.listen(port, '127.0.0.1', () => console.log('sbox-fake on ' + port + ' with ' + count))
