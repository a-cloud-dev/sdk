import { createElement as h } from 'react'
import { expect, test } from 'vitest'
import { Button, Page, Stack, Text, TextField, definePlugin, useAct, useForm, useState, type Json } from '../src/index.ts'
import { openPage, type Options, type Reply } from '../src/testing.ts'

function Notes() {
  const act = useAct()
  const form = useForm({ title: '' })
  const [asked, setAsked] = useState('')
  const send = () => void act.run('post', '/notes', { title: 'Tea' }, { done: 'saved', background: true })
  const look = async () => {
    const found = await act.ask<{ total: number }>('get', '/total')
    setAsked(found === undefined ? 'nothing' : String(found.total))
  }
  const twice = () => {
    send()
    send()
  }
  return h(
    Page,
    { title: act.message, lead: asked },
    h(
      Stack,
      null,
      h(Button, { onPress: send, disabled: act.busy, children: 'Save' }),
      h(Button, { onPress: twice, children: 'Twice' }),
      h(Button, { onPress: () => void look(), children: 'Look' }),
      h(Button, { onPress: () => act.say('own'), children: 'Say' }),
      h(TextField, { label: 'Title', ...form.field('title') }),
      h(Button, { onPress: () => form.post('/form'), children: 'Send' }),
      h(Text, null, form.error ?? 'fine'),
    ),
  )
}

definePlugin({ views: { Notes }, messages: { en: { saved: 'Saved.', own: 'My own words', 'title.taken': 'That title is taken.' }, de: { saved: 'Gespeichert.' } } })

const opened = (reply: Reply = {}, more: Partial<Options> = {}) => openPage({ view: 'Notes', visit: () => reply, ...more })

test('what was done is said in the words of the app, and options go with the visit', async () => {
  const page = await opened()
  await page.press(page.find('Button', 'Save'))
  expect(page.find('Page').props.title).toBe('Saved.')
  expect(page.visits).toEqual([{ method: 'post', path: '/notes', data: { title: 'Tea' }, background: true }])
  expect(page.find('Button', 'Save').props.disabled).toBe(false)
  page.close()
})

test.each([
  ['no connection', { visit: 'failed 0' }, 'No connection to the server. Check your network and try again.'],
  ['signed out', { call: 'failed 401' }, 'You are signed out. Sign in on a new tab and try again. What you wrote here stays.'],
  ['no right', { visit: 'failed 403' }, 'You do not have permission to do that.'],
  ['gone', { visit: 'failed 404' }, 'This item no longer exists'],
  ['a fault', { visit: 'failed 500' }, 'Something went wrong. Please try again.'],
  ['refused without a word', { call: 'invalid' }, 'Something went wrong. Please try again.'],
  ['refused with a key of the app', { title: 'title.taken' }, 'That title is taken.'],
  ['refused with words', { call: 'Only on weekdays.' }, 'Only on weekdays.'],
])('%s is said in words', async (_name, errors, words) => {
  const page = await opened({ errors })
  await page.press(page.find('Button', 'Save'))
  expect(page.find('Page').props.title).toBe(words)
  page.close()
})

test('the words are those of the language', async () => {
  const page = await opened({ errors: { visit: 'failed 0' } }, { locale: 'de' })
  await page.press(page.find('Button', 'Save'))
  expect(page.find('Page').props.title).toBe('Keine Verbindung zum Server. Prüfe dein Netzwerk und versuche es erneut.')
  page.close()
})

test('the same change asked twice at once is made once', async () => {
  const page = await opened()
  await page.press(page.find('Button', 'Twice'))
  expect(page.visits).toHaveLength(1)
  await page.press(page.find('Button', 'Save'))
  expect(page.visits).toHaveLength(2)
  page.close()
})

test('an answer comes back, and a missing one is said without losing the page', async () => {
  let value: Json | undefined = { total: 7 }
  const page = await openPage({ view: 'Notes', visit: () => (value === undefined ? { errors: { call: 'failed 403' } } : { value }) })
  await page.press(page.find('Button', 'Look'))
  expect(page.find('Page').props).toMatchObject({ title: '', lead: '7' })
  value = undefined
  await page.press(page.find('Button', 'Look'))
  expect(page.find('Page').props).toMatchObject({ title: 'You do not have permission to do that.', lead: 'nothing' })
  await page.press(page.find('Button', 'Say'))
  expect(page.find('Page').props.title).toBe('My own words')
  page.close()
})

test('a form says why it could not be sent, also when no field is wrong', async () => {
  const page = await opened({ errors: { visit: 'failed 0' } })
  await page.press(page.find('Button', 'Send'))
  expect(page.find('Text', 'No connection to the server. Check your network and try again.')).toBeTruthy()
  page.close()
})
