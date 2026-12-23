import { createElement } from 'react'
import { safeParse } from 'valibot'
import { expect, test } from 'vitest'
import { contract } from '../src/contract.ts'
import { missing, UI_LEVEL } from '../src/level.ts'
import { Button, Page, Surface, definePlugin, useSurface } from '../src/index.ts'
import { openPage } from '../src/testing.ts'

function Sheet() {
  const canvas = useSurface()
  return createElement(
    Page,
    { title: 'Sheet' },
    createElement(Surface, { name: 'grid', label: 'Grid', height: 'fill', surface: canvas }),
    createElement(Button, { onPress: canvas.focus, children: 'Back to the grid' }),
  )
}

definePlugin({ views: { sheet: Sheet } })

test('a page puts the keyboard into its surface', async () => {
  const page = await openPage({ view: 'sheet' })
  await page.press(page.find('Button'))
  expect(page.focused).toEqual([page.find('Surface').id])
  page.close()
})

test('a cloud before it is not asked and says what it lacks', async () => {
  const page = await openPage({ view: 'sheet', server: 54 })
  expect(page.focused).toEqual([])
  page.close()
  expect(missing([[2, 'Surface', { name: 'grid', label: 'Grid', height: 'fill' }, [], []]], 54)).toBe('Surface.fill')
  expect(missing([[2, 'Surface', { name: 'grid', label: 'Grid', autoFocus: true }, [], []]], 54)).toBe('Surface.autoFocus')
  expect(UI_LEVEL).toBeGreaterThanOrEqual(65)
})

test('a surface fills or has a height of its own', () => {
  const props = { name: 'grid', label: 'Grid' }
  expect(safeParse(contract.Surface.props, { ...props, height: 'fill' }).success).toBe(true)
  expect(safeParse(contract.Surface.props, { ...props, height: 320 }).success).toBe(true)
  expect(safeParse(contract.Surface.props, { ...props, height: 'all' }).success).toBe(false)
})
