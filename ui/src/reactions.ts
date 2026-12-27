import * as v from 'valibot'

export const REACTION_LIMITS = { given: 50, people: 50 }

const sign = v.pipe(v.string(), v.minLength(1), v.maxLength(64))
const given = v.strictObject({
  sign,
  count: v.pipe(v.number(), v.safeInteger(), v.minValue(1)),
  mine: v.optional(v.boolean()),
  people: v.optional(v.pipe(v.array(v.pipe(v.string(), v.maxLength(200))), v.maxLength(REACTION_LIMITS.people))),
})

export const reactionProps = { given: v.pipe(v.array(given), v.maxLength(REACTION_LIMITS.given)), disabled: v.optional(v.boolean()) }

export const reactionEvents = { react: v.strictObject({ sign, given: v.boolean() }) }
