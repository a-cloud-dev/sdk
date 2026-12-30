import * as v from 'valibot'
import { applyCommit, emptyTree, keptTree, type Tree, type TreeNode } from './check.ts'
import type { ComponentName } from './contract.ts'
import type { BegunMessage } from './begin.ts'
import { UI_LEVEL } from './level.ts'
import { guestMessage, type Errors, type HostMessage, type Json, type Method } from './protocol.ts'
import { STAYED } from './reason.ts'
import { definedPlugin, servePlugin } from './runtime.ts'

const QUIET_ROUNDS = 3

export type Visit = { method: Method; path: string; data: Record<string, Json> | undefined; only?: string[]; files?: string[]; background?: boolean; download?: string; call?: boolean }
export type Reply = { view?: string; data?: Json; errors?: Errors; value?: Json }
export type Options = { view: string; data?: Json; locale?: string; remembered?: Record<string, Json>; visit?: (visit: Visit) => Reply; server?: number; narrow?: boolean; saves?: () => boolean; leaves?: () => boolean; begun?: BegunMessage }

type Found<K extends ComponentName> = Extract<TreeNode, { type: K }>

const local = (path: string): boolean => path.startsWith('/') && !path.startsWith('//')

const textOf = (node: TreeNode): string => node.children.filter((child) => typeof child === 'string').join('')

const namesOf = (node: TreeNode): string[] => {
  const props: Record<string, unknown> = node.props
  return [props.label, props.title, textOf(node)].filter((name): name is string => typeof name === 'string')
}

export async function openPage(options: Options) {
  const plugin = definedPlugin()
  if (!plugin) throw new Error('import the page before opening it')
  const { port1, port2 } = new MessageChannel()
  const visits: Visit[] = []
  let tree: Tree = emptyTree
  let data: Json = options.data ?? {}
  let view = options.view
  let instance = 1
  let failure: string | null = null
  let narrow = options.narrow ?? false
  let received = 0
  let remembered = options.remembered ?? {}
  let sequence = 0
  const surfaced: { node: number; type: string; data: Json }[] = []
  const focused: number[] = []
  const shown: number[] = []
  const written = new Map<number, Json>()
  let ponged = (): void => undefined

  const post = (message: HostMessage) => port1.postMessage(message)

  const show = (next: string, errors: Errors) => {
    view = next
    instance += 1
    tree = keptTree(tree)
    post({ t: 'mount', i: instance, view, data, errors, locale: options.locale ?? 'en', remembered, kit: options.server ?? UI_LEVEL, narrow })
  }

  const answer = (id: number, visit: Visit) => {
    visits.push(visit)
    const reply = options.visit?.(visit) ?? {}
    const errors = reply.errors ?? {}
    const asked = instance
    if (visit.call) return post({ t: 'visited', i: asked, id, errors, value: reply.value })
    data = reply.data ?? data
    if (reply.view !== undefined && reply.view !== view) show(reply.view, errors)
    else post({ t: 'update', i: instance, data, errors })
    post({ t: 'visited', i: asked, id, errors })
  }

  const stays = () => nodes().some((node) => node.type === 'Page' && node.props.unsaved === true) && options.leaves?.() === false

  const store = (id: number, node: number) => {
    const found = tree.nodes.get(node)
    const value = written.get(node) ?? (found?.type === 'RichText' ? found.props.value : null)
    const isStored = options.saves?.() ?? true
    post({ t: 'visited', i: instance, id, errors: isStored ? {} : { flush: 'not stored' }, value })
  }

  port1.onmessage = (event: MessageEvent<string>) => {
    try {
      const message = v.parse(guestMessage, JSON.parse(event.data))
      if (message.t === 'pong') return ponged()
      received += 1
      if (message.t === 'ready') post({ t: 'mount', i: instance, view, data, errors: {}, locale: options.locale ?? 'en', remembered, kit: options.server ?? UI_LEVEL, narrow, begun: options.begun })
      else if (message.t === 'remember') remembered = { ...remembered, [message.key]: message.value }
      else if (message.t === 'error') failure = message.message
      else if (message.t === 'surface') surfaced.push({ node: message.node, type: message.type, data: message.data })
      else if (message.t === 'surfaceFocus') focused.push(message.node)
      else if (message.t === 'show') shown.push(message.node)
      else if (message.t === 'flush') store(message.id, message.node)
      else if (message.t === 'commit') {
        if (message.i === instance) tree = applyCommit(tree, message, local, 'strict')
      }
      else if (message.t === 'visit' || message.t === 'call') {
        if (!local(message.path)) throw new Error(`visit outside of the plugin: ${message.path}`)
        if (message.t === 'visit' && message.asks && stays()) return post({ t: 'visited', i: instance, id: message.id, errors: { visit: STAYED } })
        answer(message.id, {
          method: message.method,
          path: message.path,
          data: message.data,
          ...(message.only && { only: message.only }),
          ...(message.files && { files: message.files }),
          ...(message.t === 'visit' && message.background && { background: true }),
          ...(message.t === 'visit' && message.download !== undefined && { download: message.download }),
          ...(message.t === 'call' && { call: true }),
        })
      }
    } catch (cause) {
      failure = cause instanceof Error ? cause.message : String(cause)
    }
  }

  const roundTrip = async () => {
    await new Promise<void>((resolve) => {
      ponged = resolve
      post({ t: 'ping' })
    })
    await new Promise((resolve) => setTimeout(resolve, 1))
  }

  const settle = async () => {
    let seen = -1
    let quiet = 0
    while (quiet < QUIET_ROUNDS) {
      await roundTrip()
      quiet = seen === received ? quiet + 1 : 0
      seen = received
    }
    if (failure !== null) throw new Error(failure)
  }

  const nodes = () => [...tree.nodes.values()]

  const all = <K extends ComponentName>(type: K): Found<K>[] => nodes().filter((node): node is Found<K> => node.type === type)

  const find = <K extends ComponentName>(type: K, name?: string): Found<K> => {
    const found = all(type).filter((node) => name === undefined || namesOf(node).includes(name))
    const [first, second] = found
    if (!first) throw new Error(`no ${type} ${name ?? ''}`)
    if (second) throw new Error(`more than one ${type} ${name ?? ''}`)
    return first
  }

  const fire = async (node: TreeNode, name: string, detail: Json) => {
    if (!node.events.includes(name)) throw new Error(`${node.type} does not listen to ${name}`)
    sequence += 1
    if (node.type === 'RichText' && name === 'change') written.set(node.id, detail)
    post({ t: 'event', i: instance, node: node.id, name, detail, seq: sequence })
    await settle()
  }

  const formOf = (child: number): TreeNode | undefined => {
    const parent = nodes().find((node) => node.children.includes(child))
    if (!parent) return undefined
    return parent.type === 'Form' ? parent : formOf(parent.id)
  }

  const press = async (node: TreeNode) => {
    const props: Record<string, unknown> = node.props
    if (props.disabled === true) return
    if (props.type !== 'submit') return fire(node, 'press', null)
    const form = formOf(node.id)
    if (!form) throw new Error('a submit button needs a Form around it')
    return fire(form, 'submit', null)
  }

  const fileBar = () => {
    const state = () => find('FileBarState').props
    const parts = (): { id: string; label: string }[] => {
      const { start = [], end = [], search } = find('FileBar').props
      return [...[...start, ...end].flatMap((part) => [part, ...(part.items ?? [])]), ...(search?.commands ?? [])]
    }
    const action = (id: string) => {
      const part = parts().find((one) => one.id === id)
      if (!part) throw new Error(`no ${id} in the bar`)
      const { disabled = false, pressed = false, count = 0 } = state().values?.[id] ?? {}
      return { id, label: part.label, disabled, pressed, count }
    }
    return {
      title: () => state().title,
      status: () => state().status?.text,
      action,
      press: async (id: string) => {
        if (action(id).disabled) throw new Error(`${id} is disabled`)
        await fire(find('FileBar'), 'action', id)
      },
    }
  }

  servePlugin(plugin, port2)
  await settle()

  return {
    visits,
    surfaced,
    go: async (path: string) => {
      const reply = options.visit?.({ method: 'get', path, data: undefined }) ?? {}
      data = reply.data ?? data
      show(reply.view ?? view, reply.errors ?? {})
      await settle()
    },
    focused,
    shown,
    resize: async (next: boolean) => {
      narrow = next
      post({ t: 'narrow', narrow })
      await settle()
    },
    all,
    find,
    fire,
    press,
    fileBar,
    change: (node: TreeNode, value: string | boolean | string[]) => fire(node, 'change', value),
    close: () => {
      port1.close()
      port2.close()
    },
  }
}
