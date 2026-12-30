import { createElement, createContext, Fragment, type ReactNode } from 'react'
import { createRoot, instanceOf } from './reconciler.ts'
import { handlerOf, resend, type Container } from './tree.ts'
import { createStore, type Store } from './store.ts'
import { missing, notOffered, UNTOLD_LEVEL, ASKS_LEVEL, DOWNLOAD_LEVEL, FLUSH_LEVEL, FOCUS_LEVEL, SHOW_LEVEL, type Commit } from './level.ts'
import type { BegunMessage } from './begin.ts'
import { MESSAGE_CHARS, TOO_LARGE, type Errors, type GuestMessage, type HostMessage, type Json, type Method } from './protocol.ts'

type View = { run(props: object): ReactNode }['run']
type Messages = Record<string, Record<string, string>>

export type Plugin = { views: Record<string, View>; windows?: () => ReactNode; messages?: Messages }

export type Attach = { only?: string[]; files?: string[] }
export type VisitOptions = Attach & {
  background?: boolean
  /** The key of a file of the page that answers: it is saved right away when a click or key press of the person led to this visit. Otherwise the errors have a `download`, and a `FileLink` gives the file. */
  download?: string
  /** Asks the person first while the `Page` is `unsaved`, as a link does. Who stays gets `{ visit: 'stayed' }`, and nothing was sent. For a visit that leads away from what is written. */
  asks?: boolean
}
export type Answer = { data: Json | undefined; errors: Errors }

export type Session = {
  errors: Errors
  locale: string
  messages: Messages
  shared: Store
  screen: Store
  visit: (method: Method, path: string, data?: object, options?: VisitOptions) => Promise<Errors>
  call: (method: Method, path: string, data?: object, options?: Attach) => Promise<Answer>
  remembered: (key: string) => Json | undefined
  remember: (key: string, value: Json) => void
  toSurface: (node: number, type: string, data: Json) => void
  focusSurface: (node: number) => void
  show: (node: number) => void
  flush: (node: number) => Promise<Answer>
  /** What another app gave for this opening, until a form took it. */
  begun: () => BegunMessage | undefined
  took: () => void
}

export const SessionContext = createContext<Session | null>(null)

let defined: Plugin | null = null

export const definedPlugin = (): Plugin | null => defined

export function definePlugin(plugin: Plugin): void {
  defined = plugin
  if (typeof self === 'undefined') return
  self.addEventListener('message', function start(event: MessageEvent) {
    self.removeEventListener('message', start)
    const port = event.ports[0]
    if (port) servePlugin(plugin, port)
  })
}

export function servePlugin(plugin: Plugin, port: MessagePort): void {
  const pending = new Map<number, (answer: Answer) => void>()
  let lastVisit = 0

  connect()

  function connect(): void {
    const send = (message: GuestMessage) => port.postMessage(JSON.stringify(message))
    const report = (failure: unknown) => send({ t: 'error', message: String(failure).slice(0, 2000) })
    let instance = 0
    let ack = 0
    let kit = UNTOLD_LEVEL
    let blocked: Commit | null = null
    let current: { view: string; data: Json; errors: Errors; locale: string } | null = null
    let begun: BegunMessage | undefined
    const container: Container = {
      roots: [],
      dirty: new Set(),
      publish: (nodes, roots) => {
        const newer = blocked ? null : missing(nodes, kit)
        if (newer !== null) blocked = notOffered(newer, current?.view ?? '', current?.locale ?? 'en')
        send({ t: 'commit', i: instance, ...(blocked ?? { nodes, roots }), ack })
      },
    }
    const root = createRoot(container, report)

    let remembered: Record<string, Json> = {}
    const shared = createStore()
    const screen = createStore()

    const ask = (message: (id: number) => GuestMessage): Promise<Answer> =>
      new Promise((resolve) => {
        const id = ++lastVisit
        const asked = message(id)
        if (JSON.stringify(asked).length > MESSAGE_CHARS) return resolve({ data: undefined, errors: TOO_LARGE })
        pending.set(id, resolve)
        send(asked)
      })

    const request = (method: Method, path: string, data: object | undefined, options: Attach) => ({
      i: instance,
      method,
      path,
      data: data === undefined ? undefined : { ...data },
      only: options.only,
      files: options.files,
    })

    const asking = (kept?: true): Pick<Session, 'visit' | 'call'> => ({
      visit: async (method, path, data, options = {}) => {
        const isOffered = options.download === undefined || kit >= DOWNLOAD_LEVEL
        const asks = options.asks === true && kit >= ASKS_LEVEL
        if (asks) await Promise.resolve()
        const { errors } = await ask((id) => ({ t: 'visit', id, ...request(method, path, data, options), background: options.background, ...(isOffered && { download: options.download }), kept, ...(asks && { asks }) }))
        return isOffered || Object.keys(errors).length > 0 ? errors : { download: 'late' }
      },
      call: (method, path, data, options = {}) => ask((id) => ({ t: 'call', id, ...request(method, path, data, options), kept })),
    })

    const remember: Session['remember'] = (key, value) => {
      remembered = { ...remembered, [key]: value }
      send({ t: 'remember', i: instance, key, value })
    }

    const toSurface: Session['toSurface'] = (node, type, data) => send({ t: 'surface', i: instance, node, type, data })
    const focusSurface: Session['focusSurface'] = (node) => {
      if (kit >= FOCUS_LEVEL) send({ t: 'surfaceFocus', i: instance, node })
    }

    const showPlace: Session['show'] = (node) => {
      if (kit >= SHOW_LEVEL) send({ t: 'show', i: instance, node })
    }

    const flush: Session['flush'] = async (node) => (kit >= FLUSH_LEVEL ? ask((id) => ({ t: 'flush', i: instance, id, node })) : { data: null, errors: { flush: 'newer' } })

    const render = () => {
      if (!current) return
      const view = plugin.views[current.view]
      if (!view) return report(`unknown view ${current.view}`)
      const session: Session = { errors: current.errors, locale: current.locale, messages: plugin.messages ?? {}, shared, screen, ...asking(), remember, toSurface, focusSurface, show: showPlace, flush, remembered: (key) => remembered[key], begun: () => begun, took: () => (begun = undefined) }
      const data = typeof current.data === 'object' && current.data !== null ? current.data : {}
      const lasting: Session = { ...session, ...asking(true), remember: () => undefined, remembered: () => undefined, begun: () => undefined }
      const windows = plugin.windows && createElement(SessionContext, { key: 'windows', value: lasting }, createElement('Windows', null, createElement(plugin.windows)))
      root.render(createElement(Fragment, null, createElement(SessionContext, { key: 'view', value: session }, createElement(view, { ...data, key: instance })), windows))
    }

    port.onmessage = ({ data: message }: MessageEvent<HostMessage>) => {
      try {
        receive(message)
      } catch (failure) {
        report(failure)
      }
    }

    function receive(message: HostMessage): void {
      switch (message.t) {
        case 'ping':
          return send({ t: 'pong' })
        case 'mount':
          instance = message.i
          kit = message.kit ?? UNTOLD_LEVEL
          blocked = null
          current = message
          remembered = message.remembered ?? {}
          begun = message.begun
          resend(container, 'Windows')
          screen.set('narrow', message.narrow === true)
          return render()
        case 'narrow':
          return screen.set('narrow', message.narrow)
        case 'update':
          if (!current || message.i !== instance) return
          current = { ...current, data: message.data, errors: message.errors }
          return render()
        case 'visited':
          pending.get(message.id)?.({ data: message.value, errors: message.errors })
          pending.delete(message.id)
          return
        case 'event': {
          if (message.i !== instance) return
          const target = instanceOf(message.node)
          const handler = target && handlerOf(target, message.name)
          ack = message.seq
          if (handler) root.dispatch(() => handler(message.detail))
          return send({ t: 'commit', i: instance, nodes: [], roots: blocked?.roots ?? container.roots.flatMap((child) => (child.id === null ? [] : [child.id])), ack })
        }
      }
    }

    port.start()
    send({ t: 'ready' })
  }
}
