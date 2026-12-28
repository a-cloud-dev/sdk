import * as v from 'valibot'
import { several, shown } from './limits.ts'

export const ACCESS_LIMITS = { entries: 200, roles: 12, suggestions: 20 }

const exact = v.pipe(v.string(), v.maxLength(500))
const short = shown(500)
const flag = v.optional(v.boolean())

const who = { id: exact, title: short, description: v.optional(short), file: v.optional(v.pipe(v.string(), v.maxLength(200))), group: flag }
const role = v.strictObject({ value: exact, label: short, description: v.optional(short) })

export const accessProps = {
  label: v.optional(short),
  autoFocus: flag,
  first: v.optional(exact),
  roles: v.optional(several(role, ACCESS_LIMITS.roles)),
  owner: v.optional(v.strictObject(who)),
  entries: several(v.strictObject({ ...who, role: v.optional(exact) }), ACCESS_LIMITS.entries),
  total: v.optional(v.pipe(v.number(), v.safeInteger(), v.minValue(0))),
  empty: v.optional(short),
  found: v.optional(v.strictObject({ query: exact, people: several(v.strictObject(who), ACCESS_LIMITS.suggestions) })),
  disabled: flag,
}

export const accessEvents = { search: exact, add: v.strictObject({ id: exact, role: v.optional(exact) }), role: v.strictObject({ id: exact, role: exact }), remove: exact }
