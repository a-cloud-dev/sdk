import * as v from 'valibot'

/** What was over its limit: `length` signs of a text, or entries of a list, where `limit` are allowed. A `counted` list ends with how many more there are. */
export type Cut = { prop: string; length: number; limit: number; is: 'text' | 'list' | 'counted' }

type Tell = (cut: Cut) => void
type Limit = { over: unknown; most: number }

const GONE = Symbol('left out')
const ELLIPSIS = '…'

const part = (value: unknown, key: string): unknown => (typeof value === 'object' && value !== null ? Reflect.get(value, key) : undefined)
const isRecord = (value: unknown): value is Record<string, unknown> => typeof value === 'object' && value !== null && !Array.isArray(value)
const isSchema = (value: unknown): value is v.GenericSchema => part(value, 'kind') === 'schema'
const isValid = (schema: unknown, value: unknown): boolean => isSchema(schema) && v.is(schema, value)
const listed = (value: unknown): readonly unknown[] => (Array.isArray(value) ? value : [])

const stepsOf = (schema: unknown): readonly unknown[] => listed(part(schema, 'pipe')).flatMap((step) => (Array.isArray(part(step, 'pipe')) ? stepsOf(step) : [step]))

export function limitOf(schema: unknown): Limit | null {
  const steps = stepsOf(schema)
  const most = part(steps.find((step) => part(step, 'type') === 'max_length'), 'requirement')
  if (typeof most !== 'number') return null
  return { most, over: part(part(steps.find((step) => part(step, 'type') === 'metadata'), 'metadata'), 'over') }
}

export function cutAt(text: string, most: number): string {
  const kept = text.slice(0, most - ELLIPSIS.length)
  return `${/[\uD800-\uDBFF]$/.test(kept) ? kept.slice(0, -1) : kept}${ELLIPSIS}`
}

function firstOf(list: readonly unknown[], { over, most }: Limit, chosen: ReadonlySet<unknown>): unknown[] {
  if (over === 'marks') return [...list.slice(0, most - 1), { kind: 'text', text: `+${list.length - most + 1}` }]
  if (over === 'menu') return [...list.slice(0, most - 1), { id: '', label: `+${list.length - most + 1}`, disabled: true }]
  const late = chosen.size === 0 ? [] : list.slice(most).filter((item) => chosen.has(part(item, 'value')))
  return [...list.slice(0, most - Math.min(late.length, most)), ...late.slice(0, most)]
}

function fitText(schema: unknown, value: string, prop: string, tell: Tell): unknown {
  const limit = limitOf(schema)
  if (limit === null || value.length <= limit.most || (limit.over !== 'cut' && limit.over !== 'gone')) return value
  tell({ prop, length: value.length, limit: limit.most, is: 'text' })
  return limit.over === 'gone' ? GONE : cutAt(value, limit.most)
}

function fitList(schema: unknown, value: readonly unknown[], prop: string, tell: Tell, chosen: ReadonlySet<unknown>): unknown {
  const limit = limitOf(schema)
  const isLong = limit !== null && limit.over !== undefined && value.length > limit.most
  if (isLong) tell({ prop, length: value.length, limit: limit.most, is: limit.over === 'first' ? 'list' : 'counted' })
  const items = isLong ? firstOf(value, limit, chosen) : value
  return items.map((item) => fit(part(schema, 'item'), item, `${prop}[]`, tell)).filter((item) => item !== GONE)
}

function fitObject(schema: unknown, value: Record<string, unknown>, prop: string, tell: Tell): unknown {
  const entries = part(schema, 'entries')
  const chosen = new Set([value.value, ...listed(value.values), ...listed(value.some)].filter((one) => typeof one === 'string' && one !== ''))
  const next: Record<string, unknown> = {}
  for (const [key, held] of Object.entries(value)) {
    const entry = part(entries, key)
    const fitted = fit(entry, held, prop === '' ? key : `${prop}.${key}`, tell, key === 'options' ? chosen : undefined)
    if (fitted !== GONE) next[key] = fitted
    else if (part(entry, 'type') !== 'optional') return GONE
  }
  return next
}

const NONE: ReadonlySet<unknown> = new Set()

/** The same content within its limits, where the contract says that it is only shown. */
export function fit(schema: unknown, value: unknown, prop: string, tell: Tell, chosen = NONE): unknown {
  if (isValid(schema, value)) return value
  switch (part(schema, 'type')) {
    case 'optional':
    case 'nullable':
      return fit(part(schema, 'wrapped'), value, prop, tell, chosen)
    case 'string':
      return typeof value === 'string' ? fitText(schema, value, prop, tell) : value
    case 'array':
      return Array.isArray(value) ? fitList(schema, value, prop, tell, chosen) : value
    case 'strict_object':
      return isRecord(value) ? fitObject(schema, value, prop, tell) : value
    case 'union':
    case 'variant':
      for (const option of listed(part(schema, 'options'))) {
        const cuts: Cut[] = []
        const next = fit(option, value, prop, (cut) => cuts.push(cut))
        if (next === GONE) {
          cuts.forEach(tell)
          return GONE
        }
        if (!isValid(option, next)) continue
        cuts.forEach(tell)
        return next
      }
  }
  return value
}
