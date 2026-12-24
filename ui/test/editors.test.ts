import { createElement } from 'react'
import { expect, test } from 'vitest'
import { Button, definePlugin, ListItem, List, Page, RichText, Text, TextField, useEditor, useState, type Doc } from '../src/index.ts'
import { missing, UI_LEVEL } from '../src/level.ts'
import { openPage } from '../src/testing.ts'

const doc = (text: string): Doc => ({ type: 'doc', content: [{ type: 'paragraph', content: [{ type: 'text', text }] }] })

function Draft() {
  const editor = useEditor()
  const [value, setValue] = useState<Doc | null>(null)
  const [said, setSaid] = useState('nothing')
  const publish = () => void editor.flush().then(({ stored, value: now }) => setSaid(stored ? JSON.stringify(now) : 'not stored'))
  return createElement(
    Page,
    { title: said },
    createElement(RichText, { editor, label: 'Text', value, session: { kind: 'draft', id: '1' }, onChange: setValue }),
    createElement(Button, { onPress: publish, children: 'Publish' }),
  )
}

function Answer() {
  const [text, setText] = useState('')
  return createElement(Page, { title: 'Answer', unsaved: text !== '' }, createElement(TextField, { label: 'Text', value: text, onChange: setText }))
}

function Trash() {
  const [asked, setAsked] = useState(false)
  const below = asked ? createElement(Text, null, 'Delete for good?') : undefined
  return createElement(Page, { title: 'Trash' }, createElement(List, null, createElement(ListItem, { title: 'Pier', below, onPress: () => setAsked(true) })))
}

definePlugin({ views: { Draft, Answer, Trash } })

test('storing now answers with the text', async () => {
  const page = await openPage({ view: 'Draft' })
  await page.fire(page.find('RichText'), 'change', doc('Pier 4'))
  await page.press(page.find('Button', 'Publish'))
  expect(page.find('Page').props.title).toContain('Pier 4')
  page.close()
})

test('a test says that the text could not be stored', async () => {
  const page = await openPage({ view: 'Draft', stores: () => false })
  await page.press(page.find('Button', 'Publish'))
  expect(page.find('Page').props.title).toBe('not stored')
  page.close()
})

test('an older a.cloud never says that it stored the text', async () => {
  const page = await openPage({ view: 'Draft', server: 80 })
  await page.press(page.find('Button', 'Publish'))
  expect(page.find('Page').props.title).toBe('not stored')
  page.close()
})

test('a page says that it holds words that are not saved', async () => {
  const page = await openPage({ view: 'Answer' })
  expect(page.find('Page').props.unsaved).toBe(false)
  await page.change(page.find('TextField', 'Text'), 'Yes')
  expect(page.find('Page').props.unsaved).toBe(true)
  page.close()
})

test('a question stands below its row', async () => {
  const page = await openPage({ view: 'Trash' })
  await page.fire(page.find('ListItem', 'Pier'), 'press', null)
  const row = page.find('ListItem', 'Pier')
  expect(row.children).toEqual([page.find('Text').id])
  expect(row.props).not.toHaveProperty('below')
  page.close()
})

test('a cloud before level 87 is told what is missing', () => {
  expect(UI_LEVEL).toBeGreaterThanOrEqual(87)
  expect(missing([[1, 'Page', { title: 'A', unsaved: false }, [], []]], 86)).toBe('Page.unsaved')
  expect(missing([[1, 'ListItem', { title: 'A' }, [], [2]]], 86)).toBe('ListItem.below')
  expect(missing([[1, 'ListItem', { title: 'A' }, [], []]], 86)).toBeNull()
  expect(missing([[1, 'IconButton', { icon: 'restore', label: 'Restore' }, [], []]], 86)).toBe('icon:restore')
  expect(missing([[1, 'Page', { title: 'A', heading: 'content' }, [], []]], 86)).toBe('Page.heading')
  expect(missing([[1, 'NavItem', { label: 'Sheets', icon: 'spreadsheet', to: '/sheets' }, [], []]], 86)).toBe('icon:types')
  expect(missing([[1, 'FileBar', { title: 'A', icon: 'document' }, [], []]], 86)).toBeNull()
  expect(missing([[1, 'IconButton', { icon: 'undo', label: 'Undo' }, [], []]], 86)).toBeNull()
})
