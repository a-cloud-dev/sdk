import * as v from 'valibot'

export const PEOPLE_LIMITS = { chosen: 100, suggestions: 20 }

const short = v.pipe(v.string(), v.maxLength(500))
const flag = v.optional(v.boolean())

const person = v.strictObject({
  id: short,
  title: short,
  description: v.optional(short),
  file: v.optional(v.pipe(v.string(), v.maxLength(200))),
  typed: flag,
  invalid: flag,
})

const chosen = v.pipe(v.array(person), v.maxLength(PEOPLE_LIMITS.chosen))

export const peopleProps = {
  label: short,
  value: chosen,
  found: v.optional(v.strictObject({ query: short, people: v.pipe(v.array(person), v.maxLength(PEOPLE_LIMITS.suggestions)) })),
  placeholder: v.optional(short),
  hint: v.optional(short),
  error: v.optional(short),
  suggestedOnly: flag,
  disabled: flag,
  autoFocus: flag,
  variant: v.optional(v.picklist(['line'])),
}

export const peopleEvents = { change: chosen, search: short }

export type Person = v.InferOutput<typeof person>
