export type MomentShown = 'date' | 'time' | 'datetime' | 'relative'

const DAY_MS = 86_400_000
const HOUR_MS = 3_600_000
const MINUTE_MS = 60_000
const FARTHEST_DAY = 30

const CLOCK = /^(\d{2}):(\d{2})$/
const DAY = /^\d{4}-\d{2}-\d{2}$/

const dates = new Map<string, Intl.DateTimeFormat>()

function written(at: Date, locale: string, options: Intl.DateTimeFormatOptions): string {
  const name = `${locale} ${JSON.stringify(options)}`
  const held = dates.get(name) ?? new Intl.DateTimeFormat(locale, options)
  dates.set(name, held)
  return held.format(at)
}

const relative = (value: number, unit: Intl.RelativeTimeFormatUnit, locale: string) => new Intl.RelativeTimeFormat(locale, { numeric: 'auto' }).format(value, unit)

const zoned = (value: string) => {
  const text = value.replace(' ', 'T')
  if (/[+-]\d{2}$/.test(text)) return `${text}:00`
  return /(Z|[+-]\d{2}:?\d{2})$/.test(text) ? text : `${text}Z`
}

const localDay = (at: Date) => Math.round(Date.UTC(at.getFullYear(), at.getMonth(), at.getDate()) / DAY_MS)

function dayShown(value: string, show: MomentShown, locale: string, now: Date): string {
  const at = new Date(`${value}T00:00:00Z`)
  const days = Math.round(at.getTime() / DAY_MS) - localDay(now)
  if (show === 'relative' && Math.abs(days) <= FARTHEST_DAY) return relative(days, 'day', locale)
  return written(at, locale, { dateStyle: 'medium', timeZone: 'UTC' })
}

function since(at: Date, locale: string, now: Date): string {
  const passed = at.getTime() - now.getTime()
  if (Math.abs(passed) < MINUTE_MS) return relative(0, 'second', locale)
  if (Math.abs(passed) < HOUR_MS) return relative(Math.trunc(passed / MINUTE_MS), 'minute', locale)
  if (Math.abs(passed) < DAY_MS) return relative(Math.trunc(passed / HOUR_MS), 'hour', locale)
  const days = localDay(at) - localDay(now)
  return Math.abs(days) > FARTHEST_DAY ? written(at, locale, { dateStyle: 'medium' }) : relative(days, 'day', locale)
}

/** A day `2026-12-27`, a time `14:30`, a timestamp or seconds since 1970, as `DateText` shows them. */
export function formatMoment(value: string | number, show: MomentShown, locale: string, now: Date = new Date()): string {
  if (typeof value === 'string') {
    const time = CLOCK.exec(value)
    if (time) return written(new Date(Date.UTC(2000, 0, 1, Number(time[1]), Number(time[2]))), locale, { timeStyle: 'short', timeZone: 'UTC' })
    if (DAY.test(value)) return dayShown(value, show, locale, now)
  }
  const at = typeof value === 'number' ? new Date(value * 1000) : new Date(zoned(value))
  if (show === 'relative') return since(at, locale, now)
  if (show === 'time') return written(at, locale, { timeStyle: 'short' })
  return written(at, locale, show === 'datetime' ? { dateStyle: 'medium', timeStyle: 'short' } : { dateStyle: 'medium' })
}
