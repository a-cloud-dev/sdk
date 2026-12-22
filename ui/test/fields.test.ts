import { describe, expect, test } from 'vitest'
import { applyCommit, emptyTree, Refused } from '../src/check.ts'
import type { WireNode } from '../src/protocol.ts'

const local = (path: string) => path.startsWith('/') && !path.startsWith('//')
const page = (...nodes: WireNode[]) => applyCommit(emptyTree, { nodes: [[1, 'Page', { title: 'x' }, [], [2]], ...nodes], roots: [1] }, local, 'strict')
const one = (type: string, props: Record<string, unknown>, events: string[] = []) => page([2, type, props, events, []])
const options = [{ value: 'a', label: 'A', signal: 'red', mark: { kind: 'avatar', name: 'Pia Nord', colour: '#4f5bd5' } }]

describe('files', () => {
  test('a picker and a link into Files are taken', () => {
    expect(one('FilePicker', { label: 'x', open: true }, ['choose', 'close']).nodes.size).toBe(2)
    expect(one('FileLink', { label: 'Open', node: 7, name: 'a.pdf' }).nodes.size).toBe(2)
  })

  test.each<[string, Record<string, unknown>]>([
    ['zero', { label: 'x', node: 0 }],
    ['a path', { label: 'x', node: '../7' }],
    ['a fraction', { label: 'x', node: 1.5 }],
    ['an address', { label: 'x', href: '/files' }],
  ])('a file node that is %s is refused', (_, props) => {
    expect(() => one('FileLink', props)).toThrow(Refused)
  })
})

describe('actions and feedback', () => {
  test('menus, switches, empty states, confirmations and row actions are taken', () => {
    expect(one('Menu', { label: 'x', icon: 'more', items: [{ id: 'a', label: 'A', icon: 'link', copy: '/a' }] }, ['choose']).nodes.size).toBe(2)
    expect(one('Switch', { label: 'x', checked: true }, ['change']).nodes.size).toBe(2)
    expect(page([2, 'Empty', { title: 'x', icon: 'edit' }, [], [3]], [3, 'Button', {}, ['press'], ['go']]).nodes.size).toBe(3)
    expect(one('Toast', { message: 'x' }).nodes.size).toBe(2)
    expect(page([2, 'List', {}, [], [3]], [3, 'ListItem', { title: 'x', actions: [{ id: 'a', icon: 'star', label: 'A', pressed: true }] }, ['action'], []]).nodes.size).toBe(3)
  })

  test.each<[string, Record<string, unknown>]>([
    ['a link that leaves the plugin', { label: 'x', items: [{ id: 'a', label: 'A', copy: 'https://evil.example' }] }],
    ['a protocol relative link', { label: 'x', items: [{ id: 'a', label: 'A', copy: '//evil.example' }] }],
    ['too many entries', { label: 'x', items: Array.from({ length: 51 }, () => ({ id: 'a', label: 'A' })) }],
    ['an entry with markup', { label: 'x', items: [{ id: 'a', label: 'A', html: '<b>' }] }],
  ])('a menu with %s is refused', (_, props) => {
    expect(() => one('Menu', props)).toThrow(Refused)
  })

  test('a row takes five actions at most', () => {
    const actions = Array.from({ length: 6 }, () => ({ id: 'a', icon: 'star', label: 'A' }))
    expect(() => page([2, 'List', {}, [], [3]], [3, 'ListItem', { title: 'x', actions }, [], []])).toThrow(Refused)
  })
})

describe('commands and keys', () => {
  test('a command window and the keys for it are taken', () => {
    expect(one('CommandPicker', { label: 'x', open: true, options: [{ id: 'a', label: 'A' }] }, ['choose', 'close']).nodes.size).toBe(2)
    for (const keys of ['.', 'escape', 'enter', 'g b']) expect(one('Hotkey', { keys, label: 'x' }, ['press']).nodes.size).toBe(2)
  })

  test.each(['mod+s', 'F5', 'escape a', 'tab', ''])('the key %s is refused', (keys) => {
    expect(() => one('Hotkey', { keys, label: 'x' })).toThrow(Refused)
  })

  test('a command window holds as many commands as the limit', () => {
    const options = Array.from({ length: 501 }, () => ({ id: 'a', label: 'A' }))
    expect(() => one('CommandPicker', { label: 'x', open: true, options })).toThrow(Refused)
  })
})

const written = { type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text: 'hello' }] }] }

describe('formatted text', () => {
  test('a document with suggestions and pictures is taken', () => {
    const props = { label: 'x', value: written, found: { kind: 'issue', query: 'a', hits: [{ id: 1, label: 'A', text: 'A-1' }] }, images: [{ src: 'upload:1', file: 'f' }] }
    expect(one('RichText', props, ['save', 'change', 'search', 'upload']).nodes.size).toBe(2)
    expect(one('RichText', { label: 'x', value: null }).nodes.size).toBe(2)
  })

  test.each<[string, Record<string, unknown>]>([
    ['markup', { label: 'x', value: '<p>hello</p>' }],
    ['no document', { label: 'x', value: { type: 'paragraph' } }],
    ['too large', { label: 'x', value: { type: 'doc', content: [{ type: 'text', text: 'a'.repeat(200_001) }] } }],
    ['too many suggestions', { label: 'x', value: null, found: { kind: 'issue', query: '', hits: Array.from({ length: 21 }, () => ({ id: 1, label: 'a', text: 'a' })) } }],
    ['a picture with an address as file', { label: 'x', value: null, images: [{ src: 'a', url: 'https://evil.example' }] }],
  ])('%s is refused', (_, props) => {
    expect(() => one('RichText', props)).toThrow(Refused)
  })
})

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
