import { createElement } from 'react'
import { safeParse } from 'valibot'
import { afterEach, expect, test } from 'vitest'
import { applyCommit, emptyTree, keptTree } from '../src/check.ts'
import { Button, DockWindow, Page, TextField } from '../src/components.ts'
import { contract } from '../src/contract.ts'
import { useShared, useVisit } from '../src/hooks.ts'
import { missing } from '../src/level.ts'
import { definePlugin } from '../src/runtime.ts'
import { openPage } from '../src/testing.ts'

function Home({ label }: { label: string }) {
  const [, setOpen] = useShared('open', false)
  return createElement(Page, { title: label }, createElement(Button, { onPress: () => setOpen(true), children: 'Compose' }))
}

function Writing() {
  const [open, setOpen] = useShared('open', false)
  const [text, setText] = useShared('text', '')
  const visit = useVisit()
  if (!open) return null
  return createElement(
    DockWindow,
    { title: 'New', unsaved: text !== '', onClose: () => setOpen(false) },
    createElement(TextField, { label: 'Subject', value: text, onChange: setText }),
    createElement(Button, { onPress: () => void visit('post', '/send', { text }), children: 'Send' }),
  )
}

definePlugin({ views: { home: Home, other: Home }, windows: Writing })

let page: Awaited<ReturnType<typeof openPage>>

afterEach(() => page.close())

const reply = (path: { path: string }) => (path.path === '/other' ? { view: 'other', data: { label: 'Other' } } : path.path === '/home' ? { view: 'home', data: { label: 'Home' } } : {})

test('a window keeps what it holds while the view changes, and still reaches the server', async () => {
  page = await openPage({ view: 'home', data: { label: 'Home' }, visit: (visit) => reply(visit) })
  await page.press(page.find('Button', 'Compose'))
  await page.change(page.find('TextField', 'Subject'), 'Plans')
  const window = page.find('DockWindow')

  await page.press(page.find('Button', 'Send'))
  expect(page.visits.at(-1)).toMatchObject({ path: '/send', data: { text: 'Plans' } })
  await page.go('/other')

  expect(page.find('Page').props.title).toBe('Other')
  expect(page.find('TextField', 'Subject').props.value).toBe('Plans')
  expect(page.find('DockWindow').id).toBe(window.id)
  await page.change(page.find('TextField', 'Subject'), 'Plans for May')
  await page.press(page.find('Button', 'Send'))
  expect(page.visits.at(-1)).toMatchObject({ path: '/send', data: { text: 'Plans for May' } })
  await page.go('/home')
  expect(page.find('TextField', 'Subject').props.value).toBe('Plans for May')
})

test('the tree has one page and at most one root for windows', () => {
  const page = [1, 'Page', { title: 'x' }, [], []] as const
  const windows = [2, 'Windows', {}, [], [3]] as const
  const window = [3, 'DockWindow', { title: 'w' }, [], []] as const
  const wires = (...nodes: unknown[]) => nodes as Parameters<typeof applyCommit>[1]['nodes']
  const commit = (roots: number[], ...nodes: unknown[]) => applyCommit(emptyTree, { nodes: wires(...nodes), roots }, () => true, 'strict')

  const tree = commit([1, 2], page, windows, window)
  expect([...keptTree(tree).nodes.keys()].sort()).toEqual([2, 3])
  expect(keptTree(tree).roots).toEqual([2])
  expect(keptTree(commit([1], page))).toEqual(emptyTree)
  expect(() => commit([1, 4], page, [4, 'Page', { title: 'y' }, [], []])).toThrow('more than one root')
  expect(() => commit([1], [1, 'Page', { title: 'x' }, [], [3]], window)).toThrow('not allowed here')
})

test('the tools of a text stand below it from level 120 on', () => {
  const props = { label: 'Message', value: null, tools: 'below' }
  expect(safeParse(contract.RichText.props, props).success).toBe(true)
  expect(safeParse(contract.RichText.props, { ...props, tools: 'left' }).success).toBe(false)
  expect(missing([[2, 'RichText', props, ['change'], []]], 119)).toBe('RichText.tools')
  expect(missing([[2, 'RichText', props, ['change'], []]], 120)).toBeNull()
})
