import { createElement, useState } from 'react'
import { readFileSync } from 'node:fs'
import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { missing } from '../src/level.ts'
import { ICONS } from '../src/marks.ts'
import { Begin, BegunFiles, Button, definePlugin, FileBar, Form, Menu, Page, TextField, useBegun, useForm } from '../src/index.ts'
import type { BegunFile } from '../src/index.ts'
import { openPage } from '../src/testing.ts'

const about = { title: 'Offer', to: '/t/5' }

function Letter() {
  return createElement(
    Page,
    { title: 'Offer' },
    createElement(Begin, { what: 'event', with: { title: 'Offer', people: ['7', 'lena@example.com'], from: { at: '2027-01-14T14:00', zone: 'Europe/Berlin' }, about } }),
    createElement(Begin, { label: 'Begin with this mail', with: { title: 'Offer' } }),
    createElement(Menu, { label: 'More', items: [{ id: 'reply', label: 'Reply' }, { id: 'begin', begin: { with: { title: 'Offer' } } }] }),
  )
}

function Fields({ given }: { given: { title?: string; files?: BegunFile[] } | null }) {
  const form = useForm({ title: given?.title ?? '' })
  const [files, setFiles] = useState(given?.files ?? [])
  return createElement(
    Form,
    { onSubmit: () => form.post('/events') },
    createElement(TextField, { label: 'Title', ...form.field('title') }),
    createElement(BegunFiles, { files, onRemove: (id) => setFiles(files.filter((file) => file.id !== id)) }),
  )
}

function New() {
  const begun = useBegun('event')
  const [round, setRound] = useState(1)
  return createElement(Page, { title: 'New' }, createElement(Fields, { key: round, given: begun }), createElement(Button, { onPress: () => setRound(round + 1), children: 'Another' }))
}

function Late() {
  const [isOpen, setOpen] = useState(false)
  return createElement(Page, { title: 'Late' }, isOpen ? createElement(New2) : null, createElement(Button, { onPress: () => setOpen(!isOpen), children: 'Toggle' }))
}

function New2() {
  return createElement(TextField, { label: 'Title', value: useBegun('event')?.title ?? '' })
}

const File = () => createElement(Page, { title: 'a.pdf' }, createElement(FileBar, { title: 'a.pdf', icon: 'pdf', node: '5', end: [{ id: 'send', label: 'Send', icon: 'rocket', cloud: 'begin' }] }))

definePlugin({ views: { Letter, New, Late, File } })

const given = { what: 'event', values: { title: 'Offer', files: [{ id: 'begun-1', name: 'a.pdf', size: 3, type: 'application/pdf' }] } }

test('a page names what can begin and with which values', async () => {
  const page = await openPage({ view: 'Letter' })
  const event = page.all('Begin').find(({ props }) => props.what === 'event')
  const all = page.find('Begin', 'Begin with this mail')

  expect(event?.props).toMatchObject({ what: 'event', with: { title: 'Offer', about } })
  expect(all.props.label).toBe('Begin with this mail')
  expect(page.find('Menu').props.items[1]).toEqual({ id: 'begin', begin: { with: { title: 'Offer' } } })
  page.close()
})

test('the form starts with what was given, and with nothing when it was opened as usual', async () => {
  const begun = await openPage({ view: 'New', begun: given })
  const usual = await openPage({ view: 'New' })

  expect(begun.find('TextField', 'Title').props.value).toBe('Offer')
  expect(begun.find('BegunFiles').props.files).toHaveLength(1)
  expect(usual.find('TextField', 'Title').props.value).toBe('')
  begun.close()
  usual.close()
})

test('values for something else are not handed out', async () => {
  const page = await openPage({ view: 'New', begun: { ...given, what: 'task' } })

  expect(page.find('TextField', 'Title').props.value).toBe('')
  page.close()
})

test('the values are there once: not after another visit, and not in a form opened again', async () => {
  const page = await openPage({ view: 'New', begun: given })
  await page.go('/again')
  expect(page.find('TextField', 'Title').props.value).toBe('')
  page.close()

  const late = await openPage({ view: 'Late', begun: given })
  await late.press(late.find('Button', 'Toggle'))
  expect(late.find('TextField', 'Title').props.value).toBe('Offer')
  await late.press(late.find('Button', 'Toggle'))
  await late.press(late.find('Button', 'Toggle'))
  expect(late.find('TextField', 'Title').props.value).toBe('')
  late.close()
})

test('a file can leave the form', async () => {
  const page = await openPage({ view: 'New', begun: given })
  await page.fire(page.find('BegunFiles'), 'remove', 'begun-1')

  expect(page.find('BegunFiles').props.files).toEqual([])
  page.close()
})

test('a page says what it means in the types of the kit', () => {
  const takes = (value: object) => safeParse(contract.Begin.props, { what: 'event', with: value }).success

  expect(takes({ from: { day: '2027-01-14' }, files: [{ node: 5 }] })).toBe(true)
  expect(takes({ caseNumber: '17' })).toBe(true)
  expect(takes({ people: 'lena@example.com' })).toBe(false)
  expect(takes({ from: '14:00' })).toBe(false)
  expect(takes({ from: { at: 'Thursday', zone: 'Europe/Berlin' } })).toBe(false)
  expect(safeParse(contract.Begin.props, { what: 'party', with: {} }).success).toBe(false)
  expect(safeParse(contract.Begin.props, { what: 'cases:case', with: {} }).success).toBe(true)
})

test('an address outside of the plugin is not given on', async () => {
  function Outside() {
    return createElement(Page, { title: 'Outside' }, createElement(Begin, { what: 'event', with: { about: { title: 'Bank', to: 'https://bank.example' } } }))
  }
  definePlugin({ views: { Outside } })

  await expect(openPage({ view: 'Outside' })).rejects.toThrow('link leaves the plugin')
})

test('a cloud before it says what it lacks', () => {
  expect(missing([[2, 'Begin', { what: 'event', with: {} }, [], []]], 138)).toBe('Begin')
  expect(missing([[2, 'BegunFiles', { files: [] }, [], []]], 138)).toBe('BegunFiles')
  expect(missing([[2, 'Menu', { label: 'More', items: [{ id: 'b', begin: { with: {} } }] }, [], []]], 138)).toBe('Menu.begin')
  expect(missing([[2, 'FileBar', { icon: 'pdf', end: [{ id: 's', label: 'Send', icon: 'rocket', cloud: 'begin' }] }, [], []]], 138)).toBe('FileBar.begin')
  expect(missing([[2, 'Begin', { what: 'event', with: {} }, [], []]], 139)).toBeNull()
})

test('the command line knows the icons of the kit', () => {
  const known = readFileSync(new URL('../../crates/acloud-cli/src/begins/icons.txt', import.meta.url), 'utf8')

  expect(known.trimEnd().split('\n')).toEqual([...ICONS])
})
