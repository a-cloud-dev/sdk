import { use, useEffect, useRef, useState, useSyncExternalStore } from 'react'
import { SessionContext, type Session, type VisitOptions } from './runtime.ts'
import type { Begun, BeginWhat } from './begin.ts'
import type { Doc } from './doc.ts'
import { formatMoment, type MomentShown } from './moment.ts'
import type { Errors, Json, Method } from './protocol.ts'
import { reasonOf } from './reason.ts'
import { formatSize } from './size.ts'

function useSession(): Session {
  const session = use(SessionContext)
  if (!session) throw new Error('used outside a plugin view')
  return session
}

export function useT(): (key: string) => string {
  const { messages, locale } = useSession()
  return (key) => messages[locale]?.[key] ?? messages.en?.[key] ?? key
}

export function useLocale(): string {
  return useSession().locale
}

export type Format = {
  /** A text with its `{name}` filled in. */
  fill: (key: string, values: Record<string, string | number>) => string
  count: (amount: number) => string
  /** `key` with `{n}` filled in, or `key.one` for exactly one. */
  many: (key: string, amount: number, values?: Record<string, string | number>) => string
  /** A moment as `DateText` shows it, `relative` when `show` is left out. */
  when: (value: string | number, show?: MomentShown) => string
  /** The size of a file, as Files shows it. */
  size: (bytes: number) => string
}

/** Texts, numbers, times and sizes in the language of the person; `key` is a key of your messages, or the text itself. */
export function useFormat(): Format {
  const t = useT()
  const locale = useLocale()
  const fill: Format['fill'] = (key, values) => t(key).replace(/\{(\w+)\}/g, (whole, name: string) => String(values[name] ?? whole))
  const count: Format['count'] = (amount) => new Intl.NumberFormat(locale).format(amount)
  return {
    fill,
    count,
    many: (key, amount, values) => fill(amount === 1 ? `${key}.one` : key, { ...values, n: count(amount) }),
    when: (value, show = 'relative') => formatMoment(value, show, locale),
    size: (bytes) => formatSize(bytes, locale),
  }
}

/**
 * Search while the person types: `onSearch` asks, `found` is the answer to the newest question, however late an older one comes.
 * The fields wait for a pause in typing themselves. An `ask` that gives `undefined` leaves what was found before.
 */
export function useFound<Asked, Found>(ask: (asked: Asked) => Promise<Found | undefined>): { found: Found | undefined; onSearch: (asked: Asked) => void } {
  const [found, setFound] = useState<Found>()
  const newest = useRef(0)
  const search = async (asked: Asked) => {
    const turn = ++newest.current
    const answer = await ask(asked)
    if (turn === newest.current && answer !== undefined) setFound(() => answer)
  }
  return { found, onSearch: (asked) => void search(asked) }
}

/** Whether the window is as narrow as a phone: show one thing at a time. */
export function useNarrow(): boolean {
  const { screen } = useSession()
  const read = () => screen.get('narrow') === true
  return useSyncExternalStore(screen.subscribe, read, read)
}

export function useVisit(): Session['visit'] {
  return useSession().visit
}

export function useCall(): Session['call'] {
  return useSession().call
}

export type SurfaceHandle = {
  attach: (instance: { id: number } | null) => void
  send: (type: string, data?: Json) => void
  /** Puts the keyboard into the surface, if its page is in front. */
  focus: () => void
}

export function useSurface(): SurfaceHandle {
  const session = useSession()
  const latest = useRef(session)
  latest.current = session
  const target = useRef<number | null>(null)
  const [handle] = useState<SurfaceHandle>(() => ({
    attach: (instance) => {
      target.current = instance?.id ?? null
    },
    send: (type, data = null) => {
      if (target.current !== null) latest.current.toSurface(target.current, type, data)
    },
    focus: () => {
      if (target.current !== null) latest.current.focusSurface(target.current)
    },
  }))
  return handle
}

export type PlaceHandle = {
  attach: (instance: { id: number } | null) => void
  /** Scrolls the element into sight, also one that this press has only just put on the page. */
  show: () => void
}

/** A place of the page to bring into sight: give it to a `Section`, `Stack`, `ListItem` or `Comment` as `place`. */
export function usePlace(): PlaceHandle {
  const session = useSession()
  const latest = useRef(session)
  latest.current = session
  const target = useRef<number | null>(null)
  const [handle] = useState<PlaceHandle>(() => ({
    attach: (instance) => {
      target.current = instance?.id ?? null
    },
    show: () =>
      queueMicrotask(() => {
        if (target.current !== null) latest.current.show(target.current)
      }),
  }))
  return handle
}

export type EditorHandle = {
  attach: (instance: { id: number } | null) => void
  /** Stores a text with a `session` now. Answers when it is stored, with the text; `stored` is false without a connection. */
  flush: () => Promise<{ stored: boolean; value: Doc | null }>
}

export function useEditor(): EditorHandle {
  const session = useSession()
  const latest = useRef(session)
  latest.current = session
  const target = useRef<number | null>(null)
  const [handle] = useState<EditorHandle>(() => ({
    attach: (instance) => {
      target.current = instance?.id ?? null
    },
    flush: async () => {
      if (target.current === null) return { stored: false, value: null }
      const { data, errors } = await latest.current.flush(target.current)
      return { stored: Object.keys(errors).length === 0, value: (data ?? null) as Doc | null }
    },
  }))
  return handle
}

type Widened<T> = T extends number ? number : T extends string ? string : T extends boolean ? boolean : T

export function useRemember<T extends Json>(initial: T, key: string): [Widened<T>, (next: Widened<T>) => void] {
  const session = useSession()
  const [value, setValue] = useState(() => (session.remembered(key) ?? initial) as Widened<T>)
  const change = (next: Widened<T>) => {
    setValue(() => next)
    session.remember(key, next as Json)
  }
  return [value, change]
}

export function useShared<T>(key: string, initial: T): [Widened<T>, (next: Widened<T> | ((before: Widened<T>) => Widened<T>)) => void] {
  const { shared } = useSession()
  const [start] = useState(() => initial as Widened<T>)
  const read = () => (shared.has(key) ? (shared.get(key) as Widened<T>) : start)
  const value = useSyncExternalStore(shared.subscribe, read, read)
  return [value, (next) => shared.set(key, typeof next === 'function' ? (next as (before: Widened<T>) => Widened<T>)(read()) : next)]
}

/**
 * What another app gave for `what`, or `null` when the page was opened as usual or loaded again.
 * One form gets it, once: start your fields with it. Nothing is stored until the person saves.
 */
export function useBegun<Given extends object = Begun>(what: BeginWhat): Given | null {
  const session = useSession()
  const [given] = useState(() => {
    const begun = session.begun()
    return begun?.what === what ? begun : undefined
  })
  useEffect(() => {
    if (given && session.begun() === given) session.took()
  }, [given, session])
  return given ? (given.values as Given) : null
}

type Options = Omit<VisitOptions, 'download' | 'asks'> & { onSuccess?: () => void }

export function useForm<T extends object>(initial: T) {
  const session = useSession()
  const t = useT()
  const [data, setData] = useState(initial)
  const [errors, setErrors] = useState<Errors>({})
  const [processing, setProcessing] = useState(false)
  const [picked, setPicked] = useState<{ ids: string[]; clearing: number }>({ ids: [], clearing: 0 })
  const clearFiles = () => setPicked((held) => (held.ids.length > 0 ? { ids: [], clearing: held.clearing + 1 } : held))

  const submit = (method: Method) => (path: string, options: Options = {}) => {
    if (processing) return
    setProcessing(true)
    const sent = picked.ids.length > 0 ? { files: picked.ids, ...options } : options
    void session.visit(method, path, data, sent).then((failures) => {
      setProcessing(false)
      setErrors(failures)
      if (Object.keys(failures).length > 0) return
      clearFiles()
      options.onSuccess?.()
    })
  }

  return {
    data,
    errors,
    error: errors[''] ?? (errors.visit === undefined ? undefined : reasonOf({ visit: errors.visit }, session.locale, t)),
    processing,
    setData: (changes: Partial<T>) => setData((before) => ({ ...before, ...changes })),
    reset: () => {
      setData(initial)
      clearFiles()
    },
    files: {
      error: errors.files,
      clearing: picked.clearing,
      onChange: (chosen: readonly { id: string }[]) => setPicked((held) => ({ ...held, ids: chosen.map((file) => file.id) })),
    },
    field: (name: keyof T & string) => ({
      value: String(data[name]),
      error: errors[name],
      onChange: (value: string) => setData((before) => ({ ...before, [name]: value })),
    }),
    post: submit('post'),
    put: submit('put'),
    patch: submit('patch'),
    delete: submit('delete'),
  }
}
