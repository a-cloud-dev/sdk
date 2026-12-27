import * as v from 'valibot'

export const ACCESS_LIMITS = { entries: 200, roles: 12, suggestions: 20 }

const short = v.pipe(v.string(), v.maxLength(500))
const flag = v.optional(v.boolean())

const who = { id: short, title: short, description: v.optional(short), file: v.optional(v.pipe(v.string(), v.maxLength(200))), group: flag }
const role = v.strictObject({ value: short, label: short, description: v.optional(short) })

export const accessProps = {
  label: v.optional(short),
  autoFocus: flag,
  first: v.optional(short),
  roles: v.optional(v.pipe(v.array(role), v.maxLength(ACCESS_LIMITS.roles))),
  owner: v.optional(v.strictObject(who)),
  entries: v.pipe(v.array(v.strictObject({ ...who, role: v.optional(short) })), v.maxLength(ACCESS_LIMITS.entries)),
  total: v.optional(v.pipe(v.number(), v.safeInteger(), v.minValue(0))),
  empty: v.optional(short),
  found: v.optional(v.strictObject({ query: short, people: v.pipe(v.array(v.strictObject(who)), v.maxLength(ACCESS_LIMITS.suggestions)) })),
  disabled: flag,
}

export const accessEvents = { search: short, add: v.strictObject({ id: short, role: v.optional(short) }), role: v.strictObject({ id: short, role: short }), remove: short }
