import * as v from 'valibot'

export const isDay = (value: string): boolean => /^\d{4}-\d{2}-\d{2}$/.test(value) && !Number.isNaN(Date.parse(value)) && new Date(`${value}T00:00:00Z`).toISOString().startsWith(value)

export const day = v.pipe(v.string(), v.maxLength(10), v.check(isDay, 'not a date'))
