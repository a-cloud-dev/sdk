import type { Json, WireNode } from './protocol.ts'
import { shownOf } from './shown.ts'

export type Instance = {
  id: number
  type: string
  props: object
  wire: Record<string, unknown>
  events: string[]
  children: Child[]
  parent: Instance | null
}

export type TextInstance = { id: null; text: string; parent: Instance | null }
export type Child = Instance | TextInstance

export type Container = { roots: Child[]; dirty: Set<Instance>; publish: (nodes: WireNode[], roots: number[]) => void }

const isHandler = ([key, value]: [string, unknown]): boolean => key.startsWith('on') && typeof value === 'function'

export function describe(type: string, props: object): { wire: Record<string, unknown>; events: string[] } {
  const entries = Object.entries(props).filter(([key, value]) => key !== 'children' && key !== 'ref' && value !== undefined)
  return {
    wire: shownOf(type, Object.fromEntries(entries.filter((entry) => !isHandler(entry)))),
    events: entries.filter(isHandler).map(([key]) => key.slice(2).toLowerCase()),
  }
}

export function sameShape(before: Instance, after: { wire: Record<string, unknown>; events: string[] }): boolean {
  const keys = Object.keys(after.wire)
  return (
    keys.length === Object.keys(before.wire).length &&
    keys.every((key) => Object.is(before.wire[key], after.wire[key])) &&
    before.events.join() === after.events.join()
  )
}

export function handlerOf(instance: Instance, name: string): ((detail: Json) => unknown) | null {
  const wanted = `on${name}`
  const found = Object.entries(instance.props).find(([key]) => key.toLowerCase() === wanted)
  return typeof found?.[1] === 'function' ? found[1].bind(null) : null
}

const toWire = (instance: Instance): WireNode => [
  instance.id,
  instance.type,
  instance.wire,
  instance.events,
  instance.children.map((child) => (child.id === null ? child.text : child.id)),
]

export function resend(container: Container, type: string): void {
  const add = (child: Child): void => {
    if (child.id === null) return
    container.dirty.add(child)
    child.children.forEach(add)
  }
  container.roots.filter((child) => child.id !== null && child.type === type).forEach(add)
}

export function flush(container: Container): void {
  const nodes = [...container.dirty].map(toWire)
  container.dirty.clear()
  container.publish(
    nodes,
    container.roots.flatMap((child) => (child.id === null ? [] : [child.id])),
  )
}
