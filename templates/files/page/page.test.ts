import { openPage } from '@a-cloud/ui/testing'
import { expect, test } from 'vitest'
import './index.tsx'

test('a document is sent with its file', async () => {
  const page = await openPage({
    view: 'Documents',
    data: { documents: [] },
    visit: () => ({ data: { documents: [{ id: 1, title: 'Plan', file: 'b1' }] } }),
  })

  await page.change(page.find('TextField', 'Title'), 'Plan')
  await page.fire(page.find('FileField', 'File'), 'change', [{ id: 'b1', name: 'plan.txt', size: 4 }])
  await page.press(page.find('Button', 'Add'))
  await page.press(page.find('IconButton', 'Remove: Plan'))

  expect(page.visits).toEqual([
    { method: 'post', path: '/', data: { title: 'Plan' }, files: ['b1'] },
    { method: 'delete', path: '/1', data: undefined },
  ])
  expect(page.all('FileLink').map((link) => link.props.label)).toEqual(['Plan'])
  page.close()
})
