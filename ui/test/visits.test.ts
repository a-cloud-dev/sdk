import { createElement } from 'react'
import { expect, test } from 'vitest'
import { Button, Form, Page } from '../src/components.ts'
import { useForm } from '../src/hooks.ts'
import { definePlugin } from '../src/runtime.ts'
import { openPage } from '../src/testing.ts'

function Edit() {
  const form = useForm({})
  return createElement(
    Page,
    { title: 'Edit' },
    createElement(Form, { error: form.error, onSubmit: () => form.put('/1', { only: ['note'] }) }, createElement(Button, { type: 'submit', children: 'Save' })),
  )
}

const Shown = ({ title = '' }: { title?: string }) => createElement(Page, { title })

definePlugin({ views: { Edit, Shown } })

test('an error without a field belongs to the form', async () => {
  const page = await openPage({ view: 'Edit', visit: () => ({ errors: { '': 'somebody else changed it' } }) })

  await page.press(page.find('Button', 'Save'))

  expect(page.find('Form').props.error).toBe('somebody else changed it')
  expect(page.visits).toEqual([{ method: 'put', path: '/1', data: {}, only: ['note'] }])
  page.close()
})

test('a redirect to another view draws that view', async () => {
  const page = await openPage({ view: 'Edit', visit: () => ({ view: 'Shown', data: { title: 'Saved' } }) })

  await page.press(page.find('Button', 'Save'))

  expect(page.find('Page').props.title).toBe('Saved')
  page.close()
})
