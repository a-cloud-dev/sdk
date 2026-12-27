const UNITS = ['byte', 'kilobyte', 'megabyte', 'gigabyte', 'terabyte', 'petabyte'] as const

const numbers = new Map<string, Intl.NumberFormat>()

/** The size of a file in steps of 1,000, as Files shows it. */
export function formatSize(bytes: number, locale: string): string {
  let value = Math.max(0, bytes)
  let step = 0
  while (value >= 1000 && step < UNITS.length - 1) {
    value /= 1000
    step += 1
  }
  const digits = value >= 100 ? 0 : 1
  const name = `${locale} ${step} ${digits}`
  const held = numbers.get(name) ?? new Intl.NumberFormat(locale, step === 0 ? undefined : { style: 'unit', unit: UNITS[step], unitDisplay: 'short', maximumFractionDigits: digits })
  numbers.set(name, held)
  return step === 0 ? `${held.format(value)} B` : held.format(value)
}
