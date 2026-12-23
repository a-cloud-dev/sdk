import { describe, expect, test } from 'vitest'
import { safeParse } from 'valibot'
import { contract } from '../src/contract.ts'
import { missing, UI_LEVEL } from '../src/level.ts'
import type { WireNode } from '../src/protocol.ts'

const text = (props: object): WireNode => [2, 'RichText', { label: 'Text', value: null, ...props }, [], []]
const passages = [{ id: 1, quote: 'pier B', active: true }]

describe('comments on a passage and links to pages', () => {
  test('a text takes marked passages, and a press or a selection is told', () => {
    expect(safeParse(contract.RichText.props, { label: 'Text', value: null, passages, pages: { query: 'ber', hits: [{ title: 'Berth plan', to: '/pages/3' }] } }).success).toBe(true)
    expect(safeParse(contract.RichText.events.comment, { quote: 'pier B', block: null }).success).toBe(true)
    expect(safeParse(contract.RichText.events.passage, 1).success).toBe(true)
    expect(safeParse(contract.RichText.events.pagesearch, 'ber').success).toBe(true)
  })

  test('an older server is told what it lacks', () => {
    expect(UI_LEVEL).toBeGreaterThanOrEqual(39)
    expect(missing([text({ passages })], 37)).toBe('RichText.passages')
    expect(missing([text({ pages: { query: '', hits: [] } })], 37)).toBe('RichText.pages')
    expect(missing([text({ passages, pages: { query: '', hits: [] } })], 39)).toBeNull()
  })
})
