const views = new WeakMap()
const clampZoom = z => Math.max(0.05, Math.min(2.5, z))
const distance = (a, b) => Math.hypot(a.x - b.x, a.y - b.y)
const midpoint = (a, b) => ({ x: (a.x + b.x) / 2, y: (a.y + b.y) / 2 })

export function mountGraph(wrap, store, field, blueprint) {
  const previous = views.get(wrap)
  if (previous?.blueprint === blueprint) return
  previous?.dispose()
  const world = wrap.querySelector('.bp-world')
  const grid = wrap.querySelector('.bp-grid')
  const layout = () => store[field + 'Graph']()
  const fingers = new Map()
  let view = { x: 10, y: 10, z: 1 }
  let origin, start, span, rect, background, node, drag
  let pending = false, painted
  let moved = false, dirty = false, fitted = true
  let frame = 0, timer = 0, pitch = 0, gridZoom = 0
  let width = 0, height = 0
  const listeners = []
  function on(type, handler, options) {
    wrap.addEventListener(type, handler, options)
    listeners.push(() => wrap.removeEventListener(type, handler, options))
  }

  function paint(sharp = false) {
    if (view === painted && !sharp) return
    painted = view
    const { x, y, z } = view
    world.style.transform = `translate3d(${x}px,${y}px,0) scale(${z})`
    if (sharp) gridZoom = z
    let step = 24 * z
    while (step < 12) step *= 2
    if (sharp || !pitch || step < pitch || step > pitch * 1.5) {
      pitch = sharp ? step : step * 0.8
      grid.style.backgroundSize = `${pitch}px ${pitch}px`
    }
    const offset = v => v - Math.ceil(v / step) * step
    grid.style.transform = `translate3d(${offset(x)}px,${offset(y)}px,0) scale(${step / pitch})`
  }

  function schedule() {
    if (!frame) frame = requestAnimationFrame(() => {
      frame = 0
      if (!wrap.isConnected) return
      if (pending) update()
      paint()
    })
  }

  function settle() {
    clearTimeout(timer)
    timer = setTimeout(() => {
      wrap.removeAttribute('data-moving')
      if (wrap.isConnected && gridZoom !== view.z) paint(true)
      if (dirty && store[field] === blueprint) {
        dirty = false
        store.saveGraph?.(view.x, view.y, view.z)
      }
    }, 200)
  }

  function change(next) {
    if (view.x === next.x && view.y === next.y && view.z === next.z) return
    view = next
    fitted = false
    dirty = true
    if (!wrap.hasAttribute('data-moving')) wrap.setAttribute('data-moving', '')
    if (!fingers.size) {
      schedule()
      settle()
    }
  }

  function availableWidth() {
    const panel = wrap.closest('.bp-page')?.querySelector('.bp-panel')
    return Math.max(120, wrap.clientWidth - (panel ? panel.offsetWidth + 20 : 0))
  }

  function fit(save) {
    const graph = layout()
    const w = availableWidth(), h = wrap.clientHeight
    if (!graph.width || !graph.height || !h) return
    const z = clampZoom(Math.min((w - 24) / graph.width, (h - 24) / graph.height))
    view = {
      x: (w - graph.width * z) / 2 - graph.minX * z,
      y: (h - graph.height * z) / 2 - graph.minY * z,
      z,
    }
    fitted = true
    paint(true)
    if (save) {
      dirty = true
      settle()
    }
  }

  function zoom(base, from, to, factor) {
    const z = clampZoom(base.z * factor)
    const k = z / base.z
    change({ x: to.x - (from.x - base.x) * k, y: to.y - (from.y - base.y) * k, z })
  }

  function point(e, bounds) {
    return { x: e.clientX - bounds.left, y: e.clientY - bounds.top }
  }

  function begin() {
    const [a, b] = fingers.values()
    origin = view
    start = b ? midpoint(a, b) : a
    span = b ? Math.max(1, distance(a, b)) : 0
  }

  function preview(node) {
    const path = node.dataset.path
    const item = layout().nodes.find(row => row.node.path === path)
    const edges = []
    for (const edge of wrap.querySelectorAll('.bp-edge')) {
      const from = edge.dataset.from === path, to = edge.dataset.to === path
      if (!from && !to) continue
      const a = edge.getPointAtLength(0), b = edge.getPointAtLength(edge.getTotalLength())
      edges.push({ edge, from, to, a, b, d: edge.getAttribute('d') })
    }
    let dx = 0, dy = 0
    return {
      move(deltaX, deltaY) {
        dx = deltaX / view.z
        dy = deltaY / view.z
        node.style.transform = `translate(${dx}px,${dy}px)`
        for (const { edge, from, to, a, b } of edges) {
          edge.setAttribute('d', `M${a.x + (from ? dx : 0)} ${a.y + (from ? dy : 0)} L${b.x + (to ? dx : 0)} ${b.y + (to ? dy : 0)}`)
        }
      },
      finish(commit) {
        node.style.transform = ''
        for (const { edge, d } of edges) edge.setAttribute('d', d)
        if (!commit || !item || (!dx && !dy)) return
        const state = blueprint.graphState
        const position = { x: item.x + dx, y: item.y + dy }
        blueprint.graphState = { ...state, nodes: { ...state?.nodes, [path]: position } }
        dirty = true
      },
    }
  }

  function update() {
    pending = false
    const [a, b] = fingers.values()
    if (!a) return
    if (b) {
      zoom(origin, start, midpoint(a, b), distance(a, b) / span)
    } else if (moved) {
      const dx = a.x - start.x, dy = a.y - start.y
      if (node) {
        if (!drag) drag = preview(node)
        drag.move(dx, dy)
      } else {
        change({ ...origin, x: origin.x + dx, y: origin.y + dy })
      }
    }
  }

  on('pointerdown', e => {
    if (e.button !== 0 || e.target.closest('button, .bp-controls')) return
    clearTimeout(timer)
    if (!fingers.size) {
      rect = wrap.getBoundingClientRect()
      moved = false
      node = e.target.closest('[data-bp-node]')
      background = !node && !e.target.closest('[data-edge]')
    } else {
      if (pending && !node) update()
      pending = false
      drag?.finish(false)
      node = drag = null
      moved = true
    }
    fingers.set(e.pointerId, point(e, rect))
    begin()
    if (e.isTrusted) (node || wrap).setPointerCapture(e.pointerId)
  })

  on('pointermove', e => {
    if (!fingers.has(e.pointerId)) return
    const p = point(e, rect)
    fingers.set(e.pointerId, p)
    if (!moved && distance(p, start) < (e.pointerType === 'touch' ? 8 : 3)) return
    moved = true
    pending = true
    schedule()
  })

  function end(e) {
    if (!fingers.has(e.pointerId)) return
    const released = e.type === 'pointerup'
    if (pending && released) update()
    pending = false
    fingers.delete(e.pointerId)
    if (fingers.size) {
      begin()
      return
    }
    drag?.finish(released)
    node = drag = null
    if (released && !moved && background && store.selectedStage) store.clearStage()
    if (dirty) settle()
  }
  for (const event of ['pointerup', 'pointercancel', 'lostpointercapture']) on(event, end)

  on('click', e => {
    const button = e.target.closest('[data-bp-control]')
    if (button) {
      if (fingers.size) return
      const action = button.dataset.bpControl
      if (action === 'fit') fit(true)
      else {
        const center = { x: availableWidth() / 2, y: wrap.clientHeight / 2 }
        zoom(view, center, center, action === 'in' ? 1.2 : 1 / 1.2)
      }
    } else if (moved && e.detail && !e.target.closest('button')) {
      e.stopPropagation()
      e.preventDefault()
    }
  }, true)
  on('wheel', e => {
    e.preventDefault()
    if (fingers.size || !e.deltaY) return
    const at = point(e, wrap.getBoundingClientRect())
    zoom(view, at, at, e.deltaY < 0 ? 1.1 : 1 / 1.1)
  }, { passive: false })
  on('dblclick', e => {
    if (moved || e.target.closest('button, .bp-controls')) return
    const at = point(e, wrap.getBoundingClientRect())
    zoom(view, at, at, 1.2)
  })
  on('keydown', e => {
    if (fingers.size) return
    if ((e.key === 'Enter' || e.key === ' ') && e.target.matches('[data-bp-node]')) {
      e.preventDefault()
      e.target.click()
      return
    }
    const delta = { ArrowLeft: [40, 0], ArrowRight: [-40, 0], ArrowUp: [0, 40], ArrowDown: [0, -40] }[e.key]
    if (!delta) return
    e.preventDefault()
    change({ ...view, x: view.x + delta[0], y: view.y + delta[1] })
  })

  const resize = new ResizeObserver(() => {
    if (!wrap.clientWidth || !wrap.clientHeight) return
    const w = availableWidth(), h = wrap.clientHeight
    if (w === width && h === height) return
    if (!fingers.size) {
      if (fitted) fit(false)
      else if (width && height) {
        view = { ...view, x: view.x + (w - width) / 2, y: view.y + (h - height) / 2 }
        paint(true)
      }
    }
    width = w
    height = h
  })
  resize.observe(wrap)
  views.set(wrap, {
    blueprint,
    dispose() {
      resize.disconnect()
      clearTimeout(timer)
      cancelAnimationFrame(frame)
      drag?.finish(false)
      wrap.removeAttribute('data-moving')
      for (const off of listeners) off()
    },
  })
}
