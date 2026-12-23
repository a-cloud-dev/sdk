import * as v from 'valibot'
import { SIGNALS } from './marks.ts'

export const GRAPH_LIMITS = { nodes: 200, edges: 500, place: 100_000 }

const short = v.pipe(v.string(), v.maxLength(500))
const id = v.pipe(v.string(), v.maxLength(200))
const place = v.pipe(v.number(), v.finite(), v.minValue(-GRAPH_LIMITS.place), v.maxValue(GRAPH_LIMITS.place))

const node = v.strictObject({ id, label: short, signal: v.optional(v.picklist(SIGNALS)), x: v.optional(place), y: v.optional(place) })
const edge = v.strictObject({ source: id, target: id, label: v.optional(short) })

export const graphProps = {
  label: short,
  nodes: v.pipe(v.array(node), v.maxLength(GRAPH_LIMITS.nodes)),
  edges: v.pipe(v.array(edge), v.maxLength(GRAPH_LIMITS.edges)),
  empty: v.optional(short),
}

export const graphEvents = {
  move: v.strictObject({ id, x: place, y: place }),
  connect: v.strictObject({ from: id, to: id }),
  disconnect: v.strictObject({ from: id, to: id }),
  open: id,
  add: v.strictObject({ x: place, y: place }),
}
