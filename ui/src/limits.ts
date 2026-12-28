import * as v from 'valibot'

/** What happens to content over its limit when a page is drawn. Without this it is refused. */
export type Over = 'cut' | 'gone' | 'first' | 'marks' | 'menu'

const over = <T>(is: Over) => v.metadata<T, { over: Over }>({ over: is })

/** A text that is only shown: too long, it is cut with "…". */
export const shown = (most: number) => v.pipe(v.string(), v.maxLength(most), over<string>('cut'))

/** Where something leads, or what a press copies: too long, it is left out and its text stays. */
export const link = v.pipe(v.string(), v.maxLength(2000), over<string>('gone'))

/** A word to set off in a text: too long, it is left out. */
export const sought = v.pipe(v.string(), v.minLength(1), v.maxLength(100), over<string>('gone'))

/** A list that is only shown: too long, its first ones stand. */
export const several = <T extends v.GenericSchema>(item: T, most: number, is: 'first' | 'marks' | 'menu' = 'first') => v.pipe(v.array(item), v.maxLength(most), over<v.InferOutput<T>[]>(is))
