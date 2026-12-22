import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'

test('a new note is sent to the plugin and listed', async () => {
  const page = await openPage({
    view: 'Notes',
    data: { notes: [] },
    visit: () => ({ data: { notes: [{ id: 1, title: 'Milk', done: false }] } }),
  })

  await page.change(page.find('TextField', 'Title'), 'Milk')
  await page.press(page.find('Button', 'Add'))

  expect(page.visits).toEqual([{ method: 'post', path: '/', data: { title: 'Milk' } }])
  expect(page.all('ListItem').map((item) => item.props.title)).toEqual(['Milk'])
  expect(page.find('TextField', 'Title').props.value).toBe('')
  page.close()
})

test('a refused note shows why', async () => {
  const page = await openPage({ view: 'Notes', visit: () => ({ errors: { title: 'a note needs a title' } }) })

  await page.press(page.find('Button', 'Add'))

  expect(page.find('TextField', 'Title').props.error).toBe('a note needs a title')
  page.close()
})

test('a note is ticked off by its row action', async () => {
  const page = await openPage({ view: 'Notes', data: { notes: [{ id: 1, title: 'Milk', done: false }] } })

  await page.fire(page.find('ListItem', 'Milk'), 'action', 'done')

  expect(page.visits).toEqual([{ method: 'post', path: '/1/done', data: undefined }])
  page.close()
})
