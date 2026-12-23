import { createElement } from 'react'
import { expect, test } from 'vitest'
import { Page, Surface, definePlugin, useSurface, useState } from '../src/index.ts'
import { openPage } from '../src/testing.ts'

function Editor() {
  const editor = useSurface()
  const [saved, setSaved] = useState('')
  return createElement(
    Page,
    { title: saved },
    createElement(Surface, {
      name: 'editor',
      label: 'Editor',
      surface: editor,
      data: { to: 'https://elsewhere.example' },
      onMessage: ({ type, data }) => {
        setSaved(`${type} ${String(data)}`)
        editor.send('stored', data)
      },
    }),
  )
}

definePlugin({ views: { editor: Editor } })

test('a page talks with its surface in both directions', async () => {
  const page = await openPage({ view: 'editor' })
  await page.fire(page.find('Surface', 'Editor'), 'message', { type: 'save', data: 7 })
  expect(page.find('Page').props.title).toBe('save 7')
  expect(page.surfaced).toEqual([{ node: page.find('Surface').id, type: 'stored', data: 7 }])
  page.close()
})
