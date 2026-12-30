import * as v from 'valibot'
import { contract, isComponentName, LIMITS, PRESSED_KEYS, type ComponentName, type PropsOf } from './contract.ts'
import type { WireNode } from './protocol.ts'
import { fit, type Cut } from './fit.ts'
import { isOutside } from './outside.ts'

export const TREE_NODES = 5000
const LONGER = 10

export class Refused extends Error {}

type Parsed<K extends ComponentName> = { type: K; props: PropsOf<K> }
type Body = { [K in ComponentName]: Parsed<K> }[ComponentName]

/** `more`: a list was longer than what a page may show, and its first ones stand. */
export type More = { shown: number; all: number }
export type OverLimit = Cut & { type: string }

export type TreeNode = Body & { more?: More; id: number; events: readonly string[]; children: readonly (number | string)[] }
export type Tree = { nodes: ReadonlyMap<number, TreeNode>; roots: readonly number[] }

export type Placement = 'strict' | 'lenient'

export const emptyTree: Tree = { nodes: new Map(), roots: [] }

const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null && !Array.isArray(value)

const isBody = (value: { type: ComponentName; props: unknown }): value is Body => v.is(contract[value.type].props, value.props)

function body(type: ComponentName, raw: Record<string, unknown>): Body {
  const schema = contract[type].props
  const unknown = Object.keys(raw).find((key) => !Object.hasOwn(schema.entries, key))
  if (unknown !== undefined) throw new Refused(`${type} has no property ${unknown}`)
  const candidate = { type, props: raw }
  if (isBody(candidate)) return candidate
  throw new Refused(`${type}: ${v.safeParse(schema, raw).issues?.[0].message ?? 'not valid'}`)
}

const LEADS_OUTSIDE: ReadonlySet<string> = new Set<ComponentName>(['ListItem', 'Property', 'IconButton', 'Button', 'Tag', 'StatusChip', 'NavItem', 'Notice', 'Menu', 'NavAction', 'SidePanel', 'Calendar', 'Attachments'])

function addresses(value: unknown, outside: boolean): string[] {
  if (Array.isArray(value)) return value.flatMap((held) => addresses(held, outside))
  if (!isRecord(value)) return []
  return Object.entries(value).flatMap(([key, held]) => {
    if (typeof held !== 'string') return addresses(held, outside)
    if (key === 'to') return (outside || typeof value.kind === 'string') && isOutside(held) ? [] : [held]
    return key === 'copy' && held.startsWith('/') ? [held] : []
  })
}

type Told = (over: OverLimit) => void
type Drawn = { wire: WireNode; more: More | undefined }

function fitted(wire: WireNode, tell: Told): Drawn {
  const [id, type, raw, events, children] = wire
  if (!isComponentName(type)) return { wire, more: undefined }
  const cuts: Cut[] = []
  const props = fit(contract[type].props, raw, '', (cut) => cuts.push(cut))
  const isLong = type === 'List' && children.length > LIMITS.rows
  if (isLong) cuts.push({ prop: 'children', length: children.length, limit: LIMITS.rows, is: 'list' })
  if (cuts.length === 0) return { wire, more: undefined }
  cuts.forEach((cut) => tell({ type, ...cut }))
  const lists = cuts.filter(({ prop, is }) => is === 'list' && /^\w+$/.test(prop)).sort((one, other) => other.length - one.length)
  return { wire: [id, type, isRecord(props) ? props : raw, events, isLong ? children.slice(0, LIMITS.rows) : children], more: lists[0] && { shown: lists[0].limit, all: lists[0].length } }
}

function forgiven(wire: WireNode): WireNode {
  const [id, type, raw, events, children] = wire
  if ((type !== 'NavItem' && type !== 'IconButton') || !isRecord(raw) || v.is(contract[type].props.entries.count, raw.count)) return wire
  return [id, type, Object.fromEntries(Object.entries(raw).filter(([key]) => key !== 'count')), events, children]
}

function parse([id, type, raw, events, children]: WireNode, allow: (path: string) => boolean): TreeNode {
  if (!isComponentName(type)) throw new Refused(`unknown element ${type}`)
  if (!isRecord(raw)) throw new Refused(`${type} without properties`)
  const definition = contract[type]
  const event = events.find((name) => !Object.hasOwn(definition.events, name))
  if (event !== undefined) throw new Refused(`${type} has no event ${event}`)
  const allowed = { none: () => false, text: (child: number | string) => typeof child === 'string', nodes: () => true }[definition.children]
  if (!children.every(allowed)) throw new Refused(`${type} cannot hold that content`)
  const parsed = body(type, raw)
  if (parsed.type === 'Hotkey' && events.includes('press') && !PRESSED_KEYS.test(parsed.props.keys)) throw new Refused(`a page cannot take the key ${parsed.props.keys}`)
  const linking = parsed.type === 'Surface' ? {} : parsed.props
  if (!addresses(linking, LEADS_OUTSIDE.has(type)).every(allow)) throw new Refused('link leaves the plugin')
  return { ...parsed, id, events, children }
}

const HOMES: Partial<Record<ComponentName, ComponentName>> = { AppHeader: 'Page', SidePanel: 'Page', ListColumn: 'Page', DockWindow: 'Windows', Ribbon: 'Page', RibbonState: 'Ribbon', FileBar: 'Page', FileBarState: 'FileBar', NavSection: 'Page', NavAction: 'Page', NavItem: 'NavSection', Property: 'Properties' }
const SPACED: ReadonlyArray<ComponentName> = ['Row', 'AppHeader', 'SelectionBar']

function misplaced(parent: TreeNode | null, child: TreeNode): boolean {
  if (child.type === 'Page' || child.type === 'Windows') return parent !== null
  if (parent === null) return true
  const home = HOMES[child.type]
  if (home !== undefined && parent.type !== home) return true
  if (child.type === 'Spacer' && !SPACED.includes(parent.type)) return true
  if (parent.type === 'Ribbon' && child.type !== 'RibbonState') return true
  if (parent.type === 'FileBar' && child.type !== 'FileBarState') return true
  if (parent.type === 'NavSection' && child.type !== 'NavItem' && child.type !== 'MonthPicker') return true
  if (parent.type === 'Properties' && child.type !== 'Property') return true
  return (parent.type === 'List') !== (child.type === 'ListItem')
}

export function applyCommit(tree: Tree, commit: { nodes: readonly WireNode[]; roots: readonly number[] }, allow: (path: string) => boolean, placement: Placement = 'lenient', tell: Told = () => undefined): Tree {
  if (commit.nodes.length > (placement === 'strict' ? 1 : LONGER) * TREE_NODES) throw new Refused('too many nodes')
  const known = new Map<number, TreeNode>(tree.nodes)
  for (const wire of commit.nodes) {
    const { wire: drawn, more } = placement === 'strict' ? { wire, more: undefined } : fitted(forgiven(wire), tell)
    known.set(wire[0], { ...parse(drawn, allow), ...(more && { more }) })
  }
  if (commit.roots.length > 1 && (commit.roots.length > 2 || commit.roots.filter((id) => known.get(id)?.type === 'Windows').length !== 1)) throw new Refused('more than one root')
  const reached = new Map<number, TreeNode>()
  const pending: [number, TreeNode | null][] = commit.roots.map((id) => [id, null])
  for (let next = pending.pop(); next; next = pending.pop()) {
    const [id, parent] = next
    const node = known.get(id)
    if (!node || reached.has(id)) throw new Refused('not a tree')
    const isSecondBar = node.type === 'FileBar' && [...reached.values()].some((other) => other.type === 'FileBar')
    if (placement === 'strict' && (isSecondBar || misplaced(parent, node))) throw new Refused(`${node.type} is not allowed here`)
    reached.set(id, node)
    if (reached.size > TREE_NODES) throw new Refused('too many nodes')
    node.children.forEach((child) => {
      if (typeof child === 'number') pending.push([child, node])
    })
  }
  return { nodes: reached, roots: commit.roots }
}

export function keptTree(tree: Tree): Tree {
  const root = tree.roots.find((id) => tree.nodes.get(id)?.type === 'Windows')
  if (root === undefined) return emptyTree
  const nodes = new Map<number, TreeNode>()
  const pending = [root]
  for (let id = pending.pop(); id !== undefined; id = pending.pop()) {
    const node = tree.nodes.get(id)
    if (!node) continue
    nodes.set(id, node)
    node.children.forEach((child) => {
      if (typeof child === 'number') pending.push(child)
    })
  }
  return { nodes, roots: [root] }
}
