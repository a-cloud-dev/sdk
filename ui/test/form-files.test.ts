import { createElement } from 'react'
import { expect, test } from 'vitest'
import { Button, FileField, Form, Page } from '../src/components.ts'
import { useForm } from '../src/hooks.ts'
import { definePlugin } from '../src/runtime.ts'
import { openPage } from '../src/testing.ts'

function Attach() {
  const form = useForm({ title: 'Plan' })
  return createElement(
    Page,
    { title: 'Attach' },
    createElement(
      Form,
      { onSubmit: () => form.post('/', { onSuccess: form.reset }) },
      createElement(FileField, { label: 'File', ...form.files }),
      createElement(Button, { type: 'submit', children: 'Add' }),
    ),
  )
}

definePlugin({ views: { Attach } })

const picked = [{ id: 'b1', name: 'a.pdf', size: 3 }]

test('a form sends the chosen files once', async () => {
  const page = await openPage({ view: 'Attach' })

  await page.fire(page.find('FileField', 'File'), 'change', picked)
  await page.press(page.find('Button', 'Add'))
  await page.press(page.find('Button', 'Add'))

  expect(page.visits.map((visit) => visit.files)).toEqual([['b1'], undefined])
  page.close()
})

test('refused files stay chosen and say why', async () => {
  const page = await openPage({ view: 'Attach', visit: () => ({ errors: { files: 'choose it again' } }) })

  await page.fire(page.find('FileField', 'File'), 'change', picked)
  await page.press(page.find('Button', 'Add'))
  await page.press(page.find('Button', 'Add'))

  expect(page.visits.map((visit) => visit.files)).toEqual([['b1'], ['b1']])
  expect(page.find('FileField', 'File').props.error).toBe('choose it again')
  page.close()
})

test('a sent form has an empty field that works again', async () => {
  const page = await openPage({ view: 'Attach' })
  const first = page.find('FileField', 'File').id

  await page.fire(page.find('FileField', 'File'), 'change', picked)
  await page.press(page.find('Button', 'Add'))
  const second = page.find('FileField', 'File').id
  await page.fire(page.find('FileField', 'File'), 'change', [{ id: 'b2', name: 'b.pdf', size: 3 }])
  await page.press(page.find('Button', 'Add'))

  expect(second).not.toBe(first)
  expect(page.visits.map((visit) => visit.files)).toEqual([['b1'], ['b2']])
  expect(page.find('FileField', 'File').id).not.toBe(second)
  page.close()
})
