import { createElement } from 'react'
import { expect, test } from 'vitest'
import { Button, FileLink, Page } from '../src/components.ts'
import { useVisit } from '../src/hooks.ts'
import { useState } from '../src/index.ts'
import { definePlugin } from '../src/runtime.ts'
import { openPage } from '../src/testing.ts'

function Exports() {
  const visit = useVisit()
  const [failure, setFailure] = useState('')
  const save = async () => setFailure((await visit('get', '/export', undefined, { download: 'export' })).download ?? '')
  return createElement(
    Page,
    { title: 'Exports' },
    createElement(Button, { onPress: () => void save(), children: 'Export' }),
    failure === '' ? null : createElement(FileLink, { label: failure, file: 'export' }),
  )
}

definePlugin({ views: { Exports } })

test('a visit names the file that is to be saved', async () => {
  const page = await openPage({ view: 'Exports' })
  await page.press(page.find('Button', 'Export'))

  expect(page.visits).toEqual([{ method: 'get', path: '/export', data: undefined, download: 'export' }])
  expect(page.all('FileLink')).toEqual([])
  page.close()
})

test('a file that came too late is given by a link', async () => {
  const page = await openPage({ view: 'Exports', visit: () => ({ errors: { download: 'late' } }) })
  await page.press(page.find('Button', 'Export'))

  expect(page.find('FileLink').props.label).toBe('late')
  page.close()
})

test('an older server is not asked to save, the link stands there', async () => {
  const page = await openPage({ view: 'Exports', server: 103 })
  await page.press(page.find('Button', 'Export'))

  expect(page.visits).toEqual([{ method: 'get', path: '/export', data: undefined }])
  expect(page.find('FileLink').props.label).toBe('late')
  page.close()
})
