import { describe, expect, test } from 'vitest'
import { applyCommit, emptyTree, Refused } from '../src/check.ts'
import type { WireNode } from '../src/protocol.ts'

const local = (path: string) => path.startsWith('/') && !path.startsWith('//')
const page = (...nodes: WireNode[]) => applyCommit(emptyTree, { nodes: [[1, 'Page', { title: 'x' }, [], [2]], ...nodes], roots: [1] }, local)
const one = (type: string, props: Record<string, unknown>, events: string[] = []) => page([2, type, props, events, []])
const options = [{ value: 'a', label: 'A', signal: 'red', mark: { kind: 'avatar', name: 'Pia Nord', colour: '#4f5bd5' } }]

describe('the fields of a dense panel and a toolbar', () => {
  test.each<[string, Record<string, unknown>, string[]]>([
    ['Select', { label: 'x', value: 'a', options, search: true, compact: true }, ['change']],
    ['MultiSelectField', { label: 'x', values: ['a'], options }, ['change']],
    ['DateField', { label: 'x', value: '2026-12-24', min: '' }, ['change']],
    ['DateField', { label: 'x', value: '' }, []],
    ['TextField', { label: 'x', value: '', placeholder: 'none' }, ['commit']],
    ['SearchField', { label: 'x', value: '' }, ['change', 'submit']],
    ['ToggleChip', { label: 'x', pressed: false }, ['change']],
  ])('%s is taken', (type, props, events) => {
    expect(one(type, props, events).nodes.size).toBe(2)
  })

  test('Properties hold only rows and a spacer stands only in a Row', () => {
    expect(page([2, 'Properties', {}, [], [3]], [3, 'Property', { label: 'x' }, [], []]).nodes.size).toBe(3)
    expect(page([2, 'Row', {}, [], [3]], [3, 'Spacer', {}, [], []]).nodes.size).toBe(3)
    expect(() => one('Property', { label: 'x' })).toThrow(Refused)
    expect(() => one('Spacer', {})).toThrow(Refused)
    expect(() => page([2, 'Properties', {}, [], [3]], [3, 'Text', {}, [], ['x']])).toThrow(Refused)
  })

  test.each<[string, string, Record<string, unknown>]>([
    ['a day that does not exist', 'DateField', { label: 'x', value: '2026-02-30' }],
    ['a date with a time', 'DateField', { label: 'x', value: '2026-02-01T10:00' }],
    ['more chosen values than the limit', 'MultiSelectField', { label: 'x', values: Array.from({ length: 101 }, () => 'a'), options }],
    ['more options than the limit', 'Select', { label: 'x', value: 'a', options: Array.from({ length: 501 }, () => ({ value: 'a', label: 'a' })) }],
    ['an unknown key in an option', 'Select', { label: 'x', value: 'a', options: [{ value: 'a', label: 'a', html: '<b>' }] }],
    ['a signal that is a colour', 'Select', { label: 'x', value: 'a', options: [{ value: 'a', label: 'a', signal: '#ff0000' }] }],
    ['an option mark that leaves the plugin', 'Select', { label: 'x', value: 'a', options: [{ value: 'a', label: 'a', mark: { kind: 'tag', label: 'x', to: 'https://evil.example' } }] }],
  ])('%s is refused', (_, type, props) => {
    expect(() => one(type, props)).toThrow(Refused)
  })
})
