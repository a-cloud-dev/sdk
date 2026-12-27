import { icon, type IconName } from './icon.ts'
import type { SurfaceArea } from './surface.ts'
import type { SurfaceEntry } from './surfaceAsk.ts'

export type SurfaceBarAction = {
  readonly id: string
  readonly label: string
  /** Shown in place of the label, which stays its name. */
  readonly icon?: IconName
  readonly danger?: boolean
  readonly pressed?: boolean
  readonly disabled?: boolean
  /** The key that does the same, shown where the action stands in the menu. You listen for it yourself. */
  readonly keys?: string
  /** Opens a menu with these instead of acting. */
  readonly items?: readonly SurfaceEntry[]
}

export type SurfaceBar = {
  /** How many are chosen; with 0 the bar is not there. */
  readonly count: number
  readonly total?: number
  readonly actions: readonly SurfaceBarAction[]
  /** What always stands behind the three dots. */
  readonly more?: readonly SurfaceEntry[]
  /** An action, or an entry of its menu or of `more`. */
  readonly onPress: (id: string) => void
  readonly onAll?: () => void
  readonly onClear?: () => void
}

export type SurfaceBarHandle = { readonly update: (bar: SurfaceBar) => void; readonly remove: () => void }

type Around = Pick<SurfaceArea, 'menu' | 'theme' | 'onTheme'>

const ALL = 'ac:all'
const CLEAR = 'ac:clear'
const MORE = 'ac:more'
const OPEN = 'ac:open:'

function scrollerOf(element: HTMLElement): HTMLElement | null {
  const above = element.parentElement
  return above === null || /auto|scroll/.test(getComputedStyle(above).overflowY) ? above : scrollerOf(above)
}

function drawn<Name extends keyof HTMLElementTagNameMap>(name: Name, className: string): HTMLElementTagNameMap[Name] {
  const made = document.createElement(name)
  made.className = className
  return made
}

function button(id: string, className: string, label: string, sign?: IconName, filled = false): HTMLButtonElement {
  const made = drawn('button', className)
  made.type = 'button'
  made.dataset.id = id
  if (sign === undefined) made.textContent = label
  else {
    made.append(icon(sign, { filled }))
    made.title = label
    made.setAttribute('aria-label', label)
  }
  return made
}

/**
 * The bar of a.cloud for chosen things, drawn in `element`, which is empty and stands above the list.
 * It stays at the edge while the list scrolls and folds into its menu where there is no room.
 */
export function selectionBar(surface: Around, element: HTMLElement, first: SurfaceBar): SurfaceBarHandle {
  let bar = first
  let folded = 0
  const words = (name: string, n?: number) => (surface.theme.words?.[`selection.${name}`] ?? '').replace('{n}', () => (n === undefined ? '' : new Intl.NumberFormat(surface.theme.locale).format(n)))
  const place = drawn('div', 'ac-selection')
  const frame = drawn('div', 'ac-selection-bar')
  const count = drawn('span', 'ac-selection-count')
  const line = drawn('span', 'ac-selection-line')
  frame.setAttribute('role', 'toolbar')
  count.setAttribute('role', 'status')
  line.setAttribute('aria-hidden', 'true')
  place.append(frame)

  const wantsAll = () => bar.onAll !== undefined && bar.count < (bar.total ?? 0)
  const away = () => bar.actions.slice(bar.actions.length - Math.max(0, folded - (wantsAll() ? 1 : 0)))

  const act = (id: string) => {
    if (id === ALL) bar.onAll?.()
    else if (id === CLEAR) bar.onClear?.()
    else bar.onPress(id)
  }

  async function open(at: HTMLElement, label: string, entries: readonly SurfaceEntry[]): Promise<void> {
    at.setAttribute('aria-expanded', 'true')
    try {
      const picked = await surface.menu(entries, { at, label })
      const inner = picked?.startsWith(OPEN) ? bar.actions.find(({ id }) => `${OPEN}${id}` === picked) : undefined
      if (inner?.items) return await open(at, inner.label, inner.items)
      if (picked !== null) act(picked)
    } finally {
      at.removeAttribute('aria-expanded')
    }
  }

  function folding(): SurfaceEntry[] {
    const all = wantsAll() && folded > 0 ? [{ id: ALL, label: words('all', bar.total) }] : []
    const actions = away().map(({ id, label, icon: sign, danger, pressed, disabled, keys, items }) => ({ id: items ? `${OPEN}${id}` : id, label, icon: sign, danger, disabled, keys, checked: items ? undefined : pressed }))
    const [next, ...rest] = bar.more ?? []
    return [...all, ...actions, ...(next ? [{ ...next, separator: next.separator || folded > 0 }] : []), ...rest]
  }

  function shown(action: SurfaceBarAction): HTMLButtonElement {
    const look = action.icon ? 'ac-icon-button' : `ac-button ac-text ac-compact${action.danger ? ' ac-warn' : ''}${action.items ? ' ac-opens' : ''}`
    const made = button(action.id, look, action.label, action.icon, action.pressed)
    made.disabled = action.disabled === true
    if (action.pressed !== undefined) made.setAttribute('aria-pressed', String(action.pressed))
    if (action.items) made.setAttribute('aria-haspopup', 'menu')
    return made
  }

  function paint(): void {
    const held = frame.contains(document.activeElement) && document.activeElement instanceof HTMLElement ? document.activeElement.dataset.id : undefined
    const hidden = away()
    count.textContent = words(`count.${new Intl.PluralRules(surface.theme.locale).select(bar.count) === 'one' ? 'one' : 'other'}`, bar.count)
    frame.setAttribute('aria-label', words('actions'))
    const before = bar.onClear ? [button(CLEAR, 'ac-icon-button', words('clear'), 'close')] : []
    const after = [
      ...(wantsAll() && folded === 0 ? [button(ALL, 'ac-button ac-text ac-compact', words('all', bar.total))] : []),
      line,
      ...bar.actions.filter((action) => !hidden.includes(action)).map(shown),
      ...(folding().length > 0 ? [button(MORE, 'ac-icon-button', words('more'), 'more')] : []),
    ]
    for (const old of Array.from(frame.children)) if (old !== count) old.remove()
    if (!count.isConnected) frame.append(count)
    count.before(...before)
    count.after(...after)
    if (held === undefined) return
    const buttons = Array.from(frame.querySelectorAll('button'))
    ;(buttons.find((one) => one.dataset.id === held) ?? buttons.at(-1))?.focus()
  }

  function fit(): void {
    if (bar.count === 0) {
      place.remove()
      return
    }
    if (!place.isConnected) {
      element.classList.add('ac-selection-place')
      element.append(place)
      const scroller = scrollerOf(element)
      if (scroller) element.style.top = `-${getComputedStyle(scroller).paddingTop}`
    }
    const most = bar.actions.length + (wantsAll() ? 1 : 0)
    folded = 0
    paint()
    while (folded < most && place.scrollWidth > place.clientWidth) {
      folded += 1
      paint()
    }
  }

  frame.addEventListener('click', (event) => {
    const pressed = event.target instanceof Element ? event.target.closest('button') : null
    const id = pressed?.dataset.id
    if (!pressed || id === undefined) return
    if (id === MORE) return void open(pressed, words('more'), folding())
    const action = bar.actions.find((one) => one.id === id)
    if (action?.items) return void open(pressed, action.label, action.items)
    act(id)
  })

  let width = -1
  const sizes = new ResizeObserver(() => {
    if (element.clientWidth === width) return
    width = element.clientWidth
    fit()
  })
  sizes.observe(element)
  const stop = surface.onTheme(fit)
  fit()

  return {
    update: (next) => {
      bar = next
      fit()
    },
    remove: () => {
      stop()
      sizes.disconnect()
      place.remove()
      element.classList.remove('ac-selection-place')
    },
  }
}
