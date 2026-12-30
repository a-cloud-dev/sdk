import * as v from 'valibot'
import { several, shown } from './limits.ts'

export const PEOPLE_LIMITS = { chosen: 100, suggestions: 20 }

const exact = v.pipe(v.string(), v.maxLength(500))
const short = shown(500)
const flag = v.optional(v.boolean())

const person = v.strictObject({
  id: exact,
  title: exact,
  description: v.optional(exact),
  file: v.optional(v.pipe(v.string(), v.maxLength(200))),
  typed: flag,
  invalid: flag,
})

const suggested = v.strictObject({ ...person.entries, title: short, description: v.optional(short), blocked: v.optional(short) })
const chosen = v.pipe(v.array(person), v.maxLength(PEOPLE_LIMITS.chosen))

export const peopleProps = {
  label: short,
  value: chosen,
  found: v.optional(v.strictObject({ query: exact, people: several(suggested, PEOPLE_LIMITS.suggestions) })),
  placeholder: v.optional(short),
  hint: v.optional(short),
  error: v.optional(short),
  suggestedOnly: flag,
  most: v.optional(v.pipe(v.number(), v.integer(), v.minValue(1), v.maxValue(PEOPLE_LIMITS.chosen))),
  disabled: flag,
  autoFocus: flag,
  variant: v.optional(v.picklist(['line'])),
}

export const peopleEvents = { change: chosen, search: exact }

export type Person = v.InferOutput<typeof person>
