import * as v from 'valibot'
import { several, shown } from './limits.ts'

export const REACTION_LIMITS = { given: 50, people: 50 }

const sign = v.pipe(v.string(), v.minLength(1), v.maxLength(64))
const given = v.strictObject({
  sign,
  count: v.pipe(v.number(), v.safeInteger(), v.minValue(1)),
  mine: v.optional(v.boolean()),
  people: v.optional(several(shown(200), REACTION_LIMITS.people)),
})

export const reactionProps = { given: several(given, REACTION_LIMITS.given), disabled: v.optional(v.boolean()) }

export const reactionEvents = { react: v.strictObject({ sign, given: v.boolean() }) }
