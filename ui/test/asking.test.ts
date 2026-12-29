import { createElement as h } from 'react'
import { expect, test } from 'vitest'
import { Button, definePlugin, Page, reasonOf, useAct, useState, useVisit } from '../src/index.ts'
import { openPage } from '../src/testing.ts'

function Letter() {
  const [unsaved, setUnsaved] = useState(true)
  const [told, setTold] = useState('')
  const visit = useVisit()
  const act = useAct()
  const leave = async () => setTold(JSON.stringify(await visit('get', '/letters', undefined, { asks: true })))
  return h(
    Page,
    { title: 'Letter', unsaved, lead: `${told}${act.message}` },
    h(Button, { onPress: () => void leave(), children: 'Letters' }),
    h(Button, { onPress: () => void visit('get', '/more'), children: 'More' }),
    h(Button, { onPress: () => void act.run('get', '/letters', undefined, { asks: true, done: 'There' }).then((went) => setTold(String(went))), children: 'Act' }),
    h(
      Button,
      {
        onPress: () => {
          setUnsaved(false)
          void leave()
        },
        children: 'Throw away',
      },
    ),
  )
}

definePlugin({ views: { Letter } })

test('who stays keeps the page, and nothing is sent', async () => {
  const page = await openPage({ view: 'Letter', leaves: () => false })
  await page.press(page.find('Button', 'Letters'))
  expect(page.visits).toEqual([])
  expect(page.find('Page').props.lead).toBe('{"visit":"stayed"}')
  page.close()
})

test('an act of who stays was not done, and has nothing to say', async () => {
  const page = await openPage({ view: 'Letter', leaves: () => false })
  await page.press(page.find('Button', 'Act'))
  expect(page.find('Page').props.lead).toBe('false')
  page.close()
})

test.each(['More', 'Throw away'])('%s goes without a question', async (name) => {
  const page = await openPage({ view: 'Letter', leaves: () => false })
  await page.press(page.find('Button', name))
  expect(page.visits).toHaveLength(1)
  page.close()
})

test('who leaves goes on, and an older cloud is not asked to ask', async () => {
  for (const options of [{}, { server: 137, leaves: () => false }]) {
    const page = await openPage({ view: 'Letter', ...options })
    await page.press(page.find('Button', 'Letters'))
    expect(page.visits).toEqual([{ method: 'get', path: '/letters', data: undefined }])
    page.close()
  }
})

test('the words for a failure are there for every page', () => {
  const t = (key: string) => (key === 'full' ? 'The berth is taken' : key)
  expect(reasonOf({ visit: 'failed 0' }, 'en', t)).toContain('No connection')
  expect(reasonOf({ berth: 'full' }, 'en', t)).toBe('The berth is taken')
  expect(reasonOf({ visit: 'stayed' }, 'en', t)).toBeUndefined()
  expect(reasonOf({}, 'en', t)).toBeUndefined()
})
