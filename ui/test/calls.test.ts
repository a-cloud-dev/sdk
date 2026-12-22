import { createElement, useState } from 'react'
import { expect, test } from 'vitest'
import { Button, FileField, Page } from '../src/components.ts'
import { useCall, useRemember, useVisit } from '../src/hooks.ts'
import { definePlugin } from '../src/runtime.ts'
import { openPage } from '../src/testing.ts'

function Ask() {
  const call = useCall()
  const visit = useVisit()
  const [count, setCount] = useRemember(0, 'count')
  const [files, setFiles] = useState<string[]>([])
  const [answer, setAnswer] = useState('none')
  const ask = () => void call('get', '/total').then(({ data }) => setAnswer(String(data)))
  return createElement(
    Page,
    { title: `${answer} ${count}` },
    createElement(Button, { onPress: ask, children: 'Ask' }),
    createElement(Button, { onPress: () => setCount(count + 1), children: 'Count' }),
    createElement(FileField, { label: 'Scan', onChange: (picked) => setFiles(picked.map((file) => file.id)) }),
    createElement(Button, { onPress: () => void visit('post', '/scans', {}, { files, background: true }), children: 'Send' }),
  )
}

definePlugin({ views: { Ask } })

test('a call returns a value without loading the page again', async () => {
  const page = await openPage({ view: 'Ask', visit: () => ({ value: 7 }) })

  await page.press(page.find('Button', 'Ask'))

  expect(page.find('Page').props.title).toBe('7 0')
  expect(page.visits).toEqual([{ method: 'get', path: '/total', data: undefined, call: true }])
  page.close()
})

test('remembered state is there when the page is opened again', async () => {
  const page = await openPage({ view: 'Ask', remembered: { count: 4 } })

  await page.press(page.find('Button', 'Count'))

  expect(page.find('Page').props.title).toBe('none 5')
  page.close()
})

test('uploaded files go with the visit', async () => {
  const page = await openPage({ view: 'Ask' })

  await page.fire(page.find('FileField', 'Scan'), 'change', [{ id: 'b1', name: 'a.pdf', size: 3 }])
  await page.press(page.find('Button', 'Send'))

  expect(page.visits).toEqual([{ method: 'post', path: '/scans', data: {}, files: ['b1'], background: true }])
  page.close()
})
