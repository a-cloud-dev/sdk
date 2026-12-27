import { ACCESS_LIMITS } from './access.ts'

type Wire = Record<string, unknown>

function accessShown(wire: Wire): Wire {
  const { entries, total } = wire
  if (!Array.isArray(entries) || entries.length <= ACCESS_LIMITS.entries) return wire
  return { ...wire, entries: entries.slice(0, ACCESS_LIMITS.entries), total: total ?? entries.length }
}

const SHOWN: Partial<Record<string, (wire: Wire) => Wire>> = { Access: accessShown }

export const shownOf = (type: string, wire: Wire): Wire => SHOWN[type]?.(wire) ?? wire
